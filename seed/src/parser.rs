//! Recursive-descent parser for Draft 0.3 surface syntax, with the
//! infix-chain fixity pass described in the grammar chapter.
//!
//! The input must be a layout-processed token stream (see [`crate::layout`]).
//! Parsing records infix chains as [`Term::Infix`]; a fixity pass over the
//! whole parsed module then resolves them, so fixity declaration order does
//! not matter within a module. `$` needs no declaration: it is reserved
//! right-associative application looser than every ordinary operator.

use crate::ast::*;
#[path = "parser_shapes.rs"]
pub(crate) mod shapes;
use crate::lexer::{Span, Tok, Token};
use crate::{Error, Result};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- fixities

/// Fixity of an operator: associativity and precedence 0 through 9.
pub type Fixity = (Assoc, u8);

/// Operator fixities visible to one module: imported declarations plus the
/// module's own, which shadow the imported ones.
#[derive(Clone, Debug, Default)]
pub struct FixityTable {
    map: BTreeMap<String, Option<Fixity>>,
}

impl FixityTable {
    #[crate::grows_stack]
    pub fn new() -> Self {
        let mut map = BTreeMap::new();
        map.insert(">>>".to_string(), Some((Assoc::Right, 9)));
        FixityTable { map }
    }

    /// Fixity of `op` if it is declared.
    #[crate::grows_stack]
    pub fn get(&self, op: &str) -> Option<Fixity> {
        self.map.get(op).copied().flatten()
    }

    /// Declare `op`'s fixity. Redeclaring the same fixity is accepted;
    /// a conflicting redeclaration is an error.
    #[crate::grows_stack]
    pub fn insert(&mut self, op: &str, assoc: Assoc, prec: u8) -> Result<()> {
        if prec > 9 {
            return Err(Error::plain(format!(
                "fixity precedence {prec} is out of range; precedences run from 0 to 9"
            )));
        }
        match self.map.get(op) {
            Some(&Some((a, p))) if (a, p) == (assoc, prec) => Ok(()),
            Some(&Some((a, p))) => Err(Error::plain(format!(
                "conflicting fixity declarations for `{op}`: already {a:?} {p}, now {assoc:?} {prec}"
            ))),
            None | Some(None) => {
                self.map.insert(op.to_string(), Some((assoc, prec)));
                Ok(())
            }
        }
    }

    /// Merge two tables; entries of `other` shadow entries of `self`.
    pub fn merge(&self, other: &FixityTable) -> FixityTable {
        let mut map = self.map.clone();
        for (k, v) in &other.map {
            map.insert(k.clone(), *v);
        }
        FixityTable { map }
    }
}

/// One parsed signature block item: an associated type member, a
/// method signature, a method's default equation, or a class law
/// declaration.
enum SigItem {
    Member(Decl),
    Method((Name, Type)),
    Default(Equation),
    Law((Name, Type)),
}

/// The declared name of a signature's type member.
#[crate::grows_stack]
fn sig_member_name(d: &Decl) -> Name {
    match d {
        Decl::OpaqueType(o) => o.name.clone(),
        Decl::Data(t) => t.name.clone(),
        Decl::TypeFamily(tf) => tf.name.clone(),
        Decl::TypeAlias(a) => a.name.clone(),
        Decl::OpenData(o) => o.name.clone(),
        Decl::Codata(r) => r.name.clone(),
        Decl::Signature(s) => s.name.clone(),
        Decl::Attributed { inner, .. } => sig_member_name(inner),
        other => {
            let _ = other;
            Name::new("_", Span::new(0, 0))
        }
    }
}

/// A parsed module together with the fixity table for parsing the next one.
#[derive(Debug)]
pub struct ParsedModule {
    pub module: Module,
    pub fixities: FixityTable,
}

/// A parsed source file: one or more modules, plus each module's merged fixity
/// table.
#[derive(Debug)]
pub struct ParsedModules {
    pub modules: Vec<Module>,
    pub fixities: std::collections::HashMap<String, FixityTable>,
    pub exported_fixities: std::collections::HashMap<String, FixityTable>,
}

/// Parse one module from a layout-processed token stream (preserving `deriving` clauses
/// for relational Step 2 deriving).
#[crate::grows_stack]
pub fn parse_module(tokens: &[Token], imported: &FixityTable) -> Result<ParsedModule> {
    let mut p = Parser::new(tokens);
    let mut module = p.parse_file_module(true)?;
    p.expect_eof()?;
    if module.inner_attrs.is_empty()
        && module.params.is_empty()
        && module.imports.is_empty()
        && module.decls.len() == 1
        && matches!(&module.decls[0], Decl::Module(_))
    {
        if let Decl::Module(sub) = module.decls.into_iter().next().unwrap() {
            module = *sub;
        } else {
            unreachable!()
        }
    }
    let own = owned_fixities(&module, &p.own_fixities)?;
    let fixities = imported.merge(&own);
    resolve_module(&mut module, &fixities)?;
    module.imports = module
        .decls
        .iter()
        .filter_map(|d| match d {
            Decl::Import(i) => Some(i.clone()),
            _ => None,
        })
        .collect();
    Ok(ParsedModule { module, fixities })
}

/// Parse a whole source file.
pub fn parse_modules(
    tokens: &[Token],
    base: &FixityTable,
    tables: &std::collections::HashMap<String, FixityTable>,
) -> Result<ParsedModules> {
    parse_modules_with_root(tokens, "", base, tables)
}

/// Parse a whole source file, assigning `default_root` to an implicit/parameterized
/// root module (when the file is not a single-file multi-module wrapper).
pub fn parse_modules_with_root(
    tokens: &[Token],
    default_root: &str,
    base: &FixityTable,
    tables: &std::collections::HashMap<String, FixityTable>,
) -> Result<ParsedModules> {
    parse_modules_with_root_opts(tokens, default_root, true, base, tables)
}

/// [`parse_modules_with_root`] with explicit control over whether a file
/// consisting solely of `module ...` declarations collapses into top-level
/// modules (`allow_multi_wrapper = true`) or nests under `default_root`
/// (`allow_multi_wrapper = false`).
pub fn parse_modules_with_root_opts(
    tokens: &[Token],
    default_root: &str,
    allow_multi_wrapper: bool,
    base: &FixityTable,
    tables: &std::collections::HashMap<String, FixityTable>,
) -> Result<ParsedModules> {
    resolve_fixity_headers(
        fixity_headers_with_root_opts(tokens, default_root, allow_multi_wrapper)?,
        base,
        tables,
    )
}

fn resolve_nested_fixity_target(
    current: &str,
    raw: &str,
    parent_map: &std::collections::HashMap<String, String>,
    has_module: impl Fn(&str) -> bool,
) -> String {
    let mut cur = Some(current);
    while let Some(anc) = cur {
        if !anc.is_empty() {
            let candidate = format!("{anc}/{raw}");
            if has_module(&candidate) {
                return candidate;
            }
        }
        cur = parent_map.get(anc).map(String::as_str);
    }
    raw.to_string()
}

pub(crate) fn resolve_fixity_headers(
    modules: Vec<(Module, FixityTable)>,
    base: &FixityTable,
    tables: &std::collections::HashMap<String, FixityTable>,
) -> Result<ParsedModules> {
    let exported_fixities = export_fixity_headers(&modules, tables)?;
    let implicit = exported_fixities
        .get("prelude")
        .or_else(|| tables.get("prelude"))
        .unwrap_or(base);
    let mut parent_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut local_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (m, _) in &modules {
        local_names.insert(m.name.text.clone());
        if let Some(p) = &m.parent_module {
            parent_map.insert(m.name.text.clone(), p.clone());
        }
    }
    let mut out = Vec::new();
    let mut fixities = std::collections::HashMap::new();
    for (mut module, own) in modules {
        let mut table = module
            .parent_module
            .as_deref()
            .and_then(|p| fixities.get(p))
            .cloned()
            .unwrap_or_else(|| implicit.clone());
        for imp in &module.imports {
            let raw = imp.path.parts().join("/");
            let name = resolve_nested_fixity_target(
                &module.name.text,
                &raw,
                &parent_map,
                |cand| local_names.contains(cand) || exported_fixities.contains_key(cand) || tables.contains_key(cand),
            );
            if let Some(t) = exported_fixities.get(&name).or_else(|| tables.get(&name)) {
                table = table.merge(&import_fixities(imp, t, false));
            }
        }
        table = table.merge(&own);
        resolve_module(&mut module, &table)?;
        fixities.insert(module.name.text.clone(), table);
        out.push(module);
    }
    Ok(ParsedModules { modules: out, fixities, exported_fixities })
}

fn collect_fixity_decls(decls: &[Decl], out: &mut FixityTable) -> Result<()> {
    for decl in decls {
        let mut cur = decl;
        while let Decl::Attributed { inner, .. } = cur {
            cur = inner;
        }
        if let Decl::Fixity(f) = cur {
            for op in &f.ops {
                out.insert(&op.text, f.assoc, f.prec)
                    .map_err(|e| Error::at(op.span, e.message))?;
            }
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn flatten_nested_modules(
    mut module: Module,
    parent_name: Option<&str>,
    out: &mut Vec<(Module, FixityTable)>,
) -> Result<()> {
    if let Some(parent) = parent_name {
        module.parent_module = Some(parent.to_string());
        module.name.text = format!("{parent}/{}", module.name.text);
    }
    let full_name = module.name.text.clone();
    let mut kept_decls = Vec::with_capacity(module.decls.len());
    let mut children: Vec<Module> = Vec::new();
    for decl in std::mem::take(&mut module.decls) {
        match decl {
            Decl::Module(sub) => children.push(*sub),
            Decl::Attributed { attrs, inner } => match *inner {
                Decl::Module(mut sub) => {
                    let mut merged_attrs = attrs;
                    merged_attrs.extend(sub.attrs);
                    sub.attrs = merged_attrs;
                    children.push(*sub);
                }
                other => kept_decls.push(Decl::Attributed {
                    attrs,
                    inner: Box::new(other),
                }),
            },
            other => kept_decls.push(other),
        }
    }
    module.decls = kept_decls;
    module.imports = module
        .decls
        .iter()
        .filter_map(|d| match d {
            Decl::Import(i) => Some(i.clone()),
            _ => None,
        })
        .collect();
    let mut own = FixityTable::new();
    collect_fixity_decls(&module.decls, &mut own)?;
    let own = owned_fixities(&module, &own)?;
    out.push((module, own));
    for child in children {
        flatten_nested_modules(child, Some(&full_name), out)?;
    }
    Ok(())
}

fn unwrap_module_decl(d: Decl) -> std::result::Result<Module, Decl> {
    match d {
        Decl::Module(sub) => Ok(*sub),
        Decl::Attributed { attrs, inner } => match *inner {
            Decl::Module(mut sub) => {
                let mut merged = attrs;
                merged.extend(sub.attrs);
                sub.attrs = merged;
                Ok(*sub)
            }
            other => Err(Decl::Attributed {
                attrs,
                inner: Box::new(other),
            }),
        },
        other => Err(other),
    }
}

#[crate::grows_stack]
fn is_module_decl_ref(d: &Decl) -> bool {
    match d {
        Decl::Module(_) => true,
        Decl::Attributed { inner, .. } => is_module_decl_ref(inner),
        _ => false,
    }
}

pub fn fixity_headers(tokens: &[Token]) -> Result<Vec<(Module, FixityTable)>> {
    fixity_headers_with_root(tokens, "")
}

pub fn fixity_headers_with_root(tokens: &[Token], default_root: &str) -> Result<Vec<(Module, FixityTable)>> {
    fixity_headers_with_root_opts(tokens, default_root, true)
}

pub fn fixity_headers_with_root_opts(
    tokens: &[Token],
    default_root: &str,
    allow_multi_wrapper: bool,
) -> Result<Vec<(Module, FixityTable)>> {
    file_headers(tokens, default_root, allow_multi_wrapper, true)
}

// A REPL entry is a fragment. Preserve aliases and spreads while deciding
// which signatures to hold. The complete session goes through normal lowering.
pub(crate) fn repl_declarations(tokens: &[Token], root: &str, fix: &FixityTable) -> Result<ParsedModules> {
    resolve_fixity_headers(file_headers(tokens, root, true, false)?, fix, &std::collections::HashMap::new())
}

fn file_headers(tokens: &[Token], default_root: &str, allow_multi_wrapper: bool, lower_shapes: bool)
    -> Result<Vec<(Module, FixityTable)>>
{
    let mut p = Parser::new(tokens);
    let mut root = p.parse_file_module(lower_shapes)?;
    p.expect_eof()?;
    if allow_multi_wrapper
        && !root.explicit_name
        && root.params.is_empty()
        && root.imports.is_empty()
        && !root.decls.is_empty()
        && root.decls.iter().all(is_module_decl_ref)
    {
        let mut modules = Vec::new();
        for (idx, d) in root.decls.into_iter().enumerate() {
            if let Ok(mut sub) = unwrap_module_decl(d) {
                if idx == 0 && !root.inner_attrs.is_empty() {
                    let mut attrs = root.inner_attrs.clone();
                    attrs.extend(sub.inner_attrs);
                    sub.inner_attrs = attrs;
                }
                flatten_nested_modules(sub, None, &mut modules)?;
            }
        }
        return Ok(modules);
    }
    if root.name.text.is_empty() && !default_root.is_empty() {
        root.name.text = default_root.to_string();
    }
    let mut modules = Vec::new();
    flatten_nested_modules(root, None, &mut modules)?;
    Ok(modules)
}

fn is_operator_spelling(name: &str) -> bool {
    name.chars().next().is_some_and(|c| "!#$%&*+./<=>?@\\^|-~:".contains(c))
}

#[crate::grows_stack]
fn declared_operators(decl: &Decl, out: &mut FixityTable) {
    let mut add = |name: &Name| {
        if is_operator_spelling(&name.text) {
            out.map.entry(name.text.clone()).or_insert(None);
        }
    };
    match decl {
        Decl::ValueSig { name, .. } => add(name),
        Decl::Equation { eq, .. } => add(&eq.name),
        Decl::Signature(s) => for (name, _) in &s.methods { add(name); },
        Decl::Foreign(f) if f.is_import => add(&f.name),
        Decl::Prim(p) => add(&p.name),
        Decl::Effect(e) => for (name, _) in &e.ops { add(name); },
        Decl::Meta(MetaDecl::FnSig { name, .. }) => add(name),
        Decl::Meta(MetaDecl::FnEq { eq }) => add(&eq.name),
        Decl::Attributed { inner, .. } => declared_operators(inner, out),
        Decl::Module(sub) => {
            for d in &sub.decls {
                declared_operators(d, out);
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn owned_fixities(module: &Module, declared: &FixityTable) -> Result<FixityTable> {
    let mut own = FixityTable::new();
    for decl in &module.decls { declared_operators(decl, &mut own); }
    for op in declared.map.keys() {
        if !own.map.contains_key(op) {
            let span = module.decls.iter().find_map(|d| match d {
                Decl::Fixity(f) => f.ops.iter().find(|n| n.text == *op).map(|n| n.span),
                _ => None,
            }).unwrap_or(module.span);
            return Err(Error::at(span, format!(
                "only the module declaring operator `{op}` may declare its fixity; an importer must inherit it"
            )));
        }
    }
    Ok(own.merge(declared))
}

fn import_qualifier(imp: &Import) -> String {
    imp.alias.as_ref().map(|n| n.text.clone()).unwrap_or_else(|| {
        imp.path.parts().last().copied().unwrap_or("").to_string()
    })
}

fn import_fixities(imp: &Import, source: &FixityTable, qualified: bool) -> FixityTable {
    if !qualified && imp.alias.is_some() && imp.members.is_empty() {
        return FixityTable::new();
    }
    if imp.members.is_empty() {
        if imp.hidden.is_empty() { return source.clone(); }
        let mut rest = source.clone();
        for name in &imp.hidden { rest.map.remove(&name.text); }
        return rest;
    }
    let mut selected = FixityTable::new();
    for item in &imp.members {
        if let Some(fix) = source.map.get(&item.name.text) {
            let local = item.as_name.as_ref().unwrap_or(&item.name);
            if is_operator_spelling(&local.text) { selected.map.insert(local.text.clone(), *fix); }
        }
    }
    selected
}

pub fn export_fixity_headers<'a>(
    modules: impl IntoIterator<Item = &'a (Module, FixityTable)>,
    external: &std::collections::HashMap<String, FixityTable>,
) -> Result<std::collections::HashMap<String, FixityTable>> {
    #[crate::grows_stack]
    pub fn publish(
        name: &str,
        modules: &std::collections::HashMap<&str, &(Module, FixityTable)>,
        parent_map: &std::collections::HashMap<String, String>,
        external: &std::collections::HashMap<String, FixityTable>,
        done: &mut std::collections::HashMap<String, FixityTable>,
        active: &mut Vec<String>,
    ) -> Result<FixityTable> {
        if let Some(table) = done.get(name) { return Ok(table.clone()); }
        let Some((module, own)) = modules.get(name).copied() else {
            return Ok(external.get(name).cloned().unwrap_or_default());
        };
        if active.iter().any(|n| n == name) {
            return Ok(FixityTable::new());
        }
        active.push(name.to_string());
        let mut views = Vec::new();
        let mut visible = FixityTable::new();
        for imp in &module.imports {
            let raw = imp.path.parts().join("/");
            let target = resolve_nested_fixity_target(
                name,
                &raw,
                parent_map,
                |cand| modules.contains_key(cand) || external.contains_key(cand),
            );
            let source = publish(&target, modules, parent_map, external, done, active)?;
            visible = visible.merge(&import_fixities(imp, &source, false));
            views.push((imp, target, source));
        }
        visible = visible.merge(own);
        let exports: Vec<&ExportItem> = module.decls.iter().filter_map(|d| match d {
            Decl::Export(e) => Some(e.items.iter()), _ => None,
        }).flatten().collect();
        let prelude_key = "prelude";
        if name != prelude_key && exports.iter().any(|item| match item {
            ExportItem::Name(n) => is_operator_spelling(&n.text) && !visible.map.contains_key(&n.text),
            _ => false,
        }) {
            let implicit = publish(prelude_key, modules, parent_map, external, done, active)?;
            visible = implicit.merge(&visible);
        }
        let mut surface = if exports.is_empty() { own.clone() } else { FixityTable::new() };
        for item in exports {
            match item {
                ExportItem::Name(n) => if let Some(f) = visible.map.get(&n.text) {
                    surface.map.insert(n.text.clone(), *f);
                },
                ExportItem::Member(path) => {
                    let parts = path.parts();
                    let qualifier = parts[..parts.len() - 1].join("/");
                    let local = parts[parts.len() - 1];
                    let resolved_qual = resolve_nested_fixity_target(
                        name,
                        &qualifier,
                        parent_map,
                        |cand| modules.contains_key(cand) || external.contains_key(cand),
                    );
                    for (imp, target, source) in &views {
                        if import_qualifier(imp) == qualifier
                            || imp.path.parts().join("/") == qualifier
                            || target == &resolved_qual
                        {
                            if let Some(f) = import_fixities(imp, source, true).map.get(local) {
                                surface.map.insert(local.to_string(), *f);
                            }
                        }
                    }
                    if resolved_qual != qualifier && modules.contains_key(resolved_qual.as_str()) {
                        let source = publish(&resolved_qual, modules, parent_map, external, done, active)?;
                        if let Some(f) = source.map.get(local) {
                            surface.map.insert(local.to_string(), *f);
                        }
                    }
                }
                // A type's constructors carry no fixity of their own, and a
                // type name is not an operator.
                ExportItem::Full(_) => {}
                ExportItem::Module(mod_path) => {
                    let target = mod_path.parts().join("/");
                    let resolved_target = resolve_nested_fixity_target(
                        name,
                        &target,
                        parent_map,
                        |cand| modules.contains_key(cand) || external.contains_key(cand),
                    );
                    let mut matched = false;
                    for (imp, imp_target, source) in &views {
                        if imp.path.parts().join("/") == target
                            || import_qualifier(imp) == target
                            || imp_target == &resolved_target
                        {
                            surface = surface.merge(&import_fixities(imp, source, true));
                            matched = true;
                        }
                    }
                    if !matched && resolved_target != target && modules.contains_key(resolved_target.as_str()) {
                        let source = publish(&resolved_target, modules, parent_map, external, done, active)?;
                        surface = surface.merge(&source);
                    }
                }
            }
        }
        active.pop();
        done.insert(name.to_string(), surface.clone());
        Ok(surface)
    }
    let mut by_name = std::collections::HashMap::new();
    let mut parent_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut order = Vec::new();
    for pair in modules {
        let name = pair.0.name.text.as_str();
        if let Some(p) = pair.0.parent_module.as_deref() {
            parent_map.insert(name.to_string(), p.to_string());
        }
        if let std::collections::hash_map::Entry::Vacant(entry) = by_name.entry(name) {
            entry.insert(pair);
            order.push(name);
        }
    }
    let mut done = std::collections::HashMap::new();
    for name in order {
        publish(name, &by_name, &parent_map, external, &mut done, &mut Vec::new())?;
    }
    Ok(done)
}

// ----------------------------------------------------------------- helpers

#[crate::grows_stack]
fn describe(tok: &Tok) -> String {
    match tok {
        Tok::Eof => "end of input".into(),
        Tok::VarId(s) => format!("identifier `{s}`"),
        Tok::ConId(s) => format!("constructor `{s}`"),
        Tok::Op(s) => format!("operator `{s}`"),
        Tok::Int(v) => format!("integer `{v}`"),
        Tok::FloatLit(_) => "a float literal".into(),
        Tok::StrLit(_) => "a string literal".into(),
        Tok::CharLit(_) => "a character literal".into(),
        Tok::SymLit(s) => format!("symbol `'{s}`"),
        Tok::TypeNameLit(s) => format!("type name `''{s}`"),
        Tok::Fragment(_) => "an inline target-IR fragment".into(),
        Tok::Island(_) => "a syntax island".into(),
        Tok::Colon => "`:`".into(),
        Tok::QualSlash => "`/`".into(),
        Tok::ProjDot | Tok::OpticDot | Tok::Dot => "`.`".into(),
        Tok::LArrowOpt => "`<-?`".into(),
        Tok::Tilde => "`~`".into(),
        Tok::DotDot => "`..`".into(),
        other => format!("{other:?}"),
    }
}

fn mult_name(tok: &Tok) -> Option<&'static str> {
    match tok {
        Tok::MultZero => Some("%0"),
        Tok::MultOne => Some("%1"),
        Tok::MultAff => Some("%aff"),
        Tok::MultMany => Some("%many"),
        _ => None,
    }
}

fn modifier_name(tok: &Tok) -> Option<&'static str> {
    match tok {
        Tok::Proof => Some("proof"),
        Tok::Spec => Some("spec"),
        Tok::Corec => Some("corec"),
        _ => None,
    }
}

/// Whether a `machine` block item names one of its clauses (as opposed to a
/// property definition, whose name is arbitrary).
fn is_machine_clause_keyword(word: &str) -> bool {
    matches!(
        word,
        "state"
            | "init"
            | "actions"
            | "fair"
            | "strong_fair"
            | "fair_each"
            | "strong_fair_each"
            | "symmetry"
            | "max_states"
            | "observe"
    )
}

/// Whether an attribute name is a temporal contract attached to a property
/// definition: the five temporal operators plus the `#[refines]` view and the
/// `#[measure]` rank that ranks its silent steps.
fn is_temporal_prop_attr(name: &str) -> bool {
    matches!(
        name,
        "invariant"
            | "deadlock-free"
            | "stable"
            | "liveness"
            | "recurrence"
            | "refines"
            | "measure"
    )
}

/// The temporal attributes of a property definition written inside a
/// `machine` block, with the block's machine name supplied where the standalone
/// attribute would have to name it. The block already says which machine the
/// property is about, so naming it again is an error naming the machine.
///
/// `#[refines(Spec)]` is the exception: its argument is the *abstract* machine
/// the block's machine refines, and the concrete machine is the one it is
/// written in, exactly as the standalone form infers it from the view's
/// domain. Naming the enclosing machine there is a self-refinement.
fn with_machine_target(attrs: Vec<Attribute>, machine: &Name) -> Result<Vec<Attribute>> {
    let mut out = Vec::with_capacity(attrs.len());
    for mut a in attrs {
        let name = a.name();
        let raw = a.args.as_deref().unwrap_or("").trim().to_string();
        let raw = raw.strip_prefix('=').unwrap_or(&raw).trim().to_string();
        let parts = crate::meta_driver::split_attr_args(&raw);
        if name == "measure" {
            out.push(a);
            continue;
        }
        if name == "refines" {
            match parts.first() {
                Some(target) if target.trim() == machine.text => {
                    return Err(Error::at(
                        a.span,
                        format!(
                            "`#[refines({})]` inside `machine {}` names the machine it is written in as its own abstract target: `#[refines(...)]` names the machine this one refines, and the block it is written in is the concrete system",
                            machine.text, machine.text
                        ),
                    ))
                }
                Some(_) => {}
                None => {
                    return Err(Error::at(
                        a.span,
                        format!(
                            "`#[refines]` inside `machine {}` still names the abstract machine it refines: `#[refines(Spec)]` (the block supplies the concrete system)",
                            machine.text
                        ),
                    ))
                }
            }
            out.push(a);
            continue;
        }
        // The machine the property is about is the block it is written in, so
        // the attribute takes only its own clauses: `#[liveness(to = ...)]`,
        // `#[recurrence(assume = ...)]`, or nothing at all.
        let clause_shaped = |arg: &str| arg.contains('=') || arg.starts_with('[');
        if let Some(head) = parts.first() {
            if !clause_shaped(head) {
                return Err(Error::at(
                    a.span,
                    format!(
                        "`#[{name}]` inside `machine {}` takes no machine name: the block it is written in is the machine it contracts (`{}` names a machine a second time)",
                        machine.text,
                        head.trim()
                    ),
                ));
            }
        }
        let mut args = machine.text.clone();
        for clause in &parts {
            args.push_str(", ");
            args.push_str(clause);
        }
        a.args = Some(args);
        out.push(a);
    }
    Ok(out)
}

pub(crate) fn token_as_ident_segment(tok: &Tok) -> Option<String> {
    match tok {
        Tok::VarId(s) | Tok::ConId(s) => Some(s.clone()),
        Tok::Module => Some("module".into()),
        Tok::Import => Some("import".into()),
        Tok::Export => Some("export".into()),
        Tok::As => Some("as".into()),
        Tok::Signature => Some("signature".into()),
        Tok::Instance => Some("instance".into()),
        Tok::Data => Some("data".into()),
        Tok::Codata => Some("codata".into()),
        Tok::Let => Some("let".into()),
        Tok::Letrec => Some("letrec".into()),
        Tok::In => Some("in".into()),
        Tok::If => Some("if".into()),
        Tok::Then => Some("then".into()),
        Tok::Else => Some("else".into()),
        Tok::Case => Some("case".into()),
        Tok::Of => Some("of".into()),
        Tok::Do => Some("do".into()),
        Tok::Where => Some("where".into()),
        Tok::Handle => Some("handle".into()),
        Tok::With => Some("with".into()),
        Tok::Try => Some("try".into()),
        Tok::Catch => Some("catch".into()),
        Tok::Resume => Some("resume".into()),
        Tok::Return => Some("return".into()),
        Tok::Forall => Some("forall".into()),
        Tok::Sigma => Some("Sigma".into()),
        Tok::Proof => Some("proof".into()),
        Tok::Spec => Some("spec".into()),
        Tok::Corec => Some("corec".into()),
        Tok::Infix => Some("infix".into()),
        Tok::Infixl => Some("infixl".into()),
        Tok::Infixr => Some("infixr".into()),
        Tok::Foreign => Some("foreign".into()),
        Tok::Prim => Some("prim".into()),
        Tok::Opaque => Some("opaque".into()),
        Tok::Erased => Some("erased".into()),
        Tok::Own => Some("own".into()),
        Tok::Law => Some("law".into()),
        Tok::Meta => Some("meta".into()),
        Tok::Fact => Some("fact".into()),
        _ => None,
    }
}

/// Keywords that are valid as record/table field names after `.`, inside `{ ... }`,
/// or in field declarations.
fn token_as_field_name(tok: &Tok) -> Option<String> {
    match tok {
        Tok::VarId(s) if s != "_" => Some(s.clone()),
        Tok::Module => Some("module".into()),
        Tok::Signature => Some("signature".into()),
        Tok::TypeKw => Some("type".into()),
        Tok::Effect => Some("effect".into()),
        Tok::Data => Some("data".into()),
        Tok::Codata => Some("codata".into()),
        Tok::Instance => Some("instance".into()),
        Tok::Import => Some("import".into()),
        Tok::Export => Some("export".into()),
        Tok::Meta => Some("meta".into()),
        Tok::Fact => Some("fact".into()),
        Tok::As => Some("as".into()),
        Tok::In => Some("in".into()),
        Tok::Where => Some("where".into()),
        Tok::With => Some("with".into()),
        Tok::Of => Some("of".into()),
        Tok::Law => Some("law".into()),
        Tok::Proof => Some("proof".into()),
        Tok::Spec => Some("spec".into()),
        Tok::Corec => Some("corec".into()),
        Tok::Opaque => Some("opaque".into()),
        Tok::Erased => Some("erased".into()),
        Tok::Own => Some("own".into()),
        Tok::Prim => Some("prim".into()),
        Tok::Foreign => Some("foreign".into()),
        Tok::Return => Some("return".into()),
        Tok::Resume => Some("resume".into()),
        _ => None,
    }
}

// Parentheses already close their own section. Walk only the application
// and operator spine, including record arguments, never under a binder.
fn section(mut term: Term) -> Term {
    #[crate::grows_stack]
    fn collect(t: &mut Term, args: &mut Vec<Pat>) {
        match t {
            Term::Hole(sp) => {
                let name = Name::new(format!("section${}", args.len()), *sp);
                args.push(Pat::Var(name.clone(), *sp));
                *t = Term::Var(VarPath { quals: vec![], name });
            }
            Term::Infix(xs, _, _) | Term::App(_, xs, _) => {
                for x in xs { collect(x, args); }
            }
            Term::Record { fields, .. } => {
                for field in fields {
                    if let RecordFieldInit::Field { value: Some(x), .. } = field {
                        collect(x, args);
                    }
                }
            }
            _ => {}
        }
    }
    if !matches!(term, Term::Infix(..) | Term::App(..) | Term::Record { .. }) { return term; }
    let mut args = vec![];
    collect(&mut term, &mut args);
    if args.is_empty() { return term; }
    let span = term.span();
    Term::Lam(args, Box::new(term), span)
}

enum ResolveMember {
    Method(Equation),
    Sig((Name, Type)),
}

mod trace_witness;

struct Parser<'a> {
    toks: &'a [Token],
    pos: usize,
    own_fixities: FixityTable,
    in_meta: bool,
    stop_at_by: bool,
    stop_at_on: bool,
    island_ordinal: u64,
    witness_signatures: std::collections::BTreeSet<String>,
}

impl<'a> Parser<'a> {
    #[crate::grows_stack]
    fn new(toks: &'a [Token]) -> Self {
        Parser {
            toks,
            pos: 0,
            own_fixities: FixityTable::new(),
            in_meta: false,
            stop_at_by: false,
            stop_at_on: false,
            island_ordinal: 0,
            witness_signatures: Default::default(),
        }
    }

    fn peek(&self) -> &Token {
        self.toks.get(self.pos).unwrap_or_else(|| self.toks.last().expect("empty token stream"))
    }

    fn peek_tok(&self) -> &Tok {
        &self.peek().tok
    }

    fn peek_tok_at(&self, n: usize) -> Option<&Tok> {
        self.toks.get(self.pos + n).map(|t| &t.tok)
    }

    #[crate::grows_stack]
    fn at(&self, t: &Tok) -> bool {
        self.peek_tok() == t
    }

    fn at_kw(&self, kw: &str) -> bool {
        matches!(self.peek_tok(), Tok::VarId(w) if w == kw)
    }

    fn bump(&mut self) -> Token {
        let t = self.peek().clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn err(&self, message: impl Into<String>) -> Error {
        Error::at(self.peek().span, message)
    }

    #[crate::grows_stack]
    fn expect(&mut self, t: &Tok, what: &str) -> Result<Token> {
        if self.at(t) {
            Ok(self.bump())
        } else {
            Err(self.err(format!("expected {what}, found {}", describe(self.peek_tok()))))
        }
    }

    fn expect_tight_colon(&mut self, what: &str) -> Result<Token> {
        if self.at(&Tok::Colon) {
            Ok(self.bump())
        } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            Err(self.err(format!(
                "expected tight `:` {what}; whitespace before `:` makes `:` the cons operator"
            )))
        } else {
            Err(self.err(format!(
                "expected `:` {what}, found {}",
                describe(self.peek_tok())
            )))
        }
    }

    #[crate::grows_stack]
    fn expect_eof(&mut self) -> Result<()> {
        if self.at(&Tok::Eof) {
            Ok(())
        } else {
            Err(self.err(format!("expected end of input, found {}", describe(self.peek_tok()))))
        }
    }

    // ------------------------------------------------------------- modules

    #[crate::grows_stack]
    fn parse_inner_attr_list_impl(&mut self, allow_explicit_semi: bool) -> Result<Vec<Attribute>> {
        let mut attrs = Vec::new();
        loop {
            if self.at(&Tok::Semicolon)
                && (allow_explicit_semi || self.peek().virtual_)
                && matches!(self.peek_tok_at(1), Some(Tok::InnerAttr { .. }))
            {
                self.bump();
            }
            let span = self.peek().span;
            match self.peek_tok().clone() {
                Tok::InnerAttr { name, args } => {
                    self.bump();
                    attrs.push(Attribute {
                        path: name.split('.').map(|s| Name::new(s, span)).collect(),
                        args,
                        span,
                        resolved_heap: None,
                    });
                }
                _ => break,
            }
        }
        if !attrs.is_empty() {
            while self.at(&Tok::Semicolon) && (allow_explicit_semi || self.peek().virtual_) {
                self.bump();
            }
        }
        Ok(attrs)
    }

    #[crate::grows_stack]
    fn parse_inner_attr_list(&mut self) -> Result<Vec<Attribute>> {
        self.parse_inner_attr_list_impl(false)
    }

    #[crate::grows_stack]
    fn parse_module_params(&mut self) -> Result<Vec<ParamDecl>> {
        let mut params = Vec::new();
        if self.at(&Tok::LParen) {
            self.bump();
            if !self.at(&Tok::RParen) {
                loop {
                    let pspan = self.peek().span;
                    let pname = match self.peek_tok().clone() {
                        Tok::VarId(s) | Tok::ConId(s) if s != "_" => {
                            self.bump();
                            Name::new(s, pspan)
                        }
                        t => {
                            return Err(self.err(format!(
                                "expected a module parameter name, found {}",
                                describe(&t)
                            )))
                        }
                    };
                    self.expect_tight_colon("in a module parameter")?;
                    let ty = self.parse_type()?;
                    if params.iter().any(|p: &ParamDecl| p.name.text == pname.text) {
                        return Err(Error::at(pspan, format!("duplicate module parameter {}", pname.text)));
                    }
                    params.push(ParamDecl { name: pname, ty, span: pspan });
                    if self.at(&Tok::Comma) {
                        self.bump();
                    } else {
                        break;
                    }
                }
            }
            self.expect(&Tok::RParen, "`)` closing the module parameter list")?;
        }
        Ok(params)
    }

    // Lower before scoping so the pattern alias and its cold use share
    // hygiene, including clauses that destructure the original argument.
    fn expand_trace_attributes(decls: &mut Vec<Decl>) {
        let mut traced = BTreeMap::new();
        let mut redactions = Vec::new();
        let mut import_at = None;
        for decl in decls.iter() {
            let Decl::Attributed { attrs, inner } = decl else { continue };
            let redact = attrs.iter().any(|a| a.name() == "redact");
            match &**inner {
                Decl::ValueSig { name, .. } if attrs.iter().any(|a| a.name() == "trace") => {
                    traced.insert(name.text.clone(), redact);
                    if redact { import_at = Some(name.span); }
                }
                Decl::Data(data) if redact => {
                    import_at = Some(data.span);
                    redactions.push(Self::redacted_instance(data));
                }
                _ => {}
            }
        }
        if !traced.is_empty() {
            for decl in decls.iter_mut() {
                let mut inner = decl;
                while let Decl::Attributed { inner: next, .. } = inner { inner = next; }
                let Decl::Equation { eq, .. } = inner else { continue };
                let Some(&masked) = traced.get(&eq.name.text) else { continue };
                if eq.pats.is_empty() { continue; }
                let eq = std::sync::Arc::make_mut(eq);
                let mut stmts = Vec::with_capacity(eq.pats.len() + 1);
                for (i, pat) in eq.pats.iter_mut().enumerate() {
                    let span = pat.span();
                    let value = if masked {
                        Term::Con(Self::trace_path("effect/throw.Mask", span))
                    } else {
                        let name = match pat {
                            Pat::Var(name, _) | Pat::As(name, ..) => name.clone(),
                            _ => {
                                let alias = Name::new(format!("$trace{i}"), span);
                                let inner = std::mem::replace(pat, Pat::Wild(span));
                                *pat = Pat::As(alias.clone(), Box::new(inner), span);
                                alias
                            }
                        };
                        Term::Var(VarPath { quals: vec![], name })
                    };
                    stmts.push(Self::meta_statement(value, span));
                }
                let span = eq.body.span();
                let body = std::mem::replace(&mut eq.body, Term::Unit(span));
                stmts.push(DoStmt::Expr { term: body, span });
                eq.body = Term::Do { provider: None, stmts, span };
            }
        }
        if let Some(span) = import_at {
            decls.push(Decl::Import(Import {
                path: ModPath { segments: vec![Name::new("effect", span), Name::new("throw", span)] },
                alias: Some(Name::new("$trace", span)), args: vec![], members: vec![], hidden: vec![], span,
            }));
            decls.extend(redactions);
        }
    }

    /// An `effect/throw` name through the generated `$trace` import.
    fn trace_path(identity: &str, span: Span) -> ConPath {
        let (_, member) = crate::known::split_identity(identity);
        ConPath { segments: vec![Name::new("$trace", span), Name::new(member, span)] }
    }

    fn redacted_instance(data: &DataDecl) -> Decl {
        let span = data.span;
        let head = Type::Con(ConPath { segments: vec![data.name.clone()] }, span);
        let ty = data.params.iter().fold(head, |t, p| {
            Type::App(Box::new(t), Box::new(Type::Var(p.name.clone(), span)), span)
        });
        let class = Type::Con(Self::trace_path("effect/throw.Throwable", span), span);
        Decl::Instance(InstDecl {
            named: false, name: Some(Name::new(format!("Throwable_Redacted_{}", data.name.text), span)),
            params: Vec::new(), forall_binders: data.params.clone(), ctx: vec![],
            target: Type::App(Box::new(class), Box::new(ty), span),
            methods: vec![Equation {
                name: Name::new(crate::known::split_identity("effect/throw.throwable-attachment").1, span), pats: vec![Pat::Wild(span)], guard: None,
                body: Term::Con(Self::trace_path("effect/throw.RedactedAttachment", span)),
                locals: vec![], attrs: vec![], span,
            }],
            method_sigs: vec![],
            method_attrs: Vec::new(), repr_builders: vec![], repr_justifies: vec![], repr_specializes: vec![],
            resolve_ladder: None, resolve_rank: 0, span,
        })
    }

    fn meta_statement(value: Term, span: Span) -> DoStmt {
        let marker = Term::Var(VarPath { quals: Vec::new(), name: Name::new("$meta", span) });
        DoStmt::Expr { term: Term::App(Box::new(marker), vec![value], span), span }
    }

    fn finish_module_decls(&mut self, decls: Vec<Decl>) -> Result<(Vec<Import>, Vec<Decl>)> {
        let decls = Self::hoist_machine_props(decls);
        let decls = crate::ast::splice_sig_members(decls);
        let mut decls = Self::expand_axiom_decls(decls);
        Self::expand_trace_attributes(&mut decls);
        self.add_witness_decls(&mut decls)?;
        let original_len = decls.len();
        for index in 0..original_len {
            if let Decl::Resolve(ladder) = &decls[index] {
                if let Some(marker) = ladder.selection() {
                    let span = marker.span;
                    let name = ladder.name.clone();
                    decls.push(Decl::Signature(SigDecl {
                        name: marker.class.segments[0].clone(),
                        params: vec![TypeBinder {
                            slot: None,
                            name: Name::new("policy", span), ann: None, specificity: Specificity::Specified,
                        }],
                        type_members: vec![], member_decls: vec![], methods: vec![], defaults: vec![], laws: vec![], span,
                    }));
                    decls.push(Decl::Instance(InstDecl {
                        named: true, name, params: vec![], forall_binders: vec![], ctx: vec![],
                        target: Type::App(Box::new(Type::Con(marker.class, span)), Box::new(marker.args[0].clone()), span),
                        methods: vec![], method_sigs: vec![],
                        method_attrs: Vec::new(), repr_builders: vec![], repr_justifies: vec![],
                        repr_specializes: vec![], resolve_ladder: None, resolve_rank: 0, span,
                    }));
                }
            }
        }
        let mut imports = Vec::new();
        for d in &decls {
            if let Decl::Import(i) = d {
                imports.push(i.clone());
            }
        }
        Ok((imports, decls))
    }

    /// Hoist every `machine` block's property definitions to module level,
    /// immediately after the machine, so the in-block form is the standalone
    /// form for everything downstream. The declarations were already given the
    /// block's machine as their temporal target by `parse_machine_prop`.
    fn hoist_machine_props(decls: Vec<Decl>) -> Vec<Decl> {
        let mut out = Vec::with_capacity(decls.len());
        for d in decls {
            match d {
                Decl::Machine(mut m) => {
                    let props = std::mem::take(&mut m.props);
                    out.push(Decl::Machine(m));
                    out.extend(props);
                }
                Decl::Attributed { attrs, inner } => match *inner {
                    Decl::Machine(mut m) => {
                        let props = std::mem::take(&mut m.props);
                        out.push(Decl::Attributed {
                            attrs: attrs.clone(),
                            inner: Box::new(Decl::Machine(m)),
                        });
                        // The machine's own attributes annotate the machine;
                        // its in-block properties carry their own.
                        out.extend(props);
                    }
                    other => out.push(Decl::Attributed {
                        attrs,
                        inner: Box::new(other),
                    }),
                },
                other => out.push(other),
            }
        }
        out
    }

    #[crate::grows_stack]
    fn parse_file_module(&mut self, lower_shapes: bool) -> Result<Module> {
        let inner_attrs = self.parse_inner_attr_list()?;
        let start = self.peek().span;
        if self.at(&Tok::Eof) {
            return Ok(Module {
                inner_attrs,
                attrs: Vec::new(),
                name: Name::new("", start),
                explicit_name: false,
                parent_module: None,
                params: Vec::new(),
                imports: Vec::new(),
                decls: Vec::new(),
                span: start,
            });
        }
        self.expect(&Tok::LBrace, "`{`")?;
        let mut params = Vec::new();
        let mut seen_root_params = false;
        let mut raw_decls = Vec::new();
        if !self.at(&Tok::RBrace) {
            loop {
                if self.at(&Tok::Module) && matches!(self.peek_tok_at(1), Some(Tok::LParen)) {
                    if seen_root_params || !raw_decls.is_empty() {
                        return Err(self.err(
                            "`module (...)` parameter header must be the first item of the file"
                        ));
                    }
                    self.bump();
                    params = self.parse_module_params()?;
                    if self.at(&Tok::Where) {
                        return Err(self.err(
                            "Draft 0.3 removed `where` from `module` headers; write top-level declarations directly below"
                        ));
                    }
                    seen_root_params = true;
                } else if matches!(self.peek_tok(), Tok::InnerAttr { .. }) {
                    return Err(self.err(
                        "file-level inner attribute `#![...]` must appear at the very top of the file before declarations"
                    ));
                } else {
                    raw_decls.push(self.parse_declaration()?);
                }
                if self.at(&Tok::Semicolon) {
                    self.bump();
                    if self.at(&Tok::RBrace) {
                        self.bump();
                        break;
                    }
                } else if self.at(&Tok::RBrace) {
                    self.bump();
                    break;
                } else {
                    return Err(self.err(format!(
                        "expected `;` or `}}` in the file top-level block, found {}",
                        describe(self.peek_tok())
                    )));
                }
            }
        } else {
            self.bump();
        }
        let decls = if lower_shapes { shapes::lower(raw_decls)? } else { raw_decls };
        let (imports, decls) = self.finish_module_decls(decls)?;
        Ok(Module {
            inner_attrs,
            attrs: Vec::new(),
            name: Name::new("", start),
            explicit_name: false,
            parent_module: None,
            params,
            imports,
            decls,
            span: start,
        })
    }

    #[crate::grows_stack]
    fn parse_nested_module_decl(&mut self, attrs: Vec<Attribute>) -> Result<Module> {
        let start = self.expect(&Tok::Module, "`module`")?.span;
        let path = self.parse_mod_path("a nested module name")?;
        let params = if self.at(&Tok::LParen) {
            self.parse_module_params()?
        } else {
            Vec::new()
        };
        if self.at(&Tok::Colon) || matches!(self.peek_tok(), Tok::Op(s) if s == "::") {
            return Err(self.err("module signatures are not supported in Draft 0.3"));
        }
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` from `module` headers; indent the module body or use `{ ... }`"
            ));
        }
        self.expect(&Tok::LBrace, "`{`")?;
        let inner_attrs = self.parse_inner_attr_list_impl(true)?;
        let saved_fixities = std::mem::take(&mut self.own_fixities);
        let saved_witnesses = std::mem::take(&mut self.witness_signatures);
        let mut raw_decls = Vec::new();
        if !self.at(&Tok::RBrace) {
            loop {
                if matches!(self.peek_tok(), Tok::InnerAttr { .. }) {
                    self.own_fixities = saved_fixities;
                    return Err(self.err(
                        "module inner attribute `#![...]` must appear at the start of the module body"
                    ));
                }
                match self.parse_declaration() {
                    Ok(d) => raw_decls.push(d),
                    Err(e) => {
                        self.own_fixities = saved_fixities;
                        return Err(e);
                    }
                }
                if self.at(&Tok::Semicolon) {
                    self.bump();
                    if self.at(&Tok::RBrace) {
                        self.bump();
                        break;
                    }
                } else if self.at(&Tok::RBrace) {
                    self.bump();
                    break;
                } else {
                    self.own_fixities = saved_fixities;
                    return Err(self.err(format!(
                        "expected `;` or `}}` in the module body, found {}",
                        describe(self.peek_tok())
                    )));
                }
            }
        } else {
            self.bump();
        }
        self.own_fixities = saved_fixities;
        let mod_name = path.parts().join("/");
        let (imports, decls) = self.finish_module_decls(shapes::lower(raw_decls)?)?;
        self.witness_signatures = saved_witnesses;
        Ok(Module {
            inner_attrs,
            attrs,
            name: Name::new(mod_name, start),
            explicit_name: true,
            parent_module: None,
            params,
            imports,
            decls,
            span: start,
        })
    }

    #[crate::grows_stack]
    fn parse_block_items<T>(
        &mut self,
        what: &str,
        mut item: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        self.expect(&Tok::LBrace, "`{`")?;
        let mut items = Vec::new();
        if self.at(&Tok::RBrace) {
            self.bump();
            return Ok(items);
        }
        loop {
            items.push(item(self)?);
            if self.at(&Tok::Semicolon) {
                self.bump();
                if self.at(&Tok::RBrace) {
                    self.bump();
                    break;
                }
            } else if self.at(&Tok::RBrace) {
                self.bump();
                break;
            } else {
                return Err(self.err(format!(
                    "expected `;` or `}}` in {what}, found {}",
                    describe(self.peek_tok())
                )));
            }
        }
        Ok(items)
    }

    // ------------------------------------------------------- declarations

    #[crate::grows_stack]
    fn parse_attr_list(&mut self) -> Result<Vec<Attribute>> {
        let mut attrs = Vec::new();
        loop {
            if self.at(&Tok::Semicolon)
                && self.peek().virtual_
                && matches!(self.peek_tok_at(1), Some(Tok::Attr { .. }))
            {
                self.bump();
            }
            let span = self.peek().span;
            match self.peek_tok().clone() {
                Tok::Attr { name, args } => {
                    self.bump();
                    attrs.push(Attribute {
                        path: name
                            .split('.')
                            .map(|s| Name::new(s, span))
                            .collect(),
                        args,
                        span,
                        resolved_heap: None,
                    });
                }
                _ => break,
            }
        }
        if !attrs.is_empty() {
            while self.at(&Tok::Semicolon) && self.peek().virtual_ {
                self.bump();
            }
        }
        Ok(attrs)
    }

    #[crate::grows_stack]
    fn parse_declaration(&mut self) -> Result<Decl> {
        if matches!(self.peek_tok(), Tok::Attr { .. })
            || (self.at(&Tok::Semicolon)
                && self.peek().virtual_
                && matches!(self.peek_tok_at(1), Some(Tok::Attr { .. })))
        {
            let attrs = self.parse_attr_list()?;
            if self.at(&Tok::Module) && !matches!(self.peek_tok_at(1), Some(Tok::LParen)) {
                return Ok(Decl::Module(Box::new(self.parse_nested_module_decl(attrs)?)));
            }
            let inner = self.parse_declaration()?;
            return Ok(Decl::Attributed { attrs, inner: Box::new(inner) });
        }
        match self.peek_tok().clone() {
            Tok::Module => {
                if matches!(self.peek_tok_at(1), Some(Tok::LParen)) {
                    return Err(self.err(
                        "`module (...)` parameter header must be the first item of the file"
                    ));
                }
                Ok(Decl::Module(Box::new(self.parse_nested_module_decl(Vec::new())?)))
            }
            Tok::Import => Ok(Decl::Import(self.parse_import()?)),
            Tok::Export => Ok(Decl::Export(self.parse_export()?)),
            Tok::VarId(s) if (s == "shape" || s == "effects")
                && matches!(self.peek_tok_at(1), Some(Tok::ConId(_))) && matches!(self.peek_tok_at(2), Some(Tok::Equals))
                && matches!(self.peek_tok_at(3), Some(Tok::LBrace | Tok::LBracket)) => {
                let span = self.bump().span;
                let mut name = self.parse_ctor_name("an alias name")?;
                self.bump();
                if s == "shape" {
                    name.text.insert_str(0, "$shape$");
                    let fields = self.parse_field_list("shape", false)?;
                    Ok(Decl::Data(DataDecl { name, params: vec![], mult: None, kind: None, opaque: false,
                        body: DataBody::Record { ctor: None, fields }, deriving: vec![], span }))
                } else {
                    name.text.insert_str(0, "$effects$");
                    let row = self.parse_effect_row()?;
                    Ok(Decl::TypeAlias(TypeAliasDecl { name, params: vec![], kind: None,
                        rhs: Type::Comp(row, Box::new(Type::Unit(span)), span), span }))
                }
            }
            Tok::Signature => Ok(Decl::Signature(self.parse_signature()?)),
            Tok::Instance => Ok(Decl::Instance(self.parse_instance(false)?)),
            Tok::VarId(s) if s == "named" && matches!(self.peek_tok_at(1), Some(Tok::Instance)) => {
                self.bump();
                Ok(Decl::Instance(self.parse_instance(true)?))
            }
            Tok::VarId(s) if s == "resolve" && matches!(self.peek_tok_at(1), Some(Tok::Instance)) => {
                Ok(Decl::Resolve(self.parse_resolve_decl(false)?))
            }
            Tok::VarId(s) if s == "named"
                && matches!(self.peek_tok_at(1), Some(Tok::VarId(w)) if w == "resolve")
                && matches!(self.peek_tok_at(2), Some(Tok::Instance)) =>
            {
                self.bump();
                Ok(Decl::Resolve(self.parse_resolve_decl(true)?))
            }
            Tok::Data => {
                if matches!(self.peek_tok_at(1), Some(Tok::VarId(s)) if s == "family")
                    || matches!(self.peek_tok_at(1), Some(Tok::Instance))
                {
                    return Err(self.err(
                        "Draft 0.3 retired `data family` / `data instance`; use `open data` and `extend`"
                    ));
                }
                Ok(Decl::Data(self.parse_data()?))
            }
            Tok::VarId(s) if s == "open" && matches!(self.peek_tok_at(1), Some(Tok::Data)) => {
                Ok(Decl::OpenData(self.parse_open_data()?))
            }
            Tok::VarId(s) if s == "extend" && matches!(self.peek_tok_at(1), Some(Tok::ConId(_) | Tok::VarId(_))) => {
                Ok(Decl::Extend(self.parse_extend()?))
            }
            Tok::Foreign => Ok(Decl::Foreign(self.parse_foreign()?)),
            Tok::Infix | Tok::Infixl | Tok::Infixr => Ok(Decl::Fixity(self.parse_fixity()?)),
            Tok::Codata => Ok(Decl::Codata(self.parse_codata()?)),
            Tok::Effect => Ok(Decl::Effect(self.parse_effect_decl()?)),
            Tok::Opaque => {
                if matches!(self.peek_tok_at(1), Some(Tok::Data)) {
                    let span = self.bump().span;
                    Ok(Decl::Data(self.parse_data_with_opaque(true, Some(span))?))
                } else {
                    Ok(Decl::OpaqueType(self.parse_opaque_type()?))
                }
            }
            Tok::TypeKw => {
                if matches!(self.peek_tok_at(1), Some(Tok::VarId(s)) if s == "family") {
                    Ok(Decl::TypeFamily(self.parse_type_family()?))
                } else if matches!(self.peek_tok_at(1), Some(Tok::Instance)) {
                    Ok(Decl::TypeInstance(self.parse_type_instance()?))
                } else {
                    Ok(Decl::TypeAlias(self.parse_type_alias()?))
                }
            }
            Tok::Meta => Ok(Decl::Meta(self.parse_meta_decl(false)?)),
            Tok::Fact => Ok(Decl::Meta(self.parse_fact_decl(false)?)),
            Tok::VarId(s) if s == "scoped" && matches!(self.peek_tok_at(1), Some(Tok::Meta | Tok::Fact)) => {
                self.bump();
                if self.at(&Tok::Meta) {
                    Ok(Decl::Meta(self.parse_meta_decl(true)?))
                } else {
                    Ok(Decl::Meta(self.parse_fact_decl(true)?))
                }
            }
            Tok::VarId(s) if s == "use" && matches!(self.peek_tok_at(1), Some(Tok::Meta)) => {
                Ok(Decl::Meta(self.parse_use_meta_decl()?))
            }
            Tok::VarId(s)
                if s == "snapshot"
                    && matches!(self.peek_tok_at(1), Some(Tok::StrLit(_) | Tok::VarId(_))) =>
            {
                Ok(Decl::Meta(self.parse_snapshot_decl()?))
            }
            Tok::Prim => self.parse_prim(false),
            Tok::VarId(s) if s == "unsafe" && matches!(self.peek_tok_at(1), Some(Tok::Prim)) => {
                self.bump();
                self.parse_prim(true)
            }
            Tok::VarId(s)
                if s == "prop"
                    && matches!(self.peek_tok_at(1), Some(Tok::ConId(_) | Tok::VarId(_))) =>
            {
                Ok(Decl::Prop(self.parse_prop_decl()?))
            }
            Tok::VarId(s)
                if s == "axiom"
                    && matches!(self.peek_tok_at(1), Some(Tok::VarId(_)))
                    && matches!(self.peek_tok_at(2), Some(Tok::Colon)) =>
            {
                let ax_span = self.bump().span;
                let name = match self.peek_tok().clone() {
                    Tok::VarId(v) => {
                        let sp = self.bump().span;
                        Name::new(v, sp)
                    }
                    _ => unreachable!(),
                };
                self.expect_tight_colon("in `axiom` declaration")?;
                let ty = self.parse_type()?;
                Ok(Decl::ValueSig {
                    name,
                    modifier: Some(Name::new("axiom", ax_span)),
                    ty,
                    span: ax_span,
                })
            }
            Tok::VarId(s) if s == "machine" && matches!(self.peek_tok_at(1), Some(Tok::ConId(_))) => {
                self.parse_machine()
            }
            Tok::VarId(s)
                if s == "static"
                    && matches!(self.peek_tok_at(1), Some(Tok::VarId(_)))
                    && matches!(self.peek_tok_at(2), Some(Tok::Colon)) =>
            {
                Ok(Decl::Static(self.parse_static()?))
            }
            Tok::VarId(s) if s == "query" && self.at_query_fn_modifier() => {
                let qspan = self.bump().span;
                let mut decl = self.parse_sig_or_equation()?;
                match &mut decl {
                    Decl::ValueSig { modifier, .. } | Decl::Equation { modifier, .. } => {
                        *modifier = Some(Name::new("query", qspan));
                    }
                    _ => {}
                }
                Ok(decl)
            }
            Tok::VarId(_) | Tok::LParen => self.parse_sig_or_equation(),
            _ if self.at_splice() => self.parse_sig_or_equation(),
            t if modifier_name(&t).is_some() => self.parse_sig_or_equation(),
            t => Err(self.err(format!("expected a declaration, found {}", describe(&t)))),
        }
    }

    /// `static name: Type`: a zero-initialized POD static or thread-local declaration.
    #[crate::grows_stack]
    fn parse_static(&mut self) -> Result<StaticDecl> {
        let span = self.bump().span;
        let name = self.parse_value_name()?;
        self.expect_tight_colon("in `static` declaration")?;
        let ty = self.parse_type()?;
        Ok(StaticDecl { name, ty, span })
    }

    /// `prim name: type { target_body ... }` and its bodies
    /// `family { fragment } [when cond] [justify e] [uses ...] [immarg ...]`.
    #[crate::grows_stack]
    fn parse_prim(&mut self, all_unsafe: bool) -> Result<Decl> {
        let span = self.expect(&Tok::Prim, "`prim`")?.span;
        let name = self.parse_value_name()?;
        self.expect_tight_colon("after the prim's name")?;
        let ty = self.parse_type()?;
        let spec = if self.at(&Tok::Spec) {
            self.bump();
            Some(self.parse_term()?)
        } else {
            None
        };
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` from `prim`; indent the target-IR bodies directly"
            ));
        }
        let mut bodies =
            self.parse_block_items("the prim's target-IR bodies", |p| p.parse_prim_body())?;
        if all_unsafe {
            for b in &mut bodies {
                b.unverified = true;
            }
        }
        if bodies.is_empty() {
            return Err(Error::at(
                span,
                "a prim declaration needs at least one target-IR body",
            ));
        }
        Ok(Decl::Prim(PrimDecl { name, ty, spec, bodies, span }))
    }

    /// One target-IR body: `family { fragment }` followed by its clauses.
    #[crate::grows_stack]
    fn parse_prim_body(&mut self) -> Result<PrimBody> {
        let span = self.peek().span;
        let unverified = match self.peek_tok() {
            Tok::VarId(s) if s == "unsafe" => {
                self.bump();
                true
            }
            _ => false,
        };
        let family = match self.peek_tok().clone() {
            Tok::VarId(s) => {
                self.bump();
                Name::new(s, span)
            }
            t => {
                return Err(self.err(format!(
                    "expected a target-IR family name (`llvm`, `wasm`, `asm`, `clr` or `jvm`), found {}",
                    describe(&t)
                )))
            }
        };
        self.expect(&Tok::LBrace, "`{` opening the body's inline fragment")?;
        let (fragment, fragment_span) = match self.peek_tok().clone() {
            Tok::Fragment(text) => {
                let sp = self.peek().span;
                self.bump();
                (text, sp)
            }
            t => {
                return Err(self.err(format!(
                    "expected the body's inline fragment, found {}",
                    describe(&t)
                )))
            }
        };
        self.expect(&Tok::RBrace, "`}` closing the body's inline fragment")?;
        let mut when: Vec<Term> = Vec::new();
        let mut justify: Option<Term> = None;
        let mut uses: Vec<PrimUse> = Vec::new();
        let mut immarg: Vec<(u64, Span)> = Vec::new();
        loop {
            let cspan = self.peek().span;
            let slot = match self.peek_tok() {
                Tok::VarId(s) if s == "when" => 0,
                Tok::VarId(s) if s == "justify" => 1,
                Tok::VarId(s) if s == "uses" => 2,
                Tok::VarId(s) if s == "immarg" => 3,
                _ => break,
            };
            self.bump();
            let dup = |name: &str| {
                Error::at(cspan, format!("duplicate `{name}` clause in a target-IR body"))
            };
            match slot {
                0 => when.push(self.parse_prim_condition()?),
                1 => {
                    if justify.is_some() {
                        return Err(dup("justify"));
                    }
                    justify = Some(self.parse_term()?);
                }
                2 => {
                    if !uses.is_empty() {
                        return Err(dup("uses"));
                    }
                    loop {
                        let uspan = self.peek().span;
                        self.expect(&Tok::LParen, "`(` opening a `uses` entry")?;
                        let uname = self.parse_value_name()?;
                        self.expect_tight_colon("in a `uses` entry")?;
                        let uty = self.parse_type()?;
                        self.expect(&Tok::RParen, "`)` closing the `uses` entry")?;
                        uses.push(PrimUse { name: uname, ty: uty, span: uspan });
                        if self.at(&Tok::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                }
                _ => {
                    if !immarg.is_empty() {
                        return Err(dup("immarg"));
                    }
                    loop {
                        let ispan = self.peek().span;
                        match self.peek_tok().clone() {
                            Tok::Int(v) => {
                                self.bump();
                                let n = v.parse::<u64>().map_err(|_| {
                                    Error::at(ispan, "an `immarg` index is a non-negative integer")
                                })?;
                                immarg.push((n, ispan));
                            }
                            t => {
                                return Err(self.err(format!(
                                    "expected an immediate parameter index, found {}",
                                    describe(&t)
                                )))
                            }
                        }
                        if self.at(&Tok::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                }
            }
        }
        Ok(PrimBody {
            family,
            fragment,
            fragment_span,
            when,
            justify,
            uses,
            immarg,
            unverified,
            span,
        })
    }

    #[crate::grows_stack]
    fn parse_prim_condition(&mut self) -> Result<Term> {
        for (end, token) in self.toks.iter().enumerate().skip(self.pos + 1) {
            let boundary = match &token.tok {
                Tok::Semicolon | Tok::RBrace | Tok::Eof => true,
                Tok::VarId(word) => matches!(word.as_str(), "when" | "justify" | "uses" | "immarg"),
                _ => false,
            };
            if !boundary {
                continue;
            }
            let mut clause = self.toks[self.pos..end].to_vec();
            clause.push(Token { tok: Tok::Eof, span: token.span, virtual_: false });
            let mut parser = Parser::new(&clause);
            if let Ok(term) = parser.parse_term() {
                if parser.at(&Tok::Eof) && matches!(&term, Term::App(_, arguments, _) if arguments.len() == 1) {
                    self.pos = end;
                    return Ok(term);
                }
            }
            if !matches!(token.tok, Tok::VarId(_)) {
                break;
            }
        }
        self.parse_term()
    }

    /// Parse `[a, b, c]` of value names (used in `machine` fairness clauses).
    #[crate::grows_stack]
    fn parse_name_list(&mut self, what: &str) -> Result<Vec<Name>> {
        self.expect(&Tok::LBracket, &format!("`[` opening {what}"))?;
        let mut names = Vec::new();
        if !self.at(&Tok::RBracket) {
            loop {
                names.push(self.parse_value_name()?);
                if self.at(&Tok::Comma) {
                    self.bump();
                    if self.at(&Tok::RBracket) {
                        break;
                    }
                } else {
                    break;
                }
            }
        }
        self.expect(&Tok::RBracket, &format!("`]` closing {what}"))?;
        Ok(names)
    }

    /// Parse `[T1, T2]` of constructor/type paths (used in `symmetry = [...]`).
    #[crate::grows_stack]
    fn parse_con_path_list(&mut self, what: &str) -> Result<Vec<ConPath>> {
        self.expect(&Tok::LBracket, &format!("`[` opening {what}"))?;
        let mut paths = Vec::new();
        if !self.at(&Tok::RBracket) {
            loop {
                paths.push(self.parse_con_path()?);
                if self.at(&Tok::Comma) {
                    self.bump();
                    if self.at(&Tok::RBracket) {
                        break;
                    }
                } else {
                    break;
                }
            }
        }
        self.expect(&Tok::RBracket, &format!("`]` closing {what}"))?;
        Ok(paths)
    }

    /// `machine Name { state = StateTy; init = initExpr; actions = [a1, ...]; ... }`:
    /// an explicit-state temporal coalgebra.
    #[crate::grows_stack]
    fn parse_machine(&mut self) -> Result<Decl> {
        let span = self.bump().span; // contextual `machine`
        let name = match self.peek_tok().clone() {
            Tok::ConId(s) => {
                let sp = self.bump().span;
                Name::new(s, sp)
            }
            t => {
                return Err(self.err(format!(
                    "expected a machine name (uppercase identifier), found {}",
                    describe(&t)
                )))
            }
        };
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` from `machine`; indent the clauses or use `{ ... }`"
            ));
        }
        let mut state: Option<Type> = None;
        let mut init: Option<Term> = None;
        let mut actions: Option<Vec<Name>> = None;
        let mut fair: Vec<Name> = Vec::new();
        let mut strong_fair: Vec<Name> = Vec::new();
        let mut fair_each: Vec<Name> = Vec::new();
        let mut strong_fair_each: Vec<Name> = Vec::new();
        let mut symmetry: Vec<ConPath> = Vec::new();
        let mut max_states: Option<usize> = None;
        let mut observe: Option<Term> = None;
        let mut props: Vec<Decl> = Vec::new();
        let mut prop_names: Vec<String> = Vec::new();

        enum MachineItem {
            State(Type, Span),
            Init(Term, Span),
            Actions(Vec<Name>, Span),
            Fair(Vec<Name>),
            StrongFair(Vec<Name>),
            FairEach(Vec<Name>),
            StrongFairEach(Vec<Name>),
            Symmetry(Vec<ConPath>),
            MaxStates(usize),
            Observe(Term, Span),
            Prop(Decl),
        }

        let items = self.parse_block_items("the machine's clauses", |p| {
            let name_span = p.peek().span;
            if matches!(p.peek_tok(), Tok::Attr { .. }) {
                let (decl, prop_name) = p.parse_machine_prop(&name)?;
                if let Some(n) = prop_name {
                    prop_names.push(n);
                }
                return Ok(MachineItem::Prop(decl));
            }
            // A property definition's equations follow its attributed
            // signature as further block items; they carry no attribute of
            // their own (the signature's attach to both, as at module level).
            let continues_prop = match p.peek_tok() {
                Tok::VarId(s) => {
                    !is_machine_clause_keyword(s) && prop_names.iter().any(|n| n == s)
                }
                Tok::LParen => !prop_names.is_empty(),
                _ => false,
            };
            if continues_prop {
                return Ok(MachineItem::Prop(p.parse_declaration()?));
            }
            let key = match p.peek_tok().clone() {
                Tok::VarId(s) if !is_machine_clause_keyword(&s) => {
                    return Err(p.err(format!(
                        "`{s}` is a property definition with no temporal contract attribute: a definition inside a `machine` block states a property, so it carries `#[invariant]`, `#[deadlock-free]`, `#[stable]`, `#[liveness(...)]`, `#[recurrence(...)]`, or `#[refines(...)]`"
                    )));
                }
                Tok::VarId(s) => {
                    p.bump();
                    s
                }
                t => {
                    return Err(p.err(format!(
                        "expected a machine clause (`state`, `init`, `actions`, `fair`, `strong_fair`, `fair_each`, `strong_fair_each`, `symmetry`, `max_states` or `observe`) or a property definition, found {}",
                        describe(&t)
                    )))
                }
            };
            p.expect(&Tok::Equals, "`=` after a machine clause name")?;
            match key.as_str() {
                "state" => Ok(MachineItem::State(p.parse_type()?, name_span)),
                "init" => Ok(MachineItem::Init(p.parse_term()?, name_span)),
                "actions" => Ok(MachineItem::Actions(p.parse_name_list("machine actions")?, name_span)),
                "fair" => Ok(MachineItem::Fair(p.parse_name_list("weakly fair actions")?)),
                "strong_fair" => Ok(MachineItem::StrongFair(p.parse_name_list("strongly fair actions")?)),
                "fair_each" => Ok(MachineItem::FairEach(p.parse_name_list("per-instance weakly fair actions")?)),
                "strong_fair_each" => Ok(MachineItem::StrongFairEach(p.parse_name_list("per-instance strongly fair actions")?)),
                "symmetry" => Ok(MachineItem::Symmetry(p.parse_con_path_list("symmetric types")?)),
                "max_states" => match p.peek_tok().clone() {
                    Tok::Int(s) => {
                        let sp = p.bump().span;
                        let n = s.parse::<usize>().map_err(|_| {
                            Error::at(sp, "`max_states` expects a non-negative integer bound")
                        })?;
                        Ok(MachineItem::MaxStates(n))
                    }
                    t => Err(p.err(format!(
                        "expected an integer for `max_states`, found {}",
                        describe(&t)
                    ))),
                },
                "observe" => Ok(MachineItem::Observe(p.parse_term()?, name_span)),
                other => Err(Error::at(
                    name_span,
                    format!(
                        "`{other}` is not a machine clause; expected `state`, `init`, `actions`, `fair`, `strong_fair`, `fair_each`, `strong_fair_each`, `symmetry`, `max_states` or `observe`"
                    ),
                )),
            }
        })?;
        for item in items {
            match item {
                MachineItem::State(t, sp) => {
                    if state.is_some() {
                        return Err(Error::at(sp, "duplicate `state` clause in machine declaration"));
                    }
                    state = Some(t);
                }
                MachineItem::Init(t, sp) => {
                    if init.is_some() {
                        return Err(Error::at(sp, "duplicate `init` clause in machine declaration"));
                    }
                    init = Some(t);
                }
                MachineItem::Actions(a, sp) => {
                    if actions.is_some() {
                        return Err(Error::at(sp, "duplicate `actions` clause in machine declaration"));
                    }
                    actions = Some(a);
                }
                MachineItem::Fair(mut f) => fair.append(&mut f),
                MachineItem::StrongFair(mut f) => strong_fair.append(&mut f),
                MachineItem::FairEach(mut f) => fair_each.append(&mut f),
                MachineItem::StrongFairEach(mut f) => strong_fair_each.append(&mut f),
                MachineItem::Symmetry(mut s) => symmetry.append(&mut s),
                MachineItem::MaxStates(n) => max_states = Some(n),
                MachineItem::Observe(t, sp) => {
                    if observe.is_some() {
                        return Err(Error::at(sp, "duplicate `observe` clause in machine declaration"));
                    }
                    observe = Some(t);
                }
                MachineItem::Prop(d) => props.push(d),
            }
        }
        let state = state.ok_or_else(|| Error::at(span, "machine declaration requires a `state = StateType` clause"))?;
        let init = init.ok_or_else(|| Error::at(span, "machine declaration requires an `init = expr` clause"))?;
        let actions = actions.ok_or_else(|| Error::at(span, "machine declaration requires an `actions = [a1, ...]` clause"))?;
        Ok(Decl::Machine(MachineDecl {
            name,
            state,
            init,
            actions,
            fair,
            strong_fair,
            fair_each,
            strong_fair_each,
            symmetry,
            max_states,
            observe,
            props,
            span,
        }))
    }

    /// One property definition inside a `machine` block: an ordinary value
    /// declaration (a signature and its equations) whose leading attributes
    /// are temporal contracts. The machine argument is implied by the block, so
    /// an attribute that names a machine is refused by name, while
    /// `#[refines(Spec)]` keeps naming the abstract machine it refines. The
    /// declarations are hoisted to module level beside the machine, which makes
    /// the in-block form exactly the standalone form downstream: one checking
    /// path, one set of interface facts, one manifest row.
    ///
    /// Returns the declaration and, when it is the definition's signature, the
    /// definition's name so its equations are recognised as part of it.
    #[crate::grows_stack]
    fn parse_machine_prop(&mut self, machine: &Name) -> Result<(Decl, Option<String>)> {
        let attrs = self.parse_attr_list()?;
        if !attrs.iter().any(|a| is_temporal_prop_attr(&a.name())) {
            let names: Vec<String> = attrs.iter().map(|a| format!("#[{}]", a.name())).collect();
            return Err(Error::at(
                attrs[0].span,
                format!(
                    "a `machine` block holds clauses and property definitions, and a property definition carries a temporal contract attribute (`#[invariant]`, `#[deadlock-free]`, `#[stable]`, `#[liveness(...)]`, `#[recurrence(...)]`, `#[refines(...)]`, or `#[measure(...)]` beside `#[refines(...)]`); found {}",
                    names.join(", ")
                ),
            ));
        }
        let inner = self.parse_sig_or_equation()?;
        let name = match &inner {
            Decl::ValueSig { name, .. } => Some(name.text.clone()),
            _ => None,
        };
        Ok((
            Decl::Attributed {
                attrs: with_machine_target(attrs, machine)?,
                inner: Box::new(inner),
            },
            name,
        ))
    }

    #[crate::grows_stack]
    fn parse_sig_or_equation(&mut self) -> Result<Decl> {
        let modifier = self.parse_modifier()?;
        let name = self.parse_value_name()?;
        if self.at(&Tok::Colon) {
            self.bump();
            let ty = self.parse_type()?;
            let span = name.span;
            Ok(Decl::ValueSig { name, modifier, ty, span })
        } else if matches!(self.peek_tok(), Tok::Op(s) if s == "::") {
            Err(self.err("Draft 0.3 replaced `::` with tight `:` in signatures"))
        } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") && !self.starts_atomic_pattern() {
            Err(self.err(
                "expected tight `:` in value signature; whitespace before `:` makes `:` the cons operator"
            ))
        } else {
            let eq = self.parse_equation_rest(name, true)?;
            Ok(Decl::Equation { modifier, eq: std::sync::Arc::new(eq) })
        }
    }

    #[crate::grows_stack]
    fn parse_modifier(&mut self) -> Result<Option<Name>> {
        let span = self.peek().span;
        match modifier_name(self.peek_tok()) {
            Some("corec") if matches!(self.peek_tok_at(1), Some(Tok::Proof)) => {
                self.bump();
                self.bump();
                Ok(Some(Name::new("corec proof", span)))
            }
            Some(m) => {
                self.bump();
                Ok(Some(Name::new(m, span)))
            }
            None => Ok(None),
        }
    }

    /// `var_id` or `( operator )`.
    #[crate::grows_stack]
    fn parse_value_name(&mut self) -> Result<Name> {
        let span = self.peek().span;
        if self.at_splice() {
            if matches!(self.peek_tok_at(2), Some(Tok::Op(s)) if s == "#") {
                return Err(self.err("declaration name splice `$(...)` cannot use a `#slot`"));
            }
            self.bump(); // Dollar
            self.bump(); // LParen
            let expr = self.parse_term()?;
            self.expect(&Tok::RParen, "`)` closing declaration name splice")?;
            return Ok(Name::with_splice(expr, span));
        }
        match self.peek_tok().clone() {
            Tok::VarId(s) if s != "_" => {
                self.bump();
                Ok(Name::new(s, span))
            }
            Tok::LParen => {
                self.bump();
                let op = match self.peek_tok().clone() {
                    Tok::Op(s) => s,
                    Tok::Pipe => "|".to_string(),
                    Tok::Dollar => "$".to_string(),
                    // A keyword escaped as a name, `(in)`.
                    Tok::VarId(s) => s,
                    t => {
                        return Err(self.err(format!(
                            "expected an operator name in parentheses, found {}",
                            describe(&t)
                        )))
                    }
                };
                self.bump();
                self.expect(&Tok::RParen, "`)`")?;
                Ok(Name::new(op, span))
            }
            t => Err(self.err(format!("expected a name, found {}", describe(&t)))),
        }
    }

    /// `name [clause attrs] pats [| guard] = body [where locals]`.
    #[crate::grows_stack]
    fn parse_equation_rest(&mut self, name: Name, allow_where: bool) -> Result<Equation> {
        let span = name.span;
        let mut attrs = self.parse_attr_list()?;
        let mut pats = Vec::new();
        while self.starts_atomic_pattern() {
            pats.push(self.parse_atomic_pattern()?);
        }
        let guard = if self.at(&Tok::Pipe) && allow_where {
            self.bump();
            Some(self.parse_term()?)
        } else {
            None
        };
        if pats.is_empty() && guard.is_none() && matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            return Err(self.err(
                "expected tight `:` in value signature; whitespace before `:` makes `:` the cons operator"
            ));
        }
        self.expect(&Tok::Equals, "`=`")?;
        attrs.extend(self.parse_attr_list()?);
        let body = self.parse_term()?;
        let mut locals = Vec::new();
        if self.at(&Tok::Where) {
            if !allow_where {
                return Err(self.err(
                    "nested `where` blocks on local equations are not supported in Draft 0.3",
                ));
            }
            self.bump();
            locals = self.parse_block_items("the local block", |p| p.parse_local_decl())?;
        }
        Ok(Equation { attrs, name, pats, guard, body, locals, span })
    }

    #[crate::grows_stack]
    fn parse_mod_path(&mut self, what: &str) -> Result<ModPath> {
        let mut segments = Vec::new();
        let span = self.peek().span;
        let first = match self.peek_tok().clone() {
            Tok::VarId(s) if s != "_" => {
                self.bump();
                Name::new(s, span)
            }
            Tok::ConId(s) => {
                self.bump();
                Name::new(s, span)
            }
            _ if matches!(self.peek_tok_at(1), Some(Tok::QualSlash)) => {
                if let Some(s) = token_as_ident_segment(self.peek_tok()) {
                    self.bump();
                    Name::new(s, span)
                } else {
                    return Err(self.err(format!(
                        "expected {what}, found {}",
                        describe(self.peek_tok())
                    )));
                }
            }
            t => {
                return Err(self.err(format!(
                    "expected {what}, found {}",
                    describe(&t)
                )))
            }
        };
        segments.push(first);
        while self.at(&Tok::QualSlash) {
            self.bump();
            let seg_span = self.peek().span;
            if let Some(s) = token_as_ident_segment(self.peek_tok()) {
                self.bump();
                segments.push(Name::new(s, seg_span));
            } else {
                return Err(self.err(format!(
                    "expected a path segment after `/`, found {}",
                    describe(self.peek_tok())
                )));
            }
        }
        Ok(ModPath { segments })
    }

    #[crate::grows_stack]
    fn parse_import(&mut self) -> Result<Import> {
        let span = self.expect(&Tok::Import, "`import`")?.span;
        if self.at(&Tok::Data) {
            return Err(self.err(
                "Draft 0.3 removed `import data`; use `snapshot` instead",
            ));
        }
        if let Tok::VarId(s) = self.peek_tok() {
            if s == "replaceable" || s == "specialized" {
                self.bump();
            }
        }
        let path = self.parse_mod_path("a module path")?;
        let mut args = Vec::new();
        let mut members = Vec::new();
        let mut hidden: Vec<Name> = Vec::new();
        if matches!(self.peek_tok(), Tok::VarId(s) if s == "hiding")
            && matches!(self.peek_tok_at(1), Some(Tok::LParen))
        {
            self.bump();
            self.bump();
            loop {
                let nspan = self.peek().span;
                let name = match self.peek_tok().clone() {
                    Tok::VarId(s) | Tok::ConId(s) => {
                        self.bump();
                        Name::new(s, nspan)
                    }
                    Tok::LParen => self.parse_value_name()?,
                    t => {
                        return Err(self.err(format!(
                            "expected a name to hide, found {}",
                            describe(&t)
                        )))
                    }
                };
                if hidden.iter().any(|h| h.text == name.text) {
                    return Err(Error::at(nspan, format!("{} is hidden twice", name.text)));
                }
                hidden.push(name);
                if self.at(&Tok::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
            self.expect(&Tok::RParen, "`)` closing the hidden names")?;
            if self.at(&Tok::LParen) {
                return Err(Error::at(
                    span,
                    "an import either selects members or hides them: `import X (a, b)` names what comes in, `import X hiding (a, b)` what stays out",
                ));
            }
        }
        if self.at(&Tok::LParen) {
            let mut depth = 0usize;
            let mut k = 0usize;
            let mut inner_as = false;
            loop {
                match self.peek_tok_at(k) {
                    Some(Tok::LParen) => depth += 1,
                    Some(Tok::RParen) => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    Some(Tok::As) if depth == 1 => inner_as = true,
                    Some(Tok::Eof) | None => break,
                    _ => {}
                }
                k += 1;
            }
            let applied = matches!(self.peek_tok_at(k + 1), Some(Tok::As));
            if applied && inner_as {
                return Err(Error::at(
                    span,
                    "a member selection and a module alias cannot combine: `import X (a as b)` selects members, `import M (args) as N` instantiates",
                ));
            }
            if applied {
                self.bump();
                loop {
                    args.push(self.parse_module_arg()?);
                    if self.at(&Tok::Comma) {
                        self.bump();
                    } else {
                        break;
                    }
                }
                self.expect(&Tok::RParen, "`)` closing the module argument list")?;
            } else {
                self.bump();
                loop {
                    let nspan = self.peek().span;
                    let name = match self.peek_tok().clone() {
                        Tok::VarId(s) | Tok::ConId(s) => {
                            self.bump();
                            Name::new(s, nspan)
                        }
                        Tok::LParen => self.parse_value_name()?,
                        t => {
                            return Err(self.err(format!(
                                "expected a member name, found {}",
                                describe(&t)
                            )))
                        }
                    };
                    let as_name = if self.at(&Tok::As) {
                        self.bump();
                        let sspan = self.peek().span;
                        match self.peek_tok().clone() {
                            Tok::VarId(s) | Tok::ConId(s) => {
                                self.bump();
                                Some(Name::new(s, sspan))
                            }
                            Tok::LParen => Some(self.parse_value_name()?),
                            t => {
                                return Err(self.err(format!(
                                    "expected a member name after `as`, found {}",
                                    describe(&t)
                                )))
                            }
                        }
                    } else {
                        None
                    };
                    if members
                        .iter()
                        .any(|m: &ImportMember| m.name.text == name.text)
                    {
                        return Err(Error::at(
                            nspan,
                            format!("duplicate member selection for {}", name.text),
                        ));
                    }
                    members.push(ImportMember { name, as_name });
                    if self.at(&Tok::Comma) {
                        self.bump();
                    } else {
                        break;
                    }
                }
                self.expect(&Tok::RParen, "`)` closing the member list")?;
            }
        }
        let mut alias = None;
        if self.at(&Tok::As) {
            self.bump();
            let a_span = self.peek().span;
            match self.peek_tok().clone() {
                Tok::ConId(s) => {
                    self.bump();
                    alias = Some(Name::new(s, a_span));
                }
                Tok::VarId(s) if s != "_" => {
                    self.bump();
                    alias = Some(Name::new(s, a_span));
                }
                t => {
                    return Err(self.err(format!(
                        "expected an alias name after `as`, found {}",
                        describe(&t)
                    )))
                }
            }
        }
        if !args.is_empty() && alias.is_none() {
            return Err(Error::at(
                span,
                "an applied import names its instantiation unit: `import M (args) as N`",
            ));
        }
        if !members.is_empty() && alias.is_some() {
            return Err(Error::at(
                span,
                "a member selection and a module alias cannot combine: `import X (a as b)` selects members under their imported names",
            ));
        }
        Ok(Import { path, alias, args, members, hidden, span })
    }

    #[crate::grows_stack]
    fn parse_export(&mut self) -> Result<ExportDecl> {
        let span = self.expect(&Tok::Export, "`export`")?.span;
        let mut items = Vec::new();
        loop {
            items.push(self.parse_export_item()?);
            if self.at(&Tok::Comma) {
                self.bump();
            } else {
                break;
            }
        }
        Ok(ExportDecl { items, span })
    }

    #[crate::grows_stack]
    fn parse_export_item(&mut self) -> Result<ExportItem> {
        if self.at(&Tok::Module) {
            self.bump();
            let path = self.parse_mod_path("a module path after `export module`")?;
            return Ok(ExportItem::Module(path));
        }
        let item_name = |p: &mut Self| -> Result<Name> {
            let nspan = p.peek().span;
            match p.peek_tok().clone() {
                Tok::VarId(s) | Tok::ConId(s) => {
                    p.bump();
                    Ok(Name::new(s, nspan))
                }
                Tok::LParen => {
                    p.bump();
                    let op = match p.peek_tok().clone() {
                        Tok::Op(s) => s,
                        Tok::Pipe => "|".to_string(),
                        Tok::Dollar => "$".to_string(),
                        Tok::VarId(s) => s,
                        t => {
                            return Err(p.err(format!(
                                "expected an operator name in parentheses, found {}",
                                describe(&t)
                            )))
                        }
                    };
                    p.bump();
                    p.expect(&Tok::RParen, "`)`")?;
                    Ok(Name::new(op, nspan))
                }
                t => Err(p.err(match token_as_ident_segment(&t) {
                    Some(word) => format!(
                        "expected an exported name, found the keyword `{word}`; a member named `{word}` is written `({word})`"
                    ),
                    None => format!("expected an exported name, found {}", describe(&t)),
                })),
            }
        };
        let mut segments = vec![item_name(self)?];
        while self.at(&Tok::QualSlash) {
            self.bump();
            let seg_span = self.peek().span;
            if self.at(&Tok::LParen) {
                segments.push(item_name(self)?);
            } else if let Some(s) = token_as_ident_segment(self.peek_tok()) {
                self.bump();
                segments.push(Name::new(s, seg_span));
            } else {
                segments.push(item_name(self)?);
            }
        }
        // `T (..)`: the type with every constructor it declares. The
        // constructors are derived from `T`, so a sub-list naming them is
        // refused rather than silently ignored. The sub-list shares the
        // name's line: a parenthesized operator declaration that follows
        // the export list on the next line is a declaration, not a
        // sub-list.
        let same_line = segments.last().is_some_and(|last| last.span.line() == self.peek().span.line());
        if same_line && self.at(&Tok::LParen) {
            self.bump();
            if !self.at(&Tok::DotDot) {
                return Err(self.err(
                    "an export sub-list is `(..)`, naming the type's constructors implicitly; \
                     write `export T/Ctor` to export one constructor",
                ));
            }
            self.bump();
            self.expect(&Tok::RParen, "`)` closing the export sub-list")?;
            return Ok(ExportItem::Full(ConPath { segments }));
        }
        if segments.len() == 1 {
            Ok(ExportItem::Name(segments.remove(0)))
        } else {
            Ok(ExportItem::Member(ConPath { segments }))
        }
    }

    /// One module argument: a static name (an `instance` dictionary or a
    /// top-level value) or a literal.
    #[crate::grows_stack]
    fn parse_module_arg(&mut self) -> Result<ModuleArg> {
        let span = self.peek().span;
        match self.peek_tok().clone() {
            Tok::Int(v) => {
                self.bump();
                Ok(ModuleArg::Int(v, span))
            }
            Tok::Op(s) if s == "-" && matches!(self.peek_tok_at(1), Some(Tok::Int(_))) => {
                self.bump();
                match self.peek_tok().clone() {
                    Tok::Int(v) => {
                        self.bump();
                        Ok(ModuleArg::Int(format!("-{v}"), span))
                    }
                    _ => unreachable!(),
                }
            }
            Tok::CharLit(c) => {
                self.bump();
                Ok(ModuleArg::Char(c, span))
            }
            Tok::ConId(_) => {
                let path = self.parse_con_path()?;
                let mut quals: Vec<Name> = Vec::new();
                for p in &path.segments[..path.segments.len().saturating_sub(1)] {
                    quals.push(p.clone());
                }
                let name = path
                    .segments
                    .last()
                    .cloned()
                    .expect("a con path has a name");
                Ok(ModuleArg::Name { quals, name })
            }
            Tok::VarId(s) if s != "_" => {
                let path = self.parse_var_path()?;
                Ok(ModuleArg::Name {
                    quals: path.quals,
                    name: path.name,
                })
            }
            Tok::LParen => {
                self.bump();
                self.expect(&Tok::RParen, "`)` for a unit argument")?;
                Ok(ModuleArg::Unit(span))
            }
            t => Err(self.err(format!(
                "a module argument is a static name or literal, found {}",
                describe(&t)
            ))),
        }
    }

    #[crate::grows_stack]
    fn parse_signature(&mut self) -> Result<SigDecl> {
        let span = self.expect(&Tok::Signature, "`signature`")?.span;
        let name = self.parse_ctor_name("a signature name")?;
        let params = self.parse_params_before_block()?;
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` on `signature` declarations; indent the body block or wrap it in `{ ... }`",
            ));
        }
        let items = self.parse_block_items("the signature block", |p| p.parse_sig_item())?;
        let mut type_members = Vec::new();
        let mut member_decls = Vec::new();
        let mut methods = Vec::new();
        let mut defaults = Vec::new();
        let mut laws = Vec::new();
        for it in items {
            match it {
                SigItem::Member(d) => {
                    type_members.push(sig_member_name(&d));
                    member_decls.push(d);
                }
                SigItem::Method(m) => methods.push(m),
                SigItem::Default(eq) => defaults.push(eq),
                SigItem::Law(l) => laws.push(l),
            }
        }
        Ok(SigDecl { name, params, type_members, member_decls, methods, defaults, laws, span })
    }

    #[crate::grows_stack]
    fn parse_sig_item(&mut self) -> Result<SigItem> {
        if self.at(&Tok::Opaque) {
            if matches!(self.peek_tok_at(1), Some(Tok::Data)) {
                let span = self.bump().span;
                return Ok(SigItem::Member(Decl::Data(self.parse_data_with_opaque(true, Some(span))?)));
            }
            return Ok(SigItem::Member(Decl::OpaqueType(self.parse_opaque_type()?)));
        }
        if self.at(&Tok::Data) {
            return Ok(SigItem::Member(Decl::Data(self.parse_data()?)));
        }
        if self.at(&Tok::TypeKw) {
            let tspan = self.bump().span;
            let name = self.parse_ctor_name("an associated type name")?;
            let params = self.parse_params()?;
            if self.at(&Tok::Equals) {
                self.bump();
                let rhs = self.parse_type()?;
                return Ok(SigItem::Member(Decl::TypeAlias(TypeAliasDecl {
                    name,
                    params,
                    kind: None,
                    rhs,
                    span: tspan,
                })));
            }
            let kind = if self.at(&Tok::Colon) {
                self.bump();
                self.parse_type()?
            } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
                return Err(self.err(
                    "type signature colon `:` must immediately follow the type name without a space",
                ));
            } else {
                Type::Con(
                    ConPath { segments: vec![Name::new("Type", tspan)] },
                    tspan,
                )
            };
            return Ok(SigItem::Member(Decl::OpaqueType(OpaqueTypeDecl {
                name,
                mult: None,
                params,
                kind,
                span: tspan,
            })));
        }
        if self.at(&Tok::Law) {
            self.expect(&Tok::Law, "`law`")?;
            let name = self.parse_value_name()?;
            self.expect_tight_colon("`:` after `law` name")?;
            let ty = self.parse_type()?;
            return Ok(SigItem::Law((name, ty)));
        }
        if self.parse_modifier()?.is_some() {
            return Err(self.err(
                "modifiers on signature methods are not supported in the bootstrap slice",
            ));
        }
        let name = self.parse_value_name()?;
        if self.at(&Tok::Colon) {
            self.bump();
            let ty = self.parse_type()?;
            return Ok(SigItem::Method((name, ty)));
        }
        if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            return Err(self.err(
                "type signature colon `:` must immediately follow the method name without a space",
            ));
        }
        Ok(SigItem::Default(self.parse_equation_rest(name, true)?))
    }

    /// `type family Name params [: Kind] [{ Name pats = rhs; ... } | = rhs]`
    #[crate::grows_stack]
    fn parse_type_family(&mut self) -> Result<TypeFamilyDecl> {
        let span = self.expect(&Tok::TypeKw, "`type`")?.span;
        match self.peek_tok().clone() {
            Tok::VarId(s) if s == "family" => {
                self.bump();
            }
            t => {
                return Err(self.err(format!(
                    "expected `family` after `type`, found {}",
                    describe(&t)
                )));
            }
        }
        let name = self.parse_ctor_name("a type family name")?;
        let params = self.parse_params()?;
        let return_kind = if self.at(&Tok::Colon) {
            self.bump();
            Some(self.parse_type()?)
        } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            return Err(self.err(
                "kind signature colon `:` must immediately follow the type family header without a space",
            ));
        } else {
            None
        };
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` on `type family` declarations; use `{ ... }` or `= rhs`",
            ));
        }
        if self.at(&Tok::LBrace) {
            let eqs = self.parse_block_items("the type family equations", |p| {
                let eq_span = p.peek().span;
                let head = p.parse_ctor_name("the type family name")?;
                let mut lhs_args = Vec::new();
                while p.starts_type_atom() {
                    lhs_args.push(p.parse_type_atom()?);
                }
                p.expect(&Tok::Equals, "`=` in type family equation")?;
                let rhs = p.parse_type()?;
                Ok(TypeFamilyEq { head, lhs_args, rhs, span: eq_span })
            })?;
            Ok(TypeFamilyDecl {
                name,
                params,
                return_kind,
                closed: true,
                eqs,
                span,
            })
        } else if self.at(&Tok::Equals) {
            self.bump();
            let rhs = self.parse_type()?;
            let lhs_args = params
                .iter()
                .map(|b| Type::Var(b.name.clone(), b.name.span))
                .collect();
            let eq = TypeFamilyEq {
                head: name.clone(),
                lhs_args,
                rhs,
                span,
            };
            Ok(TypeFamilyDecl {
                name,
                params,
                return_kind,
                closed: true,
                eqs: vec![eq],
                span,
            })
        } else {
            Ok(TypeFamilyDecl {
                name,
                params,
                return_kind,
                closed: false,
                eqs: Vec::new(),
                span,
            })
        }
    }

    /// `type instance Family pat1 ... = rhs`
    #[crate::grows_stack]
    fn parse_type_instance(&mut self) -> Result<TypeInstanceDecl> {
        let span = self.expect(&Tok::TypeKw, "`type`")?.span;
        self.expect(&Tok::Instance, "`instance` after `type`")?;
        let family = self.parse_con_path()?;
        let mut lhs_args = Vec::new();
        while self.starts_type_atom() {
            lhs_args.push(self.parse_type_atom()?);
        }
        self.expect(&Tok::Equals, "`=` in `type instance`")?;
        let rhs = self.parse_type()?;
        Ok(TypeInstanceDecl { family, lhs_args, rhs, span })
    }

    #[crate::grows_stack]
    fn parse_opaque_type(&mut self) -> Result<OpaqueTypeDecl> {
        let span = self.expect(&Tok::Opaque, "`opaque`")?.span;
        self.expect(&Tok::TypeKw, "`type` after `opaque`")?;
        let mult = self.parse_type_decl_mult("opaque type")?;
        let name = self.parse_ctor_name("an opaque type name")?;
        let params = self.parse_params()?;
        self.expect_tight_colon("`:` before opaque type kind")?;
        let kind = self.parse_type()?;
        Ok(OpaqueTypeDecl { name, mult, params, kind, span })
    }

    fn parse_type_decl_mult(&mut self, what: &str) -> Result<Option<Name>> {
        if let Some(m) = mult_name(self.peek_tok()) {
            let tok = self.bump();
            if m == "%0" {
                return Err(Error::at(
                    tok.span,
                    format!(
                        "runtime `{what}` declarations cannot have erased multiplicity `%0`; use `prop` for erased compile-time propositions"
                    ),
                ));
            }
            Ok(Some(Name::new(m, tok.span)))
        } else {
            Ok(None)
        }
    }

    #[crate::grows_stack]
    fn parse_method_signature(&mut self) -> Result<(Name, Type)> {
        if self.parse_modifier()?.is_some() {
            return Err(self.err(
                "modifiers on signature methods are not supported in the bootstrap slice",
            ));
        }
        let name = self.parse_value_name()?;
        self.expect_tight_colon("`:`")?;
        let ty = self.parse_type()?;
        Ok((name, ty))
    }

    /// `effect L [params]` followed by an indented or `{ ; }` operation block.
    #[crate::grows_stack]
    fn parse_effect_decl(&mut self) -> Result<EffectDecl> {
        let span = self.expect(&Tok::Effect, "`effect`")?.span;
        let name = self.parse_ctor_name("an effect name")?;
        let mut params = Vec::new();
        let mut param_kinds = Vec::new();
        while !self.at(&Tok::LBrace) && !self.at(&Tok::Where) && !self.at(&Tok::Semicolon) && !self.at(&Tok::Eof) {
            if self.at(&Tok::LParen) {
                self.bump();
                let p = self.parse_value_name()?;
                let mut kind_opt = None;
                if self.at(&Tok::Colon) {
                    self.bump();
                    let kind = self.parse_ctor_name("a kind name")?;
                    if kind.text != "Region" && kind.text != "Type" {
                        return Err(Error::at(
                            kind.span,
                            "effect parameters must have kind `Region` or `Type` (`(r: Region)` or `(e: Type)`)",
                        ));
                    }
                    kind_opt = Some(kind.text);
                } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
                    return Err(self.err(
                        "kind colon `:` must immediately follow the parameter name without a space",
                    ));
                }
                self.expect(&Tok::RParen, "`)`")?;
                params.push(p);
                param_kinds.push(kind_opt);
            } else if let Tok::VarId(s) = self.peek_tok().clone() {
                if s == "_" {
                    return Err(self.err("an effect parameter needs a name"));
                }
                let sp = self.peek().span;
                self.bump();
                params.push(Name::new(s, sp));
                param_kinds.push(None);
            } else {
                return Err(self.err(format!(
                    "expected an effect parameter or operation block, found {}",
                    describe(self.peek_tok())
                )));
            }
            if params.len() > 1 {
                return Err(Error::at(
                    span,
                    "an effect takes at most one parameter in the bootstrap slice",
                ));
            }
        }
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` on `effect` declarations; indent the operations or wrap them in `{ ... }`",
            ));
        }
        let raw_ops = self.parse_block_items("the effect block", |p| {
            let attrs = p.parse_attr_list()?;
            let mut multishot = false;
            for attr in attrs {
                if attr.name() == "multishot" && attr.args.is_none() {
                    multishot = true;
                } else {
                    return Err(Error::at(
                        attr.span,
                        format!(
                            "unsupported attribute `#[{}]` on effect operation (only `#[multishot]` is allowed)",
                            attr.name()
                        ),
                    ));
                }
            }
            let (op_name, op_ty) = p.parse_method_signature()?;
            Ok((op_name, op_ty, multishot))
        })?;
        if raw_ops.is_empty() {
            return Err(Error::at(span, "an effect needs at least one operation"));
        }
        let mut ops = Vec::with_capacity(raw_ops.len());
        let mut op_multishot = Vec::with_capacity(raw_ops.len());
        for (op_name, op_ty, ms) in raw_ops {
            ops.push((op_name, op_ty));
            op_multishot.push(ms);
        }
        Ok(EffectDecl { name, params, param_kinds, ops, op_multishot, span })
    }

    #[crate::grows_stack]
    fn parse_resolve_decl(&mut self, named: bool) -> Result<ResolveDecl> {
        let start = self.bump().span; // resolve
        self.expect(&Tok::Instance, "`instance` after `resolve`")?;
        let (name, params, forall_binders) = if named || self.resolve_has_name() {
            let n = match self.peek_tok() {
                Tok::ConId(_) => self.parse_ctor_name("resolve instance name")?,
                _ => self.parse_value_name()?,
            };
            let ps = self.parse_params()?;
            self.expect_tight_colon("`:` after resolve instance name")?;
            if ps.iter().any(|b| b.ann.is_some() || b.is_inferred()) {
                (Some(n), Vec::new(), ps)
            } else {
                (Some(n), ps.into_iter().map(|b| b.name).collect::<Vec<_>>(), Vec::new())
            }
        } else {
            (None, Vec::new(), Vec::new())
        };
        let mut target = self.parse_type_atom()?;
        while self.starts_type_atom()
            && !matches!(self.peek_tok(), Tok::VarId(s) if s == "extending")
        {
            let arg = self.parse_type_atom()?;
            let span = target.span();
            target = Type::App(Box::new(target), Box::new(arg), span);
        }
        let extending = if matches!(self.peek_tok(), Tok::VarId(s) if s == "extending") {
            self.bump();
            Some(self.parse_type_app()?)
        } else {
            None
        };
        let clauses = self.parse_resolve_clauses()?;
        Ok(ResolveDecl { named, name, params, forall_binders, target, extending, clauses, span: start })
    }

    fn resolve_has_name(&self) -> bool {
        let mut k = 0usize;
        let mut depth = 0usize;
        while let Some(tok) = self.peek_tok_at(k) {
            match tok {
                Tok::LBrace => return false,
                Tok::LParen | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBracket => if depth > 0 { depth -= 1 },
                Tok::Colon if depth == 0 => return true,
                Tok::VarId(s) if s == "extending" && depth == 0 => return false,
                Tok::Eof => return false,
                _ => {}
            }
            k += 1;
        }
        false
    }

    #[crate::grows_stack]
    fn parse_resolve_clauses(&mut self) -> Result<Vec<ResolveClause>> {
        let explicit = self.at(&Tok::LBrace) && !self.peek().virtual_;
        while self.at(&Tok::Semicolon) && self.peek().virtual_ { self.bump(); }
        let has_open = if self.at(&Tok::LBrace) { self.bump(); true } else { false };
        let mut clauses = Vec::new();
        loop {
            while self.at(&Tok::Semicolon) { self.bump(); }
            if self.at(&Tok::RBrace) || self.at(&Tok::Eof) { break; }
            if !self.at(&Tok::Pipe) { break; }
            let clause_col = self.peek().span.col();
            clauses.push(self.parse_resolve_clause_layout(clause_col)?);
            while self.at(&Tok::Semicolon) && self.peek().virtual_ { self.bump(); }
        }
        if has_open && self.at(&Tok::RBrace) { self.bump(); }
        if clauses.is_empty() {
            return Err(self.err("a resolve instance needs at least one clause"));
        }
        let _ = explicit;
        Ok(clauses)
    }

    fn parse_resolve_member(&mut self) -> Result<ResolveMember> {
        let mname = self.parse_value_name()?;
        if self.at(&Tok::Colon) {
            self.bump();
            let ty = self.parse_type()?;
            Ok(ResolveMember::Sig((mname, ty)))
        } else {
            self.parse_equation_rest(mname, true).map(ResolveMember::Method)
        }
    }

    #[crate::grows_stack]
    fn parse_resolve_clause(&mut self) -> Result<ResolveClause> {
        let span = self.peek().span;
        if self.at(&Tok::Pipe) { self.bump(); }
        let (name, order, guard) = self.parse_resolve_clause_header()?;
        self.expect(&Tok::Darrow, "`=>` after the resolve clause guard")?;
        let members = self.parse_block_items("the resolve clause body", |p| p.parse_resolve_member())?;
        let mut methods = Vec::new();
        let mut method_sigs = Vec::new();
        for member in members {
            match member {
                ResolveMember::Method(eq) => methods.push(eq),
                ResolveMember::Sig(sig) => method_sigs.push(sig),
            }
        }
        Ok(ResolveClause { name, order, guard, methods, method_sigs, span })
    }

    fn parse_resolve_clause_layout(&mut self, clause_col: u32) -> Result<ResolveClause> {
        let span = self.peek().span;
        if self.at(&Tok::Pipe) { self.bump(); }
        let (name, order, guard) = self.parse_resolve_clause_header()?;
        self.expect(&Tok::Darrow, "`=>` after the resolve clause guard")?;
        let mut methods = Vec::new();
        let mut method_sigs = Vec::new();
        loop {
            if self.at(&Tok::Eof) || self.at(&Tok::RBrace) { break; }
            if self.at(&Tok::Semicolon) {
                self.bump();
                if self.at(&Tok::Pipe) || self.at(&Tok::RBrace) || self.at(&Tok::Eof) { break; }
                continue;
            }
            if self.at(&Tok::Pipe) && self.peek().span.col() <= clause_col { break; }
            if self.peek().span.col() < clause_col && self.peek().span.line() > span.line() { break; }
            match self.parse_resolve_member()? {
                ResolveMember::Method(eq) => methods.push(eq),
                ResolveMember::Sig(sig) => method_sigs.push(sig),
            }
        }
        Ok(ResolveClause { name, order, guard, methods, method_sigs, span })
    }

    fn parse_resolve_clause_header(&mut self) -> Result<(Option<Name>, Vec<ResolveOrderRel>, Type)> {
        let save = self.pos;
        let mut name = None;
        let mut order = Vec::new();
        if matches!(self.peek_tok(), Tok::VarId(_) | Tok::ConId(_)) {
            let n = self.parse_value_name()?;
            if self.at(&Tok::LParen) {
                self.bump();
                loop {
                    let rel_name = match self.peek_tok().clone() {
                        Tok::VarId(s) if s == "before" || s == "after" => {
                            self.bump();
                            let target = self.parse_value_name()?;
                            if s == "before" { ResolveOrderRel::Before(target) } else { ResolveOrderRel::After(target) }
                        }
                        t => return Err(self.err(format!("expected `before` or `after` in clause order, found {}", describe(&t)))),
                    };
                    order.push(rel_name);
                    if self.at(&Tok::Comma) {
                        self.bump();
                    } else {
                        self.expect(&Tok::RParen, "`)` closing clause order")?;
                        break;
                    }
                }
            }
            if self.at(&Tok::Colon) {
                self.bump();
                name = Some(n);
            } else {
                self.pos = save;
                order.clear();
            }
        }
        let guard = self.parse_type_app()?;
        let guard = if self.at(&Tok::Tilde) {
            let tilde = self.peek().span;
            self.bump();
            let right = self.parse_type_app()?;
            let span = guard.span();
            Type::Infix(vec![guard, right], vec![Name::new("~", tilde)], span)
        } else { guard };
        Ok((name, order, guard))
    }

    #[crate::grows_stack]
    fn parse_instance(&mut self, named: bool) -> Result<InstDecl> {
        let start = self.peek().span;
        self.expect(&Tok::Instance, "`instance`")?;
        // Scan ahead at depth 0 for a tight `:` before block start to distinguish
        // `[name params:] spec` from unnamed `spec`.
        let mut depth = 0usize;
        let mut has_explicit_name = false;
        let mut spaced_colon_span = None;
        let mut k = 0usize;
        while let Some(tok) = self.peek_tok_at(k) {
            match tok {
                Tok::LBrace if self.toks[self.pos + k].virtual_ => break,
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                Tok::Colon if depth == 0 => {
                    has_explicit_name = true;
                    break;
                }
                Tok::Op(op) if op == ":" && depth == 0 && spaced_colon_span.is_none() => {
                    spaced_colon_span = Some(self.toks[self.pos + k].span);
                }
                Tok::Darrow | Tok::Arrow | Tok::Dot | Tok::Semicolon | Tok::Where | Tok::Eof
                    if depth == 0 =>
                {
                    break;
                }
                _ => {}
            }
            k += 1;
        }
        let (name, params, mut forall_binders) = if has_explicit_name {
            let nspan = self.peek().span;
            let n = match self.peek_tok().clone() {
                // A quoted instance's name computed by a splice (D46).
                Tok::Dollar if self.at_splice() => {
                    self.bump(); // Dollar
                    self.bump(); // LParen
                    let expr = self.parse_term()?;
                    self.expect(&Tok::RParen, "`)` closing the instance name splice")?;
                    Name::with_splice(expr, nspan)
                }
                Tok::VarId(s) | Tok::ConId(s) if s != "_" => {
                    self.bump();
                    Name::new(s, nspan)
                }
                t => {
                    return Err(self.err(format!(
                        "expected an instance name before `:`, found {}",
                        describe(&t)
                    )))
                }
            };
            let ps = self.parse_params()?;
            self.expect_tight_colon("`:` after instance name")?;
            if ps.iter().any(|b| b.ann.is_some() || b.is_inferred()) {
                (Some(n), Vec::new(), ps)
            } else {
                (Some(n), ps.into_iter().map(|b| b.name).collect::<Vec<_>>(), Vec::new())
            }
        } else if named {
            if let Some(cspan) = spaced_colon_span {
                return Err(Error::at(
                    cspan,
                    "instance name colon `:` must immediately follow the instance name without a space",
                ));
            }
            return Err(Error::at(
                start,
                "`named instance` requires an explicit instance name followed by `:` (e.g. `named instance my-inst: Class Type`)",
            ));
        } else {
            (None, Vec::new(), Vec::new())
        };
        let mut cur = self.parse_type()?;
        let mut ctx = Vec::new();
        loop {
            match cur {
                Type::Forall(bs, body, _) => {
                    forall_binders.extend(bs);
                    cur = *body;
                }
                Type::Constraint(cs, body, _) => {
                    ctx.extend(cs);
                    cur = *body;
                }
                Type::SpliceConstraint(cs_tm, body, s) => {
                    ctx.push(Oblig::Splice(cs_tm, s));
                    cur = *body;
                }
                other => {
                    cur = other;
                    break;
                }
            }
        }
        let target = cur;
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` on `instance` declarations; indent the body block or wrap it in `{ ... }`",
            ));
        }
        let is_represent = matches!(
            &target,
            Type::App(f, _, _)
                if matches!(
                    f.as_ref(),
                    Type::App(g, _, _)
                        if matches!(g.as_ref(), Type::Con(p, _) if p.parts().last() == Some(&"Represent"))
                )
        );
        enum InstItem {
            Method(Equation),
            Sig((Name, Type)),
            Builder(ReprBuilder),
            Justify(ReprJustify),
            Specialize(ReprSpecialize),
        }
        let mut method_attrs = Vec::new();
        let items = self.parse_block_items("the instance block", |p| {
            if is_represent && matches!(p.peek_tok(), Tok::VarId(s) if s == "justify") {
                let jspan = p.bump().span;
                let target = if matches!(p.peek_tok(), Tok::VarId(s) if s == "view") {
                    p.bump();
                    ReprJustifyTarget::View
                } else {
                    ReprJustifyTarget::Ctor(p.parse_ctor_name("a constructor name or `view`")?)
                };
                let mut pats = Vec::new();
                while p.starts_atomic_pattern() {
                    pats.push(p.parse_atomic_pattern()?);
                }
                p.expect(&Tok::Equals, "`=`")?;
                let proof = p.parse_term()?;
                return Ok(InstItem::Justify(ReprJustify { target, pats, proof, span: jspan }));
            }
            if is_represent && matches!(p.peek_tok(), Tok::VarId(s) if s == "specialize") {
                let sspan = p.bump().span;
                let target = p.parse_var_path()?;
                let mut pats = Vec::new();
                while p.starts_atomic_pattern() {
                    pats.push(p.parse_atomic_pattern()?);
                }
                p.expect(&Tok::Equals, "`=`")?;
                let rhs = p.parse_term()?;
                let justify = if matches!(p.peek_tok(), Tok::VarId(s) if s == "justify") {
                    p.bump();
                    Some(p.parse_term()?)
                } else {
                    None
                };
                return Ok(InstItem::Specialize(ReprSpecialize {
                    target,
                    pats,
                    rhs,
                    justify,
                    span: sspan,
                }));
            }
            if is_represent && matches!(p.peek_tok(), Tok::ConId(_)) {
                let ctor = p.parse_ctor_name("a constructor name")?;
                let bspan = ctor.span;
                let mut pats = Vec::new();
                while p.starts_atomic_pattern() {
                    pats.push(p.parse_atomic_pattern()?);
                }
                p.expect(&Tok::Equals, "`=`")?;
                let body = p.parse_term()?;
                return Ok(InstItem::Builder(ReprBuilder { ctor, pats, body, span: bspan }));
            }
            let attrs = p.parse_attr_list()?;
            if p.parse_modifier()?.is_some() {
                return Err(p.err(
                    "modifiers on instance methods are not supported in the bootstrap slice",
                ));
            }
            let name = p.parse_value_name()?;
            if !attrs.is_empty() {
                method_attrs.push((name.clone(), attrs));
            }
            if p.at(&Tok::Colon) {
                p.bump();
                let ty = p.parse_type()?;
                return Ok(InstItem::Sig((name, ty)));
            }
            if matches!(p.peek_tok(), Tok::Op(s) if s == ":") {
                return Err(p.err(
                    "type signature colon `:` must immediately follow the method name without a space",
                ));
            }
            p.parse_equation_rest(name, true).map(InstItem::Method)
        })?;
        let mut methods = Vec::new();
        let mut method_sigs = Vec::new();
        let mut repr_builders = Vec::new();
        let mut repr_justifies = Vec::new();
        let mut repr_specializes = Vec::new();
        for it in items {
            match it {
                InstItem::Method(eq) => methods.push(eq),
                InstItem::Sig(sig) => method_sigs.push(sig),
                InstItem::Builder(b) => repr_builders.push(b),
                InstItem::Justify(j) => repr_justifies.push(j),
                InstItem::Specialize(s) => repr_specializes.push(s),
            }
        }
        Ok(InstDecl {
            named,
            name,
            params,
            forall_binders,
            ctx,
            target,
            methods,
            method_sigs,
            method_attrs,
            repr_builders,
            repr_justifies,
            repr_specializes,
            resolve_ladder: None,
            resolve_rank: 0,
            span: start,
        })
    }

    fn at_deriving_clause_at(&self, offset: usize) -> bool {
        matches!(self.peek_tok_at(offset), Some(Tok::VarId(s)) if s == "deriving")
            && (matches!(self.peek_tok_at(offset + 1), Some(Tok::LParen))
                || self.starts_slash_con_path_at(offset + 1))
    }

    fn at_deriving_clause(&self) -> bool {
        self.at_deriving_clause_at(0)
    }

    #[crate::grows_stack]
    fn starts_deriving_strategy_atom(&self) -> bool {
        matches!(
            self.peek_tok(),
            Tok::VarId(s) if s != "deriving" && s != "_"
        ) || matches!(
            self.peek_tok(),
            Tok::ConId(_)
                | Tok::Int(_)
                | Tok::FloatLit(_)
                | Tok::StrLit(_)
                | Tok::CharLit(_)
                | Tok::SymLit(_)
                | Tok::TypeNameLit(_)
                | Tok::LParen
                | Tok::LBracket
                | Tok::LBrace
                | Tok::OpticDot
        )
    }

    #[crate::grows_stack]
    fn parse_deriving_item(&mut self) -> Result<DerivingItem> {
        let span = self.peek().span;
        let class = self.parse_con_path()?;
        let strategy = if self.starts_deriving_strategy_atom() {
            Some(self.parse_atom()?)
        } else {
            None
        };
        Ok(DerivingItem { class, strategy, span })
    }

    #[crate::grows_stack]
    fn parse_deriving_clause(&mut self) -> Result<Vec<DerivingItem>> {
        match self.peek_tok() {
            Tok::VarId(s) if s == "deriving" => {
                self.bump();
            }
            _ => return Err(self.err("expected `deriving`")),
        }
        let mut items = Vec::new();
        if self.at(&Tok::LParen) {
            self.bump();
            if !self.at(&Tok::RParen) {
                loop {
                    items.push(self.parse_deriving_item()?);
                    if self.at(&Tok::Comma) {
                        self.bump();
                        if self.at(&Tok::RParen) {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            self.expect(&Tok::RParen, "`)` closing `deriving` list")?;
        } else {
            items.push(self.parse_deriving_item()?);
        }
        Ok(items)
    }

    #[crate::grows_stack]
    fn parse_trailing_deriving(&mut self, deriving: &mut Vec<DerivingItem>) -> Result<()> {
        loop {
            if self.at_deriving_clause() {
                deriving.extend(self.parse_deriving_clause()?);
            } else if self.at(&Tok::Semicolon)
                && self.peek().virtual_
                && self.at_deriving_clause_at(1)
            {
                self.bump();
                deriving.extend(self.parse_deriving_clause()?);
            } else {
                break;
            }
        }
        Ok(())
    }

    fn expand_axiom_decls(decls: Vec<Decl>) -> Vec<Decl> {
        #[crate::grows_stack]
        fn count_value_arrows(ty: &Type) -> usize {
            match ty {
                Type::Forall(_, body, _) | Type::Constraint(_, body, _) => {
                    count_value_arrows(body)
                }
                Type::Fun { res, .. } | Type::DepFun(_, _, _, res, _) => {
                    1 + count_value_arrows(res)
                }
                _ => 0,
            }
        }
        let mut out = Vec::with_capacity(decls.len());
        for d in decls {
            match d {
                Decl::ValueSig {
                    name,
                    modifier: Some(m),
                    ty,
                    span,
                } if m.text == "axiom" => {
                    let arity = count_value_arrows(&ty);
                    let pats: Vec<Pat> = (0..arity)
                        .map(|i| Pat::Var(Name::new(format!("_ax{i}"), span), span))
                        .collect();
                    let todo_term = Term::App(
                        Box::new(Term::Var(VarPath {
                            quals: vec![Name::new("Proof", span)],
                            name: Name::new("todo", span),
                        })),
                        vec![Term::Str(format!("axiom {}", name.text), span)],
                        span,
                    );
                    out.push(Decl::ValueSig {
                        name: name.clone(),
                        modifier: Some(Name::new("proof", m.span)),
                        ty,
                        span,
                    });
                    out.push(Decl::Equation {
                        modifier: Some(Name::new("proof", m.span)),
                        eq: std::sync::Arc::new(Equation {
                            name,
                            pats,
                            guard: None,
                            body: todo_term,
                            locals: Vec::new(),
                            attrs: Vec::new(),
                            span,
                        }),
                    });
                }
                other => out.push(other),
            }
        }
        out
    }

    #[crate::grows_stack]
    fn parse_prop_decl(&mut self) -> Result<PropDecl> {
        let span = self.bump().span;
        let name = match self.peek_tok().clone() {
            Tok::ConId(s) | Tok::VarId(s) => {
                let sp = self.bump().span;
                Name::new(s, sp)
            }
            t => {
                return Err(self.err(format!(
                    "expected a proposition name after `prop`, found {}",
                    describe(&t)
                )));
            }
        };
        let params = self.parse_params()?;
        self.expect(&Tok::Equals, "`=` in `prop` declaration")?;
        let body = self.parse_type()?;
        Ok(PropDecl { name, params, body, span })
    }

    #[crate::grows_stack]
    fn parse_pipe_ctors(
        &mut self,
        result_head: ConPath,
        data_params: &[TypeBinder],
    ) -> Result<Vec<CtorDecl>> {
        let mut ctors = Vec::new();
        while self.at(&Tok::Pipe) {
            let pspan = self.bump().span;
            let attrs = self.parse_attr_list()?;
            if self.at_splice_slot("ctors") {
                let (sspan, body) = self.parse_splice_slot("ctors")?;
                let mut res = Type::Con(result_head.clone(), sspan);
                for param in data_params {
                    res = Type::App(
                        Box::new(res),
                        Box::new(Type::Var(param.name.clone(), param.name.span)),
                        pspan,
                    );
                }
                let name = Name::new(format!("__ctors@{}:{}", sspan.line(), sspan.col()), sspan);
                ctors.push(CtorDecl { attrs, name, ty: res, span: pspan, splice: Some(Box::new(body)) });
                continue;
            }
            let name = self.parse_ctor_name("a constructor name")?;
            let ty = if self.at(&Tok::Colon) {
                self.bump();
                self.parse_type()?
            } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
                return Err(self.err(
                    "GADT constructor colon `:` must immediately follow the constructor name without a space",
                ));
            } else {
                let mut arg_tys = Vec::new();
                while !self.at(&Tok::Pipe)
                    && !self.at(&Tok::Semicolon)
                    && !self.at(&Tok::RBrace)
                    && !self.at(&Tok::Eof)
                    && !self.at_deriving_clause()
                    && self.starts_type_atom()
                {
                    arg_tys.push(self.parse_type_atom()?);
                }
                let mut res = Type::Con(result_head.clone(), name.span);
                for param in data_params {
                    res = Type::App(
                        Box::new(res),
                        Box::new(Type::Var(param.name.clone(), param.name.span)),
                        pspan,
                    );
                }
                for arg in arg_tys.into_iter().rev() {
                    let s = arg.span();
                    res = Type::Fun {
                        arg: Box::new(arg),
                        mult: None,
                        res: Box::new(res),
                        span: s,
                    };
                }
                res
            };
            ctors.push(CtorDecl { attrs, name, ty, span: pspan, splice: None });
        }
        Ok(ctors)
    }

    #[crate::grows_stack]
    fn parse_field_list(&mut self, what: &str, allow_erased: bool) -> Result<Vec<FieldDecl>> {
        self.expect(&Tok::LBrace, &format!("`{{` starting {what}"))?;
        let mut fields = Vec::new();
        while !self.at(&Tok::RBrace) {
            if self.at(&Tok::DotDot) && matches!(self.peek_tok_at(1), Some(Tok::ConId(_))) {
                let span = self.bump().span;
                let ty = Type::Con(self.parse_con_path()?, span);
                fields.push(FieldDecl::Field(FieldItem { attrs: vec![], name: Name::new("..", span), ty, erased: false, span }));
            } else if self.at_splice_slot("fields") {
                let (sspan, body) = self.parse_splice_slot("fields")?;
                fields.push(FieldDecl::Splice(Box::new(body), sspan));
            } else {
                let mut attrs = self.parse_attr_list()?;
                let erased = if self.at(&Tok::Erased)
                    && !matches!(self.peek_tok_at(1), Some(Tok::Colon))
                {
                    if !allow_erased {
                        return Err(self.err(
                            "`erased` fields are only allowed in record `data` declarations",
                        ));
                    }
                    self.bump();
                    true
                } else {
                    false
                };
                let name = if let Some(s) = token_as_field_name(self.peek_tok()) {
                    let nspan = self.peek().span;
                    self.bump();
                    Name::new(s, nspan)
                } else {
                    self.parse_value_name()?
                };
                self.expect_tight_colon(&format!("`:` in {what}"))?;
                attrs.extend(self.parse_attr_list()?);
                let ty = self.parse_type()?;
                let span = name.span;
                fields.push(FieldDecl::Field(FieldItem { attrs, name, ty, erased, span }));
            }
            if self.at(&Tok::Comma) || self.at(&Tok::Semicolon) {
                self.bump();
            } else if !self.at(&Tok::RBrace) {
                return Err(self.err(format!(
                    "expected `,` or `}}` in {what}, found {}",
                    describe(self.peek_tok())
                )));
            }
        }
        self.expect(&Tok::RBrace, &format!("`}}` closing {what}"))?;
        Ok(fields)
    }

    #[crate::grows_stack]
    fn parse_data(&mut self) -> Result<DataDecl> {
        self.parse_data_with_opaque(false, None)
    }

    #[crate::grows_stack]
    fn parse_data_with_opaque(&mut self, opaque: bool, outer_span: Option<Span>) -> Result<DataDecl> {
        let dspan = self.expect(&Tok::Data, "`data`")?.span;
        let span = outer_span.unwrap_or(dspan);
        let mult = self.parse_type_decl_mult(if opaque { "opaque data" } else { "data" })?;
        let name = self.parse_ctor_name("a data type name")?;
        let params = self.parse_nominal_params()?;
        let kind = if self.at(&Tok::Colon) {
            self.bump();
            let rk = self.parse_type()?;
            if !matches!(
                &rk,
                Type::Con(p, _) if matches!(p.parts().as_slice(), ["Prop"] | ["Type"])
            ) {
                return Err(Error::at(
                    rk.span(),
                    "a `data` declaration result kind must be `Type` or `Prop`",
                ));
            }
            if let Some(m) = &mult {
                if matches!(&rk, Type::Con(p, _) if p.parts().as_slice() == ["Prop"]) && m.text != "%many" {
                    return Err(Error::at(
                        m.span,
                        "a `Prop` data declaration is erased and cannot declare a runtime multiplicity (`%1` or `%aff`)",
                    ));
                }
            }
            Some(rk)
        } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            return Err(self.err(
                "kind signature colon `:` must immediately follow the `data` header without a space",
            ));
        } else {
            None
        };
        let mut deriving = Vec::new();
        while self.at_deriving_clause() {
            deriving.extend(self.parse_deriving_clause()?);
        }
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` on `data` declarations; use `| Ctor ...` branches or `= { ... }`",
            ));
        }
        let body = if self.at(&Tok::Equals) {
            self.bump();
            let ctor = if matches!(self.peek_tok(), Tok::ConId(_)) {
                Some(self.parse_ctor_name("a record constructor name")?)
            } else {
                None
            };
            let fields = self.parse_field_list("the record fields", true)?;
            DataBody::Record { ctor, fields }
        } else if self.at(&Tok::Pipe) {
            let result_head = ConPath { segments: vec![name.clone()] };
            let ctors = self.parse_pipe_ctors(result_head, &params)?;
            DataBody::Ctors(ctors)
        } else {
            DataBody::Ctors(Vec::new())
        };
        self.parse_trailing_deriving(&mut deriving)?;
        Ok(DataDecl { name, mult, opaque, params, kind, body, deriving, span })
    }

    /// `type Alias params [: Kind] = Type`
    #[crate::grows_stack]
    fn parse_type_alias(&mut self) -> Result<TypeAliasDecl> {
        let span = self.expect(&Tok::TypeKw, "`type`")?.span;
        let name = self.parse_ctor_name("a type alias name")?;
        let params = self.parse_nominal_params()?;
        let kind = if self.at(&Tok::Colon) {
            self.bump();
            Some(self.parse_type()?)
        } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            return Err(self.err(
                "kind signature colon `:` must immediately follow the `type` alias header without a space",
            ));
        } else {
            None
        };
        self.expect(&Tok::Equals, "`=` in `type` alias declaration")?;
        let rhs = self.parse_type()?;
        Ok(TypeAliasDecl { name, params, kind, rhs, span })
    }

    /// `open data Con [(scope = package | world)] params [: Kind] [deriving ...] [| ctors ...]`
    #[crate::grows_stack]
    fn parse_open_data(&mut self) -> Result<OpenDataDecl> {
        let span = self.bump().span; // contextual `open`
        self.expect(&Tok::Data, "`data` after `open`")?;
        let name = self.parse_ctor_name("an open data type name")?;
        let mut scope = None;
        if self.at(&Tok::LParen)
            && matches!(self.peek_tok_at(1), Some(Tok::VarId(s)) if s == "scope")
        {
            self.bump();
            self.bump();
            self.expect(&Tok::Equals, "`=` in `(scope = ...)`")?;
            scope = match self.peek_tok().clone() {
                Tok::VarId(s) if s == "local" => {
                    self.bump();
                    Some(OpenScope::Local)
                }
                Tok::VarId(s) if s == "package" => {
                    self.bump();
                    Some(OpenScope::Package)
                }
                Tok::VarId(s) if s == "world" => {
                    self.bump();
                    Some(OpenScope::World)
                }
                t => {
                    return Err(self.err(format!(
                        "expected `local`, `package`, or `world` for `open data` scope, found {}",
                        describe(&t)
                    )))
                }
            };
            self.expect(&Tok::RParen, "`)` closing `(scope = ...)`")?;
        }
        let params = self.parse_params()?;
        let kind = if self.at(&Tok::Colon) {
            self.bump();
            Some(self.parse_type()?)
        } else if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            return Err(self.err(
                "kind signature colon `:` must immediately follow the `open data` header without a space",
            ));
        } else {
            None
        };
        let mut deriving = Vec::new();
        while self.at_deriving_clause() {
            deriving.extend(self.parse_deriving_clause()?);
        }
        let ctors = if self.at(&Tok::Pipe) {
            let result_head = ConPath { segments: vec![name.clone()] };
            self.parse_pipe_ctors(result_head, &params)?
        } else {
            Vec::new()
        };
        self.parse_trailing_deriving(&mut deriving)?;
        Ok(OpenDataDecl { name, scope, params, kind, ctors, deriving, span })
    }

    /// `extend Target | ctors ...`
    #[crate::grows_stack]
    fn parse_extend(&mut self) -> Result<ExtendDecl> {
        let span = self.bump().span; // contextual `extend`
        let target = self.parse_con_path()?;
        if !self.at(&Tok::Pipe) {
            return Err(self.err("expected `|` constructor branch after `extend` target"));
        }
        let ctors = self.parse_pipe_ctors(target.clone(), &[])?;
        Ok(ExtendDecl { target, ctors, span })
    }

    /// `codata C params = { obs: T, ... } [deriving ...]`
    #[crate::grows_stack]
    fn parse_codata(&mut self) -> Result<CodataDecl> {
        let span = self.expect(&Tok::Codata, "`codata`")?.span;
        let name = self.parse_ctor_name("a codata type name")?;
        let params = self.parse_params()?;
        if self.at(&Tok::Colon) || matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            return Err(self.err(
                "kind signatures on `codata` declarations are not supported in the bootstrap slice",
            ));
        }
        let mut deriving = Vec::new();
        while self.at_deriving_clause() {
            deriving.extend(self.parse_deriving_clause()?);
        }
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` on `codata` declarations; use `= { obs: T, ... }`",
            ));
        }
        self.expect(&Tok::Equals, "`=` in `codata` declaration")?;
        let fields = self.parse_field_list("the observation block", false)?;
        self.parse_trailing_deriving(&mut deriving)?;
        Ok(CodataDecl { name, params, fields, deriving, span })
    }

    #[crate::grows_stack]
    fn parse_table_ref(&mut self) -> Result<TableRef> {
        let span = self.peek().span;
        let scope = if matches!(self.peek_tok_at(1), Some(Tok::QualSlash)) {
            match self.peek_tok() {
                Tok::VarId(s) if s == "local" => {
                    self.bump();
                    self.bump();
                    Some(TableScope::Local)
                }
                Tok::VarId(s) if s == "package" => {
                    self.bump();
                    self.bump();
                    Some(TableScope::Package)
                }
                Tok::VarId(s) if s == "world" => {
                    self.bump();
                    self.bump();
                    Some(TableScope::World)
                }
                _ => None,
            }
        } else {
            None
        };
        let path = self.parse_mod_path("a table or lattice path")?;
        Ok(TableRef {
            scope,
            path: ConPath { segments: path.segments },
            span,
        })
    }

    #[crate::grows_stack]
    fn parse_record_field_inits(&mut self) -> Result<(Option<Term>, Vec<RecordFieldInit>)> {
        self.expect(&Tok::LBrace, "`{` starting record fields")?;
        let mut spread = None;
        if self.at(&Tok::DotDot) {
            self.bump();
            spread = Some(self.parse_term()?);
            if self.at(&Tok::Comma) {
                self.bump();
            } else if !self.at(&Tok::RBrace) {
                return Err(self.err(format!(
                    "expected `,` or `}}` after record spread `..expr`, found {}",
                    describe(self.peek_tok())
                )));
            }
        }
        let mut fields = Vec::new();
        while !self.at(&Tok::RBrace) {
            if self.at_splice_slot("fields") {
                let (sspan, body) = self.parse_splice_slot("fields")?;
                fields.push(RecordFieldInit::Splice(Box::new(body), sspan));
            } else {
                let fspan = self.peek().span;
                let first = if let Some(s) = token_as_field_name(self.peek_tok()) {
                    self.bump();
                    Name::new(s, fspan)
                } else {
                    self.parse_value_name()?
                };
                let mut path = vec![OpticSeg::Field(first)];
                while self.at(&Tok::ProjDot) || self.at(&Tok::Dot) {
                    self.bump();
                    path.push(self.parse_optic_segment()?);
                }
                let value = if self.at(&Tok::Equals) {
                    self.bump();
                    Some(self.parse_term()?)
                } else if path.len() == 1 {
                    None
                } else {
                    return Err(self.err(
                        "nested field update path requires `= value`",
                    ));
                };
                fields.push(RecordFieldInit::Field { path, value, span: fspan });
            }
            if self.at(&Tok::Comma) {
                self.bump();
            } else if !self.at(&Tok::RBrace) {
                return Err(self.err(format!(
                    "expected `,` or `}}` after record field, found {}",
                    describe(self.peek_tok())
                )));
            }
        }
        self.expect(&Tok::RBrace, "`}` closing record fields")?;
        Ok((spread, fields))
    }

    #[crate::grows_stack]
    fn parse_meta_param_list(&mut self) -> Result<Vec<TypeBinder>> {
        self.expect(&Tok::LParen, "`(` starting parameter list")?;
        let mut params = Vec::new();
        while !self.at(&Tok::RParen) {
            let pspan = self.peek().span;
            let name = self.parse_value_name()?;
            self.expect_tight_colon("`:` in parameter list")?;
            let ann = self.parse_type()?;
            params.push(TypeBinder {
                slot: None,
                name,
                ann: Some(ann),
                specificity: Specificity::Specified,
            });
            if self.at(&Tok::Comma) {
                self.bump();
                if self.at(&Tok::RParen) {
                    break;
                }
            } else if !self.at(&Tok::RParen) {
                return Err(Error::at(
                    pspan,
                    "expected `,` or `)` in parameter list",
                ));
            }
        }
        self.expect(&Tok::RParen, "`)` closing parameter list")?;
        Ok(params)
    }

    #[crate::grows_stack]
    fn parse_meta_decl(&mut self, scoped: bool) -> Result<MetaDecl> {
        let saved = std::mem::replace(&mut self.in_meta, true);
        let result = self.parse_meta_body(scoped);
        self.in_meta = saved;
        result
    }

    #[crate::grows_stack]
    fn parse_meta_body(&mut self, scoped: bool) -> Result<MetaDecl> {
        let span = self.expect(&Tok::Meta, "`meta`")?.span;
        if matches!(self.peek_tok(), Tok::Colon) {
            return Err(self.err(
                "`meta` starts a compile-time declaration; a declaration named `meta` is written `(meta)`",
            ));
        }
        match self.peek_tok().clone() {
            Tok::VarId(s) if s == "table" => {
                if scoped {
                    return Err(self.err("`scoped` only applies to `meta rule`, `meta lint`, and `fact`"));
                }
                self.bump();
                let name = self.parse_ctor_name("a `meta table` name")?;
                self.expect(&Tok::Equals, "`=` in `meta table`")?;
                let fields = self.parse_field_list("`meta table` columns", false)?;
                Ok(MetaDecl::Table { name, fields, span })
            }
            Tok::VarId(s) if s == "lattice" => {
                if scoped {
                    return Err(self.err("`scoped` only applies to `meta rule`, `meta lint`, and `fact`"));
                }
                self.bump();
                let name = self.parse_ctor_name("a `meta lattice` name")?;
                let params = self.parse_meta_param_list()?;
                self.expect_tight_colon("`:` before `meta lattice` value type")?;
                let ty = self.parse_type()?;
                Ok(MetaDecl::Lattice { name, params, ty, span })
            }
            Tok::VarId(s) if s == "attr" => {
                if scoped {
                    return Err(self.err("`scoped` only applies to `meta rule`, `meta lint`, and `fact`"));
                }
                self.bump();
                let name = self.parse_value_name()?;
                let (params, payload) = if self.at(&Tok::LParen) {
                    (self.parse_meta_param_list()?, None)
                } else if self.at(&Tok::Colon) {
                    self.bump();
                    let prev_on = self.stop_at_on;
                    self.stop_at_on = true;
                    let ty_res = self.parse_type();
                    self.stop_at_on = prev_on;
                    (Vec::new(), Some(ty_res?))
                } else if matches!(self.peek_tok(), Tok::Op(op) if op == ":") {
                    return Err(self.err(
                        "attribute payload colon `:` must immediately follow the attribute name without a space",
                    ));
                } else {
                    (Vec::new(), None)
                };
                let mut targets = Vec::new();
                if matches!(self.peek_tok(), Tok::VarId(w) if w == "on") {
                    self.bump();
                    loop {
                        let tspan = self.peek().span;
                        let target = match self.peek_tok().clone() {
                            Tok::ConId(t) | Tok::VarId(t) if t != "_" => {
                                self.bump();
                                Name::new(t, tspan)
                            }
                            other => {
                                return Err(self.err(format!(
                                    "expected attribute target after `on`, found {}",
                                    describe(&other)
                                )))
                            }
                        };
                        targets.push(target);
                        if self.at(&Tok::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                }
                Ok(MetaDecl::Attr { name, params, payload, targets, span })
            }
            Tok::VarId(s) if s == "rule" => {
                self.bump();
                let name = self.parse_value_name()?;
                let ty = if self.at(&Tok::Colon) {
                    self.bump();
                    Some(self.parse_type()?)
                } else if matches!(self.peek_tok(), Tok::Op(op) if op == ":") {
                    return Err(self.err(
                        "type signature colon `:` must immediately follow the rule name without a space",
                    ));
                } else {
                    None
                };
                self.expect(&Tok::Equals, "`=` in `meta rule`")?;
                let body = self.parse_term()?;
                Ok(MetaDecl::Rule { scoped, name, ty, body, span })
            }
            Tok::VarId(s) if s == "lint" => {
                self.bump();
                let name = self.parse_value_name()?;
                self.expect(&Tok::Equals, "`=` in `meta lint`")?;
                let body = self.parse_term()?;
                Ok(MetaDecl::Lint { scoped, name, body, span })
            }
            Tok::VarId(s) if s == "test" => {
                if scoped {
                    return Err(self.err("`scoped` only applies to `meta rule`, `meta lint`, and `fact`"));
                }
                self.bump();
                let test_name = match self.peek_tok().clone() {
                    Tok::StrLit(lit) => {
                        self.bump();
                        lit
                    }
                    other => {
                        return Err(self.err(format!(
                            "expected a string literal test name after `meta test`, found {}",
                            describe(&other)
                        )))
                    }
                };
                self.expect(&Tok::Equals, "`=` in `meta test`")?;
                let body = self.parse_term()?;
                Ok(MetaDecl::Test { name: test_name, body, span })
            }
            Tok::VarId(s) if s == "insert" => {
                if scoped {
                    return Err(self.err("`scoped` only applies to `meta rule`, `meta lint`, and `fact`"));
                }
                self.bump();
                let table = self.parse_atom()?;
                if self.at(&Tok::Dollar) {
                    self.bump();
                }
                let rows = self.parse_term()?;
                Ok(MetaDecl::Insert { table, rows, span })
            }
            _ => {
                if scoped {
                    return Err(self.err("`scoped` only applies to `meta rule`, `meta lint`, and `fact`"));
                }
                let name = self.parse_value_name()?;
                if self.at(&Tok::Colon) {
                    self.bump();
                    let ty = self.parse_type()?;
                    Ok(MetaDecl::FnSig { name, ty, span })
                } else if matches!(self.peek_tok(), Tok::Op(op) if op == ":") {
                    Err(self.err(
                        "type signature colon `:` must immediately follow the `meta` function name without a space",
                    ))
                } else {
                    let eq = self.parse_equation_rest(name, true)?;
                    Ok(MetaDecl::FnEq { eq: std::sync::Arc::new(eq) })
                }
            }
        }
    }

    #[crate::grows_stack]
    fn parse_fact_decl(&mut self, scoped: bool) -> Result<MetaDecl> {
        let span = self.expect(&Tok::Fact, "`fact`")?.span;
        let table = self.parse_table_ref()?;
        if self.at(&Tok::LBrace) {
            let (spread, fields) = self.parse_record_field_inits()?;
            if spread.is_some() {
                return Err(self.err("`fact` row literal cannot use `..` spread"));
            }
            if fields.iter().any(|f| matches!(f, RecordFieldInit::Splice(..))) {
                return Err(self.err("`$(#fields ...)` splice is not allowed in `fact` row literals"));
            }
            Ok(MetaDecl::Fact {
                scoped,
                table,
                payload: FactPayload::Row(fields),
                span,
            })
        } else {
            let mut keys = Vec::new();
            while !self.at(&Tok::Equals)
                && !self.at(&Tok::Semicolon)
                && !self.at(&Tok::RBrace)
                && !self.at(&Tok::Eof)
            {
                keys.push(self.parse_atom()?);
            }
            if keys.is_empty() {
                return Err(self.err(
                    "expected `{ fields }` or lattice key(s) before `=` in `fact`",
                ));
            }
            self.expect(&Tok::Equals, "`=` in `fact` lattice cell")?;
            let value = self.parse_term()?;
            Ok(MetaDecl::Fact {
                scoped,
                table,
                payload: FactPayload::LatticeCell { keys, value },
                span,
            })
        }
    }

    #[crate::grows_stack]
    fn parse_use_meta_decl(&mut self) -> Result<MetaDecl> {
        let span = self.bump().span; // contextual `use`
        self.expect(&Tok::Meta, "`meta` after `use`")?;
        let path = self.parse_mod_path("a meta module path after `use meta`")?;
        let mut args = Vec::new();
        if self.at(&Tok::LParen) {
            self.bump();
            if !self.at(&Tok::RParen) {
                loop {
                    args.push(self.parse_term()?);
                    if self.at(&Tok::Comma) {
                        self.bump();
                        if self.at(&Tok::RParen) {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            self.expect(&Tok::RParen, "`)` closing `use meta` arguments")?;
        }
        let alias = if self.at(&Tok::As) {
            self.bump();
            let aspan = self.peek().span;
            match self.peek_tok().clone() {
                Tok::VarId(s) | Tok::ConId(s) if s != "_" => {
                    self.bump();
                    Some(Name::new(s, aspan))
                }
                t => {
                    return Err(self.err(format!(
                        "expected alias name after `as`, found {}",
                        describe(&t)
                    )))
                }
            }
        } else {
            None
        };
        Ok(MetaDecl::UseMeta { path, args, alias, span })
    }

    #[crate::grows_stack]
    fn parse_snapshot_decl(&mut self) -> Result<MetaDecl> {
        let span = self.bump().span; // contextual `snapshot`
        let (name, is_string_source) = match self.peek_tok().clone() {
            Tok::StrLit(s) => {
                let sp = self.bump().span;
                (Name::new(s, sp), true)
            }
            _ => (self.parse_value_name()?, false),
        };
        let mut options = Vec::new();
        if self.at(&Tok::LParen) {
            self.bump();
            if !self.at(&Tok::RParen) {
                loop {
                    let key = self.parse_value_name()?;
                    self.expect(&Tok::Equals, "`=` in `snapshot` option")?;
                    let val = self.parse_term()?;
                    options.push((key, val));
                    if self.at(&Tok::Comma) {
                        self.bump();
                        if self.at(&Tok::RParen) {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            self.expect(&Tok::RParen, "`)` closing `snapshot` options")?;
        }
        let table = if self.at_kw("into") {
            self.bump();
            Some(self.parse_con_path()?)
        } else if self.at(&Tok::Colon) {
            self.bump();
            Some(self.parse_con_path()?)
        } else if matches!(self.peek_tok(), Tok::Op(op) if op == ":") {
            return Err(self.err(
                "snapshot table colon `:` must immediately follow the snapshot name without a space",
            ));
        } else {
            None
        };
        let source = if self.at(&Tok::Equals) {
            self.bump();
            Some(self.parse_term()?)
        } else {
            None
        };
        if is_string_source && table.is_none() && source.is_none() {
            return Err(self.err("expected `into <Table>` after `snapshot` name and options"));
        }
        Ok(MetaDecl::Snapshot { name, options, table, source, span })
    }

    #[crate::grows_stack]
    fn parse_foreign(&mut self) -> Result<ForeignDecl> {
        let span = self.expect(&Tok::Foreign, "`foreign`")?.span;
        let is_import = match self.peek_tok() {
            Tok::Import => {
                self.bump();
                true
            }
            Tok::Export => {
                self.bump();
                false
            }
            t => {
                return Err(self.err(format!(
                    "expected `import` or `export` after `foreign`, found {}",
                    describe(t)
                )))
            }
        };
        let abi = match self.peek_tok() {
            Tok::Ccall => {
                self.bump();
                "ccall".to_string()
            }
            Tok::Component => {
                self.bump();
                "component".to_string()
            }
            t => {
                return Err(self.err(format!(
                    "expected `ccall` or `component`, found {}",
                    describe(t)
                )))
            }
        };
        let symbol = match self.peek_tok().clone() {
            Tok::StrLit(s) => {
                self.bump();
                s
            }
            t => {
                return Err(self.err(format!(
                    "expected the foreign symbol string, found {}",
                    describe(&t)
                )))
            }
        };
        let name = self.parse_value_name()?;
        self.expect_tight_colon("`:`")?;
        let ty = self.parse_type()?;
        Ok(ForeignDecl { is_import, abi, symbol, name, ty, span })
    }

    #[crate::grows_stack]
    fn parse_fixity(&mut self) -> Result<FixityDecl> {
        let span = self.peek().span;
        let assoc = match self.bump().tok {
            Tok::Infix => Assoc::None,
            Tok::Infixl => Assoc::Left,
            _ => Assoc::Right,
        };
        let prec = match self.peek_tok().clone() {
            Tok::Int(v) => {
                self.bump();
                match v.parse::<u8>() {
                    Ok(d) if d <= 9 => d,
                    _ => {
                        return Err(self.err(format!(
                            "fixity precedence {v} is out of range; precedences run from 0 to 9"
                        )))
                    }
                }
            }
            t => {
                return Err(self.err(format!(
                    "expected a fixity precedence between 0 and 9, found {}",
                    describe(&t)
                )))
            }
        };
        let mut ops = Vec::new();
        loop {
            let op_span = self.peek().span;
            match self.peek_tok().clone() {
                Tok::Op(s) => {
                    self.bump();
                    ops.push(Name::new(s, op_span));
                }
                Tok::Pipe => {
                    self.bump();
                    ops.push(Name::new("|", op_span));
                }
                Tok::Dollar => {
                    self.bump();
                    ops.push(Name::new("$", op_span));
                }
                t => {
                    return Err(self.err(format!(
                        "expected an operator in the fixity declaration, found {}",
                        describe(&t)
                    )))
                }
            }
            if self.at(&Tok::Comma) {
                self.bump();
            } else {
                break;
            }
        }
        for op in &ops {
            self.own_fixities
                .insert(&op.text, assoc, prec)
                .map_err(|e| Error::at(op.span, e.message))?;
        }
        Ok(FixityDecl { assoc, prec, ops, span })
    }

    /// Distinguish `{x [: T]}` implicit header parameter binders from an
    /// explicit SPJ `{ item ; ... }` block body.
    #[crate::grows_stack]
    fn looks_like_implicit_param_brace(&self, before_block: bool) -> bool {
        if !self.at(&Tok::LBrace) || self.peek().virtual_ {
            return false;
        }
        let mut depth = 0usize;
        let mut close_k = None;
        let mut has_stmt_punct = false;
        let mut k = 0usize;
        while let Some(tok) = self.peek_tok_at(k) {
            match tok {
                Tok::LBrace => depth += 1,
                Tok::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        close_k = Some(k);
                        break;
                    }
                }
                Tok::Semicolon | Tok::Equals | Tok::Pipe if depth == 1 => {
                    has_stmt_punct = true;
                }
                Tok::Eof => return false,
                _ => {}
            }
            k += 1;
        }
        let Some(close_k) = close_k else {
            return false;
        };
        if has_stmt_punct {
            return false;
        }
        let starts_like_binder = match self.peek_tok_at(1) {
            Some(Tok::Erased | Tok::Own) => true,
            Some(Tok::VarId(s)) if s != "_" => {
                matches!(self.peek_tok_at(2), Some(Tok::RBrace | Tok::Colon))
            }
            _ => false,
        };
        if !starts_like_binder {
            return false;
        }
        if before_block {
            // A declaration that requires a body block (e.g. `signature`)
            // cannot end immediately after an implicit binder; if `;`, `}`,
            // `where`, or `EOF` follows `}`, `{ ... }` is the body block itself.
            if matches!(
                self.peek_tok_at(close_k + 1),
                None | Some(Tok::Eof | Tok::Semicolon | Tok::RBrace | Tok::Where)
            ) {
                return false;
            }
        }
        true
    }

    /// Only data types and transparent aliases opt in to named parameters.
    #[crate::grows_stack]
    fn parse_nominal_params(&mut self) -> Result<Vec<TypeBinder>> {
        if !self.at(&Tok::At) { return self.parse_params(); }
        self.bump();
        self.expect(&Tok::LBrace, "named type parameter block")?;
        let mut params: Vec<TypeBinder> = Vec::new();
        loop {
            let name = self.slot_name()?;
            if params.iter().any(|b| b.name.text == name.text) {
                return Err(Error::at(name.span, format!("duplicate type parameter {}", name.text)));
            }
            let kind = if self.at(&Tok::Colon) {
                self.bump();
                self.parse_type()?
            } else {
                Type::Con(ConPath { segments: vec![Name::new("Type", name.span)] }, name.span)
            };
            let default = if self.at(&Tok::Equals) {
                self.bump();
                Some(self.parse_type()?)
            } else { None };
            params.push(TypeBinder {
                name, ann: Some(kind), specificity: Specificity::Specified,
                slot: Some(Box::new(TypeSlot { default })),
            });
            if !self.at(&Tok::Comma) { break; }
            self.bump();
            if self.at(&Tok::RBrace) { break; }
        }
        self.expect(&Tok::RBrace, "end of named type parameter block")?;
        Ok(params)
    }

    fn slot_name(&mut self) -> Result<Name> {
        match self.peek_tok().clone() {
            Tok::VarId(label) if label != "_" => Ok(Name::new(label, self.bump().span)),
            _ => Err(self.err("expected a type parameter name")),
        }
    }

    #[crate::grows_stack]
    fn parse_named_application(&mut self, head: ConPath, span: Span) -> Result<Type> {
        self.bump();
        let mut fields: Vec<(Name, Type)> = Vec::new();
        let mut rest = None;
        while !self.at(&Tok::RBrace) {
            if self.at(&Tok::DotDot) {
                let site = self.bump().span;
                rest = Some(if matches!(self.peek_tok(), Tok::VarId(_)) {
                    self.slot_name()?
                } else { Name::new("", site) });
                if self.at(&Tok::Comma) { self.bump(); }
                break;
            }
            let name = self.slot_name()?;
            if fields.iter().any(|(label, _)| label.text == name.text) {
                return Err(Error::at(name.span, format!("duplicate type argument {}", name.text)));
            }
            let value = if self.at(&Tok::Equals) {
                self.bump();
                self.parse_type_without_on_stop()?
            } else { Type::Var(name.clone(), name.span) };
            fields.push((name, value));
            if !self.at(&Tok::Comma) { break; }
            self.bump();
        }
        self.expect(&Tok::RBrace, "end of named type arguments (remainder must be last)")?;
        Ok(Type::Named(Box::new(NamedApplication { head, fields, rest }), span))
    }

    #[crate::grows_stack]
    fn parse_params(&mut self) -> Result<Vec<TypeBinder>> {
        self.parse_params_impl(false)
    }

    /// Parameters of declarations that must be followed by a `{ ... }` block.
    #[crate::grows_stack]
    fn parse_params_before_block(&mut self) -> Result<Vec<TypeBinder>> {
        self.parse_params_impl(true)
    }

    #[crate::grows_stack]
    fn parse_params_impl(&mut self, before_block: bool) -> Result<Vec<TypeBinder>> {
        let mut binders = Vec::new();
        loop {
            match self.peek_tok() {
                Tok::VarId(s) if s != "_" && !self.at_deriving_clause() => {
                    let span = self.peek().span;
                    let name = Name::new(s.clone(), span);
                    self.bump();
                    binders.push(TypeBinder {
                        slot: None,
                        name,
                        ann: None,
                        specificity: Specificity::Specified,
                    });
                }
                Tok::ConId(s) => {
                    let span = self.peek().span;
                    let name = Name::new(s.clone(), span);
                    self.bump();
                    binders.push(TypeBinder {
                        slot: None,
                        name,
                        ann: None,
                        specificity: Specificity::Specified,
                    });
                }
                Tok::LParen => {
                    binders.push(self.parse_type_binder()?);
                }
                Tok::LBrace if self.looks_like_implicit_param_brace(before_block) => {
                    binders.push(self.parse_type_binder()?);
                }
                _ => break,
            }
        }
        Ok(binders)
    }

    #[crate::grows_stack]
    fn parse_ctor_name(&mut self, what: &str) -> Result<Name> {
        let span = self.peek().span;
        if self.at_splice() && !matches!(self.peek_tok_at(2), Some(Tok::Op(s)) if s == "#") {
            self.bump(); // Dollar
            self.bump(); // LParen
            let expr = self.parse_term()?;
            self.expect(&Tok::RParen, "`)` closing name splice")?;
            return Ok(Name::with_splice(expr, span));
        }
        match self.peek_tok().clone() {
            Tok::ConId(s) => {
                self.bump();
                Ok(Name::new(s, span))
            }
            t => Err(self.err(format!("expected {what}, found {}", describe(&t)))),
        }
    }

    // ------------------------------------------------------ local blocks

    fn at_query_fn_modifier(&self) -> bool {
        if !matches!(self.peek_tok(), Tok::VarId(s) if s == "query") {
            return false;
        }
        let after_name = match self.peek_tok_at(1) {
            Some(Tok::VarId(n)) if n != "_" => 2usize,
            Some(Tok::LParen)
                if matches!(self.peek_tok_at(2), Some(Tok::Op(_)))
                    && matches!(self.peek_tok_at(3), Some(Tok::RParen)) =>
            {
                4usize
            }
            _ => return false,
        };
        if matches!(self.peek_tok_at(after_name), Some(Tok::Colon)) {
            return true;
        }
        // Check that this enclosing `{ ... }` block has no `query:` value signature
        // (which declares a function literally named `query`), and that the current
        // item contains `=` at delimiter depth 0.
        let mut block_start = 0usize;
        let mut bdepth = 0i32;
        let mut back = self.pos;
        while back > 0 {
            back -= 1;
            match &self.toks[back].tok {
                Tok::RBrace => bdepth += 1,
                Tok::LBrace => {
                    if bdepth == 0 {
                        block_start = back + 1;
                        break;
                    }
                    bdepth -= 1;
                }
                _ => {}
            }
        }
        let mut i = block_start;
        let mut d = 0i32;
        let mut at_item_head = true;
        while i < self.toks.len() {
            match &self.toks[i].tok {
                Tok::LBrace => {
                    d += 1;
                    at_item_head = false;
                }
                Tok::RBrace => {
                    if d == 0 {
                        break;
                    }
                    d -= 1;
                    at_item_head = false;
                }
                Tok::Semicolon if d == 0 => {
                    at_item_head = true;
                }
                Tok::Attr { .. } if d == 0 && at_item_head => {}
                Tok::VarId(w) if d == 0 && at_item_head && w == "query" => {
                    if i + 1 < self.toks.len() && matches!(self.toks[i + 1].tok, Tok::Colon) {
                        return false;
                    }
                    at_item_head = false;
                }
                _ => {
                    if d == 0 {
                        at_item_head = false;
                    }
                }
            }
            i += 1;
        }
        let mut j = self.pos + after_name;
        let mut pdepth = 0i32;
        while j < self.toks.len() {
            match &self.toks[j].tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => pdepth += 1,
                Tok::RParen | Tok::RBracket => pdepth = (pdepth - 1).max(0),
                Tok::RBrace => {
                    if pdepth == 0 {
                        break;
                    }
                    pdepth -= 1;
                }
                Tok::Semicolon if pdepth == 0 => break,
                Tok::Equals if pdepth == 0 => return true,
                _ => {}
            }
            j += 1;
        }
        false
    }

    #[crate::grows_stack]
    fn parse_local_decl(&mut self) -> Result<LocalDecl> {
        if self.parse_modifier()?.is_some() {
            return Err(self.err(
                "modifiers on local declarations are not supported in the bootstrap slice",
            ));
        }
        let is_local_query = self.at_query_fn_modifier();
        let qspan = self.peek().span;
        if is_local_query {
            self.bump();
        }
        let span = self.peek().span;
        let wrap_local_query = |decl: LocalDecl| -> LocalDecl {
            if !is_local_query {
                return decl;
            }
            match decl {
                LocalDecl::Sig { mut name, ty, span } => {
                    name.text = format!("$query${}", name.text);
                    LocalDecl::Sig { name, ty, span }
                }
                LocalDecl::Eq { name, pats, body, span } => LocalDecl::Eq {
                    name,
                    pats,
                    body: Term::App(
                        Box::new(Term::Var(VarPath {
                            quals: Vec::new(),
                            name: Name::new("__cinch_local_query__", qspan),
                        })),
                        vec![body],
                        qspan,
                    ),
                    span,
                },
                other => other,
            }
        };
        match self.peek_tok().clone() {
            Tok::VarId(s) if s != "_" => match self.peek_tok_at(1) {
                Some(Tok::Colon) => {
                    let name = self.parse_value_name()?;
                    self.bump();
                    let ty = self.parse_type()?;
                    Ok(wrap_local_query(LocalDecl::Sig { name, ty, span }))
                }
                Some(Tok::Op(op)) if op == ":" => Err(self.err(
                    "type signature colon `:` must immediately follow the local name without a space",
                )),
                Some(Tok::At) if !is_local_query => {
                    let pat = self.parse_pattern()?;
                    self.expect(&Tok::Equals, "`=`")?;
                    let body = self.parse_term()?;
                    Ok(LocalDecl::Bind { pat, body, span })
                }
                Some(Tok::Equals) => {
                    let name = self.parse_value_name()?;
                    self.parse_equation_rest(name, false).map(|eq| wrap_local_query(LocalDecl::Eq {
                        name: eq.name,
                        pats: eq.pats,
                        body: eq.body,
                        span,
                    }))
                }
                _ => {
                    let name = self.parse_value_name()?;
                    self.parse_equation_rest(name, false).map(|eq| wrap_local_query(LocalDecl::Eq {
                        name: eq.name,
                        pats: eq.pats,
                        body: eq.body,
                        span,
                    }))
                }
            },
            Tok::LParen => {
                if matches!(self.peek_tok_at(1), Some(Tok::Op(_)))
                    && matches!(self.peek_tok_at(2), Some(Tok::RParen))
                {
                    let name = self.parse_value_name()?;
                    if self.at(&Tok::Colon) {
                        self.bump();
                        let ty = self.parse_type()?;
                        Ok(wrap_local_query(LocalDecl::Sig { name, ty, span }))
                    } else if matches!(self.peek_tok(), Tok::Op(op) if op == ":") {
                        Err(self.err(
                            "type signature colon `:` must immediately follow the local name without a space",
                        ))
                    } else {
                        self.parse_equation_rest(name, false).map(|eq| LocalDecl::Eq {
                            name: eq.name,
                            pats: eq.pats,
                            body: eq.body,
                            span,
                        })
                    }
                } else {
                    let pat = self.parse_pattern()?;
                    self.expect(&Tok::Equals, "`=`")?;
                    let body = self.parse_term()?;
                    Ok(LocalDecl::Bind { pat, body, span })
                }
            }
            Tok::VarId(_)
            | Tok::ConId(_)
            | Tok::Int(_)
            | Tok::StrLit(_)
            | Tok::CharLit(_)
            | Tok::SymLit(_)
            | Tok::Underscore => {
                let pat = self.parse_pattern()?;
                self.expect(&Tok::Equals, "`=`")?;
                let body = self.parse_term()?;
                Ok(LocalDecl::Bind { pat, body, span })
            }
            Tok::Tilde => {
                self.bump();
                let name_span = self.peek().span;
                let pat = match self.peek_tok().clone() {
                    Tok::VarId(s) if s != "_" => {
                        self.bump();
                        Pat::Var(Name::new(s, name_span), name_span)
                    }
                    Tok::Underscore => {
                        self.bump();
                        Pat::Wild(name_span)
                    }
                    t => {
                        return Err(self.err(format!(
                            "expected a memo binding name after `~`, found {}",
                            describe(&t)
                        )))
                    }
                };
                self.expect(&Tok::Equals, "`=` after the memo binding")?;
                let body = self.parse_term()?;
                Ok(LocalDecl::Lazy { pat, body, span })
            }
            t => Err(self.err(format!("expected a local declaration, found {}", describe(&t)))),
        }
    }

    // ---------------------------------------------------------- patterns

    #[crate::grows_stack]
    fn starts_atomic_pattern(&self) -> bool {
        self.at_con_splice() || matches!(
            self.peek_tok(),
            Tok::VarId(_) | Tok::ConId(_) | Tok::Int(_) | Tok::StrLit(_) | Tok::CharLit(_)
                | Tok::SymLit(_) | Tok::TypeNameLit(_) | Tok::LParen | Tok::LBracket
                | Tok::Underscore | Tok::Tilde
        ) || matches!(self.peek_tok(), Tok::Op(s) if s == "-")
    }

    #[crate::grows_stack]
    fn parse_pattern(&mut self) -> Result<Pat> {
        let pat = self.parse_pattern_cons()?;
        if self.at(&Tok::Colon) {
            return Err(self.err(
                "pattern type annotations are not supported in the bootstrap slice",
            ));
        }
        Ok(pat)
    }

    #[crate::grows_stack]
    fn parse_pattern_cons(&mut self) -> Result<Pat> {
        let head = self.parse_pattern_app()?;
        if matches!(self.peek_tok(), Tok::Op(s) if s == ":") {
            self.bump();
            let tail = self.parse_pattern_cons()?;
            let span = head.span();
            Ok(Pat::Cons(Box::new(head), Box::new(tail), span))
        } else {
            Ok(head)
        }
    }

    /// `$( e )` where a constructor pattern's name belongs (a quotation's
    /// name splice, D46), not a `$(#slot ...)`.
    fn at_con_splice(&self) -> bool {
        self.at_splice() && !matches!(self.peek_tok_at(2), Some(Tok::Op(s)) if s == "#")
    }

    /// A constructor name spliced into a pattern: `$( e )`.
    fn parse_con_splice(&mut self) -> Result<ConPath> {
        let span = self.peek().span;
        self.bump(); // Dollar
        self.bump(); // LParen
        let expr = self.parse_term()?;
        self.expect(&Tok::RParen, "`)` closing the constructor name splice")?;
        Ok(ConPath { segments: vec![Name::with_splice(expr, span)] })
    }

    /// A constructor pattern's arguments: atomic patterns and
    /// `$(#args ps)` slots.
    #[crate::grows_stack]
    fn parse_pattern_args(&mut self) -> Result<Vec<Pat>> {
        let mut args = Vec::new();
        loop {
            if self.at_splice_slot("args") {
                let (span, body) = self.parse_splice_slot("args")?;
                args.push(Pat::Splice(Box::new(body), span));
            } else if self.starts_atomic_pattern() {
                args.push(self.parse_atomic_pattern()?);
            } else {
                return Ok(args);
            }
        }
    }

    #[crate::grows_stack]
    fn parse_pattern_app(&mut self) -> Result<Pat> {
        if self.at_con_splice() {
            let path = self.parse_con_splice()?;
            let span = path.span();
            let args = self.parse_pattern_args()?;
            return Ok(Pat::Con(path, args, span));
        }
        if self.starts_slash_con_path() || matches!(self.peek_tok(), Tok::ConId(_)) {
            let path = self.parse_con_path()?;
            let span = path.span();
            if self.at(&Tok::LBrace) {
                let (fields, rest) = self.parse_pattern_fields()?;
                return Ok(Pat::Record { con: path, fields, rest, span });
            }
            let args = self.parse_pattern_args()?;
            Ok(Pat::Con(path, args, span))
        } else {
            self.parse_atomic_pattern()
        }
    }

    /// `{ x = p, y, $(#fields fs), .. }` after a constructor path; supports punning, splices, and trailing `..`.
    #[crate::grows_stack]
    fn parse_pattern_fields(&mut self) -> Result<(Vec<PatRecordField>, bool)> {
        self.expect(&Tok::LBrace, "`{`")?;
        let mut fields = Vec::new();
        let mut rest = false;
        while !self.at(&Tok::RBrace) {
            if self.at(&Tok::DotDot) {
                self.bump();
                rest = true;
                if self.at(&Tok::Comma) {
                    self.bump();
                }
                break;
            }
            if self.at_splice_slot("fields") {
                let (sspan, body) = self.parse_splice_slot("fields")?;
                fields.push(PatRecordField::Splice(Box::new(body), sspan));
            } else {
                let n_span = self.peek().span;
                let name = if let Some(s) = token_as_field_name(self.peek_tok()) {
                    self.bump();
                    Name::new(s, n_span)
                } else {
                    let t = self.peek_tok().clone();
                    return Err(self.err(format!(
                        "expected a record field name in the pattern, found {}",
                        describe(&t)
                    )));
                };
                let pat = if self.at(&Tok::Equals) {
                    self.bump();
                    Some(self.parse_pattern()?)
                } else {
                    None
                };
                fields.push(PatRecordField::Field(name, pat));
            }
            if self.at(&Tok::Comma) {
                self.bump();
            } else {
                break;
            }
        }
        self.expect(&Tok::RBrace, "`}` closing the record pattern")?;
        Ok((fields, rest))
    }

    #[crate::grows_stack]
    fn parse_atomic_pattern(&mut self) -> Result<Pat> {
        let span = self.peek().span;
        if self.at_con_splice() {
            let path = self.parse_con_splice()?;
            return Ok(Pat::Con(path, Vec::new(), span));
        }
        if self.starts_slash_con_path() {
            let path = self.parse_con_path()?;
            if self.at(&Tok::LBrace) {
                let (fields, rest) = self.parse_pattern_fields()?;
                return Ok(Pat::Record { con: path, fields, rest, span });
            }
            return Ok(Pat::Con(path, Vec::new(), span));
        }
        match self.peek_tok().clone() {
            Tok::Op(s) if s == "-" => {
                self.bump();
                match self.parse_atomic_pattern()? {
                    Pat::Int(v, _) => Ok(Pat::Int(negate_literal(&v), span)),
                    other => Err(Error::at(
                        other.span(),
                        "only integer literals may be negated in patterns",
                    )),
                }
            }
            Tok::Underscore => {
                self.bump();
                Ok(Pat::Wild(span))
            }
            Tok::VarId(s) if s == "_" => {
                self.bump();
                Ok(Pat::Wild(span))
            }
            Tok::VarId(s) => {
                self.bump();
                if self.at(&Tok::At) {
                    self.bump();
                    let inner = self.parse_atomic_pattern()?;
                    Ok(Pat::As(Name::new(s, span), Box::new(inner), span))
                } else {
                    Ok(Pat::Var(Name::new(s, span), span))
                }
            }
            Tok::Int(v) => {
                self.bump();
                Ok(Pat::Int(v, span))
            }
            Tok::SymLit(s) => {
                self.bump();
                Ok(Pat::Sym(s, span))
            }
            Tok::ConId(_) => {
                let path = self.parse_con_path()?;
                if self.at(&Tok::LBrace) {
                    let (fields, rest) = self.parse_pattern_fields()?;
                    return Ok(Pat::Record { con: path, fields, rest, span });
                }
                Ok(Pat::Con(path, Vec::new(), span))
            }
            Tok::LParen => {
                self.bump();
                if self.at(&Tok::RParen) {
                    self.bump();
                    return Ok(Pat::Unit(span));
                }
                let first = self.parse_pattern()?;
                if self.at(&Tok::Comma) {
                    let mut items = vec![first];
                    while self.at(&Tok::Comma) {
                        self.bump();
                        items.push(self.parse_pattern()?);
                    }
                    self.expect(&Tok::RParen, "`)` closing the tuple pattern")?;
                    return Ok(Pat::Tuple(items, span));
                }
                self.expect(&Tok::RParen, "`)`")?;
                Ok(first)
            }
            Tok::LBracket => {
                self.bump();
                let mut items = Vec::new();
                if !self.at(&Tok::RBracket) {
                    loop {
                        items.push(self.parse_pattern()?);
                        if self.at(&Tok::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(&Tok::RBracket, "`]` closing the list pattern")?;
                Ok(Pat::List(items, span))
            }
            Tok::StrLit(s) => {
                self.bump();
                Ok(Pat::Str(s, span))
            }
            Tok::CharLit(_) | Tok::FloatLit(_) => Err(self.err(
                "character and float literal patterns are not supported in the bootstrap slice",
            )),
            Tok::TypeNameLit(s) => Err(self.err(format!(
                "the type name quote `''{s}` belongs to a staging or macro name position (surface grammar local amendments section 12)"
            ))),
            Tok::Tilde => Err(self.err(
                "irrefutable (`~`) patterns are not supported in the bootstrap slice",
            )),
            t => Err(self.err(format!("expected a pattern, found {}", describe(&t)))),
        }
    }

    // ------------------------------------------------------------ terms

    #[crate::grows_stack]
    fn starts_postfix(&self) -> bool {
        self.at_splice()
            || (self.at(&Tok::LBrace) && !self.peek().virtual_)
            || matches!(
                self.peek_tok(),
                Tok::VarId(_)
                    | Tok::ConId(_)
                    | Tok::Int(_)
                    | Tok::FloatLit(_)
                    | Tok::StrLit(_)
                    | Tok::CharLit(_)
                    | Tok::SymLit(_)
                    | Tok::TypeNameLit(_)
                    | Tok::LParen
                    | Tok::LBracket
                    | Tok::LQuote
                    | Tok::Underscore
                    | Tok::OpticDot
            )
    }

    /// Is the token pair here a splice opener `$(`? The lexer emits
    /// `Dollar` + `LParen` sharing one span for the reserved `$(` token;
    /// a spaced `$ (` is ordinary reserved application (surface grammar).
    #[crate::grows_stack]
    fn at_splice(&self) -> bool {
        matches!(self.peek_tok(), Tok::Dollar)
            && matches!(self.peek_tok_at(1), Some(Tok::LParen))
            && self.toks.get(self.pos).map(|t| t.span) == self.toks.get(self.pos + 1).map(|t| t.span)
    }

    #[crate::grows_stack]
    fn at_splice_slot(&self, slot: &str) -> bool {
        self.at_splice()
            && matches!(self.peek_tok_at(2), Some(Tok::Op(s)) if s == "#")
            && matches!(self.peek_tok_at(3), Some(Tok::VarId(k)) if k == slot)
    }

    #[crate::grows_stack]
    fn parse_splice_slot(&mut self, slot: &str) -> Result<(Span, Term)> {
        let span = self.bump().span; // Dollar
        self.bump(); // LParen
        self.bump(); // Op("#")
        match self.peek_tok() {
            Tok::VarId(k) if k == slot => {
                self.bump();
            }
            _ => {
                return Err(self.err(format!("expected splice slot `#{slot}`")));
            }
        }
        let body = self.parse_term()?;
        self.expect(&Tok::RParen, "`)` closing the splice")?;
        Ok((span, body))
    }

    #[crate::grows_stack]
    fn parse_term(&mut self) -> Result<Term> {
        match self.peek_tok() {
            Tok::Backslash => self.parse_lambda(),
            Tok::Let => self.parse_let(),
            Tok::Letrec => self.parse_letrec(),
            Tok::Tilde => Err(self.err(
                "memo bindings (`~ pattern = term`) are not supported in the bootstrap slice",
            )),
            Tok::If => self.parse_if(),
            Tok::Case | Tok::Do => self.parse_annotation(),
            Tok::VarId(s) if s == "forget" => self.parse_forget(),
            Tok::VarId(s) if s == "narrow" => self.parse_narrow(),
            Tok::VarId(s) if s == "by" && self.starts_by_tactic() => self.parse_by_tactic(),
            Tok::VarId(s) if s == "calc" && self.starts_calc() => {
                self.parse_calc()
            }
            Tok::VarId(s) if s == "assert" && self.starts_assert_by() => self.parse_assert_by(),
            Tok::VarId(s) if s == "have" && self.starts_have_by() => self.parse_have_by(),
            Tok::Handle => self.parse_handle(),
            Tok::With => self.parse_with(),
            Tok::Try => self.parse_try_catch(),
            Tok::Catch => Err(self.err("`catch` must follow a `try` block")),
            Tok::Forall => Err(self.err(
                "forall terms are not supported in the bootstrap slice; write the quantifier in a type",
            )),
            Tok::Sigma => Err(self.err(
                "Sigma terms are not supported in the bootstrap slice; write the pair type in a type",
            )),
            _ => self.parse_annotation(),
        }
    }

    /// `forget p from e` / `forget [p1, p2] from e` (refinement types
    /// design, "partial weakening"): the value at its refinement's
    /// predicate minus the named top-level conjuncts.
    #[crate::grows_stack]
    fn parse_forget(&mut self) -> Result<Term> {
        let span = self.peek().span;
        self.bump();
        let mut atoms: Vec<Type> = Vec::new();
        if self.at(&Tok::LBracket) {
            self.bump();
            loop {
                atoms.push(self.parse_type()?);
                if self.at(&Tok::Comma) {
                    self.bump();
                } else {
                    break;
                }
            }
            self.expect(&Tok::RBracket, "`]` after the forgotten predicates")?;
        } else {
            atoms.push(self.parse_type()?);
        }
        match self.peek_tok() {
            Tok::VarId(s) if s == "from" => {
                self.bump();
            }
            t => {
                return Err(self.err(format!(
                    "expected `from` between the forgotten predicates and the value, found {}",
                    describe(&t)
                )))
            }
        }
        let value = self.parse_term()?;
        Ok(Term::Forget { atoms, value: Box::new(value), span })
    }

    fn starts_assert_by(&self) -> bool {
        // Look ahead past `assert` for `by` before `;` / `}` / EOF (balanced parens).
        let mut i = 1usize;
        let mut depth = 0usize;
        while let Some(tok) = self.peek_tok_at(i) {
            match tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => {
                    if depth == 0 {
                        return false;
                    }
                    depth -= 1;
                }
                Tok::Semicolon | Tok::Eof if depth == 0 => return false,
                Tok::VarId(s) if depth == 0 && s == "by" => return true,
                _ => {}
            }
            i += 1;
            if i > 128 {
                return false;
            }
        }
        false
    }

    fn starts_have_by(&self) -> bool {
        matches!(self.peek_tok_at(1), Some(Tok::VarId(_)))
            && matches!(self.peek_tok_at(2), Some(Tok::Colon))
    }

    /// `assert <Prop> by <tactic> in <rest>` (Verus-style inline erased assertion).
    #[crate::grows_stack]
    fn parse_assert_by(&mut self) -> Result<Term> {
        let span = self.bump().span;
        let prev = self.stop_at_by;
        self.stop_at_by = true;
        let prop = self.parse_type();
        self.stop_at_by = prev;
        let prop = prop?;
        if !matches!(self.peek_tok(), Tok::VarId(s) if s == "by") {
            return Err(self.err("expected `by <tactic>` after `assert <Prop>`"));
        }
        let proof = self.parse_by_tactic()?;
        let after_proof_line = self.toks.get(self.pos.saturating_sub(1)).map(|t| t.span.line()).unwrap_or(span.line());
        if self.at(&Tok::Semicolon) || self.at(&Tok::Then) || self.at(&Tok::In) {
            self.bump();
        } else if self.peek().span.line() > after_proof_line
            && !matches!(self.peek_tok(), Tok::Eof | Tok::RBrace | Tok::RParen | Tok::RBracket)
        {
            // Layout-separated body on the next line (no semicolon required).
        } else {
            return Err(self.err("expected a newline, `;`, `then`, or `in` after `assert <Prop> by <tactic>`"));
        }
        let body = self.parse_term()?;
        let name = Name::new("_assert", span);
        Ok(Term::Let(
            vec![
                LocalDecl::Sig { name: name.clone(), ty: prop, span },
                LocalDecl::Eq { name, pats: Vec::new(), body: proof, span },
            ],
            Box::new(body),
            span,
        ))
    }

    /// `have <name> :: <Prop> by <tactic> in <rest>` (Lean-style local lemma).
    #[crate::grows_stack]
    fn parse_have_by(&mut self) -> Result<Term> {
        let span = self.bump().span;
        let name = match self.peek_tok().clone() {
            Tok::VarId(s) => {
                let sp = self.bump().span;
                Name::new(s, sp)
            }
            t => {
                return Err(self.err(format!(
                    "expected a hypothesis name after `have`, found {}",
                    describe(&t)
                )));
            }
        };
        self.expect_tight_colon("`:` in `have <name>: <Prop>`")?;
        let prev = self.stop_at_by;
        self.stop_at_by = true;
        let prop = self.parse_type();
        self.stop_at_by = prev;
        let prop = prop?;
        if !matches!(self.peek_tok(), Tok::VarId(s) if s == "by") {
            return Err(self.err("expected `by <tactic>` after `have <name>: <Prop>`"));
        }
        let proof = self.parse_by_tactic()?;
        let after_proof_line = self.toks.get(self.pos.saturating_sub(1)).map(|t| t.span.line()).unwrap_or(span.line());
        if self.at(&Tok::Semicolon) || self.at(&Tok::Then) || self.at(&Tok::In) {
            self.bump();
        } else if self.peek().span.line() > after_proof_line
            && !matches!(self.peek_tok(), Tok::Eof | Tok::RBrace | Tok::RParen | Tok::RBracket)
        {
            // Layout-separated body on the next line (no semicolon required).
        } else {
            return Err(self.err("expected a newline, `;`, `then`, or `in` after `have <name> :: <Prop> by <tactic>`"));
        }
        let body = self.parse_term()?;
        Ok(Term::Let(
            vec![
                LocalDecl::Sig { name: name.clone(), ty: prop, span },
                LocalDecl::Eq { name, pats: Vec::new(), body: proof, span },
            ],
            Box::new(body),
            span,
        ))
    }

    #[crate::grows_stack]
    fn starts_calc(&self) -> bool {
        let cur = self.peek();
        let Some(next) = self.toks.get(self.pos + 1) else {
            return false;
        };
        (matches!(next.tok, Tok::LBrace) && !next.virtual_)
            || (!next.virtual_ && next.span.line() > cur.span.line() && !matches!(next.tok, Tok::Eof | Tok::RBrace))
    }

    /// `calc` (braced or indentation-laid-out calculational proof chain, no semicolons required).
    #[crate::grows_stack]
    fn parse_calc(&mut self) -> Result<Term> {
        let span = self.bump().span;
        let in_braces = matches!(self.peek_tok(), Tok::LBrace) && !self.peek().virtual_;
        let layout_col = if in_braces {
            self.bump();
            None
        } else {
            Some(self.peek().span.col())
        };
        let mut decls: Vec<LocalDecl> = Vec::new();
        let mut prev_rhs: Option<Type> = None;
        let mut step_idx = 0usize;
        while !self.at(&Tok::RBrace) && !self.at(&Tok::Eof) {
            if in_braces {
                while self.at(&Tok::Semicolon) {
                    self.bump();
                }
                if self.at(&Tok::RBrace) {
                    break;
                }
            } else if let Some(col) = layout_col {
                if self.peek().virtual_ || self.peek().span.col() != col {
                    break;
                }
            }
            let step_span = self.peek().span;
            // Parse step proposition `<lhs> <rel> <rhs>` up to `by`.
            let lhs = if matches!(self.peek_tok(), Tok::VarId(s) if s == "_") {
                self.bump();
                prev_rhs.clone().ok_or_else(|| {
                    Error::at(step_span, "the first step of `calc` cannot start with `_`")
                })?
            } else {
                self.parse_calc_side()?
            };
            let rel_span = self.peek().span;
            let rel = match self.peek_tok().clone() {
                Tok::Op(op)
                    if matches!(
                        op.as_str(),
                        "==" | "=" | "<=" | "<" | ">=" | ">" | "==>" | "<->"
                    ) =>
                {
                    self.bump();
                    Name::new(op, rel_span)
                }
                t => {
                    return Err(self.err(format!(
                        "expected a relation (`==`, `<=`, `<`, `>=`, `>`, `==>`, `<->`) in `calc`, found {}",
                        describe(&t)
                    )));
                }
            };
            let rhs = self.parse_calc_side()?;
            if !matches!(self.peek_tok(), Tok::VarId(s) if s == "by") {
                return Err(self.err("expected `by <tactic>` at the end of a `calc` step"));
            }
            let proof = self.parse_by_tactic()?;
            let step_prop = Type::Infix(vec![lhs, rhs.clone()], vec![rel], step_span);
            let name = Name::new(format!("_calc_{step_idx}"), step_span);
            decls.push(LocalDecl::Sig { name: name.clone(), ty: step_prop, span: step_span });
            decls.push(LocalDecl::Eq { name, pats: Vec::new(), body: proof, span: step_span });
            prev_rhs = Some(rhs);
            step_idx += 1;
            if in_braces && self.at(&Tok::Semicolon) {
                self.bump();
            }
        }
        if in_braces {
            self.expect(&Tok::RBrace, "`}` closing `calc` block")?;
        }
        if decls.is_empty() {
            return Err(Error::at(span, "`calc` block requires at least one step"));
        }
        let close = Term::App(
            Box::new(Term::Var(VarPath {
                quals: vec![Name::new("Proof", span)],
                name: Name::new("search", span),
            })),
            vec![Term::Str("omega linarith grind simp ring positivity".to_string(), span)],
            span,
        );
        Ok(Term::Let(decls, Box::new(close), span))
    }

    /// Parse one side (LHS or RHS) of a `calc` step: stops before a relation
    /// operator (`==`, `<=`, `<`, `>=`, `>`, `==>`, `<->`) or `by` or `;` / `}`.
    #[crate::grows_stack]
    fn parse_calc_side(&mut self) -> Result<Type> {
        let prev = self.stop_at_by;
        self.stop_at_by = true;
        let res = (|| -> Result<Type> {
            let mut terms = vec![self.parse_type_app()?];
            let mut ops: Vec<Name> = Vec::new();
            loop {
                let span = self.peek().span;
                match self.peek_tok() {
                    Tok::Op(s)
                        if !matches!(
                            s.as_str(),
                            "==" | "=" | "<=" | "<" | ">=" | ">" | "==>" | "<->"
                        ) =>
                    {
                        let s = s.clone();
                        self.bump();
                        ops.push(Name::new(s, span));
                        terms.push(self.parse_type_app()?);
                    }
                    _ => break,
                }
            }
            if ops.is_empty() {
                Ok(terms.pop().expect("one calc side"))
            } else {
                let span = terms[0].span();
                Ok(Type::Infix(terms, ops, span))
            }
        })();
        self.stop_at_by = prev;
        res
    }

    fn starts_by_tactic(&self) -> bool {
        let Some(next) = self.toks.get(self.pos + 1) else {
            return false;
        };
        match &next.tok {
            Tok::VarId(_) | Tok::ConId(_) => true,
            Tok::LBrace if !next.virtual_ => true,
            _ => false,
        }
    }

    fn is_builtin_tactic_name(name: &str) -> bool {
        matches!(
            name,
            "assumption"
                | "linear"
                | "refl"
                | "decide"
                | "omega"
                | "simp"
                | "simplify"
                | "simp_all"
                | "grind"
                | "bv_decide"
                | "split"
                | "ring"
                | "ring_nf"
                | "positivity"
                | "linarith"
                | "nlinarith"
                | "norm_num"
                | "intro"
                | "intros"
                | "constructor"
                | "left"
                | "right"
                | "contradiction"
                | "exfalso"
                | "by_contra"
                | "congr"
        )
    }

    fn is_param_builtin_tactic_name(name: &str) -> bool {
        matches!(
            name,
            "intro" | "intros" | "use" | "witness" | "unfold" | "cases" | "exact" | "apply"
        )
    }

    fn tactic_tokens_to_str(groups: &[Vec<Token>]) -> String {
        let mut parts = Vec::new();
        for g in groups {
            let mut s = String::new();
            for tok in g {
                let piece: String = match &tok.tok {
                    Tok::VarId(v) | Tok::ConId(v) | Tok::Op(v) | Tok::Int(v) => v.clone(),
                    Tok::LParen => "(".to_string(),
                    Tok::RParen => ")".to_string(),
                    Tok::LBracket => "[".to_string(),
                    Tok::RBracket => "]".to_string(),
                    Tok::Comma => ",".to_string(),
                    Tok::Dot => ".".to_string(),
                    Tok::ProjDot => ".".to_string(),
                    Tok::QualSlash => "/".to_string(),
                    Tok::Colon => ":".to_string(),
                    Tok::Arrow => "->".to_string(),
                    Tok::LArrow => "<-".to_string(),
                    Tok::Equals => "=".to_string(),
                    Tok::Pipe => "|".to_string(),
                    _ => continue,
                };
                if !s.is_empty()
                    && !matches!(piece.as_str(), ")" | "]" | "," | ".")
                    && !s.ends_with('(')
                    && !s.ends_with('[')
                    && !s.ends_with('.')
                {
                    s.push(' ');
                }
                s.push_str(&piece);
            }
            if !s.is_empty() {
                parts.push(s);
            }
        }
        parts.join(" ")
    }

    #[crate::grows_stack]
    fn parse_tactic_lemma_list(tokens: &[Token], tactic: &str, span: Span) -> Result<Vec<String>> {
        if tokens.len() < 2
            || !matches!(tokens.first().map(|t| &t.tok), Some(Tok::LBracket))
            || !matches!(tokens.last().map(|t| &t.tok), Some(Tok::RBracket))
        {
            return Err(Error::at(
                span,
                format!("`by {tactic}` expects a bracketed lemma list `[h1, h2, ...]`"),
            ));
        }
        let inner = &tokens[1..tokens.len() - 1];
        let mut items: Vec<String> = Vec::new();
        let mut idx = 0usize;
        while idx < inner.len() {
            let mut rev = false;
            if matches!(inner[idx].tok, Tok::LArrow) {
                rev = true;
                idx += 1;
            }
            if idx >= inner.len() {
                return Err(Error::at(
                    span,
                    format!("expected a lemma or hypothesis name after `<-` in `by {tactic} [...]`"),
                ));
            }
            let mut name_parts: Vec<String> = Vec::new();
            match &inner[idx].tok {
                Tok::VarId(s) | Tok::ConId(s) => {
                    let started_upper = matches!(inner[idx].tok, Tok::ConId(_));
                    name_parts.push(s.clone());
                    idx += 1;
                    while idx + 1 < inner.len() && matches!(inner[idx].tok, Tok::QualSlash) {
                        match &inner[idx + 1].tok {
                            Tok::ConId(seg) | Tok::VarId(seg) => {
                                name_parts.push(seg.clone());
                                idx += 2;
                            }
                            _ => {
                                return Err(Error::at(
                                    inner[idx + 1].span,
                                    format!("expected a qualified lemma name inside `by {tactic} [...]`"),
                                ));
                            }
                        }
                    }
                    if started_upper && name_parts.len() < 2 {
                        return Err(Error::at(
                            inner[idx - 1].span,
                            format!("expected a lemma or hypothesis name inside `by {tactic} [...]`"),
                        ));
                    }
                }
                _ => {
                    return Err(Error::at(
                        inner[idx].span,
                        format!("expected a lemma or hypothesis name (or `<- name`) inside `by {tactic} [...]`"),
                    ));
                }
            }
            let full = name_parts.join("/");
            items.push(if rev { format!("<-{full}") } else { full });
            if idx < inner.len() {
                if matches!(inner[idx].tok, Tok::Comma) {
                    idx += 1;
                    if idx >= inner.len() {
                        return Err(Error::at(
                            inner[idx - 1].span,
                            format!("unexpected trailing comma in `by {tactic} [...]`"),
                        ));
                    }
                } else {
                    return Err(Error::at(
                        inner[idx].span,
                        format!("expected `,` or `]` inside `by {tactic} [...]`"),
                    ));
                }
            }
        }
        if tactic == "rw" && items.is_empty() {
            return Err(Error::at(
                span,
                "`by rw` requires at least one lemma or hypothesis in `[...]`",
            ));
        }
        Ok(items)
    }

    #[crate::grows_stack]
    fn starts_tactic_arg_atom(&self) -> bool {
        match self.peek_tok() {
            Tok::VarId(_)
            | Tok::ConId(_)
            | Tok::Int(_)
            | Tok::FloatLit(_)
            | Tok::StrLit(_)
            | Tok::CharLit(_)
            | Tok::SymLit(_)
            | Tok::LParen
            | Tok::LBracket => true,
            Tok::LBrace if !self.peek().virtual_ => true,
            _ => false,
        }
    }

    #[crate::grows_stack]
    fn parse_tactic_arg_tokens(&mut self) -> Result<Vec<Token>> {
        if matches!(self.peek_tok(), Tok::LParen | Tok::LBracket)
            || (matches!(self.peek_tok(), Tok::LBrace) && !self.peek().virtual_)
        {
            let tree = self.parse_token_tree()?;
            return Ok(tree.tokens);
        }
        let mut out = vec![self.bump().clone()];
        // Keep qualified names like `mod/item` or `Mod/item` in one argument group.
        while matches!(out.last().map(|t| &t.tok), Some(Tok::ConId(_) | Tok::VarId(_)))
            && self.at(&Tok::QualSlash)
            && matches!(self.peek_tok_at(1), Some(Tok::ConId(_) | Tok::VarId(_)))
        {
            out.push(self.bump().clone());
            out.push(self.bump().clone());
        }
        Ok(out)
    }

    /// Parse `[item1, <- item2, ...]` for `by simp [...]` / `by rewrite [...]` / `by rw [...]`.
    #[crate::grows_stack]
    fn parse_by_lemma_list(&mut self) -> Result<Vec<Term>> {
        self.expect(&Tok::LBracket, "`[` starting tactic lemma list")?;
        let mut items = Vec::new();
        if !self.at(&Tok::RBracket) {
            loop {
                let item_span = self.peek().span;
                let rev = if self.at(&Tok::LArrow) {
                    self.bump();
                    true
                } else {
                    false
                };
                let expr = self.parse_term()?;
                if rev {
                    items.push(Term::App(
                        Box::new(Term::Var(VarPath {
                            quals: vec![Name::new("Proof", item_span)],
                            name: Name::new("rev", item_span),
                        })),
                        vec![expr],
                        item_span,
                    ));
                } else {
                    items.push(expr);
                }
                if self.at(&Tok::Comma) {
                    self.bump();
                    if self.at(&Tok::RBracket) {
                        break;
                    }
                } else {
                    break;
                }
            }
        }
        self.expect(&Tok::RBracket, "`]` closing tactic lemma list")?;
        Ok(items)
    }

    /// `by <tactic>` / `by <t1> <|> <t2>` / `by { <t1>; <t2>; ... }` /
    /// `by simp [l1, <- l2]` / `by rewrite [l1, <- l2] in <tactic>`:
    /// First-class identifier-based tactic syntax (no strings). Built-in tactics
    /// (`assumption`, `linear`, `refl`, `decide`, `omega`, `simp`, `grind`,
    /// `bv_decide`) lower directly to `Proof.search`; rewrite/simplification
    /// plans lower to `Proof.simp` / `Proof.rewriteIn`; pluggable user/library
    /// tactics lower to macro calls `t!(args...)` composed via `Proof.orElse`,
    /// with every emitted proof term independently checked by the trusted kernel.
    #[crate::grows_stack]
    fn parse_by_tactic(&mut self) -> Result<Term> {
        let by_span = self.peek().span;
        self.bump(); // consume `by`
        self.parse_by_tactic_body(by_span, true)
    }

    #[crate::grows_stack]
    fn parse_by_tactic_body(&mut self, by_span: Span, allow_alt: bool) -> Result<Term> {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum StepSep {
            None,
            Seq,
            Alt,
        }
        enum TacticStep {
            BuiltIn(String, Span, StepSep),
            Todo(String, Span),
            Term(Term),
            Macro { path: VarPath, arg_groups: Vec<Vec<Token>>, span: Span },
        }

        let in_braces = matches!(self.peek_tok(), Tok::LBrace) && !self.peek().virtual_;
        if in_braces {
            self.bump();
        }
        let layout_col = if !in_braces
            && !self.peek().virtual_
            && self.peek().span.line() > by_span.line()
        {
            Some(self.peek().span.col())
        } else {
            None
        };

        let mut steps: Vec<TacticStep> = Vec::new();
        loop {
            if in_braces && matches!(self.peek_tok(), Tok::RBrace) && !self.peek().virtual_ {
                break;
            }
            let step_span = self.peek().span;
            let path = match self.peek_tok().clone() {
                Tok::VarId(s) if self.at(&Tok::VarId(s.clone())) && matches!(self.peek_tok_at(1), Some(Tok::QualSlash)) => {
                    self.parse_var_path()?
                }
                Tok::VarId(s) => {
                    self.bump();
                    VarPath { quals: Vec::new(), name: Name::new(s, step_span) }
                }
                Tok::ConId(_) => {
                    let cpath = self.parse_con_path()?;
                    if self.at(&Tok::QualSlash) && matches!(self.peek_tok_at(1), Some(Tok::VarId(_))) {
                        self.bump();
                        let v_span = self.peek().span;
                        if let Tok::VarId(v) = self.peek_tok().clone() {
                            self.bump();
                            VarPath { quals: cpath.segments, name: Name::new(v, v_span) }
                        } else {
                            unreachable!()
                        }
                    } else {
                        return Err(Error::at(
                            step_span,
                            "expected a tactic name after `by` (e.g. `by decide`, `by omega`, or `by my-tactic`)",
                        ));
                    }
                }
                t => {
                    return Err(self.err(format!(
                        "expected a tactic name after `by`, found {}",
                        describe(&t)
                    )));
                }
            };

            let args_start = self.pos;
            let mut arg_groups: Vec<Vec<Token>> = Vec::new();
            while self.peek().span.line() == step_span.line() && self.starts_tactic_arg_atom() {
                arg_groups.push(self.parse_tactic_arg_tokens()?);
            }
            let is_rewrite = path.quals.is_empty() && path.name.text == "rewrite";
            let is_simp_name = path.quals.is_empty()
                && matches!(path.name.text.as_str(), "simp" | "simplify");
            let is_simp_or_rw = is_simp_name
                || (path.quals.is_empty() && path.name.text == "rw");
            let named_items = if is_simp_or_rw && arg_groups.len() == 1
                && matches!(arg_groups[0].first().map(|t| &t.tok), Some(Tok::LBracket))
            {
                Some(Self::parse_tactic_lemma_list(&arg_groups[0], &path.name.text, step_span))
            } else {
                None
            };
            let has_pipe = matches!(self.peek_tok(), Tok::Op(op) if op == "|>")
                || self.at(&Tok::Then);
            if is_rewrite || (is_simp_or_rw && (has_pipe || matches!(&named_items, Some(Err(_))))) {
                self.pos = args_start;
                let mode = if is_simp_name { "simp" } else { "rewrite" };
                let lemmas = self.parse_by_lemma_list()?;
                let has_pipe = matches!(self.peek_tok(), Tok::Op(op) if op == "|>") || self.at(&Tok::Then);
                let mut args = Vec::with_capacity(lemmas.len() + if has_pipe { 2 } else { 1 });
                args.push(Term::Str(mode.to_string(), step_span));
                let operation = if has_pipe {
                    self.bump();
                    let cont_span = self.peek().span;
                    args.push(self.parse_by_tactic_body(cont_span, false)?);
                    "rewriteIn"
                } else {
                    "simp"
                };
                args.extend(lemmas);
                steps.push(TacticStep::Term(Term::App(
                    Box::new(Term::Var(VarPath {
                        quals: vec![Name::new("Proof", step_span)],
                        name: Name::new(operation, step_span),
                    })),
                    args,
                    step_span,
                )));
            } else if path.quals.is_empty()
                && matches!(path.name.text.as_str(), "todo" | "fuzz" | "bounded")
            {
                let kind = path.name.text.as_str();
                let prefix = match kind {
                    "fuzz" => "__fuzz__:",
                    "bounded" => "__bounded__:",
                    _ => "",
                };
                if arg_groups.is_empty() {
                    steps.push(TacticStep::Todo(prefix.to_string(), step_span));
                } else if arg_groups.len() == 1
                    && arg_groups[0].len() == 1
                    && matches!(arg_groups[0][0].tok, Tok::StrLit(_))
                {
                    let Tok::StrLit(reason) = arg_groups[0][0].tok.clone() else { unreachable!() };
                    steps.push(TacticStep::Todo(format!("{prefix}{reason}"), step_span));
                } else {
                    return Err(Error::at(
                        step_span,
                        format!("`by {kind}` takes an optional string reason"),
                    ));
                }
            } else if is_simp_or_rw {
                let canonical = if is_simp_name { "simp" } else { "rw" };
                // Support `by simplify only [...]`, `by simplify all`, `by simplify at *`, `by simplify at h`.
                let name = if is_simp_name
                    && arg_groups.len() == 1
                    && arg_groups[0].len() == 1
                    && matches!(&arg_groups[0][0].tok, Tok::VarId(s) if s == "all")
                {
                    "simp_all".to_string()
                } else if is_simp_name
                    && arg_groups.len() == 1
                    && arg_groups[0].len() == 1
                    && matches!(&arg_groups[0][0].tok, Tok::VarId(s) if s == "at")
                    && matches!(self.peek_tok(), Tok::Op(op) if op == "*")
                {
                    self.bump();
                    "simp_all".to_string()
                } else if is_simp_name
                    && arg_groups.len() == 2
                    && arg_groups[0].len() == 1
                    && matches!(&arg_groups[0][0].tok, Tok::VarId(s) if s == "only")
                    && matches!(arg_groups[1].first().map(|t| &t.tok), Some(Tok::LBracket))
                {
                    let items = Self::parse_tactic_lemma_list(&arg_groups[1], "simp", step_span)?;
                    format!("simp_only[{}]", items.join(","))
                } else if is_simp_name
                    && arg_groups.len() == 2
                    && arg_groups[0].len() == 1
                    && matches!(&arg_groups[0][0].tok, Tok::VarId(s) if s == "at")
                    && arg_groups[1].len() == 1
                {
                    match &arg_groups[1][0].tok {
                        Tok::Op(op) if op == "*" => "simp_all".to_string(),
                        Tok::VarId(h) => format!("simp_at({h})"),
                        _ => return Err(Error::at(step_span, "`simplify at` expects a hypothesis name or `*`")),
                    }
                } else if is_simp_name && arg_groups.is_empty() {
                    "simp".to_string()
                } else if let Some(items) = named_items {
                    let items = items?;
                    if is_simp_name && items.is_empty() {
                        "simp".to_string()
                    } else {
                        format!("{canonical}[{}]", items.join(","))
                    }
                } else {
                    return Err(Error::at(step_span, "`simp`/`simplify`/`rw` expects a bracketed lemma list, `only [...]`, `all`, or `at h`/`*`"));
                };
                steps.push(TacticStep::BuiltIn(name, step_span, StepSep::None));
            } else if path.quals.is_empty() && path.name.text == "split" {
                if !arg_groups.is_empty() {
                    return Err(Error::at(step_span, "`by split` takes no arguments"));
                }
                steps.push(TacticStep::BuiltIn("split".to_string(), step_span, StepSep::None));
            } else if path.quals.is_empty()
                && !arg_groups.is_empty()
                && Self::is_param_builtin_tactic_name(&path.name.text)
            {
                let arg_str = Self::tactic_tokens_to_str(&arg_groups);
                steps.push(TacticStep::BuiltIn(
                    format!("{}({})", path.name.text, arg_str),
                    step_span,
                    StepSep::None,
                ));
            } else if path.quals.is_empty() && arg_groups.is_empty()
                && Self::is_builtin_tactic_name(&path.name.text)
            {
                steps.push(TacticStep::BuiltIn(path.name.text, step_span, StepSep::None));
            } else {
                steps.push(TacticStep::Macro { path, arg_groups, span: step_span });
            }

            let is_alt_op = (allow_alt || in_braces) && matches!(self.peek_tok(), Tok::Op(op) if op == "<|>");
            let is_brace_semi = in_braces && matches!(self.peek_tok(), Tok::Semicolon) && !self.peek().virtual_;
            let is_brace_newline = in_braces
                && !is_alt_op
                && !is_brace_semi
                && !matches!(self.peek_tok(), Tok::RBrace | Tok::Eof)
                && self.peek().span.line() > step_span.line();
            let is_layout_next = !in_braces
                && !is_alt_op
                && layout_col.is_some_and(|col| {
                    let next = self.peek();
                    !next.virtual_
                        && next.span.line() > step_span.line()
                        && next.span.col() == col
                        && (matches!(
                            &next.tok,
                            Tok::VarId(s) if !matches!(s.as_str(), "have" | "assert" | "calc" | "by")
                        ) || matches!(&next.tok, Tok::ConId(_)))
                });
            if let Some(TacticStep::BuiltIn(_, _, sep)) = steps.last_mut() {
                *sep = if is_alt_op {
                    StepSep::Alt
                } else if is_brace_semi || is_brace_newline || is_layout_next {
                    StepSep::Seq
                } else {
                    StepSep::None
                };
            }
            if is_alt_op || is_brace_semi {
                self.bump();
                if in_braces && matches!(self.peek_tok(), Tok::RBrace) && !self.peek().virtual_ {
                    break;
                }
            } else if is_brace_newline || is_layout_next {
                continue;
            } else {
                break;
            }
        }

        if in_braces {
            self.expect(&Tok::RBrace, "`}` closing the `by { ... }` tactic block")?;
        }
        if steps.is_empty() {
            return Err(Error::at(by_span, "`by` requires at least one tactic step"));
        }

        let make_search = |names: &[String], sep: &str, sp: Span| -> Term {
            let sep = if names.iter().any(|name| {
                name == "simp"
                    || name.starts_with("simp[")
                    || name.starts_with("rw[")
                    || name == "split"
                    || name == "constructor"
                    || name == "intro"
                    || name == "intros"
                    || name == "left"
                    || name == "right"
                    || name == "exfalso"
                    || name == "by_contra"
                    || name == "congr"
                    || name == "ring_nf"
                    || name.contains('(')
            }) {
                sep
            } else {
                " "
            };
            Term::App(
                Box::new(Term::Var(VarPath {
                    quals: vec![Name::new("Proof", sp)],
                    name: Name::new("search", sp),
                })),
                vec![Term::Str(names.join(sep), sp)],
                sp,
            )
        };
        let make_todo = |reason: String, sp: Span| -> Term {
            Term::App(
                Box::new(Term::Var(VarPath {
                    quals: vec![Name::new("Proof", sp)],
                    name: Name::new("todo", sp),
                })),
                vec![Term::Str(reason, sp)],
                sp,
            )
        };
        let make_or_else = |a: Term, b: Term, sp: Span| -> Term {
            Term::App(
                Box::new(Term::Var(VarPath {
                    quals: vec![Name::new("Proof", sp)],
                    name: Name::new("orElse", sp),
                })),
                vec![a, b],
                sp,
            )
        };

        // Group consecutive `;`-separated built-in tactics into sequential
        // `Proof.search "s1; s2; ..."` plans; `<|>` always composes via
        // `Proof.orElse` (fallback); pluggable macros lower to `path!(args...)`.
        let mut terms: Vec<Term> = Vec::new();
        let mut pending_builtins: Vec<String> = Vec::new();
        let mut pending_span = by_span;
        for step in steps {
            match step {
                TacticStep::BuiltIn(name, sp, sep_after) => {
                    if pending_builtins.is_empty() {
                        pending_span = sp;
                    }
                    pending_builtins.push(name);
                    if sep_after == StepSep::Alt {
                        terms.push(make_search(&pending_builtins, "; ", pending_span));
                        pending_builtins.clear();
                    }
                }
                TacticStep::Todo(reason, sp) => {
                    if !pending_builtins.is_empty() {
                        terms.push(make_search(&pending_builtins, "; ", pending_span));
                        pending_builtins.clear();
                    }
                    terms.push(make_todo(reason, sp));
                }
                TacticStep::Term(t) => {
                    if !pending_builtins.is_empty() {
                        terms.push(make_search(&pending_builtins, "; ", pending_span));
                        pending_builtins.clear();
                    }
                    terms.push(t);
                }
                TacticStep::Macro { path, arg_groups, span } => {
                    if !pending_builtins.is_empty() {
                        terms.push(make_search(&pending_builtins, "; ", pending_span));
                        pending_builtins.clear();
                    }
                    let mut tokens = Vec::new();
                    tokens.push(Token { tok: Tok::LParen, span, virtual_: false });
                    for (idx, group) in arg_groups.into_iter().enumerate() {
                        if idx > 0 {
                            tokens.push(Token { tok: Tok::Comma, span, virtual_: false });
                        }
                        tokens.extend(group);
                    }
                    tokens.push(Token { tok: Tok::RParen, span, virtual_: false });
                    terms.push(Term::MacroCall {
                        path: Box::new(path),
                        args: Box::new(TokenTree {
                            tokens,
                            span,
                            lexical: None,
                            globals: None,
                            declarations: None,
                        }),
                        span,
                    });
                }
            }
        }
        if !pending_builtins.is_empty() {
            terms.push(make_search(&pending_builtins, "; ", pending_span));
        }

        let mut iter = terms.into_iter().rev();
        let mut acc = iter.next().expect("non-empty tactic terms");
        for prev in iter {
            acc = make_or_else(prev, acc, by_span);
        }
        Ok(acc)
    }

    /// `narrow e to T with w` (refinement types design, "narrowings"):
    /// the checked strengthening cast, carrying its `Dec` (a missing
    /// `with w` is refused by the checker naming the evidence it needs).
    #[crate::grows_stack]
    fn parse_narrow(&mut self) -> Result<Term> {
        let span = self.peek().span;
        self.bump();
        let value = self.parse_term()?;
        if matches!(self.peek_tok(), Tok::VarId(s) if s == "to") {
            self.bump();
        } else {
            return Err(self.err(format!(
                "expected `to` between the value and the stronger refinement, found {}",
                describe(self.peek_tok())
            )));
        }
        let target = self.parse_type()?;
        let witness = if self.at(&Tok::With) {
            self.bump();
            self.parse_term()?
        } else {
            Term::Hole(span)
        };
        Ok(Term::Narrow {
            value: Box::new(value),
            target: Box::new(target),
            witness: Box::new(witness),
            span,
        })
    }

    /// `infix_expr [ ":" type ]` (tight colon).
    #[crate::grows_stack]
    fn parse_annotation(&mut self) -> Result<Term> {
        let t = section(self.parse_infix_chain()?);
        if self.at(&Tok::Colon) {
            self.bump();
            let ty = self.parse_type()?;
            let span = t.span();
            return Ok(Term::Ann(Box::new(t), Box::new(ty), span));
        }
        Ok(t)
    }

    /// `operand { operator, operand }`, with `$` taking a full term
    /// on its right and ending the chain. Layout-delimited `case` and `do`
    /// blocks act as operands directly, and other term-starting forms
    /// (`\`, `let`, `letrec`, `if`, `handle`, `with`) are accepted as the
    /// final right operand of any infix operator without extra parentheses.
    #[crate::grows_stack]
    fn parse_infix_chain(&mut self) -> Result<Term> {
        let first = match self.peek_tok() {
            Tok::Case => self.parse_case()?,
            Tok::Do => self.parse_do()?,
            Tok::Try => self.parse_try_catch()?,
            _ => self.parse_application()?,
        };
        let mut terms = vec![first];
        let mut ops: Vec<Name> = Vec::new();
        loop {
            let span = self.peek().span;
            let is_dollar = match self.peek_tok() {
                Tok::Op(_) => false,
                Tok::Pipe => false,
                Tok::Dollar if !self.at_splice() => true,
                _ => break,
            };
            let name = if is_dollar {
                self.bump();
                Name::new("$", span)
            } else {
                match self.bump().tok {
                    Tok::Op(s) => Name::new(s, span),
                    Tok::Pipe => Name::new("|", span),
                    _ => unreachable!(),
                }
            };
            if is_dollar {
                let rhs = self.parse_term()?;
                let chain_span = terms[0].span();
                let lhs = if ops.is_empty() {
                    terms.pop().expect("one term")
                } else {
                    Term::Infix(std::mem::take(&mut terms), std::mem::take(&mut ops), chain_span)
                };
                return Ok(Term::Infix(vec![lhs, rhs], vec![name], chain_span));
            }
            ops.push(name);
            match self.peek_tok() {
                Tok::Case => terms.push(self.parse_case()?),
                Tok::Do => terms.push(self.parse_do()?),
                Tok::Try => terms.push(self.parse_try_catch()?),
                Tok::Backslash
                | Tok::Let
                | Tok::Letrec
                | Tok::If
                | Tok::Handle
                | Tok::With => {
                    terms.push(self.parse_term()?);
                    break;
                }
                _ => terms.push(self.parse_application()?),
            }
        }
        let span = terms[0].span();
        if ops.is_empty() {
            Ok(terms.pop().expect("one term"))
        } else {
            Ok(Term::Infix(terms, ops, span))
        }
    }

    #[crate::grows_stack]
    fn parse_type_arg(&mut self) -> Result<TypeArg> {
        let span = self.peek().span;
        if matches!(self.peek_tok(), Tok::Underscore)
            || matches!(self.peek_tok(), Tok::VarId(s) if s == "_")
        {
            self.bump();
            return Ok(TypeArg::Wild(span));
        }
        if self.at(&Tok::LBracket) {
            let save = self.pos;
            if let Ok(row) = self.parse_effect_row() {
                return Ok(TypeArg::Ty(Type::Comp(
                    row,
                    Box::new(Type::Unit(span)),
                    span,
                )));
            }
            self.pos = save;
            if let Ok(ty) = self.parse_type_atom() {
                return Ok(TypeArg::Ty(ty));
            }
            self.pos = save;
        }
        Ok(TypeArg::Ty(self.parse_type_atom()?))
    }

    /// `prefix { type_arg | named_supply | postfix }`, left-associative.
    #[crate::grows_stack]
    fn parse_application(&mut self) -> Result<Term> {
        let mut cur = self.parse_prefix()?;
        let mut args = Vec::new();
        loop {
            if self.at(&Tok::At) {
                if !args.is_empty() {
                    let span = cur.span();
                    cur = Term::App(Box::new(cur), std::mem::take(&mut args), span);
                }
                self.bump(); // `@`
                if matches!(&cur, Term::Var(v) if v.name.text == "throw")
                    && self.at(&Tok::LBrace) && self.starts_slash_con_path_at(1)
                {
                    let span = cur.span();
                    cur = self.witnessed_throw(cur, span)?;
                } else if matches!(&cur, Term::Var(v) if v.name.text == "with-witness"
                    && v.quals.last().is_some_and(|q| q.text == "trace"))
                {
                    cur = self.witness_query(cur.span())?;
                } else if self.at(&Tok::LBrace) {
                    self.bump();
                    let mut supplies = Vec::new();
                    if !self.at(&Tok::RBrace) {
                        loop {
                            let name = self.parse_value_name()?;
                            self.expect(&Tok::Equals, "`=` in named supply")?;
                            let rhs_span = self.peek().span;
                            let save = self.pos;
                            let row_opt = if self.at(&Tok::LBracket) {
                                let r = self.parse_effect_row().ok().filter(|_| self.at(&Tok::Comma) || self.at(&Tok::RBrace));
                                let row_end = self.pos;
                                self.pos = save;
                                r.map(|row| (Type::Comp(row, Box::new(Type::Unit(rhs_span)), rhs_span), row_end))
                            } else {
                                None
                            };
                            let term_res = self.parse_term();
                            let term_end = self.pos;
                            let term_ok = term_res
                                .as_ref()
                                .ok()
                                .filter(|_| self.at(&Tok::Comma) || self.at(&Tok::RBrace))
                                .map(|t| (t.clone(), term_end));
                            self.pos = save;
                            let type_res = self.parse_type();
                            let type_end = self.pos;
                            let type_ok = type_res
                                .as_ref()
                                .ok()
                                .filter(|_| self.at(&Tok::Comma) || self.at(&Tok::RBrace))
                                .map(|ty| (ty.clone(), type_end));
                            let value = if let Some((row_ty, row_end)) = row_opt {
                                self.pos = row_end;
                                if let Some((tm, _)) = term_ok {
                                    CapSupplyVal::Both(tm, row_ty)
                                } else {
                                    CapSupplyVal::Type(row_ty)
                                }
                            } else {
                                match (term_ok, type_ok) {
                                    (Some((tm, end)), Some((ty, _))) => {
                                        self.pos = end;
                                        CapSupplyVal::Both(tm, ty)
                                    }
                                    (Some((tm, end)), None) => {
                                        self.pos = end;
                                        CapSupplyVal::Term(tm)
                                    }
                                    (None, Some((ty, end))) => {
                                        self.pos = end;
                                        CapSupplyVal::Type(ty)
                                    }
                                    (None, None) => {
                                        match (term_res, type_res) {
                                            (Err(e), Err(_)) => return Err(e),
                                            (Ok(tm), _) => {
                                                self.pos = term_end;
                                                CapSupplyVal::Term(tm)
                                            }
                                            (Err(_), Ok(ty)) => {
                                                self.pos = type_end;
                                                CapSupplyVal::Type(ty)
                                            }
                                        }
                                    }
                                }
                            };
                            supplies.push((name, value));
                            if self.at(&Tok::Comma) {
                                self.bump();
                                if self.at(&Tok::RBrace) {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(&Tok::RBrace, "`}` closing `@{ ... }` supply")?;
                    let span = cur.span();
                    cur = Term::CapApply { head: Box::new(cur), supplies, span };
                } else {
                    let arg = self.parse_type_arg()?;
                    let span = cur.span();
                    cur = Term::TypeApp(Box::new(cur), arg, span);
                }
            } else if self.at_splice_slot("args") {
                let (span, body) = self.parse_splice_slot("args")?;
                args.push(Term::Splice { kind: SpliceKind::Args, body: Box::new(body), span });
            } else if self.starts_postfix() {
                args.push(self.parse_postfix()?);
            } else {
                break;
            }
        }
        if args.is_empty() {
            Ok(cur)
        } else {
            let span = cur.span();
            Ok(Term::App(Box::new(cur), args, span))
        }
    }

    /// `{ "-" }, postfix`; `- f x` is `App(Neg(f), [x])`.
    #[crate::grows_stack]
    fn parse_prefix(&mut self) -> Result<Term> {
        let mut negs = Vec::new();
        while let Tok::Op(s) = self.peek_tok() {
            if s != "-" {
                break;
            }
            negs.push(self.peek().span);
            self.bump();
        }
        let mut t = self.parse_postfix()?;
        for span in negs.into_iter().rev() {
            t = Term::Neg(Box::new(t), span);
        }
        Ok(t)
    }

    /// `atomic_term { projection | macro_call }`.
    #[crate::grows_stack]
    fn parse_postfix(&mut self) -> Result<Term> {
        let mut t = self.parse_atom()?;
        loop {
            match self.peek_tok() {
                Tok::ProjDot => {
                    self.bump();
                    if self.at_splice() {
                        if matches!(self.peek_tok_at(2), Some(Tok::Op(s)) if s == "#") {
                            return Err(self.err(
                                "projection splice `.$( ... )` expects a field-name expression, not a `#slot`",
                            ));
                        }
                        self.bump(); // Dollar
                        self.bump(); // LParen
                        let field_expr = self.parse_term()?;
                        self.expect(&Tok::RParen, "`)` closing projection splice")?;
                        let span = t.span();
                        t = Term::ProjSplice {
                            base: Box::new(t),
                            field_expr: Box::new(field_expr),
                            span,
                        };
                    } else {
                        let n_span = self.peek().span;
                        let name = if let Some(s) = token_as_field_name(self.peek_tok()) {
                            self.bump();
                            Name::new(s, n_span)
                        } else {
                            let tok = self.peek_tok().clone();
                            return Err(self.err(format!(
                                "expected a field name after `.`, found {}",
                                describe(&tok)
                            )));
                        };
                        let span = t.span();
                        t = Term::Proj(Box::new(t), name, span);
                    }
                }
                Tok::Bang => {
                    let path = match &t {
                        Term::Var(p) => p.clone(),
                        other => {
                            return Err(Error::at(
                                other.span(),
                                "a macro invocation must name a macro (`name!(...)`)",
                            ))
                        }
                    };
                    self.bump();
                    let span = t.span();
                    if self.at(&Tok::LBrace)
                        && matches!(self.peek_tok_at(1), Some(Tok::Island(_)))
                    {
                        self.bump(); // LBrace
                        let Tok::Island(lexeme) = self.bump().tok else {
                            unreachable!()
                        };
                        self.expect(&Tok::RBrace, "`}` closing syntax island")?;
                        let ord = self.island_ordinal;
                        self.island_ordinal += 1;
                        t = crate::island::lower_island_term(path, ord, lexeme, span)?;
                    } else {
                        let args = self.parse_token_tree()?;
                        t = Term::MacroCall { path: Box::new(path), args: Box::new(args), span };
                    }
                }
                // Keep keyed table queries inside meta declarations.
                Tok::LBrace if self.in_meta && !self.peek().virtual_ => match t {
                    Term::Var(vp) => {
                        let rspan = vp.name.span;
                        let mut segs = vp.quals;
                        segs.push(vp.name);
                        let (spread, fields) = self.parse_record_field_inits()?;
                        if spread.is_some() {
                            return Err(self.err("table query `{ ... }` cannot use `..` spread"));
                        }
                        if fields.iter().any(|f| matches!(f, RecordFieldInit::Splice(..))) {
                            return Err(self.err("`$(#fields ...)` splice is not allowed in table queries"));
                        }
                        t = Term::TableQuery {
                            table: TableRef {
                                scope: None,
                                path: ConPath { segments: segs },
                                span: rspan,
                            },
                            kind: TableQueryKind::Keyed(fields),
                            span: rspan,
                        };
                    }
                    _ => Err(self.err(
                        "record construction must place `R { x = e, ... }` directly on a constructor name",
                    ))?,
                }
                _ => break,
            }
        }
        Ok(t)
    }

    #[crate::grows_stack]
    fn parse_optic_segment(&mut self) -> Result<OpticSeg> {
        let span = self.peek().span;
        if let Some(s) = token_as_field_name(self.peek_tok()) {
            self.bump();
            return Ok(OpticSeg::Field(Name::new(s, span)));
        }
        match self.peek_tok().clone() {
            Tok::ConId(s) => {
                self.bump();
                Ok(OpticSeg::Ctor(Name::new(s, span)))
            }
            Tok::LBracket => {
                self.bump();
                if self.at(&Tok::RBracket) {
                    self.bump();
                    Ok(OpticSeg::Each(span))
                } else {
                    let idx = self.parse_term()?;
                    self.expect(&Tok::RBracket, "`]` closing optic index segment")?;
                    Ok(OpticSeg::Ix(Box::new(idx), span))
                }
            }
            _ => Ok(OpticSeg::Incomplete(span)),
        }
    }

    #[crate::grows_stack]
    fn parse_lattice_index_keys(&mut self) -> Result<Vec<Term>> {
        self.expect(&Tok::LBracket, "`[` starting lattice index query")?;
        let mut keys = Vec::new();
        if !self.at(&Tok::RBracket) {
            loop {
                keys.push(self.parse_term()?);
                if self.at(&Tok::Comma) {
                    self.bump();
                    if self.at(&Tok::RBracket) {
                        break;
                    }
                } else {
                    break;
                }
            }
        }
        self.expect(&Tok::RBracket, "`]` closing lattice index query")?;
        Ok(keys)
    }

    #[crate::grows_stack]
    fn is_tight_lbracket(&self) -> bool {
        if !self.at(&Tok::LBracket) || self.pos == 0 {
            return false;
        }
        let prev = &self.toks[self.pos - 1];
        let cur = self.peek();
        let Some(name) = token_as_ident_segment(&prev.tok) else {
            return false;
        };
        prev.span.line() == cur.span.line()
            && prev.span.col() + (name.len() as u32) == cur.span.col()
    }

    #[crate::grows_stack]
    fn parse_atom(&mut self) -> Result<Term> {
        let span = self.peek().span;
        // Scoped table queries: `local/Table { ... }`, `package/meta/functions { ... }`,
        // `world/TouchesPii[k]`. When not followed by `{ ... }` or tight `[keys]`,
        // fall through to `parse_slash_term_path` so bare scoped table refs
        // (`package/attr/route`, `world/meta/calls`, `world/RepeatedCall`) and ordinary
        // `local/*`/`package/*`/`world/*` module paths parse uniformly.
        if matches!(
            self.peek_tok(),
            Tok::VarId(s) if matches!(s.as_str(), "local" | "package" | "world")
        ) && matches!(self.peek_tok_at(1), Some(Tok::QualSlash))
        {
            let saved_pos = self.pos;
            if let Ok(table) = self.parse_table_ref() {
                if self.at(&Tok::LBrace) && !self.peek().virtual_ {
                    let (spread, fields) = self.parse_record_field_inits()?;
                    if spread.is_some() {
                        return Err(self.err("table query `{ ... }` cannot use `..` spread"));
                    }
                    if fields.iter().any(|f| matches!(f, RecordFieldInit::Splice(..))) {
                        return Err(self.err("`$(#fields ...)` splice is not allowed in table queries"));
                    }
                    return Ok(Term::TableQuery {
                        table,
                        kind: TableQueryKind::Keyed(fields),
                        span,
                    });
                }
                if self.is_tight_lbracket() {
                    let keys = self.parse_lattice_index_keys()?;
                    return Ok(Term::TableQuery {
                        table,
                        kind: TableQueryKind::LatticeIndex(keys),
                        span,
                    });
                }
            }
            self.pos = saved_pos;
        }

        // Slash-qualified paths (`data/list/map`, `data/list/(+)`, `Mod/Ctor`,
        // `meta/functions { ... }`, `TouchesPii[k]`) or bare constructors.
        if self.starts_slash_path() {
            let tail = self.parse_slash_term_path()?;
            match tail {
                SlashTail::Con(path) => {
                    if self.at(&Tok::LBrace) && !self.peek().virtual_ {
                        let rspan = path.span();
                        let (spread, fields) = self.parse_record_field_inits()?;
                        return Ok(Term::Record {
                            con: Some(path),
                            spread: spread.map(Box::new),
                            fields,
                            span: rspan,
                        });
                    }
                    if self.is_tight_lbracket() {
                        let keys = self.parse_lattice_index_keys()?;
                        return Ok(Term::TableQuery {
                            table: TableRef { scope: None, path, span },
                            kind: TableQueryKind::LatticeIndex(keys),
                            span,
                        });
                    }
                    return Ok(Term::Con(path));
                }
                SlashTail::Var(vpath) => {
                    if !vpath.quals.is_empty() && self.at(&Tok::LBrace) && !self.peek().virtual_ {
                        let mut segs = vpath.quals;
                        segs.push(vpath.name);
                        let (spread, fields) = self.parse_record_field_inits()?;
                        if spread.is_some() {
                            return Err(self.err("table query `{ ... }` cannot use `..` spread"));
                        }
                        if fields.iter().any(|f| matches!(f, RecordFieldInit::Splice(..))) {
                            return Err(self.err("`$(#fields ...)` splice is not allowed in table queries"));
                        }
                        return Ok(Term::TableQuery {
                            table: TableRef {
                                scope: None,
                                path: ConPath { segments: segs },
                                span,
                            },
                            kind: TableQueryKind::Keyed(fields),
                            span,
                        });
                    }
                    if !vpath.quals.is_empty() && self.is_tight_lbracket() {
                        let mut segs = vpath.quals;
                        segs.push(vpath.name);
                        let keys = self.parse_lattice_index_keys()?;
                        return Ok(Term::TableQuery {
                            table: TableRef {
                                scope: None,
                                path: ConPath { segments: segs },
                                span,
                            },
                            kind: TableQueryKind::LatticeIndex(keys),
                            span,
                        });
                    }
                    return Ok(Term::Var(vpath));
                }
            }
        }

        match self.peek_tok().clone() {
            Tok::OpticDot => {
                self.bump();
                let mut segs = vec![self.parse_optic_segment()?];
                while self.at(&Tok::ProjDot) || self.at(&Tok::Dot) {
                    let dot_span = self.peek().span;
                    let was_trailing = self.at(&Tok::Dot);
                    self.bump();
                    if was_trailing {
                        segs.push(OpticSeg::Incomplete(dot_span));
                        break;
                    }
                    segs.push(self.parse_optic_segment()?);
                }
                Ok(Term::Optic(segs, span))
            }
            Tok::Underscore => {
                self.bump();
                Ok(Term::Hole(span))
            }
            Tok::VarId(s) if s == "_" => {
                self.bump();
                Ok(Term::Hole(span))
            }
            Tok::VarId(s) if s == "handler" => self.parse_handler_expr(),
            Tok::VarId(s) if s == "quote-decls" => {
                self.bump();
                if self.at(&Tok::Where) {
                    return Err(self.err("Draft 0.3 removed `where` on `quote-decls`"));
                }
                let decls = self.parse_block_items("the `quote-decls` block", |p| {
                    p.parse_declaration()
                })?;
                Ok(Term::QuoteBlock {
                    kind: QuoteKind::Decls,
                    body: QuoteBody::Decls(decls),
                    span,
                })
            }
            Tok::VarId(s) if s == "quote-type" => {
                self.bump();
                if self.at(&Tok::Where) {
                    return Err(self.err("Draft 0.3 removed `where` on `quote-type`"));
                }
                if self.peek_block_looks_like_type_decl() {
                    let decls = self.parse_block_items("the `quote-type` declaration block", |p| {
                        p.parse_declaration()
                    })?;
                    if decls.is_empty() {
                        return Err(Error::at(span, "`quote-type` requires at least one type or type declaration"));
                    }
                    for d in &decls {
                        let mut inner = d;
                        while let Decl::Attributed { inner: next, .. } = inner {
                            inner = next;
                        }
                        if !matches!(
                            inner,
                            Decl::Data(_)
                                | Decl::Codata(_)
                                | Decl::OpenData(_)
                                | Decl::TypeAlias(_)
                                | Decl::OpaqueType(_)
                                | Decl::TypeFamily(_)
                                | Decl::TypeInstance(_)
                                | Decl::Signature(_)
                        ) {
                            return Err(Error::at(
                                span,
                                "`quote-type` declaration mode accepts only type declarations (`data`, `codata`, `open data`, `type`, `opaque`, `signature`)",
                            ));
                        }
                    }
                    Ok(Term::QuoteBlock {
                        kind: QuoteKind::Type,
                        body: QuoteBody::Decls(decls),
                        span,
                    })
                } else {
                    let mut items = self.parse_block_items("the `quote-type` block", |p| {
                        p.parse_type()
                    })?;
                    if items.len() != 1 {
                        return Err(Error::at(span, "`quote-type` requires exactly one type"));
                    }
                    Ok(Term::QuoteBlock {
                        kind: QuoteKind::Type,
                        body: QuoteBody::Type(Box::new(items.remove(0))),
                        span,
                    })
                }
            }
            Tok::VarId(s) if s == "quote-instance" => {
                self.bump();
                if self.at(&Tok::Where) {
                    return Err(self.err("Draft 0.3 removed `where` on `quote-instance`"));
                }
                let mut decls = self.parse_block_items("the `quote-instance` block", |p| {
                    if matches!(p.peek_tok(), Tok::TypeKw)
                        && matches!(p.peek_tok_at(1), Some(Tok::Instance))
                    {
                        return Ok(Decl::TypeInstance(p.parse_type_instance()?));
                    }
                    let named = if matches!(p.peek_tok(), Tok::VarId(k) if k == "named")
                        && matches!(p.peek_tok_at(1), Some(Tok::Instance))
                    {
                        p.bump();
                        true
                    } else {
                        false
                    };
                    Ok(Decl::Instance(p.parse_instance(named)?))
                })?;
                if decls.is_empty() {
                    return Err(Error::at(
                        span,
                        "`quote-instance` requires at least one `instance` or `type instance` declaration",
                    ));
                }
                let body = if decls.len() == 1 && matches!(decls.first(), Some(Decl::Instance(_))) {
                    let Decl::Instance(inst) = decls.remove(0) else { unreachable!() };
                    QuoteBody::Instance(Box::new(inst))
                } else {
                    QuoteBody::Decls(decls)
                };
                Ok(Term::QuoteBlock {
                    kind: QuoteKind::Instance,
                    body,
                    span,
                })
            }
            Tok::VarId(s) if s == "quote-value" => {
                self.bump();
                if self.at(&Tok::Where) {
                    return Err(self.err("Draft 0.3 removed `where` on `quote-value`"));
                }
                if self.peek_block_looks_like_value_decls() {
                    let decls = self.parse_block_items("the `quote-value` declaration block", |p| {
                        p.parse_declaration()
                    })?;
                    if decls.is_empty() {
                        return Err(Error::at(span, "`quote-value` requires at least one expression or value declaration"));
                    }
                    for d in &decls {
                        let mut inner = d;
                        while let Decl::Attributed { inner: next, .. } = inner {
                            inner = next;
                        }
                        if !matches!(
                            inner,
                            Decl::ValueSig { .. }
                                | Decl::Equation { .. }
                                | Decl::Foreign(_)
                                | Decl::Static(_)
                                | Decl::Prim(_)
                        ) {
                            return Err(Error::at(
                                span,
                                "`quote-value` declaration mode accepts only value declarations (`name: T`, `name pats = body`, `foreign`, `static`, `prim`)",
                            ));
                        }
                    }
                    Ok(Term::QuoteBlock {
                        kind: QuoteKind::Value,
                        body: QuoteBody::Decls(decls),
                        span,
                    })
                } else {
                    let mut items = self.parse_block_items("the `quote-value` block", |p| {
                        p.parse_term()
                    })?;
                    if items.len() != 1 {
                        return Err(Error::at(span, "`quote-value` requires exactly one expression"));
                    }
                    Ok(Term::QuoteBlock {
                        kind: QuoteKind::Value,
                        body: QuoteBody::Value(Box::new(items.remove(0))),
                        span,
                    })
                }
            }
            Tok::VarId(s) => {
                self.bump();
                Ok(Term::Var(VarPath { quals: Vec::new(), name: Name::new(s, span) }))
            }
            Tok::Int(v) => {
                self.bump();
                Ok(Term::Int(v, span))
            }
            Tok::StrLit(s) => {
                self.bump();
                Ok(Term::Str(s, span))
            }
            Tok::CharLit(s) => {
                self.bump();
                Ok(Term::Char(s, span))
            }
            Tok::SymLit(s) => {
                self.bump();
                Ok(Term::Sym(s, span))
            }
            Tok::TypeNameLit(s) => Err(self.err(format!(
                "the type name quote `''{s}` belongs to a staging or macro name position (surface grammar local amendments section 12); type-level symbols are deferred (the spelling is reserved)"
            ))),
            Tok::FloatLit(v) => {
                self.bump();
                Ok(Term::Float(v, span))
            }
            Tok::LParen => {
                self.bump();
                if self.at(&Tok::RParen) {
                    self.bump();
                    return Ok(Term::Unit(span));
                }
                if (matches!(self.peek_tok(), Tok::Op(_))
                    || matches!(self.peek_tok(), Tok::Pipe)
                    || matches!(self.peek_tok(), Tok::Dollar))
                    && matches!(self.peek_tok_at(1), Some(Tok::RParen))
                {
                    let op = match self.bump().tok {
                        Tok::Op(s) => s,
                        Tok::Pipe => "|".to_string(),
                        Tok::Dollar => "$".to_string(),
                        _ => unreachable!(),
                    };
                    self.bump();
                    return Ok(Term::Var(VarPath { quals: Vec::new(), name: Name::new(op, span) }));
                }
                let first = self.parse_term()?;
                if self.at(&Tok::Comma) {
                    let mut items = vec![first];
                    while self.at(&Tok::Comma) {
                        self.bump();
                        items.push(self.parse_term()?);
                    }
                    self.expect(&Tok::RParen, "`)` closing the tuple")?;
                    return Ok(Term::Tuple(items, span));
                }
                self.expect(&Tok::RParen, "`)`")?;
                Ok(first)
            }
            Tok::LBrace if !self.peek().virtual_ => {
                if matches!(self.peek_tok_at(1), Some(Tok::DotDot))
                    || (self.peek_tok_at(1).and_then(token_as_field_name).is_some()
                        && matches!(self.peek_tok_at(2), Some(Tok::Equals | Tok::Comma | Tok::RBrace)))
                {
                    let (spread, fields) = self.parse_record_field_inits()?;
                    return Ok(Term::Record { con: None, spread: spread.map(Box::new), fields, span });
                }
                self.bump();
                let mut kvs = Vec::new();
                if !self.at(&Tok::RBrace) {
                    loop {
                        let k = self.parse_term()?;
                        self.expect(&Tok::Darrow, "`=>` in the map literal")?;
                        let v = self.parse_term()?;
                        kvs.push((k, v));
                        if self.at(&Tok::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(&Tok::RBrace, "`}` closing the map literal")?;
                Ok(Term::Map(kvs, span))
            }
            Tok::LBracket => {
                self.bump();
                let mut items = Vec::new();
                if !self.at(&Tok::RBracket) {
                    loop {
                        items.push(self.parse_term()?);
                        if self.at(&Tok::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                }
                if self.at(&Tok::DotDot) {
                    self.bump();
                    let end = self.parse_term()?;
                    self.expect(&Tok::RBracket, "`]` closing the range")?;
                    let mut it = items.into_iter();
                    let start = match it.next() {
                        Some(s) => s,
                        None => return Err(self.err("a range literal needs a start")),
                    };
                    let step = it.next();
                    if it.next().is_some() {
                        return Err(self.err(
                            "a range literal is `[e1..e3]` or `[e1, e2 .. e3]`",
                        ));
                    }
                    return Ok(Term::Range(
                        Box::new(start),
                        step.map(Box::new),
                        Box::new(end),
                        span,
                    ));
                }
                self.expect(&Tok::RBracket, "`]` closing the list")?;
                Ok(Term::List(items, span))
            }
            Tok::LQuote => {
                self.bump();
                let body = self.parse_term()?;
                let close = self.expect(&Tok::RQuote, "`|]` closing the quotation")?;
                let _ = close;
                Ok(Term::Quote { body: Box::new(body), span })
            }
            Tok::Dollar if self.at_splice() => {
                if matches!(self.peek_tok_at(2), Some(Tok::Op(s)) if s == "#") {
                    return Err(self.err(
                        "typed splice slots (`$(#constraints ...)`, `$(#alts ...)`, `$(#fields ...)`, `$(#stmts ...)`, `$(#ctors ...)`, `$(#args ...)`) are only valid in their corresponding AST slot positions",
                    ));
                }
                self.bump();
                self.bump();
                let body = self.parse_term()?;
                self.expect(&Tok::RParen, "`)` closing the splice")?;
                Ok(Term::Splice {
                    kind: SpliceKind::Term,
                    body: Box::new(body),
                    span,
                })
            }
            t => Err(self.err(format!("expected an expression, found {}", describe(&t)))),
        }
    }

    #[crate::grows_stack]
    fn parse_lambda(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::Backslash, "`\\`")?.span;
        let mut pats = Vec::new();
        while self.starts_atomic_pattern() {
            pats.push(self.parse_atomic_pattern()?);
        }
        if pats.is_empty() {
            return Err(self.err("a lambda needs at least one pattern"));
        }
        self.expect(&Tok::Arrow, "`->`")?;
        let body = self.parse_term()?;
        Ok(Term::Lam(pats, Box::new(body), span))
    }

    #[crate::grows_stack]
    fn parse_let(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::Let, "`let`")?.span;
        let decls = self.parse_block_items("the local block", |p| p.parse_local_decl())?;
        self.expect(&Tok::In, "`in`")?;
        let body = self.parse_term()?;
        Ok(Term::Let(decls, Box::new(body), span))
    }

    #[crate::grows_stack]
    fn parse_letrec(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::Letrec, "`letrec`")?.span;
        self.expect(&Tok::Let, "`let` after `letrec`")?;
        let decls = self.parse_block_items("the recursive local block", |p| {
            p.parse_local_decl()
        })?;
        self.expect(&Tok::In, "`in`")?;
        let body = self.parse_term()?;
        Ok(Term::Letrec(decls, Box::new(body), span))
    }

    #[crate::grows_stack]
    fn parse_if(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::If, "`if`")?.span;
        let cond_attrs = self.parse_attr_list()?;
        let c = self.parse_term()?;
        self.expect(&Tok::Then, "`then`")?;
        let then_attrs = self.parse_attr_list()?;
        let t = self.parse_term()?;
        self.expect(&Tok::Else, "`else`")?;
        let else_attrs = self.parse_attr_list()?;
        let e = self.parse_term()?;
        Ok(Term::If {
            cond: Box::new(c),
            then: Box::new(t),
            els: Box::new(e),
            cond_attrs: cond_attrs.into(),
            then_attrs: then_attrs.into(),
            else_attrs: else_attrs.into(),
            span,
        })
    }

    #[crate::grows_stack]
    fn parse_case(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::Case, "`case`")?.span;
        let scrut = self.parse_term()?;
        self.expect(&Tok::Of, "`of`")?;
        let alts = self.parse_block_items("the alternative block", |p| {
            if p.at_splice_slot("alts") {
                let (sspan, body) = p.parse_splice_slot("alts")?;
                return Ok(Alt::Splice(Box::new(body), sspan));
            }
            let mut attrs = p.parse_attr_list()?;
            let pat = p.parse_pattern()?;
            let mut guard_attrs = Vec::new();
            let guard = if p.at(&Tok::Pipe) {
                p.bump();
                guard_attrs = p.parse_attr_list()?;
                Some(p.parse_term()?)
            } else {
                None
            };
            p.expect(&Tok::Arrow, "`->`")?;
            attrs.extend(p.parse_attr_list()?);
            let body = p.parse_term()?;
            let span = pat.span();
            Ok(Alt::Arm(AltArm { attrs, pat, guard, guard_attrs, body, span }))
        })?;
        Ok(Term::Case(Box::new(scrut), alts, span))
    }

    /// `try { stmts } catch { arm -> term; ... }`.
    #[crate::grows_stack]
    fn parse_try_catch(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::Try, "`try`")?.span;
        let stmts = self.parse_block_items("the try block", |p| p.parse_do_stmt())?;
        if stmts.is_empty() {
            return Err(Error::at(span, "a try block needs at least one statement"));
        }
        let body = Term::Do { provider: None, stmts, span };
        self.expect(&Tok::Catch, "`catch` after the try block")?;
        let arms = self.parse_block_items("the catch block", |p| p.parse_catch_arm())?;
        if arms.is_empty() {
            return Err(Error::at(span, "a catch block needs at least one arm"));
        }
        Ok(Term::TryCatch { body: Box::new(body), arms, span })
    }

    #[crate::grows_stack]
    fn parse_catch_arm(&mut self) -> Result<crate::ast::CatchArm> {
        let span = self.peek().span;
        let pat = self.parse_pattern_cons()?;
        let error_ty = if self.at(&Tok::Colon) {
            self.bump();
            Some(self.parse_type_atom()?)
        } else {
            None
        };
        let guard = if self.at(&Tok::Pipe) {
            self.bump();
            Some(self.parse_term()?)
        } else {
            None
        };
        let trace = if self.at(&Tok::With) {
            self.bump();
            Some(self.parse_value_name()?)
        } else {
            None
        };
        self.expect(&Tok::Arrow, "`->` after the catch arm pattern")?;
        let body = self.parse_term()?;
        Ok(crate::ast::CatchArm { error_ty, pat, guard, trace, body, span })
    }

    /// `do [(Provider)] { stmts }`.
    #[crate::grows_stack]
    fn parse_do(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::Do, "`do`")?.span;
        let provider = if self.at(&Tok::LParen) {
            self.bump();
            let p = self.parse_con_path()?;
            self.expect(&Tok::RParen, "`)` closing `do` provider")?;
            Some(p)
        } else {
            None
        };
        let stmts = self.parse_block_items("the do block", |p| p.parse_do_stmt())?;
        if stmts.is_empty() {
            return Err(self.err("a do block needs at least one statement"));
        }
        Ok(Term::Do { provider, stmts, span })
    }

    #[crate::grows_stack]
    fn parse_token_tree(&mut self) -> Result<TokenTree> {
        let start = self.peek().span;
        if !matches!(self.peek_tok(), Tok::LParen | Tok::LBracket | Tok::LBrace) {
            return Err(self.err(
                "a macro invocation needs a balanced token tree in `()`, `[]` or `{}`",
            ));
        }
        let mut stack: Vec<Tok> = Vec::new();
        let mut tokens: Vec<Token> = Vec::new();
        loop {
            let tok = self.peek_tok().clone();
            if tok == Tok::Eof {
                return Err(Error::at(start, "unterminated macro argument token tree"));
            }
            if stack.is_empty() && !tokens.is_empty() {
                return Err(Error::at(
                    start,
                    "a macro argument must be one balanced token tree",
                ));
            }
            match &tok {
                Tok::LParen => stack.push(Tok::RParen),
                Tok::LBracket => stack.push(Tok::RBracket),
                Tok::LBrace => stack.push(Tok::RBrace),
                Tok::LQuote => stack.push(Tok::RQuote),
                Tok::RParen | Tok::RBracket | Tok::RBrace | Tok::RQuote => {
                    match stack.pop() {
                        Some(expected) if expected == tok => {}
                        _ => {
                            return Err(Error::at(
                                self.peek().span,
                                "unbalanced delimiters in the macro argument token tree",
                            ))
                        }
                    }
                }
                _ => {}
            }
            tokens.push(self.bump());
            if stack.is_empty() {
                break;
            }
        }
        Ok(TokenTree::new(tokens, start))
    }

    #[crate::grows_stack]
    fn parse_do_stmt(&mut self) -> Result<DoStmt> {
        let span = self.peek().span;
        if self.at(&Tok::Let) {
            self.bump();
            let decls = self.parse_block_items("the local block", |p| p.parse_local_decl())?;
            return Ok(DoStmt::Let { decls, span });
        }
        if self.at(&Tok::Meta) && !self.starts_slash_path() {
            self.bump();
            let value = if self.at(&Tok::At) && matches!(self.peek_tok_at(1), Some(Tok::LBrace)) {
                self.bump();
                let pack = self.witness_pack(span)?;
                Self::witnessed(pack, self.parse_term()?, span)
            } else {
                self.parse_term()?
            };
            return Ok(Self::meta_statement(value, span));
        }
        if self.at_splice_slot("stmts") {
            let (sspan, body) = self.parse_splice_slot("stmts")?;
            return Ok(DoStmt::Splice { body, span: sspan });
        }
        if self.at_kw("using") {
            self.bump();
            let pat = self.parse_pattern()?;
            self.expect(&Tok::LArrow, "`<-` after the `using` binding pattern")?;
            let term = self.parse_term()?;
            let close = if self.at(&Tok::With) {
                self.bump();
                Some(self.parse_term()?)
            } else {
                None
            };
            return Ok(DoStmt::Using { pat, term, close, span });
        }
        let save = self.pos;
        if let Ok(pat) = self.parse_pattern() {
            if self.at(&Tok::LArrow) {
                self.bump();
                let term = self.parse_term()?;
                return Ok(DoStmt::Bind { pat, term, fallible: false, span });
            }
            if self.at(&Tok::LArrowOpt) {
                self.bump();
                let term = self.parse_term()?;
                return Ok(DoStmt::Bind { pat, term, fallible: true, span });
            }
        }
        self.pos = save;
        let term = self.parse_term()?;
        Ok(DoStmt::Expr { term, span })
    }

    /// `handle e with Eff [arg] { ... }` or `handle e with h`.
    #[crate::grows_stack]
    fn parse_handle(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::Handle, "`handle`")?.span;
        let handled = self.parse_term()?;
        self.expect(&Tok::With, "`with` after the handled computation")?;
        if self.starts_slash_con_path() || matches!(self.peek_tok(), Tok::ConId(_)) {
            let save = self.pos;
            if let Some(handler) = self.parse_inline_handler(span)? {
                return Ok(Term::Handle(Box::new(handled), Box::new(handler), span));
            }
            self.pos = save;
        }
        let handler = self.parse_term()?;
        Ok(Term::Handle(Box::new(handled), Box::new(handler), span))
    }

    #[crate::grows_stack]
    fn parse_with(&mut self) -> Result<Term> {
        let span = self.expect(&Tok::With, "`with`")?.span;
        self.expect(&Tok::LParen, "`(` opening the capability supply or representation scope")?;
        let is_cap_supply = matches!(self.peek_tok(), Tok::VarId(_))
            && matches!(self.peek_tok_at(1), Some(Tok::Equals));
        if is_cap_supply {
            let name = self.parse_value_name()?;
            self.bump(); // `=`
            let value = self.parse_term()?;
            self.expect(&Tok::RParen, "`)` closing the capability supply")?;
            self.expect(&Tok::In, "`in` after the capability supply")?;
            let body = self.parse_term()?;
            return Ok(Term::With { name, value: Box::new(value), body: Box::new(body), span });
        }
        let saved = self.pos;
        if let Ok(Type::Via(inner, inst, _)) = self.parse_type() {
            if self.at(&Tok::RParen) {
                self.bump();
                self.expect(&Tok::In, "`in` after the representation scope")?;
                let body = self.parse_term()?;
                return Ok(Term::WithRepr { ty: inner, inst, body: Box::new(body), span });
            }
        }
        self.pos = saved;
        if let Ok(value) = self.parse_term() {
            if self.at(&Tok::RParen) {
                self.bump();
                self.expect(&Tok::In, "`in` after the capability supply")?;
                let body = self.parse_term()?;
                return Ok(Term::With {
                    name: Name::new("_", span),
                    value: Box::new(value),
                    body: Box::new(body),
                    span,
                });
            }
        }
        self.pos = saved;
        let _ = self.parse_value_name()?;
        Err(self.err(
            "expected a capability supply binding (`name = expression` or `(Cap val)`) or representation scope (`Type via Instance`)",
        ))
    }

    #[crate::grows_stack]
    fn parse_inline_handler(&mut self, span: Span) -> Result<Option<Term>> {
        let Ok(effect) = self.parse_con_path() else {
            return Ok(None);
        };
        let (region, type_arg) = match self.peek_tok().clone() {
            Tok::VarId(s) if s != "_" && !matches!(self.peek_tok_at(1), Some(Tok::QualSlash)) => {
                let sp = self.peek().span;
                self.bump();
                let n = Name::new(s, sp);
                (Some(n.clone()), Some(Type::Var(n, sp)))
            }
            Tok::VarId(_) | Tok::ConId(_) | Tok::LParen => {
                let Ok(ty) = self.parse_type_atom() else {
                    return Ok(None);
                };
                (None, Some(ty))
            }
            _ => (None, None),
        };
        if !self.at(&Tok::LBrace) {
            return Ok(None);
        }
        // Distinguish explicit `{ a = 1 }` record literal from `{ op ... -> ... }` handler block.
        if !self.peek().virtual_ {
            let mut k = 1usize;
            let mut depth = 1usize;
            let mut saw_handler_kw_or_arrow = false;
            while let Some(tok) = self.peek_tok_at(k) {
                match tok {
                    Tok::LBrace => depth += 1,
                    Tok::RBrace => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    Tok::Arrow | Tok::Return if depth == 1 => {
                        saw_handler_kw_or_arrow = true;
                        break;
                    }
                    Tok::Equals if depth == 1 => {
                        return Ok(None);
                    }
                    Tok::Eof => break,
                    _ => {}
                }
                k += 1;
            }
            if !saw_handler_kw_or_arrow {
                return Ok(None);
            }
        }
        self.parse_handler_clauses(span, effect, region, type_arg).map(Some)
    }

    /// `handler L [r | T] { [return p -> e;] op pats [resume k] -> e }`.
    #[crate::grows_stack]
    fn parse_handler_expr(&mut self) -> Result<Term> {
        let span = self.bump().span;
        let effect = self.parse_con_path()?;
        let (region, type_arg) = match self.peek_tok().clone() {
            Tok::VarId(s) if s != "_" => {
                let sp = self.peek().span;
                self.bump();
                let n = Name::new(s, sp);
                (Some(n.clone()), Some(Type::Var(n, sp)))
            }
            Tok::ConId(_) | Tok::LParen => {
                let ty = self.parse_type_atom()?;
                (None, Some(ty))
            }
            _ => (None, None),
        };
        if self.at(&Tok::Where) {
            return Err(self.err(
                "Draft 0.3 removed `where` on `handler` expressions; indent the clauses or wrap them in `{ ... }`",
            ));
        }
        self.parse_handler_clauses(span, effect, region, type_arg)
    }

    #[crate::grows_stack]
    fn parse_handler_clauses(
        &mut self,
        span: Span,
        effect: ConPath,
        region: Option<Name>,
        type_arg: Option<Type>,
    ) -> Result<Term> {
        enum HClause {
            Ret(Pat, Term, Span),
            Op(OpClause),
        }
        let items = self.parse_block_items("the handler block", |p| {
            let start = p.peek().span;
            if p.at(&Tok::Return) {
                p.bump();
                let pat = p.parse_pattern()?;
                p.expect(&Tok::Arrow, "`->` after the return pattern")?;
                let body = p.parse_term()?;
                return Ok(HClause::Ret(pat, body, start));
            }
            let op = p.parse_value_name()?;
            let mut pats = Vec::new();
            let mut resume = None;
            while !p.at(&Tok::Arrow) {
                if p.at(&Tok::Resume) {
                    if resume.is_some() {
                        return Err(p.err("a clause takes at most one `resume` binder"));
                    }
                    p.bump();
                    let kspan = p.peek().span;
                    let k = match p.peek_tok() {
                        Tok::Underscore => {
                            p.bump();
                            Name::new("_", kspan)
                        }
                        Tok::VarId(s) if s == "_" => {
                            p.bump();
                            Name::new("_", kspan)
                        }
                        _ => p.parse_value_name()?,
                    };
                    resume = Some(Name::new(k.text, kspan));
                } else {
                    pats.push(p.parse_atomic_pattern()?);
                }
            }
            p.expect(&Tok::Arrow, "`->` after the clause patterns")?;
            let body = p.parse_term()?;
            Ok(HClause::Op(OpClause { op, pats, resume, body, span: start }))
        })?;
        let mut ret_clause: Option<(Pat, Term)> = None;
        let mut clauses = Vec::new();
        for item in items {
            match item {
                HClause::Ret(pat, body, start) => {
                    if ret_clause.is_some() {
                        return Err(Error::at(start, "a handler takes at most one `return` clause"));
                    }
                    ret_clause = Some((pat, body));
                }
                HClause::Op(c) => clauses.push(c),
            }
        }
        Ok(Term::Handler(Box::new(HandlerExpr {
            effect,
            region,
            type_arg,
            ret_clause,
            clauses,
            span,
        })))
    }

    // ------------------------------------------------------------ types

    #[crate::grows_stack]
    fn parse_type(&mut self) -> Result<Type> {
        match self.peek_tok() {
            Tok::Forall => self.parse_forall(),
            Tok::Sigma => self.parse_sigma(),
            Tok::VarId(s) if s == "exists" && self.peek_is_exists_binder() => self.parse_exists(),
            _ => self.parse_constraint_or_arrow_type(),
        }
    }

    fn peek_parens_followed_by_darrow(&self) -> bool {
        if !self.at(&Tok::LParen) {
            return false;
        }
        let mut depth = 0usize;
        let mut k = 0usize;
        while let Some(tok) = self.peek_tok_at(k) {
            match tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => {
                    if depth == 0 {
                        return false;
                    }
                    depth -= 1;
                    if depth == 0 {
                        return matches!(self.peek_tok_at(k + 1), Some(Tok::Darrow));
                    }
                }
                Tok::Eof => return false,
                _ => {}
            }
            k += 1;
        }
        false
    }

    #[crate::grows_stack]
    fn parse_constraint_or_arrow_type(&mut self) -> Result<Type> {
        if self.at_splice_slot("constraints") {
            let (sspan, body) = self.parse_splice_slot("constraints")?;
            self.expect(&Tok::Darrow, "`=>` after `$(#constraints ...)`")?;
            let rest = self.parse_type()?;
            return Ok(Type::SpliceConstraint(Box::new(body), Box::new(rest), sspan));
        }
        if self.peek_parens_followed_by_darrow() {
            let span = self.bump().span; // `(`
            let cs = self.parse_constraint_items()?;
            self.expect(&Tok::RParen, "`)` closing the constraint list")?;
            self.expect(&Tok::Darrow, "`=>` after the constraint list")?;
            let body = self.parse_type()?;
            return Ok(Type::Constraint(cs, Box::new(body), span));
        }
        self.parse_arrow_type()
    }

    fn peek_is_exists_binder(&self) -> bool {
        matches!(self.peek_tok_at(1), Some(Tok::LParen))
            && matches!(self.peek_tok_at(2), Some(Tok::VarId(_)))
            && matches!(self.peek_tok_at(3), Some(Tok::Colon))
    }

    /// An infix chain of type applications (`n + 1`, `length bytes <=
    /// limit`). Arrows and computation prefixes bind looser than operators.
    #[crate::grows_stack]
    fn parse_infix_type(&mut self) -> Result<Type> {
        let first = if self.at(&Tok::LBracket) {
            let save = self.pos;
            if let Ok(row) = self.parse_effect_row() {
                // In `[IO] %1 (A -> B)` the marker starts the result.
                // A marker followed by `->` still belongs to the domain.
                let closure = matches!(self.peek_tok(), Tok::MultOne | Tok::MultAff)
                    && matches!(self.peek_tok_at(1), Some(Tok::LParen));
                if self.starts_type_atom() || closure {
                    let span = row.span;
                    let body = self.parse_infix_type()?;
                    return Ok(Type::Comp(row, Box::new(body), span));
                }
            }
            self.pos = save;
            self.parse_type_app()?
        } else {
            self.parse_type_app()?
        };
        let mut terms = vec![first];
        let mut ops: Vec<Name> = Vec::new();
        loop {
            let span = self.peek().span;
            let name = match self.peek_tok() {
                Tok::Op(s) => {
                    let s = s.clone();
                    self.bump();
                    Name::new(s, span)
                }
                _ => break,
            };
            let is_prop_op = matches!(name.text.as_str(), "==>" | "<->" | "&&" | "||");
            ops.push(name);
            if is_prop_op
                && (matches!(self.peek_tok(), Tok::Forall)
                    || matches!(self.peek_tok(), Tok::VarId(s) if s == "exists" && self.peek_is_exists_binder()))
            {
                terms.push(self.parse_type()?);
                break;
            }
            terms.push(self.parse_type_app()?);
        }
        if ops.is_empty() {
            Ok(terms.pop().expect("one type"))
        } else {
            let span = terms[0].span();
            Ok(Type::Infix(terms, ops, span))
        }
    }

    #[crate::grows_stack]
    fn parse_forall(&mut self) -> Result<Type> {
        let span = self.expect(&Tok::Forall, "`forall`")?.span;
        let mut binders = Vec::new();
        loop {
            if self.at(&Tok::LBrace) && matches!(self.peek_tok_at(1), Some(Tok::DotDot)) {
                let site = self.bump().span;
                self.bump();
                self.expect(&Tok::RBrace, "end of inferred forall remainder")?;
                binders.push(TypeBinder {
                    name: Name::new("..", site), ann: None,
                    specificity: Specificity::Inferred, slot: None,
                });
                break;
            }
            match self.peek_tok() {
                Tok::VarId(s) if s != "_" => binders.push(self.parse_type_binder()?),
                Tok::LParen => binders.push(self.parse_type_binder()?),
                Tok::LBrace if !self.peek().virtual_ => binders.push(self.parse_type_binder()?),
                _ => break,
            }
        }
        if binders.is_empty() { return Err(self.err("expected a forall binder")); }
        self.expect(&Tok::Dot, "`.` after the `forall` binders")?;
        let body = self.parse_type()?;
        Ok(Type::Forall(binders, Box::new(body), span))
    }

    #[crate::grows_stack]
    fn parse_sigma(&mut self) -> Result<Type> {
        let span = self.expect(&Tok::Sigma, "`Sigma`")?.span;
        if !self.is_typed_binder_head() {
            return Err(self.err(
                "a `Sigma` binder must be annotated, as in `Sigma (n: Nat). t`",
            ));
        }
        let (name, ann) = self.parse_typed_binder()?;
        self.expect(&Tok::Dot, "`.` after the `Sigma` binder")?;
        let body = self.parse_type()?;
        Ok(Type::Sigma(name, Box::new(ann), Box::new(body), span))
    }

    #[crate::grows_stack]
    fn parse_exists(&mut self) -> Result<Type> {
        let span = self.bump().span;
        let mut binders: Vec<(Name, Type)> = Vec::new();
        while self.is_typed_binder_head() {
            binders.push(self.parse_typed_binder()?);
        }
        if binders.is_empty() {
            return Err(self.err(
                "an `exists` binder must be annotated, as in `exists (n: Nat). p`",
            ));
        }
        self.expect(&Tok::Dot, "`.` after the `exists` binder")?;
        let mut body = self.parse_type()?;
        for (name, ann) in binders.into_iter().rev() {
            body = Type::Exists(name, Box::new(ann), Box::new(body), span);
        }
        Ok(body)
    }

    #[crate::grows_stack]
    fn parse_single_constraint_item(&mut self, ty: Type) -> Result<Oblig> {
        let span = ty.span();
        match &ty {
            Type::Infix(terms, ops, _) if ops.len() == 1 && ops[0].text == "#" && terms.len() == 2 => {
                Ok(Oblig::Class(Constraint {
                    name: None,
                    class: ConPath {
                        segments: vec![Name::new("Apart", ops[0].span)],
                    },
                    args: terms.clone(),
                    span,
                }))
            }
            Type::Con(p, _)
                if matches!(p.parts().as_slice(), ["True"] | ["False"] | ["Not"]) =>
            {
                Ok(Oblig::Pred(ty))
            }
            Type::Con(_, _) | Type::App(_, _, _) => {
                if let Ok(c) = decompose_constraint(None, ty.clone(), span) {
                    Ok(Oblig::Class(c))
                } else {
                    Ok(Oblig::Pred(ty))
                }
            }
            _ => Ok(Oblig::Pred(ty)),
        }
    }

    #[crate::grows_stack]
    fn peek_block_looks_like_type_decl(&self) -> bool {
        if !self.at(&Tok::LBrace) {
            return false;
        }
        let mut k = 1usize;
        while let Some(tok) = self.peek_tok_at(k) {
            match tok {
                Tok::Attr { .. } | Tok::Semicolon => k += 1,
                Tok::Data | Tok::Codata | Tok::Opaque | Tok::Signature | Tok::TypeKw => return true,
                Tok::VarId(s) if matches!(s.as_str(), "type" | "open" | "record") => return true,
                _ => return false,
            }
        }
        false
    }

    #[crate::grows_stack]
    fn peek_block_looks_like_value_decls(&self) -> bool {
        if !self.at(&Tok::LBrace) {
            return false;
        }
        let mut k = 1usize;
        let mut depth = 0usize;
        let mut item_start = true;
        let mut item_is_expr_kw = false;
        while let Some(tok) = self.peek_tok_at(k) {
            if depth == 0 {
                if item_start {
                    match tok {
                        Tok::Attr { .. } => return true,
                        Tok::Foreign | Tok::Prim => return true,
                        Tok::VarId(s) if s == "static" => return true,
                        _ if modifier_name(tok).is_some() => return true,
                        Tok::Let | Tok::Do | Tok::If | Tok::Case => {
                            item_is_expr_kw = true;
                        }
                        Tok::RBrace | Tok::Eof => return false,
                        Tok::Semicolon => {
                            k += 1;
                            continue;
                        }
                        _ => {}
                    }
                    item_start = false;
                }
                match tok {
                    Tok::RBrace | Tok::Eof => return false,
                    Tok::Semicolon => {
                        item_start = true;
                        item_is_expr_kw = false;
                        k += 1;
                        continue;
                    }
                    Tok::Colon | Tok::Equals if !item_is_expr_kw => return true,
                    Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                    _ => {}
                }
            } else {
                match tok {
                    Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                    Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
                    Tok::Eof => return false,
                    _ => {}
                }
            }
            k += 1;
        }
        false
    }

    #[crate::grows_stack]
    fn parse_constraint_items(&mut self) -> Result<Vec<Oblig>> {
        let mut cs = Vec::new();
        loop {
            if self.at_splice_slot("constraints") {
                let (sp, body) = self.parse_splice_slot("constraints")?;
                cs.push(Oblig::Splice(Box::new(body), sp));
                if self.at(&Tok::Comma) {
                    self.bump();
                    if self.at(&Tok::RParen) {
                        break;
                    }
                    continue;
                } else {
                    break;
                }
            }
            let c_span = self.peek().span;
            let is_preserves = match self.peek_tok().clone() {
                Tok::VarId(s) | Tok::ConId(s) => s == "Preserves",
                _ => false,
            };
            if is_preserves {
                self.bump();
                let method = match self.peek_tok().clone() {
                    Tok::Op(s) => {
                        self.bump();
                        let bare = s
                            .strip_prefix('(')
                            .and_then(|s| s.strip_suffix(')'))
                            .unwrap_or(&s)
                            .to_string();
                        Name::new(bare, c_span)
                    }
                    Tok::LParen => {
                        self.bump();
                        let s = match self.peek_tok().clone() {
                            Tok::Op(s) | Tok::VarId(s) => {
                                self.bump();
                                s
                            }
                            Tok::Pipe => {
                                self.bump();
                                "|".to_string()
                            }
                            t => {
                                return Err(self.err(format!(
                                    "expected the preserved method's name, found {}",
                                    describe(&t)
                                )))
                            }
                        };
                        self.expect(&Tok::RParen, "`)` after the preserved method")?;
                        Name::new(s, c_span)
                    }
                    Tok::VarId(s) => {
                        self.bump();
                        Name::new(s, c_span)
                    }
                    t => {
                        return Err(self.err(format!(
                            "expected the preserved method's name, found {}",
                            describe(&t)
                        )))
                    }
                };
                let pred = self.parse_infix_type()?;
                cs.push(Oblig::Preserves { method, pred, span: c_span });
            } else if matches!(self.peek_tok(), Tok::VarId(_))
                && matches!(self.peek_tok_at(1), Some(Tok::Colon))
            {
                let name = match self.peek_tok().clone() {
                    Tok::VarId(s) if s != "_" => {
                        self.bump();
                        Name::new(s, c_span)
                    }
                    t => {
                        return Err(self.err(format!(
                            "expected a constraint name, found {}",
                            describe(&t)
                        )))
                    }
                };
                self.expect_tight_colon("`:` in the constraint")?;
                let ty = self.parse_type_app()?;
                cs.push(Oblig::Class(decompose_constraint(Some(name), ty, c_span)?));
            } else {
                let item_ty = self.parse_infix_type()?;
                cs.push(self.parse_single_constraint_item(item_ty)?);
            }
            if self.at(&Tok::Comma) {
                self.bump();
                if self.at(&Tok::RParen) {
                    break;
                }
            } else {
                break;
            }
        }
        Ok(cs)
    }

    #[crate::grows_stack]
    fn parse_arrow_type(&mut self) -> Result<Type> {
        let span = self.peek().span;
        if self.is_typed_binder_head() {
            let (name, ann) = self.parse_typed_binder()?;
            let mult = self.parse_mult_opt()?;
            self.expect(&Tok::Arrow, "`->` after the dependent binder")?;
            let res = self.parse_type()?;
            return Ok(Type::DepFun(
                name,
                Box::new(ann),
                mult.map(Box::new),
                Box::new(res),
                span,
            ));
        }
        let arg = self.parse_infix_type()?;
        if self.at(&Tok::Darrow) {
            let c_span = arg.span();
            self.bump();
            let oblig = self.parse_single_constraint_item(arg)?;
            let body = self.parse_type()?;
            return Ok(Type::Constraint(vec![oblig], Box::new(body), c_span));
        }
        if mult_name(self.peek_tok()).is_some() || self.at(&Tok::Arrow) {
            let mult = self.parse_mult_opt()?;
            self.expect(&Tok::Arrow, "`->`")?;
            let res = self.parse_type()?;
            return Ok(Type::Fun {
                arg: Box::new(arg),
                mult: mult.map(Box::new),
                res: Box::new(res),
                span,
            });
        }
        Ok(arg)
    }

    #[crate::grows_stack]
    fn parse_type_app(&mut self) -> Result<Type> {
        let head = self.parse_type_atom()?;
        let mut ty = head;
        while self.starts_type_atom() {
            let arg = self.parse_type_atom()?;
            let span = ty.span();
            ty = Type::App(Box::new(ty), Box::new(arg), span);
        }
        if matches!(self.peek_tok(), Tok::VarId(s) if s == "via") {
            let span = ty.span();
            self.bump();
            let inst = self.parse_con_path()?;
            ty = Type::Via(Box::new(ty), inst, span);
        }
        Ok(ty)
    }

    #[crate::grows_stack]
    fn at_refinement_brace(&self) -> bool {
        if !self.at(&Tok::LBrace) || self.peek().virtual_ {
            return false;
        }
        if !matches!(self.peek_tok_at(1), Some(Tok::VarId(s)) if s != "_")
            || !matches!(self.peek_tok_at(2), Some(Tok::Colon))
        {
            return false;
        }
        let mut depth = 1usize;
        let mut k = 1usize;
        while let Some(tok) = self.peek_tok_at(k) {
            match tok {
                Tok::LBrace | Tok::LParen | Tok::LBracket => depth += 1,
                Tok::RBrace | Tok::RParen | Tok::RBracket => {
                    depth -= 1;
                    if depth == 0 {
                        return false;
                    }
                }
                Tok::Pipe if depth == 1 => return true,
                Tok::Semicolon if depth == 1 => return false,
                Tok::Eof => return false,
                _ => {}
            }
            k += 1;
        }
        false
    }

    #[crate::grows_stack]
    fn at_effect_row_in_brackets(&self) -> bool {
        if !self.at(&Tok::LBracket) {
            return false;
        }
        let mut depth = 1usize;
        let mut k = 1usize;
        while let Some(tok) = self.peek_tok_at(k) {
            match tok {
                Tok::LBracket | Tok::LParen | Tok::LBrace => depth += 1,
                Tok::RBracket | Tok::RParen | Tok::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        return false;
                    }
                }
                Tok::DotDot if depth == 1 => return true,
                Tok::Eof => return false,
                _ => {}
            }
            k += 1;
        }
        false
    }

    #[crate::grows_stack]
    fn parse_type_without_on_stop(&mut self) -> Result<Type> {
        let prev = self.stop_at_on;
        self.stop_at_on = false;
        let res = self.parse_type();
        self.stop_at_on = prev;
        res
    }

    #[crate::grows_stack]
    fn starts_type_atom(&self) -> bool {
        !matches!(self.peek_tok(), Tok::VarId(s) if s == "from" || s == "via")
            && !(self.stop_at_by && matches!(self.peek_tok(), Tok::VarId(s) if s == "by"))
            && !(self.stop_at_on && matches!(self.peek_tok(), Tok::VarId(s) if s == "on"))
            && !self.at_deriving_clause()
            && (matches!(
                self.peek_tok(),
                Tok::VarId(_)
                    | Tok::ConId(_)
                    | Tok::LParen
                    | Tok::LBracket
                    | Tok::Int(_)
                    | Tok::StrLit(_)
            ) || self.starts_slash_path()
                || self.at_refinement_brace()
                || (self.at_splice()
                    && !self.at_splice_slot("constraints")
                    && !self.at_splice_slot("alts")
                    && !self.at_splice_slot("fields")
                    && !self.at_splice_slot("stmts")))
    }

    #[crate::grows_stack]
    fn parse_type_atom(&mut self) -> Result<Type> {
        let mut atom = self.parse_type_atom_base()?;
        if matches!(atom, Type::Con(..)) && self.at(&Tok::LBrace)
            && !self.peek().virtual_
            && (matches!(self.peek_tok_at(1), Some(Tok::DotDot | Tok::RBrace))
                || (matches!(self.peek_tok_at(1), Some(Tok::VarId(_)))
                    && matches!(self.peek_tok_at(2), Some(Tok::Equals | Tok::Comma | Tok::RBrace))))
        {
            if let Type::Con(head, span) = atom {
                if matches!(head.parts().as_slice(), ["Thunk"] | ["Lazy"]) {
                    let site = self.bump().span;
                    let tail = if self.at(&Tok::RBrace) { None } else { Some(self.slot_name()?) };
                    self.expect(&Tok::RBrace, "closing effect row")?;
                    let row = EffectRow { labels: vec![], label_tys: vec![], tails: tail.into_iter().collect(), span: site };
                    let arg = Type::Comp(row, Box::new(Type::Unit(site)), site);
                    atom = Type::App(Box::new(Type::Con(head, span)), Box::new(arg), span);
                } else {
                    atom = self.parse_named_application(head, span)?;
                }
            }
        }
        while self.at(&Tok::ProjDot) {
            if let Some(field) = self.peek_tok_at(1).and_then(token_as_field_name) {
                let fspan = self.toks[self.pos + 1].span;
                self.bump();
                self.bump();
                let span = atom.span();
                atom = Type::Proj(Box::new(atom), Name::new(field, fspan), span);
            } else {
                break;
            }
        }
        Ok(atom)
    }

    #[crate::grows_stack]
    fn parse_type_atom_base(&mut self) -> Result<Type> {
        let span = self.peek().span;
        // A prefix marker qualifies the function value. A suffix marker
        // belongs to the domain and is consumed by parse_arrow_type.
        if let Some(marker) = self.parse_mult_opt()? {
            if !matches!(marker.text.as_str(), "%1" | "%aff") || !self.at(&Tok::LParen) {
                return Err(Error::at(span, "a closure multiplicity requires `%1 (A -> B)` or `%aff (A -> B)`"));
            }
            let arrow = self.parse_type_atom_base()?;
            let head = Type::Con(ConPath { segments: vec![marker] }, span);
            return Ok(Type::App(Box::new(head), Box::new(arrow), span));
        }
        if self.starts_slash_path() {
            match self.parse_slash_term_path()? {
                SlashTail::Con(cpath) => return Ok(Type::Con(cpath, span)),
                SlashTail::Var(mut vpath) => {
                    if vpath.quals.is_empty() {
                        return Ok(Type::Var(vpath.name, span));
                    }
                    vpath.quals.push(vpath.name);
                    return Ok(Type::Con(ConPath { segments: vpath.quals }, span));
                }
            }
        }
        match self.peek_tok().clone() {
            Tok::Backslash => {
                self.bump();
                let mut binders: Vec<Name> = Vec::new();
                while let Tok::VarId(v) = self.peek_tok().clone() {
                    if v == "_" {
                        break;
                    }
                    let s = self.peek().span;
                    self.bump();
                    binders.push(Name::new(v, s));
                }
                if binders.is_empty() {
                    return Err(self.err(
                        "an index-level lambda needs at least one binder (`\\x -> ...`)",
                    ));
                }
                self.expect(&Tok::Arrow, "`->` in the index-level lambda")?;
                let mut body = self.parse_type()?;
                for n in binders.into_iter().rev() {
                    body = Type::Lam(n, Box::new(body), span);
                }
                Ok(body)
            }
            Tok::VarId(s) => {
                self.bump();
                Ok(Type::Var(Name::new(s, span), span))
            }
            Tok::Int(s) => {
                self.bump();
                Ok(Type::Num(s, span))
            }
            Tok::StrLit(s) => {
                self.bump();
                Ok(Type::StrLit(s, span))
            }
            Tok::LBrace if !self.peek().virtual_ => {
                self.bump();
                let bspan = self.peek().span;
                let binder = match self.peek_tok().clone() {
                    Tok::VarId(s) if s != "_" => {
                        self.bump();
                        Name::new(s, bspan)
                    }
                    t => {
                        return Err(self.err(format!(
                            "expected a refinement binder name in `{{ x: T | P }}`, found {}",
                            describe(&t)
                        )))
                    }
                };
                self.expect_tight_colon("`:` in refinement type `{ x: T | P }`")?;
                let base = self.parse_type_without_on_stop()?;
                if self.at(&Tok::Comma) || self.at(&Tok::RBrace) {
                    let mut fields = vec![(binder, base)];
                    let mut rest = None;
                    while self.at(&Tok::Comma) {
                        self.bump();
                        if self.at(&Tok::RBrace) { break; }
                        if self.at(&Tok::DotDot) {
                            self.bump();
                            rest = Some(self.slot_name()?);
                            break;
                        }
                        let key = self.slot_name()?;
                        self.expect_tight_colon("in shape")?;
                        fields.push((key, self.parse_type()?));
                    }
                    self.expect(&Tok::RBrace, "end of shape")?;
                    let head = ConPath { segments: vec![Name::new("$shape", span)] };
                    return Ok(Type::Named(Box::new(NamedApplication { head, fields, rest }), span));
                }
                self.expect(&Tok::Pipe, "`|` before refinement predicate in `{ x: T | P }`")?;
                let pred = self.parse_type_without_on_stop()?;
                self.expect(&Tok::RBrace, "`}` closing refinement type `{ x: T | P }`")?;
                Ok(Type::Refine {
                    binder,
                    base: Box::new(base),
                    pred: Box::new(pred),
                    span,
                })
            }
            Tok::LBracket => {
                if self.at_effect_row_in_brackets() {
                    let row = self.parse_effect_row()?;
                    return Ok(Type::Comp(row, Box::new(Type::Unit(span)), span));
                }
                self.bump();
                let mut items = Vec::new();
                if !self.at(&Tok::RBracket) {
                    loop {
                        items.push(self.parse_type_without_on_stop()?);
                        if self.at(&Tok::Comma) {
                            self.bump();
                            if self.at(&Tok::RBracket) {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                self.expect(&Tok::RBracket, "`]` closing the type-level list")?;
                Ok(Type::List(items, span))
            }
            Tok::SymLit(s) => Err(self.err(format!(
                "the symbol `'{s}` is not a type: type-level symbols are deferred (the `'` spelling is reserved at the type level)"
            ))),
            Tok::TypeNameLit(s) => Err(self.err(format!(
                "the type name quote `''{s}` belongs to a staging or macro name position (surface grammar local amendments section 12); type-level symbols are deferred (the spelling is reserved)"
            ))),
            Tok::LParen => {
                self.bump();
                if self.at(&Tok::RParen) {
                    self.bump();
                    return Ok(Type::Unit(span));
                }
                if self.at(&Tok::Arrow) && matches!(self.peek_tok_at(1), Some(Tok::RParen)) {
                    self.bump();
                    self.bump();
                    return Ok(Type::Con(
                        ConPath { segments: vec![Name::new("->", span)] },
                        span,
                    ));
                }
                if self.at(&Tok::Comma) {
                    let mut commas = 0;
                    while self.at(&Tok::Comma) {
                        self.bump();
                        commas += 1;
                    }
                    if self.at(&Tok::RParen) {
                        self.bump();
                        let name = format!("({})", ",".repeat(commas));
                        return Ok(Type::Con(
                            ConPath { segments: vec![Name::new(name, span)] },
                            span,
                        ));
                    }
                    return Err(self.err(
                        "a parenthesized comma list is the tuple type former `(,)`/`(,,)`/...; tuple types are `(T1, T2)`",
                    ));
                }
                if self.is_typed_binder_head_here() {
                    return Err(self.err(
                        "a dependent binder `(x: A)` is only valid immediately before `->`",
                    ));
                }
                let t = self.parse_type_without_on_stop()?;
                if self.at(&Tok::Comma) {
                    let mut items = vec![t];
                    while self.at(&Tok::Comma) {
                        self.bump();
                        items.push(self.parse_type_without_on_stop()?);
                    }
                    self.expect(&Tok::RParen, "`)` closing the tuple type")?;
                    return Ok(Type::Tuple(items, span));
                }
                self.expect(&Tok::RParen, "`)`")?;
                Ok(t)
            }
            Tok::Dollar if self.at_splice() => {
                self.bump(); // `$`
                self.bump(); // `(`
                let body = self.parse_term()?;
                self.expect(&Tok::RParen, "`)` closing the type splice")?;
                Ok(Type::Splice(Box::new(body), span))
            }
            t => Err(self.err(format!("expected a type, found {}", describe(&t)))),
        }
    }

    #[crate::grows_stack]
    fn parse_mult_opt(&mut self) -> Result<Option<Name>> {
        let span = self.peek().span;
        match mult_name(self.peek_tok()) {
            Some(m) => {
                self.bump();
                Ok(Some(Name::new(m, span)))
            }
            None => Ok(None),
        }
    }

    /// `[ ... ]` effect row.
    #[crate::grows_stack]
    fn parse_effect_row(&mut self) -> Result<EffectRow> {
        let span = self.expect(&Tok::LBracket, "`[` starting effect row")?.span;
        let mut labels = Vec::new();
        let mut label_tys = Vec::new();
        let mut tails = Vec::new();
        if matches!(self.peek_tok(), Tok::VarId(_))
            && matches!(self.peek_tok_at(1), Some(Tok::RBracket))
        {
            let t_span = self.peek().span;
            if let Tok::VarId(s) = self.peek_tok().clone() {
                self.bump();
                tails.push(Name::new(s, t_span));
            }
        } else if !self.at(&Tok::RBracket) {
            loop {
                if self.at(&Tok::DotDot) && matches!(self.peek_tok_at(1), Some(Tok::ConId(_))) {
                    self.bump();
                    let mut alias = self.parse_ctor_name("an effect alias")?;
                    alias.text.insert_str(0, "..");
                    labels.push((ConPath { segments: vec![alias] }, vec![]));
                    label_tys.push(None);
                    if !self.at(&Tok::Comma) { break; }
                    self.bump();
                    continue;
                }
                if self.at(&Tok::DotDot) {
                    self.bump();
                    let t_span = self.peek().span;
                    match self.peek_tok().clone() {
                        Tok::VarId(s) if s != "_" => {
                            self.bump();
                            if tails.iter().any(|n: &Name| n.text == s) { return Err(self.err("duplicate effect row tail")); }
                            tails.push(Name::new(s, t_span));
                        }
                        t => {
                            return Err(self.err(format!(
                                "expected a row variable after `..`, found {}",
                                describe(&t)
                            )))
                        }
                    }
                    if self.at(&Tok::Comma) && matches!(self.peek_tok_at(1), Some(Tok::DotDot)) {
                        self.bump();
                        continue;
                    }
                    break;
                }
                let path = self.parse_con_path()?;
                let mut args = Vec::new();
                let mut ty_arg = None;
                if self.at(&Tok::LParen) {
                    ty_arg = Some(self.parse_type_atom()?);
                } else {
                    // `Throw fs/Error`: a qualifier is not a variable.
                    while !self.starts_slash_con_path() {
                        let Tok::VarId(s) = self.peek_tok().clone() else { break };
                        let span = self.peek().span;
                        self.bump();
                        args.push(Name::new(s, span));
                    }
                    if args.is_empty()
                        && (self.starts_slash_con_path() || matches!(self.peek_tok(), Tok::ConId(_)))
                    {
                        let cpath = self.parse_con_path()?;
                        let cspan = cpath.span();
                        if cpath.segments.len() == 1 {
                            args.push(cpath.segments[0].clone());
                        }
                        ty_arg = Some(Type::Con(cpath, cspan));
                    }
                }
                labels.push((path, args));
                label_tys.push(ty_arg);
                if self.at(&Tok::Comma) {
                    self.bump();
                    if self.at(&Tok::RBracket) {
                        break;
                    }
                } else {
                    break;
                }
            }
            if self.at(&Tok::Pipe) {
                return Err(self.err(
                    "Draft 0.3 replaced `|` with `..` for open effect row tails (e.g. `[IO r, ..e]`)",
                ));
            }
        }
        self.expect(&Tok::RBracket, "`]` closing the effect row")?;
        Ok(EffectRow { labels, label_tys, tails, span })
    }

    #[crate::grows_stack]
    fn is_typed_binder_head(&self) -> bool {
        if !self.at(&Tok::LParen) {
            return false;
        }
        self.typed_binder_after_lparen(1)
    }

    fn is_typed_binder_head_here(&self) -> bool {
        self.typed_binder_after_lparen(0)
    }

    fn typed_binder_after_lparen(&self, base: usize) -> bool {
        match self.peek_tok_at(base) {
            Some(Tok::Erased) | Some(Tok::Own) => true,
            Some(Tok::VarId(s)) if s != "_" => {
                matches!(self.peek_tok_at(base + 1), Some(Tok::Colon))
            }
            _ => false,
        }
    }

    /// `( [erased|own] x: t )`.
    #[crate::grows_stack]
    fn parse_typed_binder(&mut self) -> Result<(Name, Type)> {
        self.expect(&Tok::LParen, "`(`")?;
        if matches!(self.peek_tok(), Tok::Erased | Tok::Own) {
            return Err(self.err(
                "the `erased` and `own` binder qualifiers are not supported in the bootstrap slice",
            ));
        }
        let span = self.peek().span;
        let name = match self.peek_tok().clone() {
            Tok::VarId(s) if s != "_" => {
                self.bump();
                Name::new(s, span)
            }
            t => return Err(self.err(format!("expected a binder name, found {}", describe(&t)))),
        };
        self.expect_tight_colon("`:` in the binder")?;
        let ty = self.parse_type()?;
        self.expect(&Tok::RParen, "`)` closing the binder")?;
        Ok((name, ty))
    }

    /// A `forall` / declaration parameter binder: `x`, `(x: t)`, or `{x [: t]}`.
    #[crate::grows_stack]
    fn parse_type_binder(&mut self) -> Result<TypeBinder> {
        let span = self.peek().span;
        match self.peek_tok().clone() {
            Tok::VarId(s) if s != "_" => {
                self.bump();
                Ok(TypeBinder {
                    slot: None,
                    name: Name::new(s, span),
                    ann: None,
                    specificity: Specificity::Specified,
                })
            }
            Tok::LParen => {
                let (name, ann) = self.parse_typed_binder()?;
                Ok(TypeBinder {
                    slot: None,
                    name,
                    ann: Some(ann),
                    specificity: Specificity::Specified,
                })
            }
            Tok::LBrace if !self.peek().virtual_ => {
                self.bump();
                if matches!(self.peek_tok(), Tok::Erased | Tok::Own) {
                    return Err(self.err(
                        "the `erased` and `own` binder qualifiers are not supported in the bootstrap slice",
                    ));
                }
                let nspan = self.peek().span;
                let name = match self.peek_tok().clone() {
                    Tok::VarId(s) if s != "_" => {
                        self.bump();
                        Name::new(s, nspan)
                    }
                    t => {
                        return Err(self.err(format!(
                            "expected a binder name, found {}",
                            describe(&t)
                        )))
                    }
                };
                let ann = if self.at(&Tok::Colon) {
                    self.bump();
                    Some(self.parse_type()?)
                } else if matches!(self.peek_tok(), Tok::Op(op) if op == ":") {
                    return Err(self.err(
                        "binder annotation colon `:` must immediately follow the binder name without a space",
                    ));
                } else {
                    None
                };
                self.expect(&Tok::RBrace, "`}` closing the inferred binder")?;
                Ok(TypeBinder {
                    slot: None,
                    name,
                    ann,
                    specificity: Specificity::Inferred,
                })
            }
            t => Err(self.err(format!("expected a binder, found {}", describe(&t)))),
        }
    }

    // ------------------------------------------------------------ paths

    #[crate::grows_stack]
    fn starts_slash_path(&self) -> bool {
        matches!(self.peek_tok(), Tok::ConId(_))
            || (token_as_ident_segment(self.peek_tok()).is_some()
                && matches!(self.peek_tok_at(1), Some(Tok::QualSlash)))
    }

    fn starts_slash_con_path_at(&self, mut k: usize) -> bool {
        while token_as_ident_segment_tok(self.peek_tok_at(k)).is_some()
            && matches!(self.peek_tok_at(k + 1), Some(Tok::QualSlash))
        {
            k += 2;
        }
        matches!(self.peek_tok_at(k), Some(Tok::ConId(_)))
    }

    fn starts_slash_con_path(&self) -> bool {
        self.starts_slash_con_path_at(0)
    }

    #[crate::grows_stack]
    fn parse_slash_term_path(&mut self) -> Result<SlashTail> {
        let mut quals = Vec::new();
        while token_as_ident_segment(self.peek_tok()).is_some()
            && self.peek_tok_at(1) == Some(&Tok::QualSlash)
        {
            let seg_span = self.peek().span;
            let seg = token_as_ident_segment(self.peek_tok()).unwrap();
            self.bump();
            self.bump(); // `/`
            quals.push(Name::new(seg, seg_span));
        }
        let span = self.peek().span;
        if let Tok::ConId(s) = self.peek_tok().clone() {
            self.bump();
            let mut segments = quals;
            segments.push(Name::new(s, span));
            return Ok(SlashTail::Con(ConPath { segments }));
        }
        if !quals.is_empty() {
            if self.at(&Tok::LParen) {
                let name = self.parse_value_name()?;
                return Ok(SlashTail::Var(VarPath { quals, name }));
            }
            if let Some(s) = token_as_ident_segment(self.peek_tok()) {
                self.bump();
                return Ok(SlashTail::Var(VarPath { quals, name: Name::new(s, span) }));
            }
        }
        let name = self.parse_value_name()?;
        Ok(SlashTail::Var(VarPath { quals, name }))
    }

    #[crate::grows_stack]
    fn parse_var_path(&mut self) -> Result<VarPath> {
        match self.parse_slash_term_path()? {
            SlashTail::Var(vp) => Ok(vp),
            SlashTail::Con(cp) => Err(Error::at(
                cp.span(),
                "expected a lowercase value name, found constructor",
            )),
        }
    }

    #[crate::grows_stack]
    fn parse_con_path(&mut self) -> Result<ConPath> {
        if self.starts_slash_con_path() {
            match self.parse_slash_term_path()? {
                SlashTail::Con(cp) => return Ok(cp),
                SlashTail::Var(vp) => {
                    return Err(Error::at(
                        vp.name.span,
                        "expected a constructor or type name",
                    ))
                }
            }
        }
        let span = self.peek().span;
        match self.peek_tok().clone() {
            Tok::ConId(s) => {
                self.bump();
                Ok(ConPath { segments: vec![Name::new(s, span)] })
            }
            t => Err(self.err(format!("expected a constructor name, found {}", describe(&t)))),
        }
    }
}

enum SlashTail {
    Con(ConPath),
    Var(VarPath),
}

fn token_as_ident_segment_tok(tok: Option<&Tok>) -> Option<String> {
    tok.and_then(token_as_ident_segment)
}

#[crate::grows_stack]
fn decompose_constraint(name: Option<Name>, ty: Type, span: Span) -> Result<Constraint> {
    let mut args = Vec::new();
    let mut t = ty;
    let head = loop {
        match t {
            Type::App(f, a, _) => {
                args.push(*a);
                t = *f;
            }
            other => break other,
        }
    };
    args.reverse();
    match head {
        Type::Con(class, _) => Ok(Constraint { name, class, args, span }),
        _ => Err(Error::at(span, "the head of a constraint must be a class constructor")),
    }
}

// ------------------------------------------------------- fixity resolution

#[crate::grows_stack]
fn resolve_module(m: &mut Module, fix: &FixityTable) -> Result<()> {
    for p in &mut m.params {
        resolve_type(&mut p.ty, fix)?;
    }
    for d in &mut m.decls {
        resolve_module_decl(d, fix)?;
    }
    Ok(())
}

#[crate::grows_stack]
fn resolve_resolve_decl(resolve: &mut ResolveDecl, fix: &FixityTable) -> Result<()> {
    for b in &mut resolve.forall_binders {
        if let Some(ann) = &mut b.ann { resolve_type(ann, fix)?; }
    }
    resolve_type(&mut resolve.target, fix)?;
    if let Some(parent) = &mut resolve.extending { resolve_type(parent, fix)?; }
    for clause in &mut resolve.clauses {
        match &mut clause.guard {
            Type::Infix(terms, ops, _) if ops.len() == 1 && ops[0].text == "~" => {
                for term in terms { resolve_type(term, fix)?; }
            }
            other => resolve_type(other, fix)?,
        }
        for (_, ty) in &mut clause.method_sigs { resolve_type(ty, fix)?; }
        for eq in &mut clause.methods { resolve_equation(eq, fix)?; }
    }
    Ok(())
}

fn resolve_inst_decl(inst: &mut InstDecl, fix: &FixityTable) -> Result<()> {
    for b in &mut inst.forall_binders {
        if let Some(ann) = &mut b.ann {
            resolve_type(ann, fix)?;
        }
    }
    for c in &mut inst.ctx {
        match c {
            Oblig::Class(c) => {
                for a in &mut c.args {
                    resolve_type(a, fix)?;
                }
            }
            Oblig::Pred(t) => resolve_type(t, fix)?,
            Oblig::Preserves { pred, .. } => resolve_type(pred, fix)?,
            Oblig::Splice(tm, _) => resolve_term(tm, fix)?,
        }
    }
    resolve_type(&mut inst.target, fix)?;
    for (_, t) in &mut inst.method_sigs {
        resolve_type(t, fix)?;
    }
    for eq in &mut inst.methods {
        resolve_equation(eq, fix)?;
    }
    for b in &mut inst.repr_builders {
        resolve_term(&mut b.body, fix)?;
    }
    for j in &mut inst.repr_justifies {
        resolve_term(&mut j.proof, fix)?;
    }
    for s in &mut inst.repr_specializes {
        resolve_term(&mut s.rhs, fix)?;
        if let Some(j) = &mut s.justify {
            resolve_term(j, fix)?;
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn resolve_field_decls(fields: &mut [FieldDecl], fix: &FixityTable) -> Result<()> {
    for f in fields {
        match f {
            FieldDecl::Field(fi) => {
                resolve_name_splice(&mut fi.name, fix)?;
                resolve_type(&mut fi.ty, fix)?;
            }
            FieldDecl::Splice(tm, _) => resolve_term(tm, fix)?,
        }
    }
    Ok(())
}

/// A constructor list's spliced names and `$(#ctors ...)` branches.
fn resolve_ctor_decls(ctors: &mut [CtorDecl], fix: &FixityTable) -> Result<()> {
    for c in ctors {
        resolve_name_splice(&mut c.name, fix)?;
        if let Some(tm) = &mut c.splice {
            resolve_term(tm, fix)?;
        }
        resolve_type(&mut c.ty, fix)?;
    }
    Ok(())
}

#[crate::grows_stack]
fn resolve_deriving_items(items: &mut [DerivingItem], fix: &FixityTable) -> Result<()> {
    for item in items {
        if let Some(strat) = &mut item.strategy {
            resolve_term(strat, fix)?;
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn resolve_optic_segs(segs: &mut [OpticSeg], fix: &FixityTable) -> Result<()> {
    for seg in segs {
        if let OpticSeg::Ix(idx, _) = seg {
            resolve_term(idx, fix)?;
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn resolve_field_inits(fields: &mut [RecordFieldInit], fix: &FixityTable) -> Result<()> {
    for f in fields {
        match f {
            RecordFieldInit::Field { path, value, .. } => {
                resolve_optic_segs(path, fix)?;
                if let Some(v) = value {
                    resolve_term(v, fix)?;
                }
            }
            RecordFieldInit::Splice(tm, _) => resolve_term(tm, fix)?,
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn resolve_pat(p: &mut Pat, fix: &FixityTable) -> Result<()> {
    match p {
        Pat::Con(path, ps, _) => {
            for seg in &mut path.segments {
                resolve_name_splice(seg, fix)?;
            }
            for sub in ps {
                resolve_pat(sub, fix)?;
            }
        }
        Pat::Tuple(ps, _) | Pat::List(ps, _) => {
            for sub in ps {
                resolve_pat(sub, fix)?;
            }
        }
        Pat::As(_, inner, _) => resolve_pat(inner, fix)?,
        Pat::Cons(h, t, _) => {
            resolve_pat(h, fix)?;
            resolve_pat(t, fix)?;
        }
        Pat::Record { fields, .. } => {
            for f in fields {
                match f {
                    PatRecordField::Field(_, Some(sub)) => resolve_pat(sub, fix)?,
                    PatRecordField::Field(_, None) => {}
                    PatRecordField::Splice(tm, _) => resolve_term(tm, fix)?,
                }
            }
        }
        _ => {}
    }
    Ok(())
}

#[crate::grows_stack]
fn resolve_name_splice(name: &mut Name, fix: &FixityTable) -> Result<()> {
    if let Some(expr) = name.splice_expr_mut() {
        resolve_term(expr, fix)?;
    }
    Ok(())
}

/// Fixity resolution of one declaration (shared by module and generated
/// declaration resolution).
#[crate::grows_stack]
fn resolve_module_decl(d: &mut Decl, fix: &FixityTable) -> Result<()> {
    match d {
        Decl::Module(m) => resolve_module(m, fix)?,
        Decl::Equation { eq, .. } => {
            let eq = std::sync::Arc::make_mut(eq);
            resolve_name_splice(&mut eq.name, fix)?;
            resolve_equation(eq, fix)?;
        }
        Decl::Instance(inst) => resolve_inst_decl(inst, fix)?,
        Decl::Resolve(resolve) => resolve_resolve_decl(resolve, fix)?,
        Decl::ValueSig { name, ty, .. } => {
            resolve_name_splice(name, fix)?;
            resolve_type(ty, fix)?;
        }
        Decl::Prim(p) => {
            resolve_type(&mut p.ty, fix)?;
            if let Some(s) = &mut p.spec {
                resolve_term(s, fix)?;
            }
            for b in &mut p.bodies {
                for w in &mut b.when {
                    resolve_term(w, fix)?;
                }
                if let Some(j) = &mut b.justify {
                    resolve_term(j, fix)?;
                }
                for u in &mut b.uses {
                    resolve_type(&mut u.ty, fix)?;
                }
            }
        }
        Decl::OpaqueType(o) => resolve_type(&mut o.kind, fix)?,
        Decl::Static(st) => resolve_type(&mut st.ty, fix)?,
        Decl::Prop(p) => {
            for b in &mut p.params {
                if let Some(ann) = &mut b.ann {
                    resolve_type(ann, fix)?;
                }
            }
            resolve_type(&mut p.body, fix)?;
        }
        Decl::TypeFamily(tf) => {
            for b in &mut tf.params {
                if let Some(ann) = &mut b.ann {
                    resolve_type(ann, fix)?;
                }
            }
            if let Some(rk) = &mut tf.return_kind {
                resolve_type(rk, fix)?;
            }
            for eq in &mut tf.eqs {
                for arg in &mut eq.lhs_args {
                    resolve_type(arg, fix)?;
                }
                resolve_type(&mut eq.rhs, fix)?;
            }
        }
        Decl::TypeInstance(ti) => {
            for arg in &mut ti.lhs_args {
                resolve_type(arg, fix)?;
            }
            resolve_type(&mut ti.rhs, fix)?;
        }
        Decl::Machine(m) => {
            resolve_type(&mut m.state, fix)?;
            resolve_term(&mut m.init, fix)?;
            if let Some(obs) = &mut m.observe {
                resolve_term(obs, fix)?;
            }
        }
        Decl::Data(data) => {
            for b in &mut data.params {
                if let Some(default) = b.slot.as_mut().and_then(|s| s.default.as_mut()) {
                    resolve_type(default, fix)?;
                }
                if let Some(ann) = &mut b.ann {
                    resolve_type(ann, fix)?;
                }
            }
            if let Some(k) = &mut data.kind {
                resolve_type(k, fix)?;
            }
            resolve_name_splice(&mut data.name, fix)?;
            match &mut data.body {
                DataBody::Ctors(ctors) => resolve_ctor_decls(ctors, fix)?,
                DataBody::Record { ctor, fields } => {
                    if let Some(c) = ctor {
                        resolve_name_splice(c, fix)?;
                    }
                    resolve_field_decls(fields, fix)?;
                }
            }
            resolve_deriving_items(&mut data.deriving, fix)?;
        }
        Decl::Codata(rec) => {
            for b in &mut rec.params {
                if let Some(ann) = &mut b.ann {
                    resolve_type(ann, fix)?;
                }
            }
            resolve_field_decls(&mut rec.fields, fix)?;
            resolve_deriving_items(&mut rec.deriving, fix)?;
        }
        Decl::TypeAlias(alias) => {
            for b in &mut alias.params {
                if let Some(default) = b.slot.as_mut().and_then(|s| s.default.as_mut()) {
                    resolve_type(default, fix)?;
                }
                if let Some(ann) = &mut b.ann {
                    resolve_type(ann, fix)?;
                }
            }
            resolve_type(&mut alias.rhs, fix)?;
        }
        Decl::OpenData(open) => {
            for b in &mut open.params {
                if let Some(ann) = &mut b.ann {
                    resolve_type(ann, fix)?;
                }
            }
            if let Some(k) = &mut open.kind {
                resolve_type(k, fix)?;
            }
            resolve_name_splice(&mut open.name, fix)?;
            resolve_ctor_decls(&mut open.ctors, fix)?;
            resolve_deriving_items(&mut open.deriving, fix)?;
        }
        Decl::Extend(ext) => {
            for c in &mut ext.ctors {
                resolve_type(&mut c.ty, fix)?;
            }
        }
        Decl::Meta(meta) => match meta {
            MetaDecl::Table { fields, .. } => resolve_field_decls(fields, fix)?,
            MetaDecl::Lattice { params, ty, .. } => {
                for b in params {
                    if let Some(ann) = &mut b.ann {
                        resolve_type(ann, fix)?;
                    }
                }
                resolve_type(ty, fix)?;
            }
            MetaDecl::Attr { params, payload, .. } => {
                for b in params {
                    if let Some(ann) = &mut b.ann {
                        resolve_type(ann, fix)?;
                    }
                }
                if let Some(ty) = payload {
                    resolve_type(ty, fix)?;
                }
            }
            MetaDecl::Rule { ty, body, .. } => {
                if let Some(ty) = ty {
                    resolve_type(ty, fix)?;
                }
                resolve_term(body, fix)?;
            }
            MetaDecl::Lint { body, .. } | MetaDecl::Test { body, .. } => {
                resolve_term(body, fix)?;
            }
            MetaDecl::FnSig { ty, .. } => resolve_type(ty, fix)?,
            MetaDecl::FnEq { eq } => resolve_equation(std::sync::Arc::make_mut(eq), fix)?,
            MetaDecl::Fact { payload, .. } => match payload {
                FactPayload::Row(fields) => resolve_field_inits(fields, fix)?,
                FactPayload::LatticeCell { keys, value } => {
                    for k in keys {
                        resolve_term(k, fix)?;
                    }
                    resolve_term(value, fix)?;
                }
            },
            MetaDecl::UseMeta { args, .. } => {
                for a in args {
                    resolve_term(a, fix)?;
                }
            }
            MetaDecl::Snapshot { options, source, .. } => {
                for (_, val) in options {
                    resolve_term(val, fix)?;
                }
                if let Some(src) = source {
                    resolve_term(src, fix)?;
                }
            }
            MetaDecl::Insert { table, rows, .. } => {
                resolve_term(table, fix)?;
                resolve_term(rows, fix)?;
            }
        },
        Decl::Foreign(f) => resolve_type(&mut f.ty, fix)?,
        Decl::Effect(e) => {
            for (_, ty) in &mut e.ops {
                resolve_type(ty, fix)?;
            }
        }
        Decl::Signature(sig) => {
            for d in &mut sig.member_decls {
                resolve_module_decl(d, fix)?;
            }
            for (_, ty) in &mut sig.methods {
                resolve_type(ty, fix)?;
            }
            for eq in &mut sig.defaults {
                resolve_equation(eq, fix)?;
            }
            for (_, ty) in &mut sig.laws {
                resolve_type(ty, fix)?;
            }
        }
        Decl::Import(_) | Decl::Export(_) | Decl::Fixity(_) => {}
        Decl::Attributed { inner, .. } => resolve_module_decl(inner, fix)?,
    }
    Ok(())
}

/// Parse spliced `Syntax` tokens as one term, resolving its infix chains
/// with the caller's fixities (macro expansion, modules specification
/// section 8).
pub fn parse_term_tokens(tokens: &[Token], fix: &FixityTable) -> Result<Term> {
    let mut toks = tokens.to_vec();
    let span = toks.last().map(|t| t.span).unwrap_or(Span::new(0, 0));
    toks.push(Token { tok: Tok::Eof, span, virtual_: false });
    let mut p = Parser::new(&toks);
    let mut t = p.parse_term()?;
    p.expect_eof()?;
    resolve_term(&mut t, fix)?;
    Ok(t)
}

/// Parse an expression token stream without resolving infix chains yet, so an
/// enclosing module parse can resolve infix operators with its complete fixities.
pub(crate) fn parse_unfixed_term_tokens(tokens: &[Token]) -> Result<Term> {
    let mut toks = tokens.to_vec();
    let span = toks.last().map(|t| t.span).unwrap_or(Span::new(0, 0));
    toks.push(Token { tok: Tok::Eof, span, virtual_: false });
    let mut p = Parser::new(&toks);
    let t = p.parse_term()?;
    p.expect_eof()?;
    Ok(t)
}

/// Parse a captured type with its source fixities, without printing or
/// reparsing any declaration surrounding it.
#[crate::grows_stack]
pub(crate) fn parse_type_tokens(tokens: &[Token], fix: &FixityTable) -> Result<Type> {
    let mut toks = tokens.to_vec();
    let span = toks.last().map(|t| t.span).unwrap_or(Span::new(0, 0));
    toks.push(Token { tok: Tok::Eof, span, virtual_: false });
    let mut parser = Parser::new(&toks);
    let mut ty = parser.parse_type()?;
    parser.expect_eof()?;
    resolve_type(&mut ty, fix)?;
    Ok(ty)
}

/// Parse a standalone type expression from source text.
#[crate::grows_stack]
pub(crate) fn parse_type(src: &str, fix: &FixityTable) -> Result<Type> {
    let tokens = crate::lexer::lex(src)?;
    parse_type_tokens(&tokens, fix)
}

/// Parse a field pack for native structural record construction.
pub(crate) fn parse_record_fields_tokens(
    tokens: &[Token],
    fix: &FixityTable,
) -> Result<(Option<Term>, Vec<RecordFieldInit>)> {
    let mut toks = tokens.to_vec();
    let span = toks
        .last()
        .map(|t| t.span)
        .unwrap_or(Span::new(0, 0));
    toks.push(Token {
        tok: Tok::Eof,
        span,
        virtual_: false,
    });
    let mut parser = Parser::new(&toks);
    let (mut spread, mut fields) = parser.parse_record_field_inits()?;
    parser.expect_eof()?;
    if let Some(s) = &mut spread {
        resolve_term(s, fix)?;
    }
    resolve_field_inits(&mut fields, fix)?;
    Ok((spread, fields))
}

/// Native declaration construction uses the ordinary record field grammar.
pub(crate) fn parse_record_declaration_fields_tokens(
    tokens: &[Token],
    fix: &FixityTable,
) -> Result<Vec<FieldDecl>> {
    let mut toks = tokens.to_vec();
    let span = toks.last().map(|t| t.span).unwrap_or(Span::new(0, 0));
    toks.push(Token { tok: Tok::Eof, span, virtual_: false });
    let mut parser = Parser::new(&toks);
    let mut fields = parser.parse_field_list("record fields", true)?;
    parser.expect_eof()?;
    resolve_field_decls(&mut fields, fix)?;
    Ok(fields)
}

#[crate::grows_stack]
fn resolve_equation(eq: &mut Equation, fix: &FixityTable) -> Result<()> {
    for p in &mut eq.pats { resolve_pat(p, fix)?; }
    for term in eq.terms_mut() { resolve_term(term, fix)?; }
    for l in &mut eq.locals {
        match l {
            LocalDecl::Eq { pats, body, .. } => {
                for p in pats { resolve_pat(p, fix)?; }
                resolve_term(body, fix)?;
            }
            LocalDecl::Bind { pat, body, .. }
            | LocalDecl::Lazy { pat, body, .. } => {
                resolve_pat(pat, fix)?;
                resolve_term(body, fix)?;
            }
            LocalDecl::Sig { ty, .. } => resolve_type(ty, fix)?,
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn resolve_term(t: &mut Term, fix: &FixityTable) -> Result<()> {
    match t {
        Term::App(f, args, _) => {
            resolve_term(f, fix)?;
            for a in args {
                resolve_term(a, fix)?;
            }
        }
        Term::Lam(pats, body, _) => {
            for p in pats { resolve_pat(p, fix)?; }
            resolve_term(body, fix)?;
        }
        Term::Let(decls, body, _) | Term::Letrec(decls, body, _) => {
            for l in decls {
                match l {
                    LocalDecl::Eq { pats, body, .. } => {
                        for p in pats { resolve_pat(p, fix)?; }
                        resolve_term(body, fix)?;
                    }
                    LocalDecl::Bind { pat, body, .. }
                    | LocalDecl::Lazy { pat, body, .. } => {
                        resolve_pat(pat, fix)?;
                        resolve_term(body, fix)?;
                    }
                    LocalDecl::Sig { ty, .. } => resolve_type(ty, fix)?,
                }
            }
            resolve_term(body, fix)?;
        }
        Term::If { cond, then, els, .. } => {
            resolve_term(cond, fix)?;
            resolve_term(then, fix)?;
            resolve_term(els, fix)?;
        }
        Term::Case(scrut, alts, _) => {
            resolve_term(scrut, fix)?;
            for alt in alts {
                match alt {
                    Alt::Arm(a) => {
                        resolve_pat(&mut a.pat, fix)?;
                        if let Some(g) = &mut a.guard {
                            resolve_term(g, fix)?;
                        }
                        resolve_term(&mut a.body, fix)?;
                    }
                    Alt::Splice(tm, _) => resolve_term(tm, fix)?,
                }
            }
        }
        Term::TryCatch { body, arms, .. } => {
            resolve_term(body, fix)?;
            for arm in arms {
                if let Some(ty) = &mut arm.error_ty {
                    resolve_type(ty, fix)?;
                }
                resolve_pat(&mut arm.pat, fix)?;
                if let Some(guard) = &mut arm.guard {
                    resolve_term(guard, fix)?;
                }
                resolve_term(&mut arm.body, fix)?;
            }
        }
        Term::Ann(e, ty, _) => {
            resolve_term(e, fix)?;
            resolve_type(ty, fix)?;
        }
        Term::Forget { atoms, value, .. } => {
            for a in atoms {
                resolve_type(a, fix)?;
            }
            resolve_term(value, fix)?;
        }
        Term::Narrow { value, target, witness, .. } => {
            resolve_term(value, fix)?;
            resolve_type(target, fix)?;
            resolve_term(witness, fix)?;
        }
        Term::Neg(e, _) => resolve_term(e, fix)?,
        Term::Tuple(items, _) | Term::List(items, _) => {
            for x in items {
                resolve_term(x, fix)?;
            }
        }
        Term::Range(start, step, end, _) => {
            resolve_term(start, fix)?;
            if let Some(x) = step {
                resolve_term(x, fix)?;
            }
            resolve_term(end, fix)?;
        }
        Term::Map(kvs, _) => {
            for (k, v) in kvs {
                resolve_term(k, fix)?;
                resolve_term(v, fix)?;
            }
        }
        Term::Proj(e, _, _) => resolve_term(e, fix)?,
        Term::ProjSplice { base, field_expr, .. } => {
            resolve_term(base, fix)?;
            resolve_term(field_expr, fix)?;
        }
        Term::Optic(segs, _) => resolve_optic_segs(segs, fix)?,
        Term::Record { spread, fields, .. } => {
            if let Some(s) = spread {
                resolve_term(s, fix)?;
            }
            resolve_field_inits(fields, fix)?;
        }
        Term::Do { stmts, .. } => {
            for s in stmts {
                match s {
                    DoStmt::Bind { pat, term, .. } => {
                        resolve_pat(pat, fix)?;
                        resolve_term(term, fix)?;
                    }
                    DoStmt::Using { pat, term, close, .. } => {
                        resolve_pat(pat, fix)?;
                        resolve_term(term, fix)?;
                        if let Some(close) = close { resolve_term(close, fix)?; }
                    }
                    DoStmt::Expr { term, .. } => {
                        resolve_term(term, fix)?
                    }
                    DoStmt::Splice { body, .. } => resolve_term(body, fix)?,
                    DoStmt::Let { decls, .. } => {
                        for decl in decls {
                            match decl {
                                LocalDecl::Eq { pats, body, .. } => {
                                    for p in pats { resolve_pat(p, fix)?; }
                                    resolve_term(body, fix)?;
                                }
                                LocalDecl::Bind { pat, body, .. }
                                | LocalDecl::Lazy { pat, body, .. } => {
                                    resolve_pat(pat, fix)?;
                                    resolve_term(body, fix)?;
                                }
                                LocalDecl::Sig { ty, .. } => resolve_type(ty, fix)?,
                            }
                        }
                    }
                }
            }
        }
        Term::Handle(e, h, _) => {
            resolve_term(e, fix)?;
            resolve_term(h, fix)?;
        }
        Term::Handler(hx) => {
            if let Some(ty) = &mut hx.type_arg {
                resolve_type(ty, fix)?;
            }
            if let Some((ret_pat, ret_body)) = &mut hx.ret_clause {
                resolve_pat(ret_pat, fix)?;
                resolve_term(ret_body, fix)?;
            }
            for c in &mut hx.clauses {
                for p in &mut c.pats {
                    resolve_pat(p, fix)?;
                }
                resolve_term(&mut c.body, fix)?;
            }
        }
        Term::With { value, body, .. } => {
            resolve_term(value, fix)?;
            resolve_term(body, fix)?;
        }
        Term::WithRepr { ty, body, .. } => {
            resolve_type(ty, fix)?;
            resolve_term(body, fix)?;
        }
        Term::TypeApp(head, arg, _) => {
            resolve_term(head, fix)?;
            if let TypeArg::Ty(ty) = arg {
                resolve_type(ty, fix)?;
            }
        }
        Term::CapApply { head, supplies, .. } => {
            resolve_term(head, fix)?;
            for (_, x) in supplies {
                if let Some(tm) = x.as_term_mut() {
                    resolve_term(tm, fix)?;
                }
                if let Some(ty) = x.as_type_mut() {
                    resolve_type(ty, fix)?;
                }
            }
        }
        Term::SeqOp(_, _) => {}
        Term::CpsWrap(body, _) | Term::Quote { body, .. } => resolve_term(body, fix)?,
        Term::QuoteBlock { body, .. } => match body {
            QuoteBody::Decls(decls) => {
                for d in decls {
                    resolve_module_decl(d, fix)?;
                }
            }
            QuoteBody::Type(ty) => resolve_type(ty, fix)?,
            QuoteBody::Instance(inst) => resolve_inst_decl(inst, fix)?,
            QuoteBody::Value(tm) => resolve_term(tm, fix)?,
        },
        Term::TableQuery { kind, .. } => match kind {
            TableQueryKind::Keyed(fields) => resolve_field_inits(fields, fix)?,
            TableQueryKind::LatticeIndex(keys) => {
                for k in keys {
                    resolve_term(k, fix)?;
                }
            }
        },
        Term::Splice { body, .. } => resolve_term(body, fix)?,
        Term::MacroCall { .. }
        | Term::SpliceHole { .. }
        | Term::Str(_, _) | Term::Bytes(..)
        | Term::Char(_, _)
        | Term::Sym(_, _)
        | Term::Unit(_)
        | Term::Hole(_)
        | Term::Var(_)
        | Term::Con(_)
        | Term::Int(_, _)
        | Term::Float(_, _) => {}
        Term::Infix(_, _, _) => {
            let (terms, ops, span) = match std::mem::replace(t, Term::Unit(Span::new(0, 0))) {
                Term::Infix(terms, ops, span) => (terms, ops, span),
                _ => unreachable!(),
            };
            let mut terms = terms;
            for x in &mut terms {
                resolve_term(x, fix)?;
            }
            *t = resolve_chain(terms, ops, span, fix)?;
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn op_fixity(op: &Name, fix: &FixityTable) -> Result<(i8, Assoc)> {
    if op.text == "$" {
        // Reserved right-associative application, looser than every ordinary
        // operator; no declaration is needed or consulted.
        return Ok((-1, Assoc::Right));
    }
    match fix.get(&op.text) {
        Some((assoc, prec)) => Ok((prec as i8, assoc)),
        None => Err(Error::at(
            op.span,
            format!(
                "there is no fixity declared for the operator `{}`, and there is no default for an undeclared operator",
                op.text
            ),
        )),
    }
}

#[crate::grows_stack]
fn reduce(vals: &mut Vec<Term>, op: Name, span: Span) -> Result<()> {
    let rhs = vals.pop().expect("right operand");
    if vals.is_empty() {
        return Err(Error::at(span, "malformed infix chain"));
    }
    let lhs = vals.pop().expect("left operand");
    let t = if op.text == "$" {
        // `$` is juxtaposition with a looser precedence, so `f a $ b` is
        // `f a b`: one application spine, not a nested application of a
        // partial application. Callers read arity off that spine.
        match lhs {
            Term::App(head, mut args, _) => {
                args.push(rhs);
                Term::App(head, args, span)
            }
            lhs => Term::App(Box::new(lhs), vec![rhs], span),
        }
    } else if op.text == "&&" || op.text == "||" {
        // Infix `&&`/`||` become `if` (primitive types specification, section 6).
        let bool_con = |text: &str| {
            Term::Con(ConPath {
                segments: vec![Name::new(text, span)],
            })
        };
        let if_term = |cond: Term, then: Term, els: Term| Term::If {
            cond: Box::new(cond),
            then: Box::new(then),
            els: Box::new(els),
            cond_attrs: crate::core::CompactVec::new(),
            then_attrs: crate::core::CompactVec::new(),
            else_attrs: crate::core::CompactVec::new(),
            span,
        };
        if op.text == "&&" {
            if_term(lhs, rhs, bool_con("False"))
        } else {
            if_term(lhs, bool_con("True"), rhs)
        }
    } else {
        let f = Term::Var(VarPath { quals: Vec::new(), name: op });
        Term::App(Box::new(f), vec![lhs, rhs], span)
    };
    vals.push(t);
    Ok(())
}

#[crate::grows_stack]
fn resolve_chain(
    terms: Vec<Term>,
    ops: Vec<Name>,
    span: Span,
    fix: &FixityTable,
) -> Result<Term> {
    let mut vals: Vec<Term> = Vec::with_capacity(terms.len());
    let mut ostack: Vec<(Name, i8, Assoc)> = Vec::new();
    let mut ts = terms.into_iter();
    vals.push(ts.next().expect("nonempty chain"));
    for (op, term) in ops.into_iter().zip(ts) {
        let (prec, assoc) = op_fixity(&op, fix)?;
        loop {
            let pop = match ostack.last() {
                None => false,
                Some((top, top_prec, top_assoc)) => {
                    if *top_prec > prec {
                        true
                    } else if *top_prec < prec {
                        false
                    } else {
                        match (*top_assoc, assoc) {
                            (Assoc::Left, Assoc::Left) => true,
                            (Assoc::Right, Assoc::Right) => false,
                            (Assoc::None, _) | (_, Assoc::None) => {
                                return Err(Error::at(
                                    op.span,
                                    format!(
                                        "the non-associative operator `{}` cannot be chained at precedence {prec}; add parentheses",
                                        if top_assoc == &Assoc::None { &top.text } else { &op.text }
                                    ),
                                ))
                            }
                            _ => {
                                return Err(Error::at(
                                    op.span,
                                    format!(
                                        "the operators `{}` and `{}` at equal precedence {prec} have incompatible associativity; add parentheses",
                                        top.text, op.text
                                    ),
                                ))
                            }
                        }
                    }
                }
            };
            if !pop {
                break;
            }
            let (top, _, _) = ostack.pop().expect("operator");
            reduce(&mut vals, top, span)?;
        }
        ostack.push((op, prec, assoc));
        vals.push(term);
    }
    while let Some((op, _, _)) = ostack.pop() {
        reduce(&mut vals, op, span)?;
    }
    if vals.len() != 1 {
        return Err(Error::at(span, "malformed infix chain"));
    }
    Ok(vals.pop().expect("one result"))
}

// ------------------------------------------------- type-level fixity

#[crate::grows_stack]
fn reduce_ty(vals: &mut Vec<Type>, op: Name, span: Span) -> Result<()> {
    let rhs = vals.pop().expect("right operand");
    if vals.is_empty() {
        return Err(Error::at(span, "malformed infix chain"));
    }
    let lhs = vals.pop().expect("left operand");
    let t = if op.text == "$" {
        Type::App(Box::new(lhs), Box::new(rhs), span)
    } else if op.text == "^" {
        if let Type::Num(ref exp_str, _) = rhs {
            let exp: usize = exp_str.parse().map_err(|_| {
                Error::at(op.span, "type-level exponent `^` must be an integer literal in 0..=16")
            })?;
            if exp == 0 {
                Type::Num("1".into(), span)
            } else if exp <= 16 {
                let mut acc = lhs.clone();
                for _ in 1..exp {
                    let f = Type::Var(Name::new("*", op.span), op.span);
                    acc = Type::App(
                        Box::new(Type::App(Box::new(f), Box::new(acc), span)),
                        Box::new(lhs.clone()),
                        span,
                    );
                }
                acc
            } else {
                return Err(Error::at(op.span, "type-level exponent `^` must be an integer literal in 0..=16"));
            }
        } else {
            return Err(Error::at(op.span, "type-level exponent `^` requires a non-negative integer literal exponent"));
        }
    } else if op.text == "%|" {
        let k_name = Name::new("_k", op.span);
        let int_ty = Type::Con(ConPath { segments: vec![Name::new("Int", op.span)] }, op.span);
        let mul = Type::App(
            Box::new(Type::App(
                Box::new(Type::Var(Name::new("*", op.span), op.span)),
                Box::new(lhs),
                span,
            )),
            Box::new(Type::Var(k_name.clone(), op.span)),
            span,
        );
        let eq = Type::App(
            Box::new(Type::App(
                Box::new(Type::Var(Name::new("==", op.span), op.span)),
                Box::new(rhs),
                span,
            )),
            Box::new(mul),
            span,
        );
        Type::Exists(k_name, Box::new(int_ty), Box::new(eq), span)
    } else if op.text == "#" {
        let f = Type::Con(
            ConPath {
                segments: vec![Name::new("Apart", op.span)],
            },
            op.span,
        );
        Type::App(
            Box::new(Type::App(Box::new(f), Box::new(lhs), span)),
            Box::new(rhs),
            span,
        )
    } else {
        let f = Type::Var(op.clone(), op.span);
        Type::App(
            Box::new(Type::App(Box::new(f), Box::new(lhs), span)),
            Box::new(rhs),
            span,
        )
    };
    vals.push(t);
    Ok(())
}

/// Fixity of a type-level operator: the module's fixity table when the
/// operator is declared, and reserved defaults for the compiler's index
/// vocabulary (`+ - *` and the comparisons) otherwise (decision D34: a
/// refinement like `length bytes <= limit` needs no fixity declaration;
/// these spellings mean the mathematical operations in index position).
#[crate::grows_stack]
fn type_op_fixity(op: &Name, fix: &FixityTable) -> Result<(i8, Assoc)> {
    if op.text == "^" {
        return Ok((10, Assoc::Right));
    }
    if op.text == "%|" || op.text == "#" {
        return Ok((4, Assoc::None));
    }
    if let Some((assoc, prec)) = fix.get(&op.text) {
        return Ok((prec as i8, assoc));
    }
    Ok(match op.text.as_str() {
        "^" => (8, Assoc::Right),
        "*" => (7, Assoc::Left),
        "+" | "-" => (6, Assoc::Left),
        "<" | "<=" | ">" | ">=" | "==" | "=" | "/=" | "!=" | "%|" | "#" => (4, Assoc::None),
        "&&" => (3, Assoc::Right),
        "||" => (2, Assoc::Right),
        "==>" => (1, Assoc::Right),
        "<->" => (0, Assoc::Right),
        "$" => (-1, Assoc::Right),
        _ => {
            return Err(Error::at(
                op.span,
                format!(
                    "there is no fixity declared for the operator `{}`, and there is no default for an undeclared operator",
                    op.text
                ),
            ))
        }
    })
}

/// Resolve a type-level infix chain with the same fixity rules as terms.
#[crate::grows_stack]
fn resolve_type_chain(
    terms: Vec<Type>,
    ops: Vec<Name>,
    span: Span,
    fix: &FixityTable,
) -> Result<Type> {
    let mut vals: Vec<Type> = Vec::with_capacity(terms.len());
    let mut ostack: Vec<(Name, i8, Assoc)> = Vec::new();
    let mut ts = terms.into_iter();
    vals.push(ts.next().expect("nonempty chain"));
    for (op, term) in ops.into_iter().zip(ts) {
        let (prec, assoc) = type_op_fixity(&op, fix)?;
        loop {
            let pop = match ostack.last() {
                None => false,
                Some((top, top_prec, top_assoc)) => {
                    if *top_prec > prec {
                        true
                    } else if *top_prec < prec {
                        false
                    } else {
                        match (*top_assoc, assoc) {
                            (Assoc::Left, Assoc::Left) => true,
                            (Assoc::Right, Assoc::Right) => false,
                            _ => {
                                return Err(Error::at(
                                    op.span,
                                    format!(
                                        "the operators `{}` and `{}` at equal precedence {prec} have incompatible associativity; add parentheses",
                                        top.text, op.text
                                    ),
                                ))
                            }
                        }
                    }
                }
            };
            if !pop {
                break;
            }
            let (top, _, _) = ostack.pop().expect("operator");
            reduce_ty(&mut vals, top, span)?;
        }
        ostack.push((op, prec, assoc));
        vals.push(term);
    }
    while let Some((op, _, _)) = ostack.pop() {
        reduce_ty(&mut vals, op, span)?;
    }
    if vals.len() != 1 {
        return Err(Error::at(span, "malformed infix chain"));
    }
    Ok(vals.pop().expect("one result"))
}

/// Fixity resolution over the type grammar: type-level infix chains are
/// resolved into `App` spines over the operator names, and nested types
/// are walked.
#[crate::grows_stack]
fn resolve_type(t: &mut Type, fix: &FixityTable) -> Result<()> {
    match t {
        Type::Named(app, _) => {
            for (_, value) in &mut app.fields { resolve_type(value, fix)?; }
        }
        Type::Elaborated(_, _) | Type::IndexOperand(..) | Type::Con(_, _) | Type::Var(_, _) | Type::Unit(_) | Type::Num(_, _) | Type::StrLit(_, _) => {}
        Type::Lam(_, b, _) => resolve_type(b, fix)?,
        Type::App(f, a, _) | Type::IndexAnnotated(f, a, _) => {
            resolve_type(f, fix)?;
            resolve_type(a, fix)?;
        }
        Type::Via(f, _, _) | Type::Proj(f, _, _) => resolve_type(f, fix)?,
        Type::Comp(row, body, _) => {
            for ty_opt in &mut row.label_tys {
                if let Some(ty) = ty_opt {
                    resolve_type(ty, fix)?;
                }
            }
            resolve_type(body, fix)?;
        }
        Type::Fun { arg, res, .. } => {
            resolve_type(arg, fix)?;
            resolve_type(res, fix)?;
        }
        Type::Forall(binders, body, _) => {
            for b in binders {
                if let Some(ann) = &mut b.ann {
                    resolve_type(ann, fix)?;
                }
            }
            resolve_type(body, fix)?;
        }
        Type::Constraint(cs, body, _) => {
            for c in cs {
                match c {
                    Oblig::Class(c) => {
                        for a in &mut c.args {
                            resolve_type(a, fix)?;
                        }
                    }
                    Oblig::Pred(t) => resolve_type(t, fix)?,
                    Oblig::Preserves { pred, .. } => resolve_type(pred, fix)?,
                    Oblig::Splice(tm, _) => resolve_term(tm, fix)?,
                }
            }
            resolve_type(body, fix)?;
        }
        Type::SpliceConstraint(cs_tm, body, _) => {
            resolve_term(cs_tm, fix)?;
            resolve_type(body, fix)?;
        }
        Type::Splice(tm, _) => resolve_term(tm, fix)?,
        Type::DepFun(_, ann, _, res, _) => {
            resolve_type(ann, fix)?;
            resolve_type(res, fix)?;
        }
        Type::Refine { base, pred, .. } => {
            resolve_type(base, fix)?;
            resolve_type(pred, fix)?;
        }
        Type::Sigma(_, ann, body, _) | Type::Exists(_, ann, body, _) => {
            resolve_type(ann, fix)?;
            resolve_type(body, fix)?;
        }
        Type::Tuple(items, _) | Type::List(items, _) => {
            for i in items {
                resolve_type(i, fix)?;
            }
        }
        Type::Infix(_, _, _) => {
            let (terms, ops, span) = match std::mem::replace(t, Type::Unit(Span::new(0, 0)))
            {
                Type::Infix(terms, ops, span) => (terms, ops, span),
                _ => unreachable!(),
            };
            let mut terms = terms;
            for x in &mut terms {
                resolve_type(x, fix)?;
            }
            *t = resolve_type_chain(terms, ops, span, fix)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[crate::grows_stack]
    fn parse(src: &str) -> Result<ParsedModule> {
        let toks = crate::lexer::lex(src)?;
        let toks = crate::layout::layout(toks)?;
        parse_module(&toks, &FixityTable::new())
    }

    #[crate::grows_stack]
    fn ok(src: &str) -> ParsedModule {
        parse(src).expect("parse should succeed")
    }

    #[crate::grows_stack]
    fn err(src: &str) -> String {
        parse(src).expect_err("parse should fail").message
    }

    fn eq_body<'a>(m: &'a Module, name: &str) -> &'a Term {
        for d in &m.decls {
            if let Decl::Equation { eq, .. } = d {
                if eq.name.text == name {
                    return &eq.body;
                }
            }
        }
        panic!("no equation named {name}");
    }

    fn sig_ty<'a>(m: &'a Module, name: &str) -> &'a Type {
        for d in &m.decls {
            if let Decl::ValueSig { name: n, ty, .. } = d {
                if n.text == name {
                    return ty;
                }
            }
        }
        panic!("no signature named {name}");
    }

    fn app(t: &Term) -> (&Term, &[Term]) {
        match t {
            Term::App(f, args, _) => (f, args),
            other => panic!("not an application: {other:?}"),
        }
    }

    fn var(t: &Term) -> &str {
        match t {
            Term::Var(p) => &p.name.text,
            other => panic!("not a variable: {other:?}"),
        }
    }

    fn int(t: &Term) -> i64 {
        match t {
            Term::Int(v, _) => v.parse().unwrap(),
            other => panic!("not an integer: {other:?}"),
        }
    }

    #[test]
    fn parses_every_declaration_form() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "parses_every_declaration_form"),
        );
        let m = &p.module;
        assert_eq!(m.name.text, "");
        assert_eq!(m.imports.len(), 2);
        assert_eq!(m.imports[0].path.parts(), vec!["prelude"]);
        assert_eq!(m.imports[1].path.parts(), vec!["data", "list"]);
        assert_eq!(m.imports[1].alias.as_ref().unwrap().text, "list");
        assert_eq!(m.decls.len(), 15);

        let data = m
            .decls
            .iter()
            .find_map(|d| match d {
                Decl::Data(x) => Some(x),
                _ => None,
            })
            .expect("data decl");
        assert_eq!(data.name.text, "Option");
        assert_eq!(data.params.len(), 1);
        assert_eq!(data.params[0].name.text, "a");
        assert_eq!(data.ctors().len(), 2);
        assert_eq!(data.ctors()[0].name.text, "None");
        assert!(matches!(data.ctors()[1].ty, Type::Fun { .. }));

        let sig = m
            .decls
            .iter()
            .find_map(|d| match d {
                Decl::Signature(x) => Some(x),
                _ => None,
            })
            .expect("signature decl");
        assert_eq!(sig.name.text, "Eq");
        assert_eq!(sig.params[0].name.text, "a");
        assert_eq!(sig.methods.len(), 2);
        assert_eq!(sig.methods[1].0.text, "/=");

        let inst = m
            .decls
            .iter()
            .find_map(|d| match d {
                Decl::Instance(x) => Some(x),
                _ => None,
            })
            .expect("instance decl");
        assert!(!inst.named);
        assert!(inst.name.is_none());
        assert_eq!(inst.ctx.len(), 1);
        match &inst.ctx[0] {
            Oblig::Class(c) => {
                assert!(c.name.is_none());
                assert_eq!(c.class.parts(), vec!["Eq"]);
            }
            other => panic!("expected a class constraint, got {other:?}"),
        }
        assert!(matches!(inst.target, Type::App(_, _, _)));
        assert_eq!(inst.methods.len(), 1);

        match &m.decls[7] {
            Decl::ValueSig { name, modifier, .. } => {
                assert_eq!(name.text, "thm");
                assert_eq!(modifier.as_ref().unwrap().text, "proof");
            }
            other => panic!("expected a value signature, got {other:?}"),
        }

        let f = m
            .decls
            .iter()
            .find_map(|d| match d {
                Decl::Foreign(x) if x.is_import => Some(x),
                _ => None,
            })
            .expect(crate::cinch_corpus::source("src_parser", "parses_every_declaration_form_2"));
        assert_eq!(f.abi, "ccall");
        assert_eq!(f.symbol, "sin");
        assert_eq!(f.name.text, "sinF");

        assert_eq!(p.fixities.get("+"), Some((Assoc::Left, 6)));
        assert_eq!(p.fixities.get("&&"), Some((Assoc::Right, 5)));
    }

    #[test]
    fn precedence_and_order_independence() {
        let p = ok("f = 1 + 2 * 3\ninfixl 6 +\ninfixl 7 *\n(+) x y = x\n(*) x y = x\n");
        let (f, args) = app(eq_body(&p.module, "f"));
        assert_eq!(var(f), "+");
        assert_eq!(int(&args[0]), 1);
        let (g, gargs) = app(&args[1]);
        assert_eq!(var(g), "*");
        assert_eq!(int(&gargs[0]), 2);
        assert_eq!(int(&gargs[1]), 3);
    }

    #[test]
    fn left_associativity() {
        let p = ok("infixl 6 -\nf = 1 - 2 - 3\n(-) x y = x\n");
        let (f, args) = app(eq_body(&p.module, "f"));
        assert_eq!(var(f), "-");
        assert_eq!(int(&args[1]), 3);
        let (g, gargs) = app(&args[0]);
        assert_eq!(var(g), "-");
        assert_eq!(int(&gargs[0]), 1);
        assert_eq!(int(&gargs[1]), 2);
    }

    #[test]
    fn right_associativity() {
        let p = ok("infixr 6 ^\nf = 1 ^ 2 ^ 3\n(^) x y = x\n");
        let (f, args) = app(eq_body(&p.module, "f"));
        assert_eq!(var(f), "^");
        assert_eq!(int(&args[0]), 1);
        let (g, gargs) = app(&args[1]);
        assert_eq!(var(g), "^");
        assert_eq!(int(&gargs[0]), 2);
        assert_eq!(int(&gargs[1]), 3);
    }

    #[test]
    fn non_associative_chain_is_rejected() {
        let e = err("infix 4 ==\nf = 1 == 2 == 3\n(==) x y = x\n");
        assert!(e.contains("cannot be chained"), "{e}");
    }

    #[test]
    fn mixed_associativity_at_equal_precedence_is_rejected() {
        let e = err("infixl 6 +\ninfixr 6 ^\nf = 1 + 2 ^ 3\n(+) x y = x\n(^) x y = x\n");
        assert!(e.contains("incompatible associativity"), "{e}");
    }

    #[test]
    fn undeclared_operator_is_rejected() {
        let e = err("f = 1 + 2\n");
        assert!(e.contains("no default for an undeclared operator"), "{e}");
    }

    #[test]
    fn dollar_is_right_associative_application() {
        let p = ok("f = g $ h $ x\n");
        let (f, args) = app(eq_body(&p.module, "f"));
        assert_eq!(var(f), "g");
        let (g, gargs) = app(&args[0]);
        assert_eq!(var(g), "h");
        assert_eq!(var(&gargs[0]), "x");
    }

    #[test]
    fn dollar_is_looser_than_infix_operators() {
        // `$` adds its right operand to the left operand's application
        // spine (`p + q $ x` is `(+) p q x`), which is what an arity
        // check sees.
        let p = ok("infixl 6 +\nf = p + q $ x\n(+) a b = a\n");
        let (f, args) = app(eq_body(&p.module, "f"));
        assert_eq!(var(f), "+");
        assert_eq!(args.len(), 3);
        assert_eq!(var(&args[0]), "p");
        assert_eq!(var(&args[1]), "q");
        assert_eq!(var(&args[2]), "x");
    }

    #[test]
    fn dollar_extends_the_application_spine() {
        let p = ok("f = g a $ b\n");
        let (f, args) = app(eq_body(&p.module, "f"));
        assert_eq!(var(f), "g");
        assert_eq!(args.len(), 2);
        assert_eq!(var(&args[0]), "a");
        assert_eq!(var(&args[1]), "b");
    }

    #[test]
    fn dollar_takes_a_full_term_on_the_right() {
        let p = ok("f = g $ \\x -> x\n");
        let (f, args) = app(eq_body(&p.module, "f"));
        assert_eq!(var(f), "g");
        assert!(matches!(&args[0], Term::Lam(pats, _, _) if pats.len() == 1));
    }

    #[test]
    fn lambda_let_if_case_and_ascription_terms() {
        let p = ok(
            "f = \\x y -> x\n\
             g = let x = 1 in x\n\
             h = if c then 1 else 2\n\
             k = case v of\n\
             \x20 A -> 1\n\
             \x20 B | guard v -> 2\n\
             \x20 _ -> 3\n\
             m = e: Int\n",
        );
        let m = &p.module;
        match eq_body(m, "f") {
            Term::Lam(pats, body, _) => {
                assert_eq!(pats.len(), 2);
                assert!(matches!(body.as_ref(), Term::Var(_)));
            }
            other => panic!("expected a lambda, got {other:?}"),
        }
        match eq_body(m, "g") {
            Term::Let(decls, body, _) => {
                assert_eq!(decls.len(), 1);
                assert!(matches!(
                    &decls[0],
                    LocalDecl::Eq { name, pats, .. }
                        if name.text == "x" && pats.is_empty()
                ));
                assert!(matches!(body.as_ref(), Term::Var(_)));
            }
            other => panic!("expected a let, got {other:?}"),
        }
        assert!(matches!(eq_body(m, "h"), Term::If { .. }));
        match eq_body(m, "k") {
            Term::Case(scrut, alts, _) => {
                assert!(matches!(scrut.as_ref(), Term::Var(_)));
                assert_eq!(alts.len(), 3);
                assert!(alts[0].as_arm().unwrap().guard.is_none());
                assert!(alts[1].as_arm().unwrap().guard.is_some());
                assert!(matches!(alts[2].as_arm().unwrap().pat, Pat::Wild(_)));
            }
            other => panic!("expected a case, got {other:?}"),
        }
        match eq_body(m, "m") {
            Term::Ann(e, ty, _) => {
                assert!(matches!(e.as_ref(), Term::Var(_)));
                assert!(matches!(ty.as_ref(), Type::Con(_, _)));
            }
            other => panic!("expected an annotation, got {other:?}"),
        }
    }

    #[test]
    fn memo_bindings_parse_and_tilde_stays_reserved_elsewhere() {
        let p = ok("f x = y\n  where ~y = x\n");
        let locals = p
            .module
            .decls
            .iter()
            .find_map(|d| match d {
                Decl::Equation { eq, .. } if eq.name.text == "f" => Some(eq.locals.clone()),
                _ => None,
            })
            .expect("equation f");
        assert!(
            matches!(locals.as_slice(), [LocalDecl::Lazy { .. }]),
            "expected one memo binding, got {locals:?}"
        );
        assert!(err("f ~x = x\n").contains("irrefutable"));
        assert!(err(crate::cinch_corpus::source("src_parser", "memo_bindings_parse_and_tilde_stays_reserved_elsewhere")).contains("memo"));
    }

    #[test]
    fn effect_rows_and_comp_types_parse() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "effect_rows_and_comp_types_parse"),
        );
        match &p.module.decls[0] {
            Decl::ValueSig { ty, .. } => match ty {
                Type::Forall(_, body, _) => match body.as_ref() {
                    Type::Fun { arg, res, .. } => {
                        assert!(matches!(arg.as_ref(), Type::App(_, _, _)));
                        match res.as_ref() {
                            Type::Comp(eff, _, _) => {
                                assert_eq!(eff.labels.len(), 1);
                                assert_eq!(eff.labels[0].0.parts(), vec!["Eval"]);
                                assert_eq!(eff.labels[0].1.len(), 1);
                                assert_eq!(eff.tails[0].text, "e");
                            }
                            other => panic!("expected Comp type, got {other:?}"),
                        }
                    }
                    other => panic!("expected an arrow, got {other:?}"),
                },
                other => panic!("expected a forall, got {other:?}"),
            },
            other => panic!("expected a signature, got {other:?}"),
        }
    }

    #[test]
    fn local_blocks_hold_sigs_equations_and_pattern_bindings() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "local_blocks_hold_sigs_equations_and_pattern_bindings"),
        );
        let eqs: Vec<&Equation> = p
            .module
            .decls
            .iter()
            .filter_map(|d| match d {
                Decl::Equation { eq, .. } => Some(eq.as_ref()),
                _ => None,
            })
            .collect();
        assert_eq!(eqs.len(), 1);
        let eq = eqs[0];
        assert_eq!(eq.name.text, "f");
        assert_eq!(eq.pats.len(), 1);
        assert_eq!(eq.locals.len(), 4);
        assert!(matches!(&eq.locals[0], LocalDecl::Eq { name, .. } if name.text == "y"));
        assert!(matches!(
            &eq.locals[1],
            LocalDecl::Bind { pat: Pat::Con(p, args, _), .. }
                if p.parts() == vec!["Just"] && args.len() == 1
        ));
        assert!(matches!(&eq.locals[2], LocalDecl::Sig { name, .. } if name.text == "w"));
    }

    #[test]
    fn forall_arrow_constraints_and_dependent_types() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "forall_arrow_constraints_and_dependent_types"),
        );
        let m = &p.module;
        match sig_ty(m, "sigA") {
            Type::Forall(binders, body, _) => {
                assert_eq!(binders.len(), 3);
                assert!(binders[0].ann.is_none() && !binders[0].is_inferred());
                assert!(binders[1].ann.is_some());
                assert!(binders[2].is_inferred());
                assert!(matches!(body.as_ref(), Type::Fun { .. }));
            }
            other => panic!("expected a forall, got {other:?}"),
        }
        match sig_ty(m, "sigB") {
            Type::DepFun(name, ann, _, res, _) => {
                assert_eq!(name.text, "x");
                assert!(matches!(ann.as_ref(), Type::Con(_, _)));
                assert!(matches!(res.as_ref(), Type::Con(_, _)));
            }
            other => panic!("expected a dependent function, got {other:?}"),
        }
        match sig_ty(m, "sigC") {
            Type::Fun { mult, res, .. } => {
                assert_eq!(mult.as_ref().unwrap().text, "%1");
                match res.as_ref() {
                    Type::Comp(eff, _, _) => {
                        assert_eq!(eff.labels[0].0.parts(), vec!["IO"]);
                        assert_eq!(eff.tails[0].text, "e");
                    }
                    other => panic!("expected Comp return, got {other:?}"),
                }
            }
            other => panic!("expected a function type, got {other:?}"),
        }
        match sig_ty(m, "sigD") {
            Type::Constraint(cs, body, _) => {
                assert_eq!(cs.len(), 1);
                match &cs[0] {
                    Oblig::Class(c) => {
                        assert_eq!(c.name.as_ref().unwrap().text, "d");
                        assert_eq!(c.class.parts(), vec!["Show"]);
                        assert_eq!(c.args.len(), 1);
                    }
                    other => panic!("expected a class constraint, got {other:?}"),
                }
                assert!(matches!(body.as_ref(), Type::Fun { .. }));
            }
            other => panic!("expected a constraint type, got {other:?}"),
        }
        match sig_ty(m, "sigD2") {
            Type::Constraint(cs, _, _) => match &cs[0] {
                Oblig::Class(c) => {
                    assert!(c.name.is_none());
                    assert_eq!(c.class.parts(), vec!["Show"]);
                }
                other => panic!("expected unnamed class constraint, got {other:?}"),
            },
            other => panic!("expected a constraint type, got {other:?}"),
        }
        match sig_ty(m, "sigE") {
            Type::Sigma(name, ann, body, _) => {
                assert_eq!(name.text, "n");
                assert!(matches!(ann.as_ref(), Type::Con(_, _)));
                assert!(matches!(body.as_ref(), Type::App(_, _, _)));
            }
            other => panic!("expected a Sigma type, got {other:?}"),
        }
        match sig_ty(m, "sigF") {
            Type::Fun { arg, .. } => {
                assert!(matches!(arg.as_ref(), Type::Refine { binder, .. } if binder.text == "n"));
            }
            other => panic!("expected a refinement domain, got {other:?}"),
        }
    }

    #[test]
    fn application_spine_and_operator_values() {
        let p = ok("f = g x y\nh = (+)\n");
        let (f, args) = app(eq_body(&p.module, "f"));
        assert_eq!(var(f), "g");
        assert_eq!(args.len(), 2);
        assert_eq!(var(eq_body(&p.module, "h")), "+");
    }

    #[test]
    fn not_supported_declarations_are_named() {
        let e = err(crate::cinch_corpus::source("src_parser", "not_supported_declarations_are_named"));
        assert!(e.contains("effect parameters must have kind `Region` or `Type`"), "{e}");
    }

    #[test]
    fn codata_declarations_parse_observations() {
        let p = ok(
            "codata Stream (a: Type) = {\n  head: a,\n  tail: Later (Stream a),\n}\n",
        );
        match &p.module.decls[0] {
            Decl::Codata(r) => {
                assert_eq!(r.name.text, "Stream");
                let names: Vec<&str> = r
                    .fields
                    .iter()
                    .filter_map(|f| f.as_field().map(|fi| fi.name.text.as_str()))
                    .collect();
                assert_eq!(names, vec!["head", "tail"]);
                assert!(r.fields.iter().all(|f| !f.as_field().unwrap().erased));
            }
            other => panic!("expected a codata declaration, got {other:?}"),
        }
        let e = err("codata C = { erased x: Int }\n");
        assert!(e.contains("erased"), "{e}");
    }

    #[test]
    fn unified_data_records_adts_gadts_and_erased_fields_parse() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "unified_data_records_adts_gadts_and_erased_fields_parse"),
        );
        match &p.module.decls[0] {
            Decl::Data(d) => match &d.body {
                DataBody::Record { ctor, fields } => {
                    assert!(ctor.is_none());
                    let names: Vec<&str> = fields
                        .iter()
                        .map(|f| f.as_field().unwrap().name.text.as_str())
                        .collect();
                    assert_eq!(names, vec!["x", "y"]);
                }
                other => panic!("expected record body, got {other:?}"),
            },
            other => panic!("expected data, got {other:?}"),
        }
        match &p.module.decls[1] {
            Decl::Data(d) => match &d.body {
                DataBody::Record { ctor, fields } => {
                    assert_eq!(ctor.as_ref().unwrap().text, "MkBounded");
                    let erased: Vec<bool> =
                        fields.iter().map(|f| f.as_field().unwrap().erased).collect();
                    assert_eq!(erased, vec![false, true]);
                }
                other => panic!("expected record body, got {other:?}"),
            },
            other => panic!("expected data, got {other:?}"),
        }
        match &p.module.decls[2] {
            Decl::Data(d) => assert!(matches!(&d.body, DataBody::Ctors(cs) if cs.is_empty())),
            other => panic!("expected empty data, got {other:?}"),
        }
        match &p.module.decls[3] {
            Decl::Data(d) => {
                assert!(matches!(&d.body, DataBody::Record { ctor: None, fields } if fields.is_empty()))
            }
            other => panic!("expected marker unit data, got {other:?}"),
        }
        match &p.module.decls[4] {
            Decl::Data(d) => assert_eq!(d.ctors().len(), 2),
            other => panic!("expected GADT data, got {other:?}"),
        }
    }

    #[test]
    fn not_supported_terms_are_named() {
        let p = ok("f = 1.5\n");
        match eq_body(&p.module, "f") {
            Term::Float(v, _) => assert_eq!(v, "1.5"),
            other => panic!("expected a float literal, got {other:?}"),
        }
        let e = err("f = m ! x\n");
        assert!(e.contains("needs a balanced token tree"), "{e}");
        let p = ok("f = m! x\n");
        match eq_body(&p.module, "f") {
            Term::App(head, args, _) => {
                let Term::Var(path) = &**head else { panic!("expected a variable head") };
                assert_eq!(path.name.text, "m!");
                assert_eq!(args.len(), 1);
            }
            other => panic!("expected an application, got {other:?}"),
        }
    }

    #[test]
    fn meta_and_quotation_forms_parse() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "meta_and_quotation_forms_parse"),
        );
        let m = &p.module;
        let gen = m
            .decls
            .iter()
            .find_map(|d| match d {
                Decl::Meta(MetaDecl::FnEq { eq }) if eq.name.text == "gen-decls" => Some(&eq.body),
                _ => None,
            })
            .expect("gen-decls");
        match gen {
            Term::QuoteBlock { kind: QuoteKind::Decls, body: QuoteBody::Decls(decls), .. } => {
                assert_eq!(decls.len(), 2);
                assert!(matches!(decls[0], Decl::Attributed { .. }));
            }
            other => panic!("expected QuoteBlock Decls, got {other:?}"),
        }
        let beq = m
            .decls
            .iter()
            .find_map(|d| match d {
                Decl::Meta(MetaDecl::FnEq { eq }) if eq.name.text == "build-eq" => Some(&eq.body),
                _ => None,
            })
            .expect("build-eq");
        assert!(matches!(
            beq,
            Term::QuoteBlock { kind: QuoteKind::Instance, .. }
        ));
        match eq_body(m, "main") {
            Term::MacroCall { path, args, .. } => {
                assert_eq!(path.name.text, "decorate");
                assert_eq!(args.arg_groups().len(), 1);
            }
            other => panic!("expected a macro call, got {other:?}"),
        }
    }

    #[test]
    fn effects_handlers_do_and_capabilities_parse() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "effects_handlers_do_and_capabilities_parse"),
        );
        let m = &p.module;
        assert!(
            m.decls.iter().any(|d| matches!(d, Decl::Effect(_))),
            "expected an effect declaration"
        );
        let run = eq_body(m, "run");
        assert!(matches!(run, Term::With { .. }), "expected a with supply, got {run:?}");
        let call = eq_body(m, "call");
        assert!(
            matches!(call, Term::App(f, _, _) if matches!(**f, Term::CapApply { .. })),
            "expected capability supplies, got {call:?}"
        );
        match eq_body(m, "seq") {
            Term::Do { provider, stmts, .. } => {
                assert_eq!(provider.as_ref().unwrap().parts(), vec!["Result"]);
                assert_eq!(stmts.len(), 2);
                assert!(matches!(stmts[0], DoStmt::Bind { fallible: true, .. }));
                assert!(matches!(stmts[1], DoStmt::Expr { .. }));
            }
            other => panic!("expected a do block, got {other:?}"),
        }
    }

    #[test]
    fn tuples_lists_projection_and_record_construction_parse() {
        let p = ok("f = (1, 2, 3)\ng = [1, 2]\nh = []\ni = x.y\nj = R { a = 1, b }\nk = R { ..r, a.b = 2 }\nl = R {}\n");
        match eq_body(&p.module, "f") {
            Term::Tuple(items, _) => assert_eq!(items.len(), 3),
            other => panic!("expected a tuple, got {other:?}"),
        }
        match eq_body(&p.module, "g") {
            Term::List(items, _) => assert_eq!(items.len(), 2),
            other => panic!("expected a list, got {other:?}"),
        }
        match eq_body(&p.module, "h") {
            Term::List(items, _) => assert!(items.is_empty()),
            other => panic!("expected a list, got {other:?}"),
        }
        match eq_body(&p.module, "i") {
            Term::Proj(t, f, _) => {
                assert_eq!(f.text, "y");
                assert!(matches!(**t, Term::Var(_)));
            }
            other => panic!("expected a projection, got {other:?}"),
        }
        match eq_body(&p.module, "j") {
            Term::Record { con, spread, fields, .. } => {
                assert_eq!(con.as_ref().unwrap().parts(), vec!["R"]);
                assert!(spread.is_none());
                assert_eq!(fields.len(), 2);
                assert!(matches!(&fields[0], RecordFieldInit::Field { value: Some(_), .. }));
                assert!(matches!(&fields[1], RecordFieldInit::Field { value: None, .. })); // punning
            }
            other => panic!("expected record construction, got {other:?}"),
        }
        match eq_body(&p.module, "k") {
            Term::Record { spread, fields, .. } => {
                assert!(spread.is_some());
                assert!(matches!(&fields[0], RecordFieldInit::Field { path, .. } if path.len() == 2));
            }
            other => panic!("expected record update, got {other:?}"),
        }
        match eq_body(&p.module, "l") {
            Term::Record { fields, .. } => assert!(fields.is_empty()),
            other => panic!("expected record construction, got {other:?}"),
        }
    }

    #[test]
    fn tuple_types_parse() {
        let p = ok(crate::cinch_corpus::source("src_parser", "tuple_types_parse"));
        match sig_ty(&p.module, "f") {
            Type::Tuple(items, _) => {
                assert_eq!(items.len(), 3);
                assert!(matches!(items[1], Type::Con(_, _)));
            }
            other => panic!("expected a tuple type, got {other:?}"),
        }
    }

    #[test]
    fn not_supported_patterns_and_module_forms() {
        let e = err("module u: Sig\n  f = 1\n");
        assert!(e.contains("module signatures are not supported"), "{e}");
        let e = err(crate::cinch_corpus::source("src_parser", "not_supported_patterns_and_module_forms"));
        assert!(
            e.contains("a member selection and a module alias cannot combine"),
            "{e}"
        );
        let e = err(crate::cinch_corpus::source("src_parser", "not_supported_patterns_and_module_forms_2"));
        assert!(e.contains("expected a member name"), "{e}");
    }

    #[test]
    fn import_renaming_and_exports_parse() {
        let p = ok(crate::cinch_corpus::source("src_parser", "import_renaming_and_exports_parse"));
        let imp = match &p.module.decls[0] {
            Decl::Import(i) => i.clone(),
            other => panic!("expected an import, got {other:?}"),
        };
        assert_eq!(imp.members.len(), 2);
        assert_eq!(imp.members[0].name.text, "d");
        assert_eq!(
            imp.members[0].as_name.as_ref().map(|a| a.text.as_str()),
            Some("e")
        );
        assert_eq!(imp.members[1].name.text, "f");
        assert!(imp.members[1].as_name.is_none());

        let p = ok(crate::cinch_corpus::source("src_parser", "import_renaming_and_exports_parse_2"));
        let imp = match &p.module.decls[0] {
            Decl::Import(i) => i.clone(),
            other => panic!("expected an import, got {other:?}"),
        };
        assert_eq!(imp.path.parts(), vec!["data", "list"]);
        assert_eq!(imp.alias.as_ref().map(|a| a.text.as_str()), Some("list"));
        assert!(imp.members.is_empty());

        let p = ok(crate::cinch_corpus::source("src_parser", "import_renaming_and_exports_parse_3"));
        let items = match &p.module.decls[1] {
            Decl::Export(e) => e.items.clone(),
            other => panic!("expected an export, got {other:?}"),
        };
        assert!(matches!(&items[0], ExportItem::Full(p) if p.parts() == ["T"]));
        assert!(matches!(&items[1], ExportItem::Full(p) if p.parts() == ["list", "U"]));
        let bad = err("export T (A, B)\nf = 1\n");
        assert!(bad.contains("`(..)`"), "{bad}");

        let p = ok(crate::cinch_corpus::source("src_parser", "import_renaming_and_exports_parse_4"));
        let items = match &p.module.decls[1] {
            Decl::Export(e) => e.items.clone(),
            other => panic!("expected an export, got {other:?}"),
        };
        assert_eq!(items.len(), 3);
        assert!(matches!(&items[0], ExportItem::Module(mp) if mp.parts() == vec!["list"]));
        assert!(matches!(&items[1], ExportItem::Name(n) if n.text == "helper"));
        assert!(matches!(&items[2], ExportItem::Member(p) if p.parts() == ["list", "thing"]));
    }

    #[test]
    fn module_parameters_and_instantiations_parse() {
        let p = ok("module (seq: ResultSequencing ConfigError, k: Int)\nf = 1\n");
        let names: Vec<&str> = p.module.params.iter().map(|x| x.name.text.as_str()).collect();
        assert_eq!(names, vec!["seq", "k"]);
        let p = ok(crate::cinch_corpus::source("src_parser", "module_parameters_and_instantiations_parse"));
        let imp = match &p.module.decls[0] {
            Decl::Import(i) => i.clone(),
            other => panic!("expected an import, got {other:?}"),
        };
        assert_eq!(imp.path.parts(), vec!["m"]);
        assert_eq!(imp.alias.as_ref().map(|a| a.text.as_str()), Some("N"));
        assert_eq!(imp.args.len(), 2);
    }

    #[test]
    fn tuple_list_and_record_patterns_parse() {
        let p = ok(
            "f = case x of\n  (a, b) -> 1\n  [p, q] -> 2\n  [] -> 3\n  C { a = p, b, .. } -> 4\n",
        );
        let alts = match eq_body(&p.module, "f") {
            Term::Case(_, alts, _) => alts.clone(),
            other => panic!("expected a case, got {other:?}"),
        };
        assert!(matches!(&alts[0].as_arm().unwrap().pat, Pat::Tuple(ps, _) if ps.len() == 2));
        assert!(matches!(&alts[1].as_arm().unwrap().pat, Pat::List(ps, _) if ps.len() == 2));
        assert!(matches!(&alts[2].as_arm().unwrap().pat, Pat::List(ps, _) if ps.is_empty()));
        match &alts[3].as_arm().unwrap().pat {
            Pat::Record { con, fields, rest, .. } => {
                assert_eq!(con.parts(), vec!["C"]);
                assert!(*rest);
                assert!(matches!(&fields[0], PatRecordField::Field(n, Some(_)) if n.text == "a"));
                assert!(matches!(&fields[1], PatRecordField::Field(n, None) if n.text == "b")); // punning
            }
            other => panic!("expected a record pattern, got {other:?}"),
        }
    }

    #[test]
    fn parses_the_prelude() {
        let family = crate::driver::parse_prelude(&[]).expect("parse family");
        let m = family.modules.iter().find(|m| m.name.text == "prelude").unwrap();
        let exports = m.decls.iter().filter(|d| matches!(d, Decl::Export(_))).count();
        assert!(exports >= 20, "expected the curated export surface, got {exports}");
    }

    #[test]
    fn parses_inline_draft_03_prelude_program() {
        let src = crate::cinch_corpus::source("src_parser", "parses_inline_draft_03_prelude_program");
        let parsed = module_program(src, &FixityTable::new()).expect("inline Draft 0.3 prelude");
        assert_eq!(parsed.modules.len(), 2);
        assert_eq!(parsed.modules[0].name.text, "core/option");
        assert_eq!(parsed.modules[1].name.text, "core/io");
    }

    #[test]
    fn fixity_table_conflicts_and_distinct_local_bindings() {
        let mut own = FixityTable::new();
        own.insert("+", Assoc::Left, 6).unwrap();
        own.insert("+", Assoc::Left, 6).unwrap();
        assert!(own.insert("+", Assoc::Right, 7).is_err());
        assert!(own.insert("%", Assoc::Left, 10).is_err());

        let mut imported = FixityTable::new();
        imported.insert("+", Assoc::Right, 9).unwrap();
        let merged = imported.merge(&own);
        assert_eq!(merged.get("+"), Some((Assoc::Left, 6)));
    }

    #[test]
    fn imported_fixities_cannot_be_redeclared() {
        let mut imported = FixityTable::new();
        imported.insert("+", Assoc::Right, 9).unwrap();
        for declaration in ["infixl 6 +", "infixr 9 +"] {
            let source = format!("{declaration}\nf = 1 + 2 + 3\n");
            let toks = crate::layout::layout(crate::lexer::lex(&source).unwrap()).unwrap();
            let error = parse_module(&toks, &imported).unwrap_err();
            assert!(error.message.contains("only the module declaring operator"), "{error}");
        }
    }

    fn module_program(source: &str, base: &FixityTable) -> Result<ParsedModules> {
        let tokens = crate::layout::layout(crate::lexer::lex(source)?)?;
        let mut external = std::collections::HashMap::new();
        external.insert("prelude".to_string(), base.clone());
        parse_modules(&tokens, base, &external)
    }

    #[test]
    fn operator_fixities_follow_selected_renamed_reexports() {
        let parsed = module_program(
            crate::cinch_corpus::source("src_parser", "operator_fixities_follow_selected_renamed_reexports"),
            &FixityTable::new(),
        )
        .unwrap();
        let main = parsed.modules.iter().find(|m| m.name.text == "main").unwrap();
        let (op, args) = app(eq_body(main, "f"));
        assert_eq!(var(op), "<*>");
        assert_eq!(int(&args[0]), 1);
        let (_, right) = app(&args[1]);
        assert_eq!(int(&right[0]), 2);
        assert_eq!(int(&right[1]), 3);
        assert_eq!(parsed.exported_fixities["facade"].get("<*>"), Some((Assoc::Right, 6)));
        assert_eq!(parsed.exported_fixities["facade"].get("<+>"), None);
    }

    #[test]
    fn private_fixity_context_is_not_implicitly_reexported() {
        let source = crate::cinch_corpus::source("src_parser", "private_fixity_context_is_not_implicitly_reexported");
        assert!(module_program(source, &FixityTable::new()).is_err());
    }

    #[test]
    fn new_operator_without_fixity_is_prefix_only_despite_inherited_spelling() {
        let mut base = FixityTable::new();
        base.insert("+", Assoc::Left, 8).unwrap();
        let prefix = "module local-mod\n  (+) a b = a\n  f = (+) 1 2\n";
        module_program(prefix, &base).unwrap();
        let infix = "module local-mod\n  (+) a b = a\n  f = 1 + 2\n";
        assert!(module_program(infix, &base).is_err());
        let imported_prefix = crate::cinch_corpus::source("src_parser", "new_operator_without_fixity_is_prefix_only_despite_inherited_spelling");
        let parsed = module_program(imported_prefix, &base).unwrap();
        assert_eq!(parsed.fixities["main"].get("+"), None);
        let imported_infix = crate::cinch_corpus::source("src_parser", "new_operator_without_fixity_is_prefix_only_despite_inherited_spelling_2");
        assert!(module_program(imported_infix, &base).is_err());
    }

    #[test]
    fn implicit_prelude_operator_reexport_carries_its_fixity() {
        let mut base = FixityTable::new();
        base.insert("+", Assoc::Left, 8).unwrap();
        let parsed = module_program(
            crate::cinch_corpus::source("src_parser", "implicit_prelude_operator_reexport_carries_its_fixity"),
            &base,
        )
        .unwrap();
        assert_eq!(parsed.exported_fixities["facade"].get("+"), Some((Assoc::Left, 8)));
    }

    #[test]
    fn draft_03_optics_type_app_and_meta_dsl_parse() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "draft_03_optics_type_app_and_meta_dsl_parse"),
        );
        let m = &p.module;
        assert_eq!(m.inner_attrs.len(), 1);
        assert!(matches!(eq_body(m, "lens-ex"), Term::Optic(segs, _) if segs.len() == 5));
        assert!(matches!(eq_body(m, "ix-ex"), Term::Optic(segs, _) if segs.len() == 2));
        match eq_body(m, "incomplete-ex") {
            Term::Optic(segs, _) => {
                assert!(matches!(segs.as_slice(), [OpticSeg::Field(_), OpticSeg::Incomplete(_)]));
            }
            other => panic!("expected incomplete optic, got {other:?}"),
        }
        assert!(matches!(eq_body(m, "tapp-ex"), Term::CapApply { .. }));
        // `Some [1, 2]` with space must remain `App(Con(Some), [List])`, not TableQuery.
        assert!(matches!(eq_body(m, "list-ctor"), Term::App(h, _, _) if matches!(&**h, Term::Con(_))));
        // `data/list/map (cinch/type)` parses keyword-segment paths cleanly.
        assert!(matches!(eq_body(m, "kw-path"), Term::App(_, _, _)));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::TypeAlias(_))));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::OpenData(_))));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::Extend(_))));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::Meta(MetaDecl::Table { .. }))));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::Meta(MetaDecl::Lattice { .. }))));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::Meta(MetaDecl::Attr { .. }))));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::Meta(MetaDecl::Rule { scoped: true, .. }))));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::Meta(MetaDecl::Fact { .. }))));
        assert!(m.decls.iter().any(|d| matches!(d, Decl::Meta(MetaDecl::UseMeta { .. }))));
        assert!(m.decls.iter().any(|d| matches!(
            d,
            Decl::Meta(MetaDecl::Snapshot { name, options, table: Some(t), .. })
                if name.text == "postgres-schema" && options.len() == 1 && t.parts() == ["DbColumn"]
        )));
    }

    #[test]
    fn draft_03_iteration_2_regression_cases() {
        // 1. Bare scoped table refs & contextual `local`/`package`/`world` module paths.
        let p = ok(
            "infixl 4 ==\n\
             (==) a b = True\n\
             a-local = local/Foo\n\
             b-pkg = package/Bar\n\
             c-world = world/Baz\n\
             d-helper = local/helper x\n\
             meta rule collect-routes = do\n\
             \x20\x20a <- package/attr/route\n\
             \x20\x20c <- world/meta/calls\n\
             \x20\x20rep <- world/RepeatedCall\n\
             \x20\x20path <- shortest-witness world/sqli/HasFlow hit\n\
             \x20\x20cols <- group-by (.table_name) package/DbColumn\n\
             \x20\x20pure (a, c, rep, path, cols)\n",
        );
        assert!(matches!(eq_body(&p.module, "a-local"), Term::Con(cp) if cp.parts() == ["local", "Foo"]));
        assert!(matches!(eq_body(&p.module, "b-pkg"), Term::Con(cp) if cp.parts() == ["package", "Bar"]));
        assert!(matches!(eq_body(&p.module, "c-world"), Term::Con(cp) if cp.parts() == ["world", "Baz"]));
        assert!(matches!(eq_body(&p.module, "d-helper"), Term::App(h, _, _) if matches!(&**h, Term::Var(vp) if vp.quals.len() == 1 && vp.quals[0].text == "local" && vp.name.text == "helper")));

        // 2. `meta attr name: PayloadType on Target...` (while keeping `on` contextual elsewhere).
        let p = ok(
            crate::cinch_corpus::source("src_parser", "draft_03_iteration_2_regression_cases"),
        );
        match &p.module.decls[0] {
            Decl::Meta(MetaDecl::Attr { name, payload, targets, .. }) => {
                assert_eq!(name.text, "tag");
                assert!(matches!(payload, Some(Type::Con(cp, _)) if cp.parts() == ["String"]));
                assert_eq!(targets.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), vec!["Function", "Data"]);
            }
            other => panic!("expected meta attr, got {other:?}"),
        }
        match &p.module.decls[1] {
            Decl::Meta(MetaDecl::Attr { name, payload, targets, .. }) => {
                assert_eq!(name.text, "complex");
                assert!(matches!(payload, Some(Type::Fun { .. })));
                assert_eq!(targets.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), vec!["Function"]);
            }
            other => panic!("expected meta attr, got {other:?}"),
        }

        // 3. Projection splice `a.$(f.name)` inside quotation and template hole collection.
        let p = ok(
            "infixl 4 ==\n\
             (==) a b = True\n\
             eq-expr = [| a.$(f.name) == b.$(f.name) |]\n",
        );
        match eq_body(&p.module, "eq-expr") {
            Term::Quote { body, .. } => match &**body {
                Term::App(_, args, _) => {
                    assert!(matches!(&args[0], Term::ProjSplice { .. }));
                    assert!(matches!(&args[1], Term::ProjSplice { .. }));
                }
                other => panic!("expected == app, got {other:?}"),
            },
            other => panic!("expected quote, got {other:?}"),
        }

        // 4. `$(#fields fs)` inside record literals, updates, and record patterns (incl. template holes).
        let p = ok(
            "lit-q = quote-value\n\
             \x20\x20R { $(#fields fs) }\n\
             upd-q = quote-value\n\
             \x20\x20R { ..r, $(#fields fs) }\n\
             pat-q = quote-value { case x of { R { x, $(#fields fs), .. } -> 1 } }\n",
        );
        let mut q1 = eq_body(&p.module, "lit-q").clone();
        let mut holes1 = Vec::new();
        collect_template_holes(&mut q1, &mut holes1);
        assert_eq!(holes1.len(), 1);
        assert!(matches!(&holes1[0], HoleExpr::Slot { kind: SpliceKind::Fields, .. }));

        let mut q2 = eq_body(&p.module, "upd-q").clone();
        let mut holes2 = Vec::new();
        collect_template_holes(&mut q2, &mut holes2);
        assert_eq!(holes2.len(), 1);
        assert!(matches!(&holes2[0], HoleExpr::Slot { kind: SpliceKind::Fields, .. }));

        let mut q3 = eq_body(&p.module, "pat-q").clone();
        let mut holes3 = Vec::new();
        collect_template_holes(&mut q3, &mut holes3);
        assert_eq!(holes3.len(), 1);
        assert!(matches!(&holes3[0], HoleExpr::Slot { kind: SpliceKind::Fields, .. }));

        // 5. PR #38 `snapshot` syntax.
        let p = ok("snapshot \"postgres-schema\" (env = \"CINCH_SCHEMA_TOOL\") into DbColumn\n");
        assert!(matches!(
            &p.module.decls[0],
            Decl::Meta(MetaDecl::Snapshot { name, options, table: Some(t), source: None, .. })
                if name.text == "postgres-schema"
                    && options.len() == 1
                    && options[0].0.text == "env"
                    && t.parts() == ["DbColumn"]
        ));

        // 6. Explicit `;` after `#![...]` inside braced nested modules.
        let p = ok("module m { #![inline]; #![no-alloc]; f = 1 }\n");
        assert_eq!(p.module.name.text, "m");
        assert_eq!(p.module.inner_attrs.len(), 2);
        assert_eq!(p.module.decls.len(), 1);
        let p = ok("top = 0\nmodule m { #![inline]; #![no-alloc]; f = 1 }\n");
        match &p.module.decls[1] {
            Decl::Module(sub) => {
                assert_eq!(sub.name.text, "m");
                assert_eq!(sub.inner_attrs.len(), 2);
                assert_eq!(sub.decls.len(), 1);
            }
            other => panic!("expected nested module, got {other:?}"),
        }

        // 7. Multiline `signature Foo {a}\n  (b: a)\n  op: b -> b`.
        let p = ok(crate::cinch_corpus::source("src_parser", "draft_03_iteration_2_regression_cases_2"));
        match &p.module.decls[0] {
            Decl::Signature(sig) => {
                assert_eq!(sig.name.text, "Foo");
                assert_eq!(sig.params.len(), 2);
                assert_eq!(sig.methods.len(), 1);
            }
            other => panic!("expected signature, got {other:?}"),
        }

        // 8. Indented `handler Eff` inside parentheses.
        let p = ok("f = g (handler Eff\n  return x -> x\n  op a resume k -> k a)\n");
        assert!(matches!(eq_body(&p.module, "f"), Term::App(_, args, _) if matches!(&args[0], Term::Handler(_))));

        // 9. `deriving mod/Class` without parens is preserved on DataDecl (not erased by parser).
        let p = ok("data Foo | Bar deriving data/eq/Eq\ndata Baz | Qux deriving data/my/CustomClass\n");
        match &p.module.decls[0] {
            Decl::Data(d) => {
                assert!(matches!(&d.body, DataBody::Ctors(cs) if cs.len() == 1 && cs[0].name.text == "Bar"));
                assert_eq!(d.deriving.len(), 1);
                assert_eq!(d.deriving[0].class.parts(), ["data", "eq", "Eq"]);
            }
            other => panic!("expected data decl, got {other:?}"),
        }
        match &p.module.decls[1] {
            Decl::Data(d) => {
                assert!(matches!(&d.body, DataBody::Ctors(cs) if cs.len() == 1 && cs[0].name.text == "Qux"));
                assert_eq!(d.deriving.len(), 1);
                assert_eq!(d.deriving[0].class.parts(), ["data", "my", "CustomClass"]);
            }
            other => panic!("expected data decl, got {other:?}"),
        }

        // 10. `named instance` must require a name.
        let e = err("named instance Eq Int\n  (==) a b = True\n");
        assert!(e.contains("`named instance` requires an explicit instance name"), "{e}");
        let p = ok("named instance my-eq: Eq Int\n  (==) a b = True\n");
        assert!(matches!(
            &p.module.decls[0],
            Decl::Instance(inst) if inst.named && inst.name.as_ref().is_some_and(|n| n.text == "my-eq")
        ));
    }

    #[test]
    fn quote_value_type_decl_mode_name_splice_and_constraints_splice_parse() {
        // Gap (a) + (b): quote-value decl-mode with $(sym) name splice & quote-type decl-mode
        let p = ok(
            "infixl 6 +\n\
             (+) a b = a\n\
             gen-val sym ty body = quote-value\n\
             \x20 $(sym): $(ty)\n\
             \x20 $(sym) x = $(body)\n\
             gen-val-expr = quote-value\n\
             \x20 1 + 2\n\
             gen-ty-decl nm = quote-type\n\
             \x20 data $(nm) | Mk$(nm)\n\
             gen-ty-expr = quote-type\n\
             \x20 List Int\n",
        );
        assert!(matches!(
            eq_body(&p.module, "gen-val"),
            Term::QuoteBlock { kind: QuoteKind::Value, body: QuoteBody::Decls(ds), .. } if ds.len() == 2
        ));
        assert!(matches!(
            eq_body(&p.module, "gen-val-expr"),
            Term::QuoteBlock { kind: QuoteKind::Value, body: QuoteBody::Value(_), .. }
        ));
        assert!(matches!(
            eq_body(&p.module, "gen-ty-decl"),
            Term::QuoteBlock { kind: QuoteKind::Type, body: QuoteBody::Decls(ds), .. } if ds.len() == 1
        ));
        assert!(matches!(
            eq_body(&p.module, "gen-ty-expr"),
            Term::QuoteBlock { kind: QuoteKind::Type, body: QuoteBody::Type(_), .. }
        ));

        // Gap (c): $(#constraints ...) inside parenthesized constraint list
        let p = ok(
            "gen-inst ctx ty = quote-instance\n\
             \x20 instance (Show Int, $(#constraints ctx)) => Eq $(ty)\n\
             \x20   eq a b = True\n",
        );
        match eq_body(&p.module, "gen-inst") {
            Term::QuoteBlock { kind: QuoteKind::Instance, body: QuoteBody::Instance(inst), .. } => {
                assert_eq!(inst.ctx.len(), 2);
                assert!(matches!(inst.ctx[1], Oblig::Splice(..)));
            }
            other => panic!("expected QuoteBlock Instance, got {other:?}"),
        }
    }

    #[test]
    fn draft_03_rejects_retired_draft_02_syntax() {
        let cases = [
            crate::cinch_corpus::source("src_parser", "draft_03_rejects_retired_draft_02_syntax"),
            crate::cinch_corpus::source("src_parser", "draft_03_rejects_retired_draft_02_syntax_2"),
            "instance Eq Int where\n  (==) a b = True\n",
            crate::cinch_corpus::source("src_parser", "draft_03_rejects_retired_draft_02_syntax_3"),
            "data Opt a where\n  None: Opt a\n",
            "codata Stream a where\n  head: a\n",
            "record Point where\n  x: Int\n",
            "implicit instance Eq_Int: Eq Int\n  (==) a b = True\n",
            crate::cinch_corpus::source("src_parser", "draft_03_rejects_retired_draft_02_syntax_4"),
            "f: using (d: Eq a) => a -> Bool\n",
            "f: Int ->{IO r} Int\n",
            "f: [IO r | e] Int\n",
            "f : Int -> Int\n",
            "import Data.List\n",
            "import data \"cfg.json\" as cfg\n",
            "data family F a\n",
            "data instance F Int | C\n",
            "rewrite r match x replace x justify refl\n",
            "upgrade A to B where\n  x = 1\n",
            "contract C\n  invariant True\n",
            "generate do\n  emit 1\n",
            crate::cinch_corpus::source("src_parser", "draft_03_rejects_retired_draft_02_syntax_5"),
            "stage f: Int\nf = 1\n",
            "macro m: Int -> Int\nm x = x\n",
        ];
        for (i, src) in cases.iter().enumerate() {
            assert!(
                parse(src).is_err(),
                "case {i} should be rejected in Draft 0.3: {src}"
            );
        }
    }

    #[test]
    fn path_derived_implicit_root_and_parameterized_unnamed_module() {
        let bare_toks = crate::layout::layout(
            crate::lexer::lex(crate::cinch_corpus::source("src_parser", "path_derived_implicit_root_and_parameterized_unnamed_module")).unwrap(),
        )
        .unwrap();
        let bare = parse_modules_with_root(
            &bare_toks,
            "data/list",
            &FixityTable::new(),
            &std::collections::HashMap::new(),
        )
        .unwrap();
        assert_eq!(bare.modules.len(), 1);
        assert_eq!(bare.modules[0].name.text, "data/list");
        assert_eq!(bare.modules[0].parent_module, None);

        let param_toks = crate::layout::layout(
            crate::lexer::lex(crate::cinch_corpus::source("src_parser", "path_derived_implicit_root_and_parameterized_unnamed_module_2")).unwrap(),
        )
        .unwrap();
        let param = parse_modules_with_root(
            &param_toks,
            "algebra/group",
            &FixityTable::new(),
            &std::collections::HashMap::new(),
        )
        .unwrap();
        assert_eq!(param.modules.len(), 1);
        assert_eq!(param.modules[0].name.text, "algebra/group");
        assert_eq!(param.modules[0].params.len(), 1);
        assert_eq!(param.modules[0].parent_module, None);
    }

    #[test]
    fn nested_submodules_flatten_recursively_and_inherit_fixities_top_down() {
        let src = crate::cinch_corpus::source("src_parser", "nested_submodules_flatten_recursively_and_inherit_fixities_top_down");
        let toks = crate::layout::layout(crate::lexer::lex(src).unwrap()).unwrap();
        let parsed = parse_modules_with_root(
            &toks,
            "data/bytes",
            &FixityTable::new(),
            &std::collections::HashMap::new(),
        )
        .unwrap();
        assert_eq!(parsed.modules.len(), 3);
        assert_eq!(parsed.modules[0].name.text, "data/bytes");
        assert_eq!(parsed.modules[0].parent_module, None);
        assert_eq!(parsed.modules[1].name.text, "data/bytes/word");
        assert_eq!(parsed.modules[1].parent_module.as_deref(), Some("data/bytes"));
        assert_eq!(parsed.modules[2].name.text, "data/bytes/word/le");
        assert_eq!(parsed.modules[2].parent_module.as_deref(), Some("data/bytes/word"));

        // Parent's fixity does not include child's `<*>`.
        assert_eq!(parsed.fixities["data/bytes"].get("<+>"), Some((Assoc::Left, 6)));
        assert_eq!(parsed.fixities["data/bytes"].get("<*>"), None);
        assert_eq!(parsed.fixities["data/bytes/word"].get("<+>"), Some((Assoc::Left, 6)));
        assert_eq!(parsed.fixities["data/bytes/word"].get("<*>"), Some((Assoc::Right, 7)));
        assert_eq!(parsed.fixities["data/bytes/word/le"].get("<*>"), Some((Assoc::Right, 7)));

        // Child fixity must NOT leak into parent body.
        let leak = crate::cinch_corpus::source("src_parser", "nested_submodules_flatten_recursively_and_inherit_fixities_top_down_2");
        let leak_toks = crate::layout::layout(crate::lexer::lex(leak).unwrap()).unwrap();
        assert!(parse_modules_with_root(
            &leak_toks,
            "data/bytes",
            &FixityTable::new(),
            &std::collections::HashMap::new(),
        )
        .is_err());
    }

    #[test]
    fn derive_attributes_survive_parsing_in_an_implicit_root_and_its_nested_child() {
        let src = crate::cinch_corpus::source("src_parser", "derive_attributes_survive_parsing_in_an_implicit_root_and_its_nested_child");
        let toks = crate::layout::layout(crate::lexer::lex(src).unwrap()).unwrap();
        let parsed = parse_modules_with_root(
            &toks,
            "parent",
            &FixityTable::new(),
            &std::collections::HashMap::new(),
        )
        .unwrap();
        assert_eq!(parsed.modules.len(), 2);
        let top = &parsed.modules[0];
        let child = &parsed.modules[1];
        assert_eq!(top.name.text, "parent");
        assert_eq!(child.name.text, "parent/child");

        // The parser keeps `#[derive(Generic, Show)]` for Step 2 deriving.
        assert!(
            top.decls.iter().any(|d| matches!(
                d,
                Decl::Attributed { attrs, inner } if matches!(inner.as_ref(), Decl::Data(_)) && attrs.iter().any(|a| a.name() == "derive")
            ) || matches!(d, Decl::Data(dt) if !dt.deriving.is_empty())),
            "expected DataDecl deriving preserved on parent"
        );
        assert!(
            child.decls.iter().any(|d| matches!(
                d,
                Decl::Attributed { attrs, inner } if matches!(inner.as_ref(), Decl::Data(_)) && attrs.iter().any(|a| a.name() == "derive")
            ) || matches!(d, Decl::Data(dt) if !dt.deriving.is_empty())),
            "expected DataDecl deriving preserved on parent/child"
        );
    }

    #[test]
    fn spj_brace_signature_parses_single_and_multi_methods_and_implicit_binder() {
        let src = "\
signature Eq a { eq: a -> a -> Bool }
signature Ord a { cmp: a -> a -> Int ; lt: a -> a -> Bool }
signature Scoped {r: Region} a { touch: a -> Int }
";
        let toks = crate::layout::layout(crate::lexer::lex(src).unwrap()).unwrap();
        let parsed = parse_modules_with_root(
            &toks,
            "Demo",
            &FixityTable::new(),
            &std::collections::HashMap::new(),
        )
        .unwrap();
        assert_eq!(parsed.modules.len(), 1);
        let decls = &parsed.modules[0].decls;
        assert_eq!(decls.len(), 3);
        match &decls[0] {
            Decl::Signature(s) => {
                assert_eq!(s.name.text, "Eq");
                assert_eq!(s.params.len(), 1);
                assert_eq!(s.methods.len(), 1);
                assert_eq!(s.methods[0].0.text, "eq");
            }
            other => panic!("expected Signature Eq, got {other:?}"),
        }
        match &decls[1] {
            Decl::Signature(s) => {
                assert_eq!(s.name.text, "Ord");
                assert_eq!(s.methods.len(), 2);
            }
            other => panic!("expected Signature Ord, got {other:?}"),
        }
        match &decls[2] {
            Decl::Signature(s) => {
                assert_eq!(s.name.text, "Scoped");
                assert_eq!(s.params.len(), 2);
                assert_eq!(s.params[0].name.text, "r");
                assert_eq!(s.methods.len(), 1);
                assert_eq!(s.methods[0].0.text, "touch");
            }
            other => panic!("expected Signature Scoped, got {other:?}"),
        }
    }

    #[test]
    fn m1_3a_reg_r4_contextual_signature_and_module_field_projections() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "m1_3a_reg_r4_contextual_signature_and_module_field_projections"),
        );
        match eq_body(&p.module, "get-sig") {
            Term::Proj(_, field, _) => assert_eq!(field.text, "signature"),
            other => panic!("expected Term::Proj for req.signature, got {other:?}"),
        }
        match eq_body(&p.module, "get-mod") {
            Term::Proj(_, field, _) => assert_eq!(field.text, "module"),
            other => panic!("expected Term::Proj for req.module, got {other:?}"),
        }
    }

    #[test]
    fn m1_3a_reg_r5_field_keywords_and_erased_modifier_disambiguation() {
        let p = ok(
            crate::cinch_corpus::source("src_parser", "m1_3a_reg_r5_field_keywords_and_erased_modifier_disambiguation"),
        );

        // Verify `R` fields and `Er` erased modifier vs `erased:` field name.
        let mut saw_r = false;
        let mut saw_er = false;
        let mut saw_table = false;
        for d in &p.module.decls {
            match d {
                Decl::Data(dd) if dd.name.text == "R" => {
                    saw_r = true;
                    let DataBody::Record { fields, .. } = &dd.body else { panic!("expected record") };
                    let names: Vec<(&str, bool)> = fields
                        .iter()
                        .map(|f| match f {
                            FieldDecl::Field(fi) => (fi.name.text.as_str(), fi.erased),
                            _ => panic!("unexpected splice"),
                        })
                        .collect();
                    assert_eq!(
                        names,
                        vec![
                            ("prim", false),
                            ("in", false),
                            ("where", false),
                            ("of", false),
                            ("with", false),
                            ("erased", false),
                        ]
                    );
                }
                Decl::Data(dd) if dd.name.text == "Er" => {
                    saw_er = true;
                    let DataBody::Record { fields, .. } = &dd.body else { panic!("expected record") };
                    let names: Vec<(&str, bool)> = fields
                        .iter()
                        .map(|f| match f {
                            FieldDecl::Field(fi) => (fi.name.text.as_str(), fi.erased),
                            _ => panic!("unexpected splice"),
                        })
                        .collect();
                    assert_eq!(names, vec![("witness", true), ("erased", true)]);
                }
                Decl::Meta(MetaDecl::Table { name, fields, .. }) if name.text == "T" => {
                    saw_table = true;
                    let names: Vec<&str> = fields
                        .iter()
                        .map(|f| match f {
                            FieldDecl::Field(fi) => fi.name.text.as_str(),
                            _ => panic!("unexpected splice"),
                        })
                        .collect();
                    assert_eq!(names, vec!["prim", "in", "where", "of", "with", "erased"]);
                }
                _ => {}
            }
        }
        assert!(saw_r && saw_er && saw_table);

        for (fn_name, expected_field) in [
            ("proj-prim", "prim"),
            ("proj-in", "in"),
            ("proj-where", "where"),
            ("proj-of", "of"),
            ("proj-with", "with"),
            ("proj-erased", "erased"),
        ] {
            match eq_body(&p.module, fn_name) {
                Term::Proj(_, field, _) => assert_eq!(field.text, expected_field),
                other => panic!("expected Term::Proj for {fn_name}, got {other:?}"),
            }
        }
        assert!(matches!(eq_body(&p.module, "in-handle"), Term::Handle { .. }));
        assert!(matches!(eq_body(&p.module, "real-blocks"), Term::Case { .. }));

        // `erased` modifier in `meta table` is still rejected when followed by a name, not `:`.
        let e = err("meta table Bad = { erased witness: Int }");
        assert!(e.contains("`erased` fields are only allowed in record `data` declarations"), "{e}");
    }
}


// -------------------------------------------- WIT: component interface grammar

/// Parse a WIT package (WebAssembly and WASI specification sections 3
/// and 4): the `package` header with its `interface` and `world` items.
/// The grammar is the WIT reference's interface subset: type definitions
/// (`type`, `enum`, `record`, `variant`, `flags`, `union`, `resource`),
/// `func` declarations and `world` import/export lists. `use` and
/// `include` are rejected with a diagnostic until a slice needs them.
pub fn parse_wit(src: &str) -> Result<WitPackage> {
    let toks = lex_wit(src)?;
    let mut p = WitParser { toks, pos: 0, src };
    p.package()
}

/// One WIT token with its source position.
#[derive(Clone, Debug, PartialEq, Eq)]
struct WitTok {
    kind: WitTokKind,
    line: u32,
    col: u32,
    /// Byte offsets into the source, for raw slices (version strings).
    start: usize,
    end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum WitTokKind {
    /// `[A-Za-z0-9_-]+`, including WIT keywords and kebab-case names.
    Ident(String),
    /// A run of decimal digits.
    Num(String),
    At,
    Colon,
    Eq,
    Semi,
    Comma,
    Dot,
    LBrace,
    RBrace,
    LParen,
    RParen,
    Lt,
    Gt,
    Arrow,
}

/// The WIT scanner: ASCII identifiers (kebab-case allowed), the single
/// reserved punctuation of the grammar, and `//` line comments.
fn lex_wit(src: &str) -> Result<Vec<WitTok>> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let (mut i, mut line, mut col) = (0usize, 1u32, 1u32);
    while i < b.len() {
        let start = i;
        let (sl, sc) = (line, col);
        let c = b[i];
        let kind = match c {
            b' ' | b'\t' | b'\r' => {
                i += 1;
                col += 1;
                continue;
            }
            b'\n' => {
                i += 1;
                line += 1;
                col = 1;
                continue;
            }
            b'/' if i + 1 < b.len() && b[i + 1] == b'/' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'@' => {
                i += 1;
                col += 1;
                WitTokKind::At
            }
            b'=' => {
                i += 1;
                col += 1;
                WitTokKind::Eq
            }
            b':' => {
                i += 1;
                col += 1;
                WitTokKind::Colon
            }
            b';' => {
                i += 1;
                col += 1;
                WitTokKind::Semi
            }
            b',' => {
                i += 1;
                col += 1;
                WitTokKind::Comma
            }
            b'.' => {
                i += 1;
                col += 1;
                WitTokKind::Dot
            }
            b'{' => {
                i += 1;
                col += 1;
                WitTokKind::LBrace
            }
            b'}' => {
                i += 1;
                col += 1;
                WitTokKind::RBrace
            }
            b'(' => {
                i += 1;
                col += 1;
                WitTokKind::LParen
            }
            b')' => {
                i += 1;
                col += 1;
                WitTokKind::RParen
            }
            b'<' => {
                i += 1;
                col += 1;
                WitTokKind::Lt
            }
            b'>' => {
                i += 1;
                col += 1;
                WitTokKind::Gt
            }
            b'-' if i + 1 < b.len() && b[i + 1] == b'>' => {
                i += 2;
                col += 2;
                WitTokKind::Arrow
            }
            b'0'..=b'9' => {
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                    col += 1;
                }
                WitTokKind::Num(src[start..i].to_string())
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                while i < b.len()
                    && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'-')
                {
                    i += 1;
                    col += 1;
                }
                WitTokKind::Ident(src[start..i].to_string())
            }
            _ => {
                return Err(Error::at(
                    Span::new(sl, sc),
                    format!(
                        "WIT: unexpected character {:?}",
                        src[i..].chars().next().unwrap_or('?')
                    ),
                ))
            }
        };
        out.push(WitTok { kind, line: sl, col: sc, start, end: i });
    }
    Ok(out)
}

struct WitParser<'a> {
    toks: Vec<WitTok>,
    pos: usize,
    src: &'a str,
}

impl<'a> WitParser<'a> {
    #[crate::grows_stack]
    fn peek(&self) -> Option<&WitTok> {
        self.toks.get(self.pos)
    }

    #[crate::grows_stack]
    fn span(&self) -> Span {
        match self.peek() {
            Some(t) => Span::new(t.line, t.col),
            None => self
                .toks
                .last()
                .map(|t| Span::new(t.line, t.col + (t.end - t.start) as u32))
                .unwrap_or(Span::new(1, 1)),
        }
    }

    #[crate::grows_stack]
    fn err<T>(&self, msg: impl Into<String>) -> Result<T> {
        Err(Error::at(self.span(), msg))
    }

    #[crate::grows_stack]
    fn bump(&mut self) -> Option<WitTok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    #[crate::grows_stack]
    fn at_ident(&self, kw: &str) -> bool {
        matches!(self.peek(), Some(t) if t.kind == WitTokKind::Ident(kw.to_string()))
    }

    #[crate::grows_stack]
    fn eat_ident(&mut self, kw: &str) -> bool {
        if self.at_ident(kw) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    #[crate::grows_stack]
    fn expect_ident(&mut self, kw: &str) -> Result<()> {
        if self.eat_ident(kw) {
            Ok(())
        } else {
            self.err(format!("WIT: expected `{kw}`, found {}", self.describe()))
        }
    }

    #[crate::grows_stack]
    fn at_punct(&self, k: &WitTokKind) -> bool {
        matches!(self.peek(), Some(t) if &t.kind == k)
    }

    #[crate::grows_stack]
    fn eat_punct(&mut self, k: &WitTokKind) -> bool {
        if self.at_punct(k) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    #[crate::grows_stack]
    fn expect_punct(&mut self, k: &WitTokKind) -> Result<()> {
        if self.eat_punct(k) {
            Ok(())
        } else {
            self.err(format!("WIT: expected `{}`, found {}", punct_spelling(k), self.describe()))
        }
    }

    #[crate::grows_stack]
    fn describe(&self) -> String {
        match self.peek() {
            None => "end of input".to_string(),
            Some(t) => match &t.kind {
                WitTokKind::Ident(s) => format!("`{s}`"),
                WitTokKind::Num(s) => format!("number `{s}`"),
                k => format!("`{}`", punct_spelling(k)),
            },
        }
    }

    /// A kebab-case or snake_case name: any identifier, including `_`.
    #[crate::grows_stack]
    fn name(&mut self, what: &str) -> Result<(String, Span)> {
        let span = self.span();
        match self.bump() {
            Some(WitTok { kind: WitTokKind::Ident(n), .. }) => Ok((n, span)),
            _ => self.err(format!("WIT: expected a {what} name")),
        }
    }

    /// `ns:name` with the `@version` suffix when present.
    fn package(&mut self) -> Result<WitPackage> {
        let span = self.span();
        self.expect_ident("package")?;
        let (ns, _) = self.name("package namespace")?;
        self.expect_punct(&WitTokKind::Colon)?;
        let (name, _) = self.name("package")?;
        let version = if self.eat_punct(&WitTokKind::At) {
            let t = self.span();
            let start = match self.peek() {
                Some(t) => t.start,
                None => return Err(Error::at(t, "WIT: expected a version after `@`")),
            };
            // The version runs to the `;`: digits, dots and a possible
            // pre-release suffix.
            let mut end = start;
            loop {
                let t = match self.peek() {
                    Some(t) => t.clone(),
                    None => break,
                };
                match &t.kind {
                    WitTokKind::Semi => break,
                    WitTokKind::Num(_) | WitTokKind::Dot | WitTokKind::At => {
                        end = t.end;
                        self.pos += 1;
                    }
                    WitTokKind::Ident(_)
                        if t.start == end || self.src[end..t.start].ends_with('-') =>
                    {
                        end = t.end;
                        self.pos += 1;
                    }
                    _ => {
                        return Err(Error::at(
                            Span::new(t.line, t.col),
                            "WIT: malformed package version",
                        ))
                    }
                }
            }
            Some(self.src[start..end].trim_end().to_string())
        } else {
            None
        };
        self.expect_punct(&WitTokKind::Semi)?;
        let mut interfaces = Vec::new();
        let mut worlds = Vec::new();
        while self.peek().is_some() {
            if self.at_ident("interface") {
                interfaces.push(self.interface()?);
            } else if self.at_ident("world") {
                worlds.push(self.world()?);
            } else if self.at_ident("use") || self.at_ident("include") {
                return self.err(format!(
                    "WIT: `{}` is not supported in this package subset",
                    if self.at_ident("use") { "use" } else { "include" }
                ));
            } else {
                return self.err(format!(
                    "WIT: expected `interface` or `world`, found {}",
                    self.describe()
                ));
            }
        }
        Ok(WitPackage {
            name: format!("{ns}:{name}"),
            version,
            interfaces,
            worlds,
            span,
        })
    }

    fn interface(&mut self) -> Result<WitInterface> {
        let span = self.span();
        self.expect_ident("interface")?;
        let (name, _) = self.name("interface")?;
        self.expect_punct(&WitTokKind::LBrace)?;
        let mut items = Vec::new();
        while !self.at_punct(&WitTokKind::RBrace) {
            if self.peek().is_none() {
                return self.err("WIT: unterminated interface body");
            }
            items.push(self.item()?);
        }
        self.expect_punct(&WitTokKind::RBrace)?;
        Ok(WitInterface { name, items, span })
    }

    #[crate::grows_stack]
    fn item(&mut self) -> Result<WitItem> {
        if self.at_ident("type") {
            self.pos += 1;
            let (name, span) = self.name("type")?;
            self.expect_punct(&WitTokKind::Eq)?;
            let ty = self.ty()?;
            self.expect_punct(&WitTokKind::Semi)?;
            return Ok(WitItem::Type(WitTypeDef { name, kind: WitTypeDefKind::Alias(ty), span }));
        }
        if self.at_ident("enum") {
            let td = self.typedef_cases(WitTokKind::Ident("enum".into()), false)?;
            return Ok(WitItem::Type(td));
        }
        if self.at_ident("variant") {
            let td = self.typedef_cases(WitTokKind::Ident("variant".into()), true)?;
            return Ok(WitItem::Type(td));
        }
        if self.at_ident("flags") {
            let span = self.span();
            self.expect_ident("flags")?;
            let (name, _) = self.name("flags type")?;
            self.expect_punct(&WitTokKind::LBrace)?;
            let mut cases = Vec::new();
            while !self.at_punct(&WitTokKind::RBrace) {
                let (c, _) = self.name("flag")?;
                cases.push(c);
                if !self.eat_punct(&WitTokKind::Comma) {
                    break;
                }
            }
            self.expect_punct(&WitTokKind::RBrace)?;
            return Ok(WitItem::Type(WitTypeDef {
                name,
                kind: WitTypeDefKind::Flags(cases),
                span,
            }));
        }
        if self.at_ident("union") {
            let span = self.span();
            self.expect_ident("union")?;
            let (name, _) = self.name("union type")?;
            self.expect_punct(&WitTokKind::LBrace)?;
            let mut cases = Vec::new();
            while !self.at_punct(&WitTokKind::RBrace) {
                cases.push(self.ty()?);
                if !self.eat_punct(&WitTokKind::Comma) {
                    break;
                }
            }
            self.expect_punct(&WitTokKind::RBrace)?;
            return Ok(WitItem::Type(WitTypeDef {
                name,
                kind: WitTypeDefKind::Union(cases),
                span,
            }));
        }
        if self.at_ident("record") {
            let span = self.span();
            self.expect_ident("record")?;
            let (name, _) = self.name("record type")?;
            self.expect_punct(&WitTokKind::LBrace)?;
            let mut fields = Vec::new();
            while !self.at_punct(&WitTokKind::RBrace) {
                let (fnm, fspan) = self.name("field")?;
                self.expect_punct(&WitTokKind::Colon)?;
                let ty = self.ty()?;
                fields.push(WitField { name: fnm, ty, span: fspan });
                if !self.eat_punct(&WitTokKind::Comma) {
                    break;
                }
            }
            self.expect_punct(&WitTokKind::RBrace)?;
            return Ok(WitItem::Type(WitTypeDef {
                name,
                kind: WitTypeDefKind::Record(fields),
                span,
            }));
        }
        if self.at_ident("resource") {
            return Ok(WitItem::Resource(self.resource()?));
        }
        // `name: func(x: t, ...) -> u;`
        let (name, span) = self.name("function")?;
        self.expect_punct(&WitTokKind::Colon)?;
        self.expect_ident("func")?;
        let (params, result) = self.func_sig()?;
        self.expect_punct(&WitTokKind::Semi)?;
        Ok(WitItem::Func(WitFunc { name, params, result, span }))
    }

    /// `enum e { a, b }` or `variant v { a(t), b }`.
    #[crate::grows_stack]
    fn typedef_cases(&mut self, _kw: WitTokKind, payloads: bool) -> Result<WitTypeDef> {
        let span = self.span();
        let kw = if payloads { "variant" } else { "enum" };
        self.expect_ident(kw)?;
        let (name, _) = self.name("type")?;
        self.expect_punct(&WitTokKind::LBrace)?;
        let mut cases = Vec::new();
        while !self.at_punct(&WitTokKind::RBrace) {
            let (c, cspan) = self.name("case")?;
            let payload = if payloads && self.at_punct(&WitTokKind::LParen) {
                self.pos += 1;
                let mut tys = Vec::new();
                while !self.at_punct(&WitTokKind::RParen) {
                    tys.push(self.ty()?);
                    if !self.eat_punct(&WitTokKind::Comma) {
                        break;
                    }
                }
                self.expect_punct(&WitTokKind::RParen)?;
                match tys.len() {
                    0 => None,
                    1 => Some(tys.remove(0)),
                    _ => Some(WitType::Tuple(tys, cspan)),
                }
            } else {
                None
            };
            if !payloads && payload.is_some() {
                return Err(Error::at(cspan, "WIT: an enum case has no payload"));
            }
            cases.push(WitCase { name: c, payload, span: cspan });
            if !self.eat_punct(&WitTokKind::Comma) {
                break;
            }
        }
        self.expect_punct(&WitTokKind::RBrace)?;
        Ok(WitTypeDef {
            name,
            kind: if payloads {
                WitTypeDefKind::Variant(cases)
            } else {
                WitTypeDefKind::Enum(cases)
            },
            span,
        })
    }

    #[crate::grows_stack]
    fn resource(&mut self) -> Result<WitResource> {
        let span = self.span();
        self.expect_ident("resource")?;
        let (name, _) = self.name("resource")?;
        let mut items = Vec::new();
        if self.eat_punct(&WitTokKind::LBrace) {
            while !self.at_punct(&WitTokKind::RBrace) {
                if self.at_ident("constructor") {
                    let cspan = self.span();
                    self.pos += 1;
                    let (params, result) = self.func_sig()?;
                    if result.is_some() {
                        return Err(Error::at(cspan, "WIT: a constructor has no result"));
                    }
                    self.expect_punct(&WitTokKind::Semi)?;
                    items.push(WitResourceItem::Constructor { params, span: cspan });
                    continue;
                }
                let is_static = self.eat_ident("static");
                let (mname, mspan) = self.name("method")?;
                self.expect_punct(&WitTokKind::Colon)?;
                self.expect_ident("func")?;
                let (params, result) = self.func_sig()?;
                self.expect_punct(&WitTokKind::Semi)?;
                let _ = is_static;
                items.push(WitResourceItem::Method { name: mname, params, result, span: mspan });
            }
            self.expect_punct(&WitTokKind::RBrace)?;
        } else {
            self.expect_punct(&WitTokKind::Semi)?;
        }
        Ok(WitResource { name, items, span })
    }

    /// `(x: t, y: u) -> v`, the parameter and result list of a `func`.
    #[crate::grows_stack]
    fn func_sig(&mut self) -> Result<(Vec<WitParam>, Option<WitType>)> {
        self.expect_punct(&WitTokKind::LParen)?;
        let mut params = Vec::new();
        while !self.at_punct(&WitTokKind::RParen) {
            let (name, span) = self.name("parameter")?;
            self.expect_punct(&WitTokKind::Colon)?;
            let ty = self.ty()?;
            params.push(WitParam { name, ty, span });
            if !self.eat_punct(&WitTokKind::Comma) {
                break;
            }
        }
        self.expect_punct(&WitTokKind::RParen)?;
        let result = if self.eat_punct(&WitTokKind::Arrow) { Some(self.ty()?) } else { None };
        Ok((params, result))
    }

    #[crate::grows_stack]
    fn ty(&mut self) -> Result<WitType> {
        let span = self.span();
        let t = match self.bump() {
            Some(WitTok { kind: WitTokKind::Ident(n), .. }) => n,
            _ => return self.err("WIT: expected a type"),
        };
        let simple = match t.as_str() {
            "bool" => Some(WitType::Bool(span)),
            "u8" => Some(WitType::U8(span)),
            "u16" => Some(WitType::U16(span)),
            "u32" => Some(WitType::U32(span)),
            "u64" => Some(WitType::U64(span)),
            "s8" => Some(WitType::S8(span)),
            "s16" => Some(WitType::S16(span)),
            "s32" => Some(WitType::S32(span)),
            "s64" => Some(WitType::S64(span)),
            "f32" => Some(WitType::F32(span)),
            "f64" => Some(WitType::F64(span)),
            "char" => Some(WitType::Char(span)),
            "string" => Some(WitType::Str(span)),
            _ => None,
        };
        if let Some(ty) = simple {
            return Ok(ty);
        }
        match t.as_str() {
            "list" | "option" | "stream" | "future" => {
                self.expect_punct(&WitTokKind::Lt)?;
                let inner = self.ty()?;
                self.expect_punct(&WitTokKind::Gt)?;
                return Ok(match t.as_str() {
                    "list" => WitType::List(Box::new(inner), span),
                    "option" => WitType::Option(Box::new(inner), span),
                    "stream" => WitType::Stream(Box::new(inner), span),
                    _ => WitType::Future(Box::new(inner), span),
                });
            }
            "own" | "borrow" => {
                self.expect_punct(&WitTokKind::Lt)?;
                let (n, _) = self.name("resource")?;
                self.expect_punct(&WitTokKind::Gt)?;
                return Ok(if t == "own" {
                    WitType::Own(n, span)
                } else {
                    WitType::Borrow(n, span)
                });
            }
            // `result` and `tuple` also stand alone (`result`, `tuple<>`).
            "tuple" | "result" => {
                if !self.eat_punct(&WitTokKind::Lt) {
                    return Ok(match t.as_str() {
                        "result" => WitType::Result(None, None, span),
                        _ => WitType::Tuple(Vec::new(), span),
                    });
                }
                if t == "tuple" {
                    let mut tys = Vec::new();
                    while !self.at_punct(&WitTokKind::Gt) {
                        tys.push(self.ty()?);
                        if !self.eat_punct(&WitTokKind::Comma) {
                            break;
                        }
                    }
                    self.expect_punct(&WitTokKind::Gt)?;
                    return Ok(WitType::Tuple(tys, span));
                }
                // `result<t, e>` with `_` for a missing payload.
                let ok = self.underscore_ty()?;
                let err = if self.eat_punct(&WitTokKind::Comma) {
                    self.underscore_ty()?
                } else {
                    None
                };
                self.expect_punct(&WitTokKind::Gt)?;
                return Ok(WitType::Result(ok, err, span));
            }
            _ => {}
        }
        Ok(WitType::Named(t, span))
    }

    /// A `result` payload slot: `_` or a type.
    #[crate::grows_stack]
    fn underscore_ty(&mut self) -> Result<Option<Box<WitType>>> {
        if self.at_ident("_") {
            self.pos += 1;
            return Ok(None);
        }
        Ok(Some(Box::new(self.ty()?)))
    }

    fn world(&mut self) -> Result<WitWorld> {
        let span = self.span();
        self.expect_ident("world")?;
        let (name, _) = self.name("world")?;
        self.expect_punct(&WitTokKind::LBrace)?;
        let (mut imports, mut exports) = (Vec::new(), Vec::new());
        while !self.at_punct(&WitTokKind::RBrace) {
            let is_export = if self.eat_ident("export") {
                true
            } else if self.eat_ident("import") {
                false
            } else {
                return self.err(format!(
                    "WIT: expected `import` or `export`, found {}",
                    self.describe()
                ));
            };
            let (mut path, pspan) = self.name("interface")?;
            while self.eat_punct(&WitTokKind::Dot) {
                let (seg, _) = self.name("interface")?;
                path.push('.');
                path.push_str(&seg);
            }
            // The versioned form `ns:name@version` ends with `;`.
            if self.eat_punct(&WitTokKind::Colon) {
                let (seg, _) = self.name("interface")?;
                path.push(':');
                path.push_str(&seg);
                if self.eat_punct(&WitTokKind::At) {
                    let start = match self.peek() {
                        Some(t) => t.start,
                        None => return self.err("WIT: expected a version after `@`"),
                    };
                    let mut end = start;
                    loop {
                        let t = match self.peek() {
                            Some(t) => t.clone(),
                            None => break,
                        };
                        match &t.kind {
                            WitTokKind::Semi => break,
                            WitTokKind::Num(_) | WitTokKind::Dot | WitTokKind::At => {
                                end = t.end;
                                self.pos += 1;
                            }
                            WitTokKind::Ident(_) => {
                                end = t.end;
                                self.pos += 1;
                            }
                            _ => return self.err("WIT: malformed interface version"),
                        }
                    }
                    path.push('@');
                    path.push_str(self.src[start..end].trim_end());
                }
            }
            self.expect_punct(&WitTokKind::Semi)?;
            let item = WitWorldItem { iface: path, span: pspan };
            if is_export {
                exports.push(item);
            } else {
                imports.push(item);
            }
        }
        self.expect_punct(&WitTokKind::RBrace)?;
        Ok(WitWorld { name, imports, exports, span })
    }
}

fn punct_spelling(k: &WitTokKind) -> &'static str {
    match k {
        WitTokKind::At => "@",
        WitTokKind::Colon => ":",
        WitTokKind::Eq => "=",
        WitTokKind::Semi => ";",
        WitTokKind::Comma => ",",
        WitTokKind::Dot => ".",
        WitTokKind::LBrace => "{",
        WitTokKind::RBrace => "}",
        WitTokKind::LParen => "(",
        WitTokKind::RParen => ")",
        WitTokKind::Lt => "<",
        WitTokKind::Gt => ">",
        WitTokKind::Arrow => "->",
        WitTokKind::Ident(_) | WitTokKind::Num(_) => "identifier",
    }
}
