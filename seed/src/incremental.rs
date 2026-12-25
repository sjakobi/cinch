//! P29: Blaze-style incremental recompilation (design/incremental-recompilation.md).
//!
//! Three cooperating layers, mirroring REAPER, INCR, and LINK:
//!
//! * REAPER equivalent: [`ItemGraph`], an on-demand whole-program item
//!   graph (modules, values, types, classes, instances, contract fact
//!   nodes) with edges labeled by kind ([`EdgeKind::Surface`] for
//!   type/contract dependences, [`EdgeKind::Body`] for body/call
//!   dependences) and direction (each edge indexes both its dependents
//!   and its dependencies). Nodes and surface edges come from the
//!   `.cinchif` interface metadata and its contract facts (assertion,
//!   temporal, and law rows); body edges come from the checked
//!   declarations' name references, resolved against the same metadata.
//! * INCR equivalent: [`Session`], a persistent recompilation session
//!   with declaration-level dirty sets. A body-only change rechecks the
//!   changed declaration alone; a signature or contract change rechecks
//!   the dependents' closure ([`ItemGraph::dirty_closure`]). The recheck
//!   runs the shared whole-program checker over the minimal module slice
//!   (dirty modules plus their dependency closure, the name-resolution
//!   context) and the report states what was actually touched:
//!   `rechecked` (the dirty declarations), `retyped` (declarations the
//!   slice run re-typed as context), and `kept`.
//! * LINK equivalent: [`Session::link_units`], a declaration-hash-keyed
//!   object cache over the emitted codegen units. Each unit object is
//!   keyed on its owning declaration's [`Item::decl_hash`]; a rebuild
//!   re-places only the units whose key or bytes changed and reuses the
//!   rest. The linked artifact is assembled from the cache objects and
//!   verified against a fresh emission, so deleting the cache costs
//!   time, never correctness (the advisory rule; byte-identity is
//!   pinned by `tests/incremental.rs`).
//!
//! Honesty discipline: latency claims are measured, never assumed.
//! [`SessionReport::timings`] carries real numbers per rebuild. This
//! bootstrap's codegen emits one LLVM module per program
//! (`codegen::emit_for` is whole-program), so unit extraction for the
//! object cache follows a whole-program emission; the cache still keys,
//! diffs, and assembles at declaration granularity and the assembly is
//! verified against the emission. Per-unit emission is a codegen
//! follow-up outside this module's fence.

use crate::ast::{self, Decl, RefKind, RefSite};
use crate::check::{
    DataImport, LitFold, SafetyAssertion, SafetyReport, StageInput, StageMode, StageReport,
    StagingCx, TemporalRow,
};
use crate::core::{
    CtorLayout, FnDef, ForeignPlan, InstanceDef, LawRow, PrimPlan, Program, RewriteRule,
    TargetProfile,
};
use crate::interface::{self, Iface};
use crate::parser::FixityTable;
use crate::{Error, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::{
    load_project, load_project_for, parse_prelude, wit_for_source, write_artifacts,
    PreludeSources, Project,
};

// ============================================================ REAPER: the item graph

/// The namespace an item lives in (values and types resolve apart).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ItemKind {
    /// A module's own surface (its `.cinchif` contract projection).
    Module,
    /// An exported value, constructor, or method unit's declaration.
    Value,
    /// A declared type (data, record, codata, opaque, refinement).
    Type,
    /// A class (`signature`) declaration.
    Class,
    /// An instance declaration.
    Instance,
    /// A contract fact node: one assertion, temporal contract, or law
    /// row of a definition (the P20/P28 contract facts).
    Contract,
}

impl ItemKind {
    fn tag(self) -> &'static str {
        match self {
            ItemKind::Module => "m",
            ItemKind::Value => "v",
            ItemKind::Type => "t",
            ItemKind::Class => "c",
            ItemKind::Instance => "i",
            ItemKind::Contract => "k",
        }
    }

    fn from_tag(tag: &str) -> ItemKind {
        match tag {
            "m" => ItemKind::Module,
            "t" => ItemKind::Type,
            "c" => ItemKind::Class,
            "i" => ItemKind::Instance,
            "k" => ItemKind::Contract,
            _ => ItemKind::Value,
        }
    }
}

/// What part of the dependent a change in the dependency invalidates
/// (the edge kind the design note asks for).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeKind {
    /// The dependent's type/contract surface depends on the
    /// dependency's surface (schemes, instance heads, contract facts).
    Surface,
    /// The dependent's body references the dependency (calls,
    /// constructor uses, value references): code may embed code.
    Body,
}

/// How one item changed between two checked states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// Body identity changed, surface identity held: recheck the
    /// declaration alone (the `.cinchif` chain does not stale).
    Body,
    /// Signature or contract facts changed: recheck the dependents'
    /// closure.
    Surface,
    /// The item is new to the program.
    Added,
    /// The item left the program.
    Removed,
}

/// A graph item's identity and hashes. `id` is `tag:Module.name`
/// (`v:Lib.double`, `t:Lib.Count`, `k:Lib.count-value#f0`, ...).
#[derive(crate::StackClone, Debug)]
pub struct Item {
    pub id: String,
    pub kind: ItemKind,
    pub module: String,
    pub name: String,
    /// Content hash of the item's contract projection (its `.cinchif`
    /// rows: scheme, contract facts, layouts, laws).
    pub surface_hash: String,
    /// Content hash of the item's checked body identity (its units'
    /// `FnDef` state, span-free).
    pub body_hash: String,
    /// Declaration identity: the content hash of `surface_hash` and
    /// `body_hash`. The object cache keys on this.
    pub decl_hash: String,
    /// The contract facts this item carries (normalized spellings): the
    /// labels the graph records.
    pub facts: Vec<String>,
    /// For a contract node: the item the fact is stated for.
    pub owner: Option<String>,
}

/// One labeled dependency edge: `from` depends on `to`.
#[derive(Clone, Debug)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
}

/// The whole-program item graph (REAPER equivalent), built on demand
/// from the `.cinchif` metadata, its contract facts, and the checked
/// declarations' references.
#[derive(Clone, Debug, Default)]
pub struct ItemGraph {
    items: BTreeMap<String, Item>,
    edges: Vec<Edge>,
    /// Edge indices whose `to` is the key (the key's dependents).
    dependents: BTreeMap<String, Vec<usize>>,
    /// Edge indices whose `from` is the key (the key's dependencies).
    dependencies: BTreeMap<String, Vec<usize>>,
}

impl ItemGraph {
    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.get(id)
    }

    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.items.values()
    }

    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// The edges pointing at `id`: who depends on `id`.
    pub fn dependents_of(&self, id: &str) -> Vec<&Edge> {
        match self.dependents.get(id) {
            Some(ix) => ix.iter().map(|i| &self.edges[*i]).collect(),
            None => Vec::new(),
        }
    }

    /// The edges leaving `id`: what `id` depends on.
    pub fn dependencies_of(&self, id: &str) -> Vec<&Edge> {
        match self.dependencies.get(id) {
            Some(ix) => ix.iter().map(|i| &self.edges[*i]).collect(),
            None => Vec::new(),
        }
    }

    /// Every edge between two items (either direction), for probes.
    pub fn edges_between(&self, a: &str, b: &str) -> Vec<&Edge> {
        self.edges
            .iter()
            .filter(|e| (e.from == a && e.to == b) || (e.from == b && e.to == a))
            .collect()
    }

    /// The dirty closure of a change set (INCR's rule): a body-only
    /// change marks its own declaration; a surface/contract change marks
    /// the dependents' closure (transitive over both edge kinds, since a
    /// changed signature can break any dependent's check and a changed
    /// contract fact can break any dependent's fact verification).
    /// Removed items seed their recorded dependents.
    pub fn dirty_closure(&self, changes: &[(String, ChangeKind)]) -> BTreeSet<String> {
        let mut dirty: BTreeSet<String> = BTreeSet::new();
        let mut work: Vec<String> = Vec::new();
        for (id, kind) in changes {
            match kind {
                ChangeKind::Body => {
                    dirty.insert(id.clone());
                }
                ChangeKind::Surface | ChangeKind::Added => {
                    if dirty.insert(id.clone()) {
                        work.push(id.clone());
                    }
                }
                ChangeKind::Removed => {
                    for e in self.dependents_of(id) {
                        if dirty.insert(e.from.clone()) {
                            work.push(e.from.clone());
                        }
                    }
                }
            }
        }
        while let Some(id) = work.pop() {
            for e in self.dependents_of(&id) {
                if dirty.insert(e.from.clone()) {
                    work.push(e.from.clone());
                }
            }
        }
        dirty
    }

    fn insert_item(&mut self, item: Item) {
        self.items.insert(item.id.clone(), item);
    }

    fn insert_edge(&mut self, from: &str, to: &str, kind: EdgeKind) {
        let idx = self.edges.len();
        self.edges.push(Edge {
            from: from.to_string(),
            to: to.to_string(),
            kind,
        });
        self.dependents.entry(to.to_string()).or_default().push(idx);
        self.dependencies.entry(from.to_string()).or_default().push(idx);
    }
}

/// Render an item id from its parts.
pub fn item_id(kind: ItemKind, module: &str, name: &str) -> String {
    format!("{}:{module}.{name}", kind.tag())
}

/// Render a contract fact node's id (the owner is already
/// module-qualified).
pub fn contract_id(owner: &str, fact: &str) -> String {
    format!("k:{owner}#{fact}")
}

/// The kind encoded in a rendered item id.
pub fn kind_of_id(id: &str) -> ItemKind {
    ItemKind::from_tag(id.split(':').next().unwrap_or_default())
}

/// The module-qualified name inside a rendered item id (without the
/// kind tag or any `#fact` suffix).
pub fn name_of_id(id: &str) -> &str {
    let rest = id.split(':').nth(1).unwrap_or_default();
    rest.split('#').next().unwrap_or(rest)
}

// ============================================================ declaration identity

/// The canonical surface projection of one item (the `.cinchif` rows it
/// owns): span-free, so a moved declaration keeps its identity.
fn surface_rows(iface: &Iface, id: &str) -> String {
    let mut out = String::new();
    let module = iface.module.as_str();
    if kind_of_id(id) == ItemKind::Module {
        // A signature query never reads ordinary bodies. The session
        // tracks the evaluator's implementation reads separately.
        return iface.iface_hash();
    }
    let bare = name_of_id(id);
    let local = bare
        .strip_prefix(&format!("{module}."))
        .unwrap_or(bare)
        .to_string();
    for v in &iface.exports.values {
        if local == v.name {
            out.push_str(&format!("v|{}|{}|{}|{}", v.name, v.scheme, v.symbol, v.arity));
        }
    }
    for t in &iface.exports.types {
        if local == t.name {
            out.push_str(&format!("t|{}|{:?}|{}|{:?}", t.name, t.params, t.kind, t.ctors));
            out.push_str(&format!("|fields={:?}", t.fields));
            for l in &iface.layouts {
                if l.name == t.name {
                    out.push_str(&format!("|layout={l:?}"));
                }
            }
        }
        for c in t.ctors.iter().filter(|c| !c.private) {
            if local == c.name {
                out.push_str(&format!("ctor|{}|{}|{:?}|{:?}", c.name, c.tag, c.fields, c.erased));
                // Matching an unboxed constructor binds its payload directly.
                // A constructor-only dependency must see that ABI change.
                if c.name != t.name {
                    if let Some(layout) = iface.layouts.iter().find(|l| l.name == t.name && (l.repr == "unboxed" || l.repr == "niche")) {
                        out.push_str(&format!("|layout={layout:?}"));
                    }
                }
            }
        }
    }
    for s in &iface.exports.signatures {
        if local == s.name {
            out.push_str(&format!("c|{}|{:?}|{:?}", s.name, s.params, s.methods));
        }
    }
    for i in &iface.exports.instances {
        if local == i.id {
            out.push_str(&format!(
                "i|{}|{}|{}|{:?}|{:?}|{}",
                i.id, i.class, i.target, i.ctx, i.methods, i.implicit
            ));
        }
    }
    // Contract facts keyed by owner name.
    for a in &iface.assertions {
        if a.name == local {
            out.push_str(&format!("|assert={:?}", a.facts));
        }
    }
    for c in &iface.contracts {
        if c.name == local {
            out.push_str(&format!("|contract={}|{}|{:?}", c.kind, c.formula, c.assumptions));
        }
    }
    for l in &iface.laws {
        if l.instance == local {
            out.push_str(&format!("|law={}|{}|{}", l.class, l.law, l.status));
        }
    }
    if iface.must_use_names().iter().any(|n| n.as_str() == local) {
        out.push_str("|must-use");
    }
    out
}

/// The span-free body identity of one item: the checked `FnDef` state of
/// the units it owns (elaborated core plus hints; no source positions).
fn body_rows(fns: &[&FnDef]) -> String {
    let mut owned: Vec<&FnDef> = fns.to_vec();
    owned.sort_by(|a, b| a.id.symbol().cmp(&b.id.symbol()));
    let mut out = String::new();
    for f in owned {
        out.push_str(&format!("{}={:?}\n", f.id.symbol(), f));
    }
    out
}

fn hash_of(text: &str) -> String {
    interface::content_hash(text)
}

/// [`surface_rows`] as the query graph reads it: the contract projection
/// of one item, which is what `Query::Signature` answers with.
pub fn surface_text(iface: &Iface, id: &str) -> String {
    surface_rows(iface, id)
}

/// The span-free body text of one item over a function list: the units
/// the item owns (its own symbol, its methods under it, and its hoisted
/// closures), which is what `Query::ElaboratedBody` answers with.
pub fn body_text(module: &str, id: &str, fns: &[FnDef]) -> String {
    let name = name_of_id(id);
    if !name.starts_with(&format!("{module}.")) && name != module {
        return String::new();
    }
    let prefix = format!("{name}.");
    let owned: Vec<&FnDef> = fns
        .iter()
        .filter(|f| f.id.symbol() == name || f.id.as_str().starts_with(&prefix))
        .collect();
    body_rows(&owned)
}

/// The total-body rows an item's contract projection carries: the
/// `ProofClosure` query's answer. A value export's `total_body` and an
/// instance's method bodies are the primitive definitions whose
/// totality the interface states, so they are what a proof consumer
/// reads.
pub fn proof_text(iface: &Iface, id: &str) -> String {
    let bare = name_of_id(id);
    let local = bare
        .strip_prefix(&format!("{}.", iface.module))
        .unwrap_or(bare);
    let mut out = String::new();
    for v in &iface.exports.values {
        if v.name != local {
            continue;
        }
        if let Some(graph) = &v.total_body {
            let mut rows: Vec<String> = graph
                .definitions()
                .map(|d| format!("{}={:?}", d.identity, d.body))
                .collect();
            rows.sort();
            out.push_str(&rows.join("\n"));
        }
    }
    for i in &iface.exports.instances {
        if i.id != local {
            continue;
        }
        let mut rows: Vec<String> = Vec::new();
        for body in &i.method_bodies {
            for d in body.total_body.definitions() {
                rows.push(format!("{}={:?}", d.identity, d.body));
            }
        }
        rows.sort();
        out.push_str(&rows.join("\n"));
    }
    out
}

/// Every item id a module's interface declares, without the module node.
pub fn item_ids_from(iface: &Iface, module: &str) -> Vec<String> {
    let mut out = Vec::new();
    for v in &iface.exports.values {
        out.push(item_id(ItemKind::Value, module, &v.name));
    }
    for t in &iface.exports.types {
        out.push(item_id(ItemKind::Type, module, &t.name));
        for c in t.ctors.iter().filter(|c| !c.private) {
            out.push(item_id(ItemKind::Value, module, &c.name));
        }
    }
    for s in &iface.exports.signatures {
        out.push(item_id(ItemKind::Class, module, &s.name));
    }
    for i in &iface.exports.instances {
        out.push(item_id(ItemKind::Instance, module, &i.id));
    }
    out
}

/// The normalized head symbol of an instance's checked identity. The
/// identity is spelled `<Module>.<instance name>`; the head is the
/// instance's target type, which the interface's export row carries, so
/// this reads it from there and falls back to the instance's own name.
pub fn instance_head(
    identity: &str,
    modules: &BTreeMap<String, crate::driver::query::ModuleView<'_>>,
) -> String {
    for view in modules.values() {
        for i in &view.iface.exports.instances {
            if i.id == identity {
                if let Some(head) = crate::driver::query::head_symbol(&i.target) {
                    return head;
                }
            }
        }
    }
    // An instance whose target does not start with an identifier serves
    // every head: `"*"` keeps the bucket coarse rather than dropping the
    // candidate.
    "*".to_string()
}

// ============================================================ reference extraction

/// The declared surface of one declaration: the type/contract references
/// a change there propagates through.
#[crate::grows_stack]
fn surface_refs(d: &Decl, out: &mut Vec<RefSite>) {
    match d {
        Decl::ValueSig { ty, .. } => ast::collect_type_refs(ty, out),
        Decl::Equation { .. } => {}
        Decl::Resolve(r) => {
            ast::collect_type_refs(&r.target, out);
            if let Some(parent) = &r.extending { ast::collect_type_refs(parent, out); }
            for clause in &r.clauses {
                ast::collect_type_refs(&clause.guard, out);
                for (_, ty) in &clause.method_sigs { ast::collect_type_refs(ty, out); }
            }
        }
        Decl::Data(data) => match &data.body {
            ast::DataBody::Ctors(ctors) => {
                for c in ctors {
                    ast::collect_type_refs(&c.ty, out);
                }
            }
            ast::DataBody::Record { fields, .. } => {
                for f in fields {
                    if let ast::FieldDecl::Field(f) = f {
                        ast::collect_type_refs(&f.ty, out);
                    }
                }
            }
        },
        Decl::Codata(r) => {
            for f in &r.fields {
                if let ast::FieldDecl::Field(f) = f {
                    ast::collect_type_refs(&f.ty, out);
                }
            }
        }
        Decl::OpenData(o) => {
            for c in &o.ctors {
                ast::collect_type_refs(&c.ty, out);
            }
        }
        Decl::TypeAlias(a) => {
            for b in &a.params {
                if let Some(ann) = &b.ann {
                    ast::collect_type_refs(ann, out);
                }
            }
            ast::collect_type_refs(&a.rhs, out);
        }
        Decl::Signature(s) => {
            for (_, ty) in &s.methods {
                ast::collect_type_refs(ty, out);
            }
            for (_, ty) in &s.laws {
                ast::collect_type_refs(ty, out);
            }
        }
        Decl::Instance(i) => {
            for b in &i.forall_binders {
                if let Some(ann) = &b.ann {
                    ast::collect_type_refs(ann, out);
                }
            }
            ast::collect_type_refs(&i.target, out);
            for c in &i.ctx {
                match c {
                    ast::Oblig::Class(c) => {
                        for a in &c.args {
                            ast::collect_type_refs(a, out);
                        }
                    }
                    ast::Oblig::Pred(t) => ast::collect_type_refs(t, out),
                    ast::Oblig::Preserves { pred, .. } => ast::collect_type_refs(pred, out),
                    ast::Oblig::Splice(tm, _) => ast::collect_term_refs(tm, out),
                }
            }
            for (_, ty) in &i.method_sigs {
                ast::collect_type_refs(ty, out);
            }
        }
        Decl::Prop(p) => {
            for b in &p.params {
                if let Some(ann) = &b.ann {
                    ast::collect_type_refs(ann, out);
                }
            }
            ast::collect_type_refs(&p.body, out);
        }
        Decl::TypeFamily(tf) => {
            for b in &tf.params {
                if let Some(ann) = &b.ann {
                    ast::collect_type_refs(ann, out);
                }
            }
            if let Some(rk) = &tf.return_kind {
                ast::collect_type_refs(rk, out);
            }
            for eq in &tf.eqs {
                for arg in &eq.lhs_args {
                    ast::collect_type_refs(arg, out);
                }
                ast::collect_type_refs(&eq.rhs, out);
            }
        }
        Decl::TypeInstance(ti) => {
            out.push(path_ref(RefKind::Type, &ti.family.segments, ti.family.span()));
            for arg in &ti.lhs_args {
                ast::collect_type_refs(arg, out);
            }
            ast::collect_type_refs(&ti.rhs, out);
        }
        Decl::Prim(p) => {
            ast::collect_type_refs(&p.ty, out);
            for b in &p.bodies {
                for u in &b.uses {
                    ast::collect_type_refs(&u.ty, out);
                }
            }
        }
        Decl::Effect(e) => {
            for (_, ty) in &e.ops {
                ast::collect_type_refs(ty, out);
            }
        }
        Decl::Attributed { inner, .. } => surface_refs(inner, out),
        Decl::Module(m) => {
            for d in &m.decls {
                surface_refs(d, out);
            }
        }
        Decl::Foreign(_)
        | Decl::Static(_)
        | Decl::OpaqueType(_)
        | Decl::Extend(_)
        | Decl::Meta(_)
        | Decl::Import(_)
        | Decl::Export(_)
        | Decl::Fixity(_) => {}
    }
}

/// The body of one declaration: the term references whose change the
/// body depends on (calls, constructor uses, value references).
#[crate::grows_stack]
fn body_refs(d: &Decl, out: &mut Vec<RefSite>) {
    match d {
        Decl::Equation { eq, .. } => {
            for term in eq.terms() { ast::collect_term_refs(term, out); }
            local_refs(&eq.locals, out);
        }
        Decl::Instance(i) => {
            for m in &i.methods {
                for term in m.terms() { ast::collect_term_refs(term, out); }
                local_refs(&m.locals, out);
            }
        }
        Decl::Resolve(r) => {
            for clause in &r.clauses {
                for m in &clause.methods {
                    for term in m.terms() { ast::collect_term_refs(term, out); }
                    local_refs(&m.locals, out);
                }
            }
        }
        // A default's body is the class's own code, like an instance
        // method's is the instance's.
        Decl::Signature(s) => {
            for eq in &s.defaults {
                for term in eq.terms() { ast::collect_term_refs(term, out); }
                local_refs(&eq.locals, out);
            }
        }
        Decl::Prim(p) => {
            for b in &p.bodies {
                for w in &b.when {
                    ast::collect_term_refs(w, out);
                }
                if let Some(j) = &b.justify {
                    ast::collect_term_refs(j, out);
                }
            }
        }
        Decl::Attributed { inner, .. } => body_refs(inner, out),
        Decl::Module(m) => {
            for d in &m.decls {
                body_refs(d, out);
            }
        }
        Decl::Data(data) => {
            if let ast::DataBody::Record { fields, .. } = &data.body {
                for f in fields {
                    if let ast::FieldDecl::Splice(tm, _) = f {
                        ast::collect_term_refs(tm, out);
                    }
                }
            }
        }
        Decl::ValueSig { .. }
        | Decl::Codata(_)
        | Decl::OpenData(_)
        | Decl::TypeAlias(_)
        | Decl::Extend(_)
        | Decl::Meta(_)
        | Decl::Prop(_)
        | Decl::TypeFamily(_)
        | Decl::TypeInstance(_)
        | Decl::Foreign(_)
        | Decl::Static(_)
        | Decl::OpaqueType(_)
        | Decl::Effect(_)
        | Decl::Import(_)
        | Decl::Export(_)
        | Decl::Fixity(_) => {}
    }
}

fn local_refs(locals: &[ast::LocalDecl], out: &mut Vec<RefSite>) {
    for l in locals {
        match l {
            ast::LocalDecl::Sig { ty, .. } => ast::collect_type_refs(ty, out),
            ast::LocalDecl::Eq { body, .. }
            | ast::LocalDecl::Bind { body, .. }
            | ast::LocalDecl::Lazy { body, .. } => ast::collect_term_refs(body, out),
        }
    }
}

fn path_ref(kind: RefKind, segments: &[ast::Name], span: crate::lexer::Span) -> RefSite {
    RefSite {
        kind,
        quals: segments[..segments.len().saturating_sub(1)]
            .iter()
            .map(|n| n.text.clone())
            .collect(),
        name: segments.last().map(|n| n.text.clone()).unwrap_or_default(),
        span,
    }
}

// ============================================================ the session

/// One module's cached checked state (user and prelude modules alike).
#[derive(Clone, Debug, Default)]
struct ModuleState {
    total_bodies: Vec<crate::total::Definition>,
    imports: Vec<String>,
    source_hash: String,
    iface: Option<Iface>,
    /// Checked function units (pre-optimization), in check order.
    fns: Vec<FnDef>,
    instances: Vec<InstanceDef>,
    laws: Vec<LawRow>,
    rewrites: Vec<RewriteRule>,
    prims: Vec<PrimPlan>,
    plans: BTreeMap<String, CtorLayout>,
    foreigns: BTreeMap<String, ForeignPlan>,
    /// Report rows this module contributed (merged into the manifest).
    generated: Vec<String>,
    generated_syntax: Vec<(ast::Decl, ast::Span)>,
    literal_folds: Vec<LitFold>,
    data_imports: Vec<DataImport>,
    safety: Vec<SafetyAssertion>,
    temporal: Vec<TemporalRow>,
}

/// A recorded layout segment: the ids, in list order, the checker
/// emitted contiguously for one owner (module name, or empty for the
/// owner-less builtins the checker interleaves).
#[derive(Clone, Debug)]
struct Segment {
    owner: String,
    ids: Vec<String>,
}

/// Group an id list into maximal same-owner segments (the checker's
/// emission shape: one owner's units in check order, interleaved with
/// other owners only at segment boundaries).
fn segment_ids(ids: &[String], modules: &HashSet<String>) -> Vec<Segment> {
    let mut segs: Vec<Segment> = Vec::new();
    for id in ids {
        let owner = owner_module(id, modules).unwrap_or_default();
        match segs.last_mut() {
            Some(s) if s.owner == owner => s.ids.push(id.clone()),
            _ => segs.push(Segment {
                owner,
                ids: vec![id.clone()],
            }),
        }
    }
    segs
}

/// One cache index row (the object cache keys on `decl_hash`).
#[derive(Clone, Debug)]
pub struct CacheRow {
    /// The owning declaration's item id.
    pub decl: String,
    /// The codegen unit's symbol.
    pub symbol: String,
    /// The declaration identity the object is keyed on.
    pub decl_hash: String,
    /// The object bytes' content hash.
    pub object_hash: String,
}

/// The session's link report: what the object cache did this rebuild.
#[derive(Clone, Debug, Default)]
pub struct LinkReport {
    /// Unit symbols re-placed into the cache (new, key changed, or byte
    /// drift).
    pub placed: Vec<String>,
    /// Unit symbols reused from the cache (key and bytes matched).
    pub reused: Vec<String>,
    /// Cache entries dropped (their unit left the program).
    pub dropped: Vec<String>,
    /// The assembled artifact matched a fresh emission byte for byte.
    pub verified: bool,
    /// The cache disagreed with the fresh emission and was repaired
    /// (every unit re-placed); the artifact still matches the emission.
    pub repaired: bool,
    /// The program has no `main` and no foreign exports (a library):
    /// there is no linked artifact to cache, and the artifact set is the
    /// interfaces plus the manifest.
    pub skipped: bool,
}

/// Real timings for one rebuild (milliseconds, wall clock).
#[derive(Clone, Debug, Default)]
pub struct Timings {
    pub parse_ms: f64,
    pub check_ms: f64,
    pub optimize_ms: f64,
    pub emit_ms: f64,
    pub link_ms: f64,
    pub total_ms: f64,
}

/// What one build or rebuild actually did (the driver's own report;
/// `tests/incremental.rs` asserts on these fields, not on timings).
#[derive(Clone, Debug, Default)]
pub struct SessionReport {
    /// Declarations whose identity changed and whose check was redone
    /// (the dirty closure).
    pub rechecked: Vec<String>,
    /// Declarations the slice run re-typed as name-resolution context
    /// but whose identity held (honest disclosure of the checker's
    /// whole-slice entry).
    pub retyped: Vec<String>,
    /// Declarations not touched at all.
    pub kept: Vec<String>,
    /// The user modules the checker ran over. The embedded prelude
    /// family is the implicit base layer of every slice run and is
    /// never listed here (it is hash-stable and never a change source).
    pub typed_modules: Vec<String>,
    /// The classified changes this rebuild responded to.
    pub changes: Vec<(String, ChangeKind)>,
    /// The merged `.cinchif` "checked against" chain verifies.
    pub chain_ok: bool,
    /// The session fell back to a full recheck (the cache fallback
    /// valve: staging inputs, `jpl` profile, instantiation units, new
    /// modules, or layout drift). Correctness first: the fast path
    /// never guesses.
    pub full_rebuild: bool,
    pub link: LinkReport,
    /// What the query graph found this rebuild: the queries that
    /// re-executed and changed, the ones that re-executed and produced
    /// the fingerprint they had (the early cutoffs), the declarations
    /// whose instance searches have to run again, and the counts.
    pub queries: QueryReport,
    pub timings: Timings,
}

/// The query graph's part of a rebuild report.
#[derive(Clone, Debug, Default)]
pub struct QueryReport {
    /// Items whose contract, body, or proof-closure fingerprint moved.
    pub changed: Vec<String>,
    /// Items that re-executed and produced the fingerprint they had
    /// before, so their dependents were reused.
    pub cutoff: Vec<String>,
    /// Declarations whose instance searches consulted a bucket whose
    /// answer moved, including the negative lookups that found nothing.
    pub researched: Vec<String>,
    /// Queries evaluated from scratch.
    pub executed: usize,
    /// Stale entries proven valid by their dependencies' fingerprints.
    pub verified: usize,
    /// Entries already valid at the revision.
    pub hits: usize,
    /// The revision the memo is at.
    pub revision: u64,
    /// The graph was consulted for the dirty set (false on a cold build,
    /// which has no prior state to compare against).
    pub used: bool,
}

/// The persistent recompilation session (INCR equivalent).
pub struct Session {
    entry: PathBuf,
    root: PathBuf,
    entry_stem: String,
    out_dir: PathBuf,
    cache_dir: PathBuf,
    profile: TargetProfile,
    wit: Vec<crate::interface::WitAdapter>,
    prelude: PreludeSources,
    /// Module name to declaring file key (user modules).
    module_file: BTreeMap<String, String>,
    file_root: HashMap<String, String>,
    file_allow_multi: HashMap<String, bool>,
    /// Module name to import names (user modules).
    imports: BTreeMap<String, Vec<String>>,
    /// User modules in dependency order (the driver's project order:
    /// entry modules last).
    order: Vec<String>,
    entry_modules: Vec<String>,
    /// Prelude modules in check order (the embedded family).
    prelude_order: Vec<String>,
    /// File key to current source text.
    texts: BTreeMap<String, String>,
    edits_pending: bool,
    /// File key to the content hash of the text last seen.
    text_hashes: BTreeMap<String, String>,
    /// Checked state for every module (user and prelude).
    states: BTreeMap<String, ModuleState>,
    /// Every module name (user plus prelude) for prefix attribution.
    all_modules: HashSet<String>,
    /// Coherence of the last successfully published interface chain.
    chain_ok: bool,
    /// The recorded emission layout (segment structure) per list, from
    /// the last full check or merge: the merge reproduces this order.
    layouts: Layouts,
    /// The last full run's raw lists (a full run is its own canonical
    /// order; no merge needed).
    run: Option<RunLists>,
    /// The entry's synthesized exit adapter id, when the entry module
    /// defines `main`.
    main_exit: Option<String>,
    /// Staging inputs recorded by the last check (non-empty forces full
    /// rebuilds: per-module input merging is ambiguous).
    staging_inputs: Vec<StageInput>,
    /// Retain earlier readers across partial checks. A complete check
    /// replaces the set, including when a generator stops using a body.
    staged_body_reads: HashSet<String>,
    stage_mode: StageMode,
    graph: Option<ItemGraph>,
    /// The instance-search buckets each declaration's check consulted,
    /// keyed by declaration unit: the query graph's negative-lookup
    /// dependencies (design/compilation-speed.md section 3). A row is
    /// present whether the search found an instance or not.
    searches: BTreeMap<String, Vec<(String, String)>>,
    /// The query graph of the current checked state (built on demand).
    queries: Option<crate::driver::query::Engine<crate::driver::query::Value>>,
    /// The assembled program IR of the last artifact build (the LINK
    /// artifact, also written to `build/<entry>.ll`).
    ir: Option<String>,
    /// Latest converged meta tables and columns from the checker.
    meta_tables: HashMap<String, Vec<Vec<crate::meta_tables::MetaValue>>>,
    meta_table_cols: HashMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default)]
struct Layouts {
    fns: Vec<Segment>,
    instances: Vec<Segment>,
    laws: Vec<Segment>,
    rewrites: Vec<Segment>,
    prims: Vec<Segment>,
}

/// A checked run's raw global lists (pre-optimization).
#[derive(Clone, Debug, Default)]
struct RunLists {
    total_bodies: crate::total::CheckedGraph,
    fns: Vec<FnDef>,
    instances: Vec<InstanceDef>,
    laws: Vec<LawRow>,
    rewrites: Vec<RewriteRule>,
    prims: Vec<PrimPlan>,
    plans: BTreeMap<String, CtorLayout>,
    foreigns: BTreeMap<String, ForeignPlan>,
    full: bool,
}

fn since_ms(t: std::time::Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

impl Session {
    pub fn total_bodies(&mut self) -> Result<crate::total::CheckedGraph> {
        Ok(self.merged_program()?.total_bodies)
    }

    /// Open the project at `entry` and run a full cold build.
    pub fn open(entry: &Path) -> Result<(Session, SessionReport)> {
        let root = entry
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let entry_stem = entry
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let project = load_project(entry)?;
        let wit = wit_for_source(entry)?;
        let parse_started = std::time::Instant::now();
        let prelude = parse_prelude(&wit)?;
        let prelude_parse_ms = since_ms(parse_started);
        let prelude_order = prelude.modules.iter().map(|m| m.name.text.clone()).collect();
        let out_dir = root.join("build");
        let cache_dir = out_dir.join("incr");
        let mut session = Session {
            entry: entry.to_path_buf(),
            root,
            entry_stem,
            out_dir,
            cache_dir,
            profile: TargetProfile::native(),
            wit,
            prelude,
            module_file: BTreeMap::new(),
            file_root: HashMap::new(),
            file_allow_multi: HashMap::new(),
            imports: BTreeMap::new(),
            order: Vec::new(),
            entry_modules: Vec::new(),
            prelude_order,
            texts: BTreeMap::new(),
            edits_pending: false,
            text_hashes: BTreeMap::new(),
            states: BTreeMap::new(),
            all_modules: HashSet::new(),
            chain_ok: false,
            layouts: Layouts::default(),
            run: None,
            main_exit: None,
            staging_inputs: Vec::new(),
            staged_body_reads: HashSet::new(),
            stage_mode: StageMode::Refresh,
            graph: None,
            searches: BTreeMap::new(),
            queries: None,
            ir: None,
            meta_tables: HashMap::new(),
            meta_table_cols: HashMap::new(),
        };
        session.texts = session.install_project(project);
        let mut report = session.rebuild_from_texts()?;
        report.timings.parse_ms += prelude_parse_ms;
        report.timings.total_ms += prelude_parse_ms;
        Ok((session, report))
    }

    /// Change one file's text in memory (the session's edit surface; the
    /// tests edit without racing the disk).
    pub fn set_source(&mut self, file: &str, text: &str) {
        if self.texts.get(file).map(String::as_str) != Some(text) {
            self.texts.insert(file.to_string(), text.to_string());
            self.edits_pending = true;
        }
    }

    /// Re-read every project file from disk and rebuild incrementally.
    #[crate::grows_stack]
    pub fn rebuild(&mut self) -> Result<SessionReport> {
        let project = load_project(&self.entry)?;
        self.texts = self.install_project(project);
        self.rebuild_from_texts()
    }

    /// Rebuild after in-memory [`Session::set_source`] edits.
    pub fn rebuild_edits(&mut self) -> Result<SessionReport> {
        if self.edits_pending {
            let project = load_project_for(
                &self.entry,
                &crate::core::BuildProfiles::native(),
                None,
                Some(&self.texts),
                false,
            )?;
            let sources = self.install_project(project);
            // Keep edits to files that temporarily leave the import graph.
            self.texts.extend(sources);
        }
        self.rebuild_from_texts()
    }

    /// The item graph of the current checked state (built on demand).
    pub fn graph(&mut self) -> Result<&ItemGraph> {
        if self.graph.is_none() {
            let g = self.build_graph()?;
            self.graph = Some(g);
        }
        Ok(self.graph.as_ref().expect("graph just built"))
    }

    /// The assembled program IR of the last artifact build.
    pub fn ir_artifact(&self) -> Option<&str> {
        self.ir.as_deref()
    }

    /// Demand one query of the current state and return its value's text
    /// (`""` for an instance answer). This is the query graph's read path:
    /// a front end that wants one signature or one unit's IR asks for it
    /// and nothing else is recomputed.
    pub fn query(&mut self, key: crate::driver::query::Query) -> Result<String> {
        // The engine moves out of the session for the demand, so the state
        // can borrow the session immutably while the engine is mutably
        // held here.
        let mut engine = self
            .queries
            .take()
            .ok_or_else(|| Error::plain("the session has no query graph yet: build it first"))?;
        let mut units: BTreeMap<String, String> = BTreeMap::new();
        if let Some(ir) = &self.ir {
            if let Ok(split) = split_ir(ir) {
                for (symbol, text) in split.units {
                    units.insert(symbol, text);
                }
            }
        }
        let inline: BTreeMap<String, String> = BTreeMap::new();
        let result = {
            let mut state = self.query_state(units, inline);
            crate::driver::query::get(&mut engine, &mut state, &key)
        };
        self.queries = Some(engine);
        match result? {
            crate::driver::query::Value::Text(t) => Ok(t),
            crate::driver::query::Value::MetaRows(r) => Ok(r.fingerprint_hex()),
            crate::driver::query::Value::Evicted { digest, .. } => Ok(digest),
            crate::driver::query::Value::Instances(_) => Ok(String::new()),
        }
    }

    /// The instance buckets a declaration's check consulted, as
    /// `(class, head)`: the query graph's negative-lookup dependencies.
    pub fn instance_searches(&self, decl: &str) -> Vec<(String, String)> {
        self.searches.get(decl).cloned().unwrap_or_default()
    }

    /// The build directory (artifact home).
    pub fn out_dir(&self) -> &Path {
        &self.out_dir
    }

    /// The object cache directory.
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    // -------------------------------------------------------- project shape

    fn install_project(&mut self, project: Project) -> BTreeMap<String, String> {
        let module_file: BTreeMap<_, _> = project
            .module_file
            .into_iter()
            .map(|(module, file)| (module, file.display().to_string()))
            .collect();
        let imports: BTreeMap<_, _> = project.imports.into_iter().collect();
        if self.module_file != module_file
            || self.file_root != project.file_root
            || self.file_allow_multi != project.file_allow_multi
            || self.imports != imports
            || self.order != project.order
            || self.entry_modules != project.entry_modules
        {
            self.all_modules = super::prelude_module_names()
                .into_iter()
                .chain(module_file.keys().cloned())
                .collect();
            self.module_file = module_file;
            self.file_root = project.file_root;
            self.file_allow_multi = project.file_allow_multi;
            self.imports = imports;
            self.order = project.order;
            self.entry_modules = project.entry_modules;
            self.text_hashes.clear();
            self.states.clear();
            self.searches.clear();
            self.graph = None;
            self.queries = None;
        }
        self.edits_pending = false;
        project.sources.into_iter().collect()
    }

    // -------------------------------------------------------- the rebuild

    #[crate::grows_stack]
    fn rebuild_from_texts(&mut self) -> Result<SessionReport> {
        let result = self.rebuild_impl(self.text_hashes.is_empty());
        if result.is_err() {
            // A slice can fail after replacing some of the checked state.
            // Make the next request rebuild the entire project, including
            // when it submits the same invalid text or undoes the edit.
            self.text_hashes.clear();
            self.graph = None;
            self.queries = None;
        }
        result
    }

    #[crate::grows_stack]
    fn rebuild_impl(&mut self, cold: bool) -> Result<SessionReport> {
        let t_total = std::time::Instant::now();
        let mut timings = Timings::default();
        let mut report = SessionReport::default();

        // 1. Which files changed since the last check?
        let mut changed_files = HashSet::new();
        for (file, text) in &self.texts {
            let h = interface::content_hash(text);
            match self.text_hashes.get(file) {
                Some(prev) if *prev == h => {}
                _ => {
                    changed_files.insert(file);
                    self.text_hashes.insert(file.clone(), h);
                }
            }
        }
        let changed_modules: Vec<String> = self
            .order
            .iter()
            .filter(|m| {
                self.module_file
                    .get(*m)
                    .map(|f| changed_files.contains(f))
                    .unwrap_or(false)
            })
            .cloned()
            .collect();

        if !cold && changed_modules.is_empty() {
            // Unchanged rebuild: hash comparison and graph bookkeeping
            // only. Nothing is rechecked and nothing is re-emitted.
            for m in &self.order {
                for id in self.item_ids_of(m) {
                    report.kept.push(id);
                }
            }
            report.chain_ok = self.chain_ok;
            // The memo is still valid at the revision: report the state it
            // is in rather than claiming the graph was not consulted. An
            // unchanged rebuild is exactly the case the memo exists for, so
            // its counts are zero executions and no moved query.
            if let Some(engine) = &self.queries {
                report.queries = QueryReport {
                    used: true,
                    revision: engine.revision(),
                    ..QueryReport::default()
                };
            }
            report.timings.total_ms = since_ms(t_total);
            self.write_rebuild_manifest(&report)?;
            return Ok(report);
        }

        // 2. The fallback valve: cases where a faithful merge of cached
        //    and fresh state is not provable. Correctness first.
        let new_module_edit = changed_modules.iter().any(|m| {
            self.states
                .get(m)
                .map(|s| s.iface.is_none())
                .unwrap_or(true)
        });
        let unit_installs = self.states.values().any(|s| {
            s.iface
                .as_ref()
                .map(|i| !i.units.is_empty())
                .unwrap_or(false)
        });
        let mut full = cold
            || self.profile.jpl
            || !self.staging_inputs.is_empty()
            || changed_modules.iter().any(|m| self.staged_body_reads.contains(m))
            || unit_installs
            || new_module_edit;

        // 3. The recheck rounds: the changed modules (round 1) classify
        //    the change kinds; the dirty closure then widens the slice
        //    (round 2 and beyond) until the classification is stable.
        let mut checked: BTreeSet<String> = BTreeSet::new();
        let mut changes: Vec<(String, ChangeKind)> = Vec::new();
        let mut dirty: BTreeSet<String> = BTreeSet::new();
        let mut t_parse = 0.0;
        let mut t_check = 0.0;
        let mut rounds = 0;
        loop {
            rounds += 1;
            if rounds > 8 {
                return Err(Error::plain(
                    "incremental recompilation did not reach a stable dirty set in 8 rounds",
                ));
            }
            let want: BTreeSet<String> = if full {
                self.order.iter().cloned().collect()
            } else if rounds == 1 {
                changed_modules.iter().cloned().collect()
            } else {
                dirty
                    .iter()
                    .filter_map(|id| self.module_of_item(id))
                    .collect()
            };
            let slice = if full {
                self.order.clone()
            } else {
                self.slice_with_deps(&want)
            };
            if slice.iter().all(|m| checked.contains(m)) {
                break;
            }
            let (parse_ms, check_ms, drift) = self.check_slice(&slice, &mut checked, &mut changes)?;
            t_parse += parse_ms;
            t_check += check_ms;
            if drift && !full {
                // The merge cannot be proven faithful (a fresh
                // owner-less unit, or captured staging inputs): full
                // recheck.
                full = true;
                continue;
            }
            if full {
                break;
            }
            let closure = self.query_dirty(&changes)?;
            if closure == dirty {
                break;
            }
            dirty = closure;
        }
        timings.parse_ms = t_parse;
        timings.check_ms = t_check;
        report.changes = changes.clone();
        report.full_rebuild = full;

        // 4. The dirty set is the report's `rechecked`.
        dirty = self.query_dirty(&changes)?;
        report.rechecked = dirty.iter().cloned().collect();

        // 5. Merge the checked state into the canonical program, then
        //    run the whole-program passes (optimize, emit) exactly as a
        //    cold build would. A library program (no `main`, no foreign
        //    exports) has no linked artifact: its artifact set is the
        //    interfaces plus the manifest (the driver's `check` mode).
        let t_opt = std::time::Instant::now();
        let merged = self.merged_program()?;
        let can_emit =
            merged.main.is_some() || merged.foreigns.values().any(|p| p.export);
        let (opt_program, opt) = crate::specialize::optimize(&merged, &self.profile)?;
        timings.optimize_ms = since_ms(t_opt);
        if can_emit {
            let t_emit = std::time::Instant::now();
            // Reference counting after specialization, as in a cold
            // build (design/reclamation.md section 4).
            let counted = crate::rc::insert(opt_program.clone(), &self.profile)?;
            let ir = crate::codegen::emit_for(&self.profile, &counted)?;
            timings.emit_ms = since_ms(t_emit);

            // 6. LINK: the declaration-keyed object cache assembles the
            //    artifact and re-places only changed units.
            let t_link = std::time::Instant::now();
            let link = self.link_units(&ir)?;
            timings.link_ms = since_ms(t_link);
            report.link = link;
            let ir_path = self.out_dir.join(format!("{}.ll", self.entry_stem));
            std::fs::write(&ir_path, &ir)
                .map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
            self.ir = Some(ir);
        } else {
            report.link.skipped = true;
            self.ir = None;
        }

        // 7. Artifacts: interfaces, manifest, and the linked IR.
        let ifaces = self.merged_ifaces();
        let contract_hashes = interface::contract_hashes(&ifaces);
        let stage = self.merged_report();
        let manifest_path = self.out_dir.join(format!("{}.manifest.json", self.entry_stem));
        write_artifacts(
            &self.out_dir,
            &self.entry_stem,
            &ifaces,
            &manifest_path,
            &stage,
            &opt_program,
            None,
            &opt,
            &self.profile,
            &crate::core::BuildProfiles::of_target(&self.profile),
            &crate::driver::ModuleAvailability::untracked(
                "the incremental session resolves no package manifest, so it compiles one module set",
            ),
            &self.wit,
            // The session has no `--rebuild` flag of its own: the CLI
            // flag is the driver's. A store entry that disagrees with the
            // session's interfaces is still a hard error here.
            &crate::driver::DriverOptions::default(),
            &crate::driver::LinkPlan::default(),
            crate::driver::Mode::EmitIr,
            &contract_hashes,
            None,
            // A session lowers module by module: it depends on contracts.
            &ifaces.iter().map(|iface| (iface.module.clone(), contract_hashes[iface.module.as_str()].clone(), None)).collect::<Vec<_>>(),
        )?;
        report.chain_ok = interface::verify_chain_with(&ifaces, &contract_hashes).is_ok();

        // 7b. The query graph over the state this rebuild produced. The
        //     demand re-executes what a re-checked module invalidated and
        //     verifies the rest by fingerprint, so the report states what
        //     the change actually reached (`queries.changed`) and what it
        //     did not have to (`queries.cutoff`).
        report.queries = self.refresh_queries(&checked, &opt_program.inline)?;

        // 8. Kept and retyped: everything else, split by whether the
        //    checker re-typed it in a slice run.
        let retyped: BTreeSet<String> = checked
            .iter()
            .flat_map(|m| self.item_ids_of(m))
            .collect();
        for m in &self.order {
            for id in self.item_ids_of(m) {
                if report.rechecked.contains(&id) {
                    continue;
                }
                if retyped.contains(&id) {
                    report.retyped.push(id);
                } else {
                    report.kept.push(id);
                }
            }
        }
        report.typed_modules = checked
            .iter()
            .filter(|m| self.order.contains(*m))
            .cloned()
            .collect();
        timings.total_ms = since_ms(t_total);
        report.timings = timings;
        self.write_rebuild_manifest(&report)?;
        self.chain_ok = report.chain_ok;
        Ok(report)
    }

    /// The dirty closure over the current graph for an accumulated
    /// change set (the graph is built on demand).
    fn graph_dirty(&mut self, changes: &[(String, ChangeKind)]) -> Result<BTreeSet<String>> {
        let g = self.build_graph()?;
        Ok(g.dirty_closure(changes))
    }

    /// The dirty set of a change set from the query graph: everything that
    /// recorded a read of something the change moved. This is the
    /// precision win over [`Session::graph_dirty`]: that closure follows
    /// the reference edges the source spells, so a changed declaration
    /// reaches every declaration that names it; this one follows the reads
    /// the evaluations actually performed, so an item that names a changed
    /// declaration only from a body whose fingerprint the change cannot
    /// move stays clean, and an item whose instance search consulted a
    /// bucket whose answer moved becomes dirty even though no reference
    /// edge connects the two.
    ///
    /// The fallback is deliberate and named: a query the state cannot
    /// answer, or a state the session has not built yet, falls back to the
    /// edge closure, so a bug here costs time and never a stale build.
    fn query_dirty(&mut self, changes: &[(String, ChangeKind)]) -> Result<BTreeSet<String>> {
        if self.queries.is_none() {
            return self.graph_dirty(changes);
        }
        let mut seeds: BTreeSet<crate::driver::query::Query> = BTreeSet::new();
        for (id, kind) in changes {
            match kind {
                ChangeKind::Body => {
                    seeds.insert(crate::driver::query::Query::ElaboratedBody(id.clone()));
                }
                ChangeKind::Surface | ChangeKind::Added | ChangeKind::Removed => {
                    seeds.insert(crate::driver::query::Query::Signature(id.clone()));
                }
            }
        }
        let engine = match self.queries.as_ref() {
            Some(e) => e,
            None => return self.graph_dirty(changes),
        };
        let mut stale = engine.stale_from(&seeds);
        stale.extend(seeds);
        let mut out: BTreeSet<String> = BTreeSet::new();
        for q in stale {
            if let Some(item) = q.item() {
                out.insert(item.to_string());
            }
        }
        Ok(out)
    }

    /// Assemble the query state from the current checked state: the module
    /// views, the reference dependencies, the search rows, and the
    /// per-unit emission. The state borrows `self`, so it is built, used
    /// for one round, and dropped.
    fn query_state(
        &self,
        units: BTreeMap<String, String>,
        inline: BTreeMap<String, String>,
    ) -> crate::driver::query::QueryState<'_> {
        let mut modules: BTreeMap<String, crate::driver::query::ModuleView<'_>> =
            BTreeMap::new();
        let mut order = self.prelude_order.clone();
        order.extend(self.order.iter().cloned());
        for m in &order {
            let Some(state) = self.states.get(m) else { continue };
            let Some(iface) = &state.iface else { continue };
            modules.insert(
                m.clone(),
                crate::driver::query::ModuleView {
                    source_hash: &state.source_hash,
                    iface,
                    fns: &state.fns,
                },
            );
        }
        // The reference dependencies are the item graph's edges, which are
        // built from the parsed reference sites.
        let mut deps: BTreeMap<String, crate::driver::query::Deps> = BTreeMap::new();
        if let Some(g) = &self.graph {
            for e in g.edges() {
                let entry = deps.entry(e.from.clone()).or_default();
                match e.kind {
                    EdgeKind::Surface => entry.surface.push(e.to.clone()),
                    EdgeKind::Body => entry.body.push(e.to.clone()),
                }
            }
        }
        for d in deps.values_mut() {
            d.surface.sort();
            d.surface.dedup();
            d.body.sort();
            d.body.dedup();
        }
        let mut program = Program::from_functions(Vec::new());
        program.instances = self.merged_instance_rows();
        let mut state = crate::driver::query::QueryState::of(
            modules,
            &program,
            deps,
            self.searches.clone(),
        );
        // The contract fact nodes' own text, which is what their
        // signatures answer with.
        if let Some(g) = &self.graph {
            for item in g.items() {
                if item.kind == ItemKind::Contract {
                    state
                        .facts
                        .insert(item.id.clone(), item.facts.join("\n"));
                }
            }
        }
        state.high_durability_modules = self.prelude_order.iter().cloned().collect();
        state.set_emission(units, inline);

        let reg = crate::meta_tables::TableRegistry::with_builtins();
        for (tname, rows) in &self.meta_tables {
            if rows.is_empty() {
                continue;
            }
            let Some(schema) = reg.lookup(tname) else {
                continue;
            };
            let tid = schema.id;
            let scope = match schema.step {
                crate::meta_tables::TableStep::Step4World => crate::meta_tables::MetaScope::World,
                _ => crate::meta_tables::MetaScope::Package,
            };
            let canonical = crate::meta_tables::CanonicalRows::from_meta_rows(
                tid,
                scope,
                schema.lattice.is_some(),
                schema.columns.len() as u16,
                rows.clone(),
            );
            state.meta_tables.insert((scope, tid), canonical);
            state.demanded_tables.insert((scope, tid));
            if !schema.key_columns.is_empty() {
                state.demanded_indices.insert((scope, tid, 0));
            }
        }
        for m in &order {
            let Some(st) = self.states.get(m) else {
                continue;
            };
            if !st.generated.is_empty() {
                let mut g = st.generated.clone();
                g.sort();
                state.generated_decls.insert(m.clone(), g.join("\n"));
            }
            if let Some(iface) = &st.iface {
                if !iface.call_summary.summary_digest.is_empty() {
                    state.core_analysis_facts.insert(
                        (m.clone(), crate::driver::query::CoreFactKind::CallSummary),
                        iface.call_summary.summary_digest.clone(),
                    );
                }
                if !iface.meta_rules.is_empty() {
                    let rule_names: Vec<&str> = iface.meta_rules.iter().map(|r| r.name.as_str()).collect();
                    state.meta_strata.insert(
                        (crate::meta_tables::MetaScope::World, 0),
                        rule_names.join(","),
                    );
                }
            }
            for f in &st.fns {
                state.core_analysis_facts.insert(
                    (f.id.to_string(), crate::driver::query::CoreFactKind::Usage),
                    format!("params={}", f.params.len()),
                );
            }
        }
        if !self.meta_tables.is_empty() {
            state
                .meta_strata
                .entry((crate::meta_tables::MetaScope::Package, 0))
                .or_insert_with(|| format!("tables={}", self.meta_tables.len()));
        }
        state
    }

    /// Demand the query graph over the state this rebuild produced, and
    /// report what it found. Every module the checker re-typed is forced:
    /// its source input may be identical (a recheck of a dependent whose
    /// context changed) while its checked state is new, and a fingerprint
    /// comparison against an input that did not move would otherwise keep
    /// a value the fresh check replaced. The prior fingerprint is kept
    /// through the recomputation, so a recheck that reproduces the value
    /// still reports a cutoff.
    fn refresh_queries(
        &mut self,
        checked: &BTreeSet<String>,
        inline_facts: &BTreeMap<String, crate::simplify::InlineFacts>,
    ) -> Result<QueryReport> {
        // The item graph supplies the reference dependencies. It is built
        // on demand and kept, because the query state reads its edges.
        let g = self.build_graph()?;
        self.graph = Some(g);
        let mut units: BTreeMap<String, String> = BTreeMap::new();
        if let Some(ir) = &self.ir {
            if let Ok(split) = split_ir(ir) {
                for (symbol, text) in split.units {
                    units.insert(symbol, text);
                }
            }
        }
        // The optimizer's per-unit facts, straight from the simplifier: how
        // many sites it inlined into each unit and how many nodes those
        // copies added. These are what `OptSummary` answers with.
        let inline: BTreeMap<String, String> = inline_facts
            .iter()
            .map(|(unit, f)| {
                let mut callees = f.callees.clone();
                callees.sort();
                callees.dedup();
                (
                    unit.clone(),
                    format!("sites={} nodes={} callees={}", f.sites, f.nodes, callees.join(",")),
                )
            })
            .collect();
        let mut engine = self
            .queries
            .take()
            .unwrap_or_else(crate::driver::query::Engine::new);
        let emitted = !self.ir.as_deref().unwrap_or("").is_empty();
        let analysis = {
            let mut state = self.query_state(units, inline);
            // The forced set: every item of every module the checker ran
            // over, at both layers, because both were recomputed.
            let forced: Vec<crate::driver::query::Query> = checked
                .iter()
                .flat_map(|m| {
                    let mut keys = vec![crate::driver::query::Query::source(m)];
                    for id in self.item_ids_of(m) {
                        keys.push(crate::driver::query::Query::Signature(id.clone()));
                        keys.push(crate::driver::query::Query::ElaboratedBody(id));
                    }
                    keys
                })
                .collect();
            engine.force(forced);
            let a = crate::driver::query::analyze(&mut engine, &mut state)?;
            if emitted {
                engine.reclaim_core_analysis_after_emit();
            }
            a
        };
        let out = QueryReport {
            changed: analysis.changed.iter().cloned().collect(),
            cutoff: analysis.cutoff.iter().cloned().collect(),
            researched: analysis.researched.iter().cloned().collect(),
            executed: analysis.report.executed,
            verified: analysis.report.verified,
            hits: analysis.report.hits,
            revision: analysis.report.revision,
            used: true,
        };
        self.queries = Some(engine);
        Ok(out)
    }

    /// The instance rows the query state's buckets are built from.
    fn merged_instance_rows(&self) -> Vec<InstanceDef> {
        let mut out: Vec<InstanceDef> = Vec::new();
        for state in self.states.values() {
            out.extend(state.instances.iter().cloned());
        }
        out
    }

    /// The module a rendered item id belongs to.
    fn module_of_item(&self, id: &str) -> Option<String> {
        let name = name_of_id(id);
        if self.all_modules.contains(name) {
            Some(name.to_owned())
        } else {
            owner_module(name, &self.all_modules)
        }
    }

    /// Every item id a module owns in the current checked state.
    fn item_ids_of(&self, module: &str) -> Vec<String> {
        let mut out = vec![item_id(ItemKind::Module, module, "")];
        let Some(state) = self.states.get(module) else {
            return out;
        };
        let Some(iface) = &state.iface else {
            return out;
        };
        let items = self.item_ids_from_iface(iface, module);
        // The contract fact nodes: one per assertion, temporal contract,
        // or law row of a definition (the P20/P28 facts). They are items
        // in the graph, so they are items of the module.
        for id in &items {
            for (ix, _) in contract_facts_of(iface, id).iter().enumerate() {
                out.push(contract_id(name_of_id(id), &format!("f{ix}")));
            }
        }
        out.extend(items);
        out
    }

    fn item_ids_from_iface(&self, iface: &Iface, module: &str) -> Vec<String> {
        let mut out = Vec::new();
        for v in &iface.exports.values {
            out.push(item_id(ItemKind::Value, module, &v.name));
        }
        for t in &iface.exports.types {
            out.push(item_id(ItemKind::Type, module, &t.name));
            for c in t.ctors.iter().filter(|c| !c.private) {
                out.push(item_id(ItemKind::Value, module, &c.name));
            }
        }
        for s in &iface.exports.signatures {
            out.push(item_id(ItemKind::Class, module, &s.name));
        }
        for i in &iface.exports.instances {
            out.push(item_id(ItemKind::Instance, module, &i.id));
        }
        out
    }

    /// The dirty modules plus the dependency closure the whole-program
    /// checker needs to resolve their names, in project order (entry
    /// modules last, exactly as the cold driver checks).
    fn slice_with_deps(&self, want: &BTreeSet<String>) -> Vec<String> {
        let mut slice: BTreeSet<String> = want.clone();
        let mut work: Vec<String> = want.iter().cloned().collect();
        while let Some(m) = work.pop() {
            for dep in self.imports.get(&m).into_iter().flatten() {
                if self.module_file.contains_key(dep) && slice.insert(dep.clone()) {
                    work.push(dep.clone());
                }
            }
        }
        self.order
            .iter()
            .filter(|m| slice.contains(*m))
            .cloned()
            .collect()
    }

    /// Check one slice: parse what is needed, run the shared checker,
    /// absorb the results into the per-module state, and classify
    /// per-item changes against the prior identity. Returns (parse ms,
    /// check ms, loose-unit drift).
    #[crate::grows_stack]
    fn check_slice(
        &mut self,
        slice: &[String],
        checked: &mut BTreeSet<String>,
        changes: &mut Vec<(String, ChangeKind)>,
    ) -> Result<(f64, f64, bool)> {
        // The cached item graph describes the checked state this call is
        // about to replace, and the object cache's declaration hashes read
        // it. Dropping it here is what keeps a cached graph from ever
        // answering about a state it was not built from.
        self.graph = None;
        let t0 = std::time::Instant::now();
        let prelude = &self.prelude;
        let prelude_fixities = prelude.base.clone();
        let mut module_fixities: HashMap<String, FixityTable> = prelude.fixities.clone();
        let mut exported_fixities = prelude.exported_fixities.clone();
        let mut parsed_by_file: HashMap<String, crate::parser::ParsedModules> = HashMap::new();
        let mut modules: Vec<crate::ast::Module> = Vec::new();
        for name in slice {
            let file = self.module_file[name].clone();
            if !parsed_by_file.contains_key(&file) {
                let parsed = self.parse_file(&file, &self.texts[&file], &prelude_fixities, &exported_fixities)?;
                for (m, f) in &parsed.fixities {
                    module_fixities.insert(m.clone(), f.clone());
                }
                for (m, f) in &parsed.exported_fixities {
                    exported_fixities.insert(m.clone(), f.clone());
                }
                parsed_by_file.insert(file.clone(), parsed);
            }
            let parsed = &parsed_by_file[&file];
            let m = parsed
                .modules
                .iter()
                .find(|m| m.name.text == *name)
                .cloned()
                .ok_or_else(|| Error::plain(format!("{file}: no module {name}")))?;
            modules.push(m);
        }
        let parse_ms = since_ms(t0);

        let t1 = std::time::Instant::now();
        let mut hashes: HashMap<String, String> = HashMap::new();
        let mut files: HashMap<String, String> = HashMap::new();
        for name in slice {
            let file = self.module_file[name].clone();
            hashes.insert(name.clone(), self.text_hashes[&file].clone());
            files.insert(name.clone(), file);
        }
        let scx = StagingCx {
            fixities: module_fixities,
            files,
            prior_inputs: Vec::new(),
            mode: self.stage_mode,
            workdir: self.root.clone(),
            entry_modules: self.entry_modules.clone(),
            schema_tool: std::env::var("CINCH_SCHEMA_TOOL").ok(),
            ..Default::default()
        };
        let (program, ifaces, report, _diags, searches) =
            crate::check::check_program_multi_full_recorded(
                &prelude.modules,
                &modules,
                &hashes,
                &scx,
                &self.wit,
                &self.profile,
            )?;
        // The instance-search buckets this run consulted, as the query
        // graph's negative-lookup dependencies: `(declaration unit,
        // class, head)`. The rows cover the whole slice, so they replace
        // the modules the run covered and leave every other module's rows
        // alone.
        let covered_now: BTreeSet<String> = slice.iter().cloned().collect();
        self.searches.retain(|decl, _| {
            owner_module(decl, &self.all_modules)
                .map(|m| !covered_now.contains(&m))
                .unwrap_or(true)
        });
        for (decl, class, head) in searches {
            self.searches
                .entry(decl)
                .or_default()
                .push((class, head));
        }
        for rows in self.searches.values_mut() {
            rows.sort();
            rows.dedup();
        }
        let check_ms = since_ms(t1);

        // Group the run's rows per module (longest module prefix; the
        // checker's units spell out `Module.name`).
        let slice_set: BTreeSet<String> = slice.iter().cloned().collect();
        let all = &self.all_modules;
        let mut fns_by: HashMap<String, Vec<FnDef>> = HashMap::new();
        let mut loose: Vec<FnDef> = Vec::new();
        for f in &program.fns {
            match owner_module(&f.id.symbol(), all) {
                Some(m) => fns_by.entry(m).or_default().push(f.clone()),
                None => loose.push(f.clone()),
            }
        }
        let mut totals_by: HashMap<String, Vec<crate::total::Definition>> = HashMap::new();
        for definition in program.total_bodies.definitions() {
            if let Some(owner) = owner_module(&definition.identity, all).or_else(|| slice.last().cloned()) {
                totals_by.entry(owner).or_default().push(definition.clone());
            }
        }
        let mut inst_by: HashMap<String, Vec<InstanceDef>> = HashMap::new();
        for i in &program.instances {
            if let Some(m) = owner_module(&i.id.symbol(), all) {
                inst_by.entry(m).or_default().push(i.clone());
            }
        }
        let mut laws_by: HashMap<String, Vec<LawRow>> = HashMap::new();
        for l in &program.laws {
            if let Some(m) = owner_module(&l.instance, all) {
                laws_by.entry(m).or_default().push(l.clone());
            }
        }
        let mut rew_by: HashMap<String, Vec<RewriteRule>> = HashMap::new();
        for r in &program.rewrites {
            rew_by.entry(r.module.clone()).or_default().push(r.clone());
        }
        let mut prims_by: HashMap<String, Vec<PrimPlan>> = HashMap::new();
        for p in &program.prims {
            prims_by.entry(p.module.clone()).or_default().push(p.clone());
        }
        let mut plans_by: HashMap<String, BTreeMap<String, CtorLayout>> = HashMap::new();
        for (k, v) in &program.plans {
            let m = owner_module(k, all).unwrap_or_default();
            plans_by.entry(m).or_default().insert(k.clone(), v.clone());
        }
        let mut foreigns_by: HashMap<String, BTreeMap<String, ForeignPlan>> = HashMap::new();
        for (k, v) in &program.foreigns {
            let m = owner_module(k, all).unwrap_or_default();
            foreigns_by.entry(m).or_default().insert(k.clone(), v.clone());
        }
        let mut gen_by: HashMap<String, Vec<String>> = HashMap::new();
        for (m, names) in &report.generated {
            gen_by.entry(m.clone()).or_default().extend(names.clone());
        }
        let mut syntax_by: HashMap<_, _> = report.generated_syntax.iter().cloned().collect();
        let mut folds_by: HashMap<String, Vec<LitFold>> = HashMap::new();
        for f in &report.literal_folds {
            if let Some(m) = owner_module(&f.unit, all) {
                folds_by.entry(m).or_default().push(f.clone());
            }
        }
        let mut di_by: HashMap<String, Vec<DataImport>> = HashMap::new();
        for d in &report.data_imports {
            di_by.entry(d.module.clone()).or_default().push(d.clone());
        }
        let mut safety_by: HashMap<String, Vec<SafetyAssertion>> = HashMap::new();
        for a in &report.safety.assertions {
            if let Some(m) = owner_module(&a.definition, all) {
                safety_by.entry(m).or_default().push(a.clone());
            }
        }
        let mut temp_by: HashMap<String, Vec<TemporalRow>> = HashMap::new();
        for t in &report.temporal {
            if let Some(m) = owner_module(&t.definition, all) {
                temp_by.entry(m).or_default().push(t.clone());
            }
        }
        // Staging inputs have no per-module merge story: any captured
        // input forces the caller back to a full rebuild (drift below).
        let mut drift = !report.inputs.is_empty();
        if !report.inputs.is_empty() {
            self.staging_inputs = report.inputs.clone();
        }
        if slice_set.len() == self.order.len() {
            self.staged_body_reads = report.staged_body_reads;
        } else {
            self.staged_body_reads.extend(report.staged_body_reads);
        }
        self.meta_tables = report.meta_tables;
        self.meta_table_cols = report.meta_table_cols;

        // Absorb every module the run covered (prelude and slice), and
        // classify the slice's changes against the prior identity. An
        // already-checked module is absorbed but never re-classified
        // (its change kind was decided when it first changed).
        let mut covered: BTreeSet<String> = self.prelude_order.iter().cloned().collect();
        covered.extend(slice.iter().cloned());
        for m in &covered {
            let Some(iface) = ifaces.iter().find(|i| i.module == *m) else {
                continue;
            };
            let fresh_fns = fns_by.remove(m).unwrap_or_default();
            let prior_iface = self.states.get(m).and_then(|s| s.iface.clone());
            if !checked.contains(m) && slice_set.contains(m) {
                self.classify_module(
                    m,
                    prior_iface.as_ref(),
                    iface,
                    &fresh_fns,
                    changes,
                );
            }
            let st = self.states.entry(m.clone()).or_default();
            st.imports = self.imports.get(m).cloned().unwrap_or_default();
            st.source_hash = hashes.get(m).cloned().unwrap_or_default();
            st.iface = Some(iface.clone());
            st.fns = fresh_fns;
            st.total_bodies = totals_by.remove(m).unwrap_or_default();
            st.instances = inst_by.remove(m).unwrap_or_default();
            st.laws = laws_by.remove(m).unwrap_or_default();
            st.rewrites = rew_by.remove(m).unwrap_or_default();
            st.prims = prims_by.remove(m).unwrap_or_default();
            st.plans = plans_by.remove(m).unwrap_or_default();
            st.foreigns = foreigns_by.remove(m).unwrap_or_default();
            st.generated = gen_by.remove(m).unwrap_or_default();
            st.generated_syntax = syntax_by.remove(m).unwrap_or_default();
            st.literal_folds = folds_by.remove(m).unwrap_or_default();
            st.data_imports = di_by.remove(m).unwrap_or_default();
            st.safety = safety_by.remove(m).unwrap_or_default();
            st.temporal = temp_by.remove(m).unwrap_or_default();
            checked.insert(m.clone());
        }
        if slice_set
            .iter()
            .any(|m| self.entry_modules.contains(m))
        {
            self.main_exit = program.main.as_ref().map(|g| g.to_string());
        }

        // The run's raw lists: a full run is its own canonical order.
        let full = slice_set.len() == self.order.len();
        self.run = Some(RunLists {
            total_bodies: program.total_bodies.clone(),
            fns: program.fns.clone(),
            instances: program.instances.clone(),
            laws: program.laws.clone(),
            rewrites: program.rewrites.clone(),
            prims: program.prims.clone(),
            plans: program.plans.clone(),
            foreigns: program.foreigns.clone(),
            full,
        });
        if full {
            self.layouts.fns = segment_ids(
                &program.fns.iter().map(|f| f.id.to_string()).collect::<Vec<_>>(),
                &self.all_modules,
            );
            self.layouts.instances = segment_ids(
                &program
                    .instances
                    .iter()
                    .map(|i| i.id.to_string())
                    .collect::<Vec<_>>(),
                &self.all_modules,
            );
            self.layouts.laws = segment_ids(
                &program
                    .laws
                    .iter()
                    .map(|l| format!("{}#{}", l.instance, l.law))
                    .collect::<Vec<_>>(),
                &self.all_modules,
            );
            self.layouts.rewrites = segment_ids(
                &program
                    .rewrites
                    .iter()
                    .map(|r| format!("{}.{}", r.module, r.name))
                    .collect::<Vec<_>>(),
                &self.all_modules,
            );
            self.layouts.prims = segment_ids(
                &program
                    .prims
                    .iter()
                    .map(|p| format!("{}.{}", p.module, p.name))
                    .collect::<Vec<_>>(),
                &self.all_modules,
            );
        }
        // A loose (owner-less) unit the layout has never seen cannot be
        // placed by the merge: report drift so the caller falls back.
        for f in &loose {
            if !self.layouts.fns.iter().any(|s| s.ids.iter().any(|x| x == f.id.as_str())) {
                drift = true;
            }
        }
        if !loose.is_empty() {
            // Keep loose units visible to the merge through the run's
            // raw lists (they are in `run.fns`); their state home is the
            // last module checked, so `item_ids_of` stays complete.
            if let Some(m) = slice.last() {
                let st = self.states.entry(m.clone()).or_default();
                for f in &loose {
                    if !st.fns.iter().any(|x| x.id == f.id) {
                        st.fns.push(f.clone());
                    }
                }
            }
        }
        Ok((parse_ms, check_ms, drift))
    }

    /// Classify one module's per-item changes: added, removed, surface
    /// (signature or contract facts), or body.
    fn classify_module(
        &self,
        module: &str,
        prior: Option<&Iface>,
        fresh: &Iface,
        fresh_fns: &[FnDef],
        changes: &mut Vec<(String, ChangeKind)>,
    ) {
        let prior = match prior {
            Some(p) => p,
            None => {
                for id in self.item_ids_from_iface(fresh, module) {
                    changes.push((id, ChangeKind::Added));
                }
                changes.push((
                    item_id(ItemKind::Module, module, ""),
                    ChangeKind::Added,
                ));
                return;
            }
        };
        let old_ids = self.item_ids_from_iface(prior, module);
        let new_ids = self.item_ids_from_iface(fresh, module);
        for id in &new_ids {
            if !old_ids.contains(id) {
                changes.push((id.clone(), ChangeKind::Added));
            }
        }
        for id in &old_ids {
            if !new_ids.contains(id) {
                changes.push((id.clone(), ChangeKind::Removed));
            }
        }
        // A contract fact node is an item whose identity is the fact, so a
        // fact that appears, changes, or leaves is a change like any other
        // (a contract change is exactly this case).
        let facts_of = |iface: &Iface| -> Vec<String> {
            let mut out = Vec::new();
            for id in self.item_ids_from_iface(iface, module) {
                for (ix, fact) in contract_facts_of(iface, &id).iter().enumerate() {
                    out.push(format!(
                        "{}\x01{}",
                        contract_id(name_of_id(&id), &format!("f{ix}")),
                        fact
                    ));
                }
            }
            out
        };
        let old_facts = facts_of(prior);
        let new_facts = facts_of(fresh);
        for f in &new_facts {
            if !old_facts.contains(f) {
                let id = f.split('\x01').next().unwrap_or(f).to_string();
                changes.push((id, ChangeKind::Added));
            }
        }
        for f in &old_facts {
            if !new_facts.contains(f) {
                let id = f.split('\x01').next().unwrap_or(f).to_string();
                changes.push((id, ChangeKind::Removed));
            }
        }
        let mut all_ids = new_ids.clone();
        all_ids.push(item_id(ItemKind::Module, module, ""));
        for id in &all_ids {
            if !old_ids.contains(id) && id != &item_id(ItemKind::Module, module, "") {
                continue;
            }
            let old_surface = surface_rows(prior, id);
            let new_surface = surface_rows(fresh, id);
            let old_body = self.body_rows_for(module, id, self.states.get(module).map_or(&[], |s| s.fns.as_slice()));
            let new_body = self.body_rows_for(module, id, fresh_fns);
            if old_surface != new_surface {
                changes.push((id.clone(), ChangeKind::Surface));
            } else if old_body != new_body {
                changes.push((id.clone(), ChangeKind::Body));
            }
        }
    }

    /// The body identity of an item over a function list: the units the
    /// item owns (its own symbol, its methods under it, and its hoisted
    /// closures).
    fn body_rows_for(&self, module: &str, id: &str, fns: &[FnDef]) -> String {
        let name = name_of_id(id);
        if !name.starts_with(&format!("{module}.")) {
            return String::new();
        }
        let prefix = format!("{name}.");
        let owned: Vec<&FnDef> = fns
            .iter()
            .filter(|f| f.id.symbol() == name || f.id.as_str().starts_with(&prefix))
            .collect();
        body_rows(&owned)
    }

    // -------------------------------------------------------- merge and artifacts

    /// The canonical checked program: the per-module state assembled in
    /// the checker's own order (the recorded layout), so the merged
    /// output is byte-identical to a cold check of the same sources. A
    /// full run needs no merge: its raw lists are the canonical order.
    fn merged_program(&mut self) -> Result<Program> {
        if let Some(run) = self.run.clone() {
            if run.full {
                let main_exit = self.main_exit.clone().map(crate::core::GlobalId::from);
                let mut program = Program::from_functions(run.fns);
                program.total_bodies = run.total_bodies;
                program.instances = run.instances;
                program.main = main_exit;
                program.rewrites = run.rewrites;
                program.plans = run.plans;
                program.foreigns = run.foreigns;
                program.prims = run.prims;
                program.laws = run.laws;
                program.certify_builtin_constructors()?;
                return Ok(program);
            }
        }
        let fns: Vec<FnDef> = self.merge_list(ListKind::Fns, |s| s.fns.clone())?;
        let instances: Vec<InstanceDef> =
            self.merge_list(ListKind::Instances, |s| s.instances.clone())?;
        let laws: Vec<LawRow> = self.merge_list(ListKind::Laws, |s| s.laws.clone())?;
        let rewrites: Vec<RewriteRule> =
            self.merge_list(ListKind::Rewrites, |s| s.rewrites.clone())?;
        let prims: Vec<PrimPlan> = self.merge_list(ListKind::Prims, |s| s.prims.clone())?;
        let mut plans: BTreeMap<String, CtorLayout> = BTreeMap::new();
        let mut foreigns: BTreeMap<String, ForeignPlan> = BTreeMap::new();
        for s in self.states.values() {
            plans.extend(s.plans.clone());
            foreigns.extend(s.foreigns.clone());
        }
        let main_exit = self.main_exit.clone().map(crate::core::GlobalId::from);
        // Refresh the layout from the merged order so the next merge
        // tracks the current structure.
        let fns_ids: Vec<String> = fns.iter().map(|f| f.id.to_string()).collect();
        self.layouts.fns = segment_ids(&fns_ids, &self.all_modules);
        let inst_ids: Vec<String> = instances.iter().map(|i| i.id.to_string()).collect();
        self.layouts.instances = segment_ids(&inst_ids, &self.all_modules);
        let law_ids: Vec<String> = laws
            .iter()
            .map(|l| format!("{}#{}", l.instance, l.law))
            .collect();
        self.layouts.laws = segment_ids(&law_ids, &self.all_modules);
        let rew_ids: Vec<String> = rewrites
            .iter()
            .map(|r| format!("{}.{}", r.module, r.name))
            .collect();
        self.layouts.rewrites = segment_ids(&rew_ids, &self.all_modules);
        let prim_ids: Vec<String> = prims
            .iter()
            .map(|p| format!("{}.{}", p.module, p.name))
            .collect();
        self.layouts.prims = segment_ids(&prim_ids, &self.all_modules);
        let total_bodies = crate::total::CheckedGraph::closed_subset(self.states.values().flat_map(|s| s.total_bodies.clone()).collect());
        let mut program = Program::from_functions(fns);
        program.total_bodies = total_bodies;
        program.instances = instances;
        program.main = main_exit;
        program.rewrites = rewrites;
        program.plans = plans;
        program.foreigns = foreigns;
        program.prims = prims;
        program.laws = laws;
        // Merging creates an independent program: validate the final merged
        // inventory instead of borrowing any individual module's certificate.
        program.certify_builtin_constructors()?;
        Ok(program)
    }

    /// Assemble one list from the recorded segment layout and the
    /// per-module state. Each recorded segment takes the ids assigned to
    /// it: its recorded ids that still exist (in the owner's current
    /// order, so edits that move declarations inside a segment stay
    /// correct) plus new ids placed after their nearest surviving
    /// predecessor. A declaration that moves across a segment boundary
    /// of its own module keeps its recorded slot (the artifact stays
    /// semantics-identical; the pinned cases never move decls).
    fn merge_list<T: Identifiable + Clone>(
        &self,
        kind: ListKind,
        collect: impl Fn(&ModuleState) -> Vec<T>,
    ) -> Result<Vec<T>> {
        let layout: &[Segment] = match kind {
            ListKind::Fns => &self.layouts.fns,
            ListKind::Instances => &self.layouts.instances,
            ListKind::Laws => &self.layouts.laws,
            ListKind::Rewrites => &self.layouts.rewrites,
            ListKind::Prims => &self.layouts.prims,
        };
        // The current pool: every item the states hold, grouped by its
        // owner in current (check) order.
        let mut pool: BTreeMap<String, T> = BTreeMap::new();
        let mut current: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for st in self.states.values() {
            for it in collect(st) {
                let id = it.ident();
                if pool.contains_key(&id) {
                    continue;
                }
                let owner = owner_module(&id, &self.all_modules).unwrap_or_default();
                current.entry(owner).or_default().push(id.clone());
                pool.insert(id, it);
            }
        }
        // Assign each current id to a recorded segment: its own recorded
        // slot when it has one, else the slot of its nearest surviving
        // predecessor (a new declaration lands inside its module's
        // segment at the right place).
        let mut assigned: BTreeMap<String, usize> = BTreeMap::new();
        for (owner, ids) in &current {
            let mut last: Option<usize> = None;
            for id in ids {
                let recorded = layout
                    .iter()
                    .position(|s| s.owner == *owner && s.ids.contains(id));
                let seg = recorded.or(last);
                match seg {
                    Some(i) => {
                        assigned.insert(id.clone(), i);
                        last = Some(i);
                    }
                    None => {
                        // No recorded position (a new owner): append.
                        assigned.insert(id.clone(), usize::MAX);
                    }
                }
            }
        }
        let mut out: Vec<T> = Vec::new();
        let mut emitted: BTreeSet<String> = BTreeSet::new();
        for (i, s) in layout.iter().enumerate() {
            if s.owner.is_empty() {
                // The owner-less interleaved units keep their recorded
                // order (their current grouping carries no order).
                for id in &s.ids {
                    if let Some(t) = pool.get(id) {
                        out.push(t.clone());
                        emitted.insert(id.clone());
                    }
                }
                continue;
            }
            if let Some(ids) = current.get(&s.owner) {
                for id in ids {
                    if assigned.get(id) == Some(&i) {
                        if let Some(t) = pool.get(id) {
                            out.push(t.clone());
                            emitted.insert(id.clone());
                        }
                    }
                }
            }
        }
        let mut rest: Vec<&T> = pool
            .values()
            .filter(|t| !emitted.contains(&t.ident()))
            .collect();
        rest.sort_by_key(|t| t.ident());
        for t in rest {
            out.push(t.clone());
        }
        Ok(out)
    }

    /// The merged interfaces of every module (prelude in family order,
    /// then user modules in project order).
    fn merged_ifaces(&self) -> Vec<Iface> {
        let mut out = Vec::new();
        let mut order = self.prelude_order.clone();
        order.extend(self.order.iter().cloned());
        for m in &order {
            if let Some(Some(i)) = self.states.get(m).map(|s| s.iface.clone()) {
                out.push(i);
            }
        }
        out
    }

    /// The merged stage report: the rows every module contributed, in
    /// the checker's order.
    fn merged_report(&self) -> StageReport {
        let mut generated: Vec<(String, Vec<String>)> = Vec::new();
        let mut generated_syntax = Vec::new();
        let mut folds: Vec<LitFold> = Vec::new();
        let mut imports: Vec<DataImport> = Vec::new();
        let mut safety: Vec<SafetyAssertion> = Vec::new();
        let mut temporal: Vec<TemporalRow> = Vec::new();
        let mut order = self.prelude_order.clone();
        order.extend(self.order.iter().cloned());
        for m in &order {
            let Some(s) = self.states.get(m) else { continue };
            if !s.generated.is_empty() {
                generated.push((m.clone(), s.generated.clone()));
            }
            if !s.generated_syntax.is_empty() {
                generated_syntax.push((m.clone(), s.generated_syntax.clone()));
            }
            folds.extend(s.literal_folds.clone());
            imports.extend(s.data_imports.clone());
            safety.extend(s.safety.clone());
            temporal.extend(s.temporal.clone());
        }
        StageReport {
            mode: self.stage_mode,
            staged_body_reads: self.staged_body_reads.clone(),
            inputs: self.staging_inputs.clone(),
            generated,
            generated_syntax,
            literal_folds: folds,
            data_imports: imports,
            safety: SafetyReport {
                assertions: safety,
                jpl: None,
            },
            temporal,
            meta_tests: Vec::new(),
            meta_diagnostics: Vec::new(),
            meta_tables: self.meta_tables.clone(),
            meta_table_cols: self.meta_table_cols.clone(),
            meta_artifacts: Vec::new(),
            opt_hints_applied: Vec::new(),
        }
    }

    // -------------------------------------------------------- LINK

    /// The declaration-keyed object cache: split the fresh emission into
    /// its codegen units, key each on its owning declaration's
    /// `decl_hash`, re-place only the units whose key or bytes changed,
    /// and assemble the linked artifact from the cache objects. The
    /// assembly is verified against the fresh emission; any disagreement
    /// repairs the cache from the emission (the cache is advisory).
    fn link_units(&mut self, ir: &str) -> Result<LinkReport> {
        let split = split_ir(ir)?;
        let index_path = self.cache_dir.join("index.tsv");
        let objects_dir = self.cache_dir.join("objects");
        std::fs::create_dir_all(&objects_dir)
            .map_err(|e| Error::plain(format!("{}: {e}", objects_dir.display())))?;
        let prior: BTreeMap<String, CacheEntry> = read_index(&index_path);

        let decl_of_symbol = self.symbol_owners();
        let mut report = LinkReport {
            verified: false,
            repaired: false,
            ..LinkReport::default()
        };
        let mut next_index: BTreeMap<String, CacheEntry> = BTreeMap::new();
        let mut unit_texts: Vec<(String, String)> = Vec::new();
        for (symbol, text) in &split.units {
            // A representation copy (`unit@letters`) belongs to the
            // declaration of the generic unit it was copied from.
            let owner = decl_of_symbol
                .get(symbol)
                .or_else(|| decl_of_symbol.get(crate::repr::base_unit(symbol).as_ref()))
                .cloned();
            let decl_hash = match &owner {
                Some(o) => self.decl_hash_of(o),
                None => hash_of(symbol),
            };
            let obj_hash = hash_of(text);
            let entry = CacheEntry {
                decl: owner.clone().unwrap_or_else(|| symbol.clone()),
                decl_hash: decl_hash.clone(),
                object_hash: obj_hash.clone(),
            };
            let reuse = match prior.get(symbol) {
                Some(p) => {
                    p.decl_hash == decl_hash
                        && p.object_hash == obj_hash
                        && read_object(&objects_dir, symbol).as_deref() == Some(text.as_str())
                }
                None => false,
            };
            if reuse {
                report.reused.push(symbol.clone());
            } else {
                report.placed.push(symbol.clone());
                write_object(&objects_dir, symbol, text)?;
            }
            next_index.insert(symbol.clone(), entry);
            unit_texts.push((symbol.clone(), text.clone()));
        }
        for key in prior.keys() {
            if !next_index.contains_key(key) {
                report.dropped.push(key.clone());
            }
        }
        let assembled = assemble_ir(&split, &unit_texts);
        report.verified = assembled == ir;
        if !report.verified {
            // The cache disagreed with the emission (byte drift at an
            // unchanged key): repair from the emission and report it.
            report.repaired = true;
            report.placed = split.units.iter().map(|(s, _)| s.clone()).collect();
            report.reused.clear();
            for (symbol, text) in &split.units {
                write_object(&objects_dir, symbol, text)?;
            }
            let assembled = assemble_ir(&split, &unit_texts);
            report.verified = assembled == ir;
        }
        write_index(&index_path, &next_index)?;
        Ok(report)
    }

    /// Unit symbol to owning item id: the declaration whose code the
    /// unit is. Values and ctors key on their own name, instance
    /// dictionary and method units on the instance, hoisted closures on
    /// their parent declaration, and the synthesized exit adapter on
    /// `main`.
    fn symbol_owners(&self) -> BTreeMap<String, String> {
        let mut out: BTreeMap<String, String> = BTreeMap::new();
        let mut all: Vec<&str> = self.prelude_order.iter().map(|s| s.as_str()).collect();
        all.extend(self.order.iter().map(|s| s.as_str()));
        for m in all {
            let Some(state) = self.states.get(m) else { continue };
            let Some(iface) = &state.iface else { continue };
            for v in &iface.exports.values {
                out.insert(v.symbol.clone(), item_id(ItemKind::Value, m, &v.name));
            }
            for t in &iface.exports.types {
                for c in t.ctors.iter().filter(|c| !c.private) {
                    out.insert(format!("{m}.{}", c.name), item_id(ItemKind::Value, m, &c.name));
                }
            }
            for i in &iface.exports.instances {
                out.insert(format!("{}.mk", i.id), item_id(ItemKind::Instance, m, &i.id));
            }
            for f in &state.fns {
                let sym = f.id.to_string();
                if out.contains_key(sym.as_str()) {
                    continue;
                }
                let owner = self
                    .decl_owner_of(&sym)
                    .unwrap_or_else(|| item_id(ItemKind::Value, m, &sym));
                out.insert(sym.to_string(), owner);
            }
        }
        if let Some(exit) = &self.main_exit {
            let module = self.module_of_item(exit).unwrap_or_default();
            let local = name_of_id(exit);
            let parent = local.strip_suffix(".exit").unwrap_or(local);
            let parent = parent.rsplit('.').next().unwrap_or(parent);
            out.insert(
                exit.clone(),
                item_id(ItemKind::Value, &module, parent),
            );
        }
        out
    }

    /// The declaration a unit symbol belongs to: its exact item, else
    /// the longest declaration symbol it is a strict extension of
    /// (hoisted closures spell out `Unit.name`).
    fn decl_owner_of(&self, symbol: &str) -> Option<String> {
        let module = owner_module(symbol, &self.all_modules)?;
        let state = self.states.get(&module)?;
        let iface = state.iface.as_ref()?;
        let mut best: Option<(usize, String)> = None;
        let mut consider = |sym: &str, id: String| {
            if symbol == sym {
                return Some(id);
            }
            if symbol.starts_with(&format!("{sym}.")) {
                let score = sym.len();
                if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                    best = Some((score, id));
                }
            }
            None
        };
        for v in &iface.exports.values {
            if let Some(id) = consider(&v.symbol, item_id(ItemKind::Value, &module, &v.name)) {
                return Some(id);
            }
        }
        for t in &iface.exports.types {
            for c in t.ctors.iter().filter(|c| !c.private) {
                let sym = format!("{module}.{}", c.name);
                if let Some(id) = consider(&sym, item_id(ItemKind::Value, &module, &c.name)) {
                    return Some(id);
                }
            }
        }
        for i in &iface.exports.instances {
            let id = item_id(ItemKind::Instance, &module, &i.id);
            if symbol == i.id || symbol.starts_with(&format!("{}.", i.id)) {
                let score = i.id.len();
                if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                    best = Some((score, id));
                }
            }
        }
        best.map(|(_, id)| id)
    }

    /// The declaration identity the object cache keys on.
    fn decl_hash_of(&self, item: &str) -> String {
        if let Some(g) = &self.graph {
            if let Some(it) = g.item(item) {
                return it.decl_hash.clone();
            }
        }
        let module = match self.module_of_item(item) {
            Some(m) => m,
            None => return hash_of(item),
        };
        let Some(state) = self.states.get(&module) else {
            return hash_of(item);
        };
        let Some(iface) = &state.iface else {
            return hash_of(item);
        };
        let surface = surface_rows(iface, item);
        let body = self.body_rows_for(&module, item, &state.fns);
        hash_of(&format!("{surface}\n{body}"))
    }

    // -------------------------------------------------------- graph construction

    /// Build the item graph from the current checked state (REAPER:
    /// on-demand, whole program; nodes and surface edges from the
    /// `.cinchif` metadata and contract facts, body edges from the
    /// checked declarations' references resolved against it).
    fn build_graph(&mut self) -> Result<ItemGraph> {
        let mut g = ItemGraph::default();
        let mut order = self.prelude_order.clone();
        order.extend(self.order.iter().cloned());
        // Nodes: modules and their items, with contract fact nodes.
        for m in &order {
            let Some(state) = self.states.get(m) else { continue };
            let Some(iface) = &state.iface else { continue };
            let source_hash = state.source_hash.clone();
            let module_id = item_id(ItemKind::Module, m, "");
            let surface = surface_rows(iface, &module_id);
            let body = hash_of(&source_hash);
            g.insert_item(Item {
                id: module_id.clone(),
                kind: ItemKind::Module,
                module: m.clone(),
                name: String::new(),
                surface_hash: surface.clone(),
                body_hash: body.clone(),
                decl_hash: hash_of(&format!("{surface}\n{body}")),
                facts: Vec::new(),
                owner: None,
            });
            for id in self.item_ids_from_iface(iface, m) {
                let kind = kind_of_id(&id);
                let surface = surface_rows(iface, &id);
                let body = self.body_rows_for(m, &id, &state.fns);
                let facts = contract_facts_of(iface, &id);
                for (ix, fact) in facts.iter().enumerate() {
                    let cid = contract_id(name_of_id(&id), &format!("f{ix}"));
                    let s = fact.clone();
                    g.insert_item(Item {
                        id: cid.clone(),
                        kind: ItemKind::Contract,
                        module: m.clone(),
                        name: fact.clone(),
                        surface_hash: hash_of(&s),
                        body_hash: String::new(),
                        decl_hash: hash_of(&s),
                        facts: vec![fact.clone()],
                        owner: Some(id.clone()),
                    });
                    g.insert_edge(&cid, &id, EdgeKind::Surface);
                    g.insert_edge(&id, &cid, EdgeKind::Surface);
                }
                g.insert_item(Item {
                    id: id.clone(),
                    kind,
                    module: m.clone(),
                    name: name_of_id(&id).to_string(),
                    surface_hash: surface.clone(),
                    body_hash: body.clone(),
                    decl_hash: hash_of(&format!("{surface}\n{body}")),
                    facts,
                    owner: None,
                });
                // The item's surface is part of its module's surface.
                g.insert_edge(&module_id, &id, EdgeKind::Surface);
                // A constructor unit's code and identity come from its
                // type declaration: a type change reaches the ctor and
                // through it every body that constructs it.
                if kind == ItemKind::Type {
                    for t in &iface.exports.types {
                        if item_id(ItemKind::Type, m, &t.name) != id {
                            continue;
                        }
                        for c in t.ctors.iter().filter(|c| !c.private) {
                            let ctor_id = item_id(ItemKind::Value, m, &c.name);
                            g.insert_edge(&ctor_id, &id, EdgeKind::Surface);
                        }
                    }
                }
            }
            // Module import edges (the `.cinchif` chain's spine).
            let imports = state.imports.clone();
            for imp in &imports {
                let dep = item_id(ItemKind::Module, imp, "");
                if g.item(&dep).is_some() {
                    g.insert_edge(&module_id, &dep, EdgeKind::Surface);
                }
            }
        }
        // Edges from the declarations' references, resolved against the
        // interface metadata.
        let exports = self.export_table();
        let files: Vec<(String, String, String)> = self
            .order
            .iter()
            .filter_map(|m| {
                self.states.get(m)?;
                let file = self.module_file.get(m)?.clone();
                let text = self.texts.get(&file)?.clone();
                Some((m.clone(), file, text))
            })
            .collect();
        for (m, file, text) in files {
            let parsed = self.parse_for_graph(&file, &text)?;
            for module_ast in parsed.modules.iter().filter(|x| x.name.text == m) {
                for d in &module_ast.decls {
                    let owner = decl_item_of(d, &m);
                    let Some(owner) = owner else { continue };
                    if g.item(&owner).is_none() {
                        continue;
                    }
                    let mut srefs = Vec::new();
                    let mut brefs = Vec::new();
                    surface_refs(d, &mut srefs);
                    body_refs(d, &mut brefs);
                    for r in &srefs {
                        for target in resolve_ref(&exports, &m, r) {
                            if target != owner {
                                g.insert_edge(&owner, &target, EdgeKind::Surface);
                            }
                        }
                    }
                    for r in &brefs {
                        for target in resolve_ref(&exports, &m, r) {
                            if target != owner {
                                g.insert_edge(&owner, &target, EdgeKind::Body);
                            }
                        }
                    }
                }
            }
        }
        Ok(g)
    }

    /// The export table for reference resolution: bare name to the items
    /// that could own it (values, ctors, types, classes, instances).
    fn export_table(&self) -> BTreeMap<String, Vec<(String, ItemKind)>> {
        let mut out: BTreeMap<String, Vec<(String, ItemKind)>> = BTreeMap::new();
        let mut order = self.prelude_order.clone();
        order.extend(self.order.iter().cloned());
        for m in &order {
            let Some(state) = self.states.get(m) else { continue };
            let Some(iface) = &state.iface else { continue };
            for v in &iface.exports.values {
                out.entry(v.name.clone()).or_default().push((
                    item_id(ItemKind::Value, m, &v.name),
                    ItemKind::Value,
                ));
            }
            for t in &iface.exports.types {
                out.entry(t.name.clone()).or_default().push((
                    item_id(ItemKind::Type, m, &t.name),
                    ItemKind::Type,
                ));
                for c in t.ctors.iter().filter(|c| !c.private) {
                    out.entry(c.name.clone()).or_default().push((
                        item_id(ItemKind::Value, m, &c.name),
                        ItemKind::Value,
                    ));
                }
            }
            for s in &iface.exports.signatures {
                out.entry(s.name.clone()).or_default().push((
                    item_id(ItemKind::Class, m, &s.name),
                    ItemKind::Class,
                ));
                // A method call is a reference to the class's method and
                // to every instance that could discharge it (over-
                // approximate: resolution is the checker's job, the
                // graph only bounds the dirty set from above).
                for meth in &s.methods {
                    out.entry(meth.name.clone()).or_default().push((
                        item_id(ItemKind::Class, m, &s.name),
                        ItemKind::Class,
                    ));
                    for i in &iface.exports.instances {
                        if i.class == s.name {
                            out.entry(meth.name.clone()).or_default().push((
                                item_id(ItemKind::Instance, m, &i.id),
                                ItemKind::Instance,
                            ));
                        }
                    }
                }
            }
            for i in &iface.exports.instances {
                out.entry(i.id.clone()).or_default().push((
                    item_id(ItemKind::Instance, m, &i.id),
                    ItemKind::Instance,
                ));
            }
        }
        out
    }

    /// Both checking and reference discovery need the project root
    /// identity. A file stem alone loses prefixes such as `meta/`.
    fn parse_file(
        &self,
        file: &str,
        text: &str,
        base: &FixityTable,
        tables: &HashMap<String, FixityTable>,
    ) -> Result<crate::parser::ParsedModules> {
        let tokens = super::source_tokens(text, file)?;
        super::parse_source_tokens_with_root_opts(
            &tokens,
            file,
            self.file_root.get(file).map(String::as_str).unwrap_or(""),
            self.file_allow_multi.get(file).copied().unwrap_or(true),
            base,
            tables,
        )
    }

    /// Parse one file for graph construction, threading the prelude and
    /// already-parsed siblings' fixities (an operator-heavy module must
    /// parse the same way the checker parsed it, or edges would be
    /// missed).
    fn parse_for_graph(
        &self,
        file: &str,
        text: &str,
    ) -> Result<crate::parser::ParsedModules> {
        let prelude = &self.prelude;
        let mut tables = prelude.exported_fixities.clone();
        // Thread the fixities of every file that precedes this one in
        // project order (dependency order: imports first).
        let order_files: Vec<String> = self
            .order
            .iter()
            .filter_map(|m| self.module_file.get(m).cloned())
            .collect();
        for f in &order_files {
            if f == file {
                break;
            }
            let Some(t) = self.texts.get(f) else { continue };
            if let Ok(pm) = self.parse_file(f, t, &prelude.base, &tables) {
                for (m, fix) in &pm.exported_fixities {
                    tables.insert(m.clone(), fix.clone());
                }
            }
        }
        self.parse_file(file, text, &prelude.base, &tables)
    }

    // -------------------------------------------------------- rebuild manifest

    /// Write the rebuild report (the driver's own manifest of what this
    /// rebuild touched; deterministic content, no timings: it is build
    /// metadata, not artifact identity).
    fn write_rebuild_manifest(&self, report: &SessionReport) -> Result<()> {
        std::fs::create_dir_all(&self.out_dir)
            .map_err(|e| Error::plain(format!("{}: {e}", self.out_dir.display())))?;
        let path = self.out_dir.join(format!("{}.rebuild.json", self.entry_stem));
        use crate::interface::JsonValue as J;
        let doc = J::obj([
            ("rechecked", (&report.rechecked).into()),
            ("retyped", (&report.retyped).into()),
            ("kept", (&report.kept).into()),
            ("typed_modules", (&report.typed_modules).into()),
            (
                "changes",
                J::arr(&report.changes, |(id, k)| {
                    J::obj([("item", id.into()), ("kind", format!("{k:?}").into())])
                }),
            ),
            ("chain_ok", report.chain_ok.into()),
            ("full_rebuild", report.full_rebuild.into()),
            (
                "queries",
                J::obj([
                    ("used", report.queries.used.into()),
                    ("changed", (&report.queries.changed).into()),
                    ("cutoff", (&report.queries.cutoff).into()),
                    ("researched", (&report.queries.researched).into()),
                    ("executed", (report.queries.executed as u64).into()),
                    ("verified", (report.queries.verified as u64).into()),
                    ("hits", (report.queries.hits as u64).into()),
                    ("revision", report.queries.revision.into()),
                ]),
            ),
            (
                "link",
                J::obj([
                    ("placed", (&report.link.placed).into()),
                    ("reused", (&report.link.reused).into()),
                    ("dropped", (&report.link.dropped).into()),
                    ("verified", report.link.verified.into()),
                    ("repaired", report.link.repaired.into()),
                ]),
            ),
        ]);
        std::fs::write(&path, doc.to_canonical_string())
            .map_err(|e| Error::plain(format!("{}: {e}", path.display())))?;
        Ok(())
    }
}

/// The longest module prefix an id belongs to (`Module.name` ids).
fn owner_module(id: &str, modules: &HashSet<String>) -> Option<String> {
    id.rmatch_indices('.')
        .map(|(dot, _)| &id[..dot])
        .find(|name| modules.contains(*name))
        .map(str::to_owned)
}

// ============================================================ helpers

/// The contract facts an item carries (the labels the graph records).
fn contract_facts_of(iface: &Iface, id: &str) -> Vec<String> {
    let name = name_of_id(id);
    let name = name
        .strip_prefix(&format!("{}.", iface.module))
        .unwrap_or(name);
    let mut out = Vec::new();
    for a in &iface.assertions {
        if a.name == name {
            for f in &a.facts {
                out.push(format!("assertion:{f}"));
            }
        }
    }
    for c in &iface.contracts {
        if c.name == name {
            out.push(format!("contract:{}:{}", c.kind, c.formula));
        }
    }
    for l in &iface.laws {
        if l.instance == name {
            out.push(format!("law:{}:{}", l.law, l.status));
        }
    }
    out
}

/// The graph item a declaration owns (the value or instance its
/// equations elaborate into).
#[crate::grows_stack]
fn decl_item_of(d: &Decl, module: &str) -> Option<String> {
    match d {
        Decl::ValueSig { name, .. } => Some(item_id(ItemKind::Value, module, &name.text)),
        Decl::Equation { eq, .. } => Some(item_id(ItemKind::Value, module, &eq.name.text)),
        Decl::Instance(i) => i.name.as_ref().map(|n| item_id(ItemKind::Instance, module, &n.text)),
        Decl::Data(data) => Some(item_id(ItemKind::Type, module, &data.name.text)),
        Decl::Codata(r) => Some(item_id(ItemKind::Type, module, &r.name.text)),
        Decl::OpenData(r) => Some(item_id(ItemKind::Type, module, &r.name.text)),
        Decl::TypeAlias(a) => Some(item_id(ItemKind::Type, module, &a.name.text)),
        Decl::Signature(s) => Some(item_id(ItemKind::Class, module, &s.name.text)),
        Decl::Prop(p) => Some(item_id(ItemKind::Type, module, &p.name.text)),
        Decl::TypeFamily(tf) => Some(item_id(ItemKind::Type, module, &tf.name.text)),
        Decl::Prim(p) => Some(item_id(ItemKind::Value, module, &p.name.text)),
        Decl::Static(st) => Some(item_id(ItemKind::Value, module, &st.name.text)),
        Decl::OpaqueType(o) => Some(item_id(ItemKind::Type, module, &o.name.text)),
        Decl::Attributed { inner, .. } => decl_item_of(inner, module),
        _ => None,
    }
}

/// Resolve one reference to the items it could name. A qualified name
/// narrows to its own module when that resolves; every other case
/// matches by name across the exports. Over-approximate on purpose: an
/// ambiguous or unresolved name adds edges to every candidate, so the
/// dirty set can only overshoot, never miss.
fn resolve_ref(
    exports: &BTreeMap<String, Vec<(String, ItemKind)>>,
    module: &str,
    r: &RefSite,
) -> Vec<String> {
    if r.kind == RefKind::Effect {
        return vec![item_id(ItemKind::Module, module, "")];
    }
    let want_type = r.kind == RefKind::Type;
    let fits = |k: &ItemKind| -> bool {
        match (want_type, k) {
            (true, ItemKind::Type) | (true, ItemKind::Class) => true,
            (true, _) => false,
            (false, ItemKind::Type) => false,
            // A value reference may name a class method (the class and
            // its instances) as well as a value or instance.
            (false, _) => true,
        }
    };
    if !r.quals.is_empty() {
        let qual = r.quals.join("/");
        if qual == module {
            if let Some(items) = exports.get(&r.name) {
                let own: Vec<String> = items
                    .iter()
                    .filter(|(id, k)| id.contains(&format!("{module}.")) && fits(k))
                    .map(|(id, _)| id.clone())
                    .collect();
                if !own.is_empty() {
                    return own;
                }
            }
        }
    }
    match exports.get(&r.name) {
        Some(items) => items
            .iter()
            .filter(|(_, k)| fits(k))
            .map(|(id, _)| id.clone())
            .collect(),
        None => Vec::new(),
    }
}

// ============================================================ the typed merge

/// Which recorded list the merge assembles.
#[derive(Clone, Copy, Debug)]
enum ListKind {
    Fns,
    Instances,
    Laws,
    Rewrites,
    Prims,
}

/// The identity one merged list orders by (the checker's unit name).
trait Identifiable {
    fn ident(&self) -> String;
}

impl Identifiable for FnDef {
    fn ident(&self) -> String {
        self.id.to_string()
    }
}

impl Identifiable for InstanceDef {
    fn ident(&self) -> String {
        self.id.to_string()
    }
}

impl Identifiable for LawRow {
    fn ident(&self) -> String {
        // Several rows share an instance (one per law): the row's
        // identity is the pair.
        format!("{}#{}", self.instance, self.law)
    }
}

impl Identifiable for RewriteRule {
    fn ident(&self) -> String {
        format!("{}.{}", self.module, self.name)
    }
}

impl Identifiable for PrimPlan {
    fn ident(&self) -> String {
        format!("{}.{}", self.module, self.name)
    }
}

/// One cached unit object's identity (the index row).
#[derive(Clone, Debug, Default)]
struct CacheEntry {
    decl: String,
    decl_hash: String,
    object_hash: String,
}

// ============================================================ LINK: IR units

/// A split program emission: the shared preamble and tail, and the
/// per-unit code blocks in emission order. Every codegen unit `U`
/// contributes `@"U"`, `@"U.app"` and `@"U.clo"` (codegen's module doc),
/// so a unit's block ends at its `.clo` global and every symbol in the
/// block is `U` or `U.<suffix>`.
struct SplitIr {
    preamble: String,
    units: Vec<(String, String)>,
    tail: String,
}

/// The name in one top-level IR item: the quoted or bare identifier
/// after `@`, with `quote()`'s `\XX` hex escapes decoded. Quoted names
/// may contain operator characters (`Data.Nat.Eq_Nat.==`), so the name
/// ends at the closing quote, never at the first `=` or `(`.
fn ir_symbol(chunk: &str) -> (u8, String) {
    if chunk.starts_with("define ") {
        let Some(at) = chunk.find('@') else {
            return (1, String::new());
        };
        (1, decode_ir_name(&chunk[at + 1..]))
    } else if chunk.starts_with('@') {
        (2, decode_ir_name(&chunk[1..]))
    } else {
        (0, String::new())
    }
}

fn decode_ir_name(rest: &str) -> String {
    let bytes = rest.as_bytes();
    if bytes.first() != Some(&b'"') {
        return rest
            .split(['(', ' ', '='])
            .next()
            .unwrap_or_default()
            .to_string();
    }
    let mut out: Vec<u8> = Vec::new();
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => break,
            b'\\' => {
                let hex = |b: u8| -> u8 {
                    (b as char).to_digit(16).unwrap_or(0) as u8
                };
                if i + 2 < bytes.len() {
                    out.push((hex(bytes[i + 1]) << 4) | hex(bytes[i + 2]));
                    i += 3;
                } else {
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Split one emission into its units. The split is validated by exact
/// reassembly; any surprise falls back to a single blob unit (the cache
/// stays advisory).
fn split_ir(ir: &str) -> Result<SplitIr> {
    struct Chunk {
        start: usize,
        end: usize,
        kind: u8, // 0 other, 1 define, 2 global
        symbol: String,
    }
    let mut starts: Vec<usize> = Vec::new();
    let mut line_start = 0usize;
    for (i, ch) in ir.char_indices() {
        if ch == '\n' {
            line_start = i + 1;
            continue;
        }
        if i != line_start {
            continue;
        }
        let head = &ir[line_start..];
        let is_top = head.starts_with("define ")
            || head.starts_with('@')
            || head.starts_with('%')
            || head.starts_with("declare ")
            || head.starts_with("attributes ")
            || head.starts_with('!')
            || head.starts_with("target ")
            || head.starts_with(';');
        if is_top {
            starts.push(line_start);
        }
    }
    let mut chunks: Vec<Chunk> = Vec::new();
    for (k, &s) in starts.iter().enumerate() {
        let e = starts.get(k + 1).copied().unwrap_or(ir.len());
        let text = &ir[s..e];
        let (kind, symbol) = ir_symbol(text);
        chunks.push(Chunk {
            start: s,
            end: e,
            kind,
            symbol,
        });
    }
    // Unit names: every unit emits a `define` of its own symbol. The
    // closure global (`.clo`) was the earlier anchor, but codegen omits the
    // closure and its stub for a unit that is never taken as a value, so a
    // program that only ever calls its functions directly emits none: the
    // anchor has to be the definition, which every emitted unit has.
    let mut clo_units: Vec<String> = Vec::new();
    for c in &chunks {
        if c.kind == 1 && !c.symbol.is_empty() {
            clo_units.push(c.symbol.clone());
        }
    }
    // A unit's mixed-arity worker (`X#tail`) is part of `X`, not a unit of
    // its own: the `define` above names it, and leaving it in the anchor
    // list would split one unit into two blocks.
    clo_units.retain(|u| !u.contains("#tail"));
    clo_units.sort();
    clo_units.dedup();
    let owner_of = |symbol: &str, kind: u8| -> Option<String> {
        if kind == 0 {
            return None;
        }
        let mut best: Option<String> = None;
        for u in &clo_units {
            // A unit's own symbols: the unit, its `.`-suffixed companions
            // (`.clo`, `.app`, `.blk`) and its `#`-suffixed workers (the
            // mixed-arity tail group's `#tail`).
            if symbol == u.as_str()
                || symbol.starts_with(&format!("{u}."))
                || symbol.starts_with(&format!("{u}#"))
            {
                if best.as_ref().map(|b: &String| u.len() > b.len()).unwrap_or(true) {
                    best = Some(u.clone());
                }
            }
        }
        best
    };
    // Group chunks into contiguous unit blocks. A chunk no unit owns (the
    // module-level tables codegen emits between units: `__cinch_layouts`,
    // the FFI tables) rides with the block it follows, because the
    // assembler writes the preamble, then the unit texts in order, then the
    // tail: a chunk dropped from the middle would be silently lost, and a
    // chunk attached to a block makes its bytes part of that unit's object
    // hash, so a change to the table re-places exactly that one unit.
    // Leading unowned chunks stay in the preamble, which the assembler
    // copies verbatim.
    let mut blocks: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, c) in chunks.iter().enumerate() {
        let owner = owner_of(&c.symbol, c.kind);
        match (owner, blocks.last_mut()) {
            (Some(o), Some((bo, ix))) if *bo == o => ix.push(i),
            (Some(o), _) => blocks.push((o, vec![i])),
            (None, Some((_, ix))) => ix.push(i),
            (None, None) => {}
        }
    }
    // Each block must cover exactly one unit's chunks, including its
    // define and its closing clo; otherwise fall back to a blob.
    let mut ok = true;
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for (u, ix) in &blocks {
        if !seen.insert(u.clone()) {
            ok = false;
        }
        let mut has_define = false;
        for &i in ix {
            let c = &chunks[i];
            if c.kind == 1 && c.symbol == *u {
                has_define = true;
            }
            // A chunk no unit owns is a module-level table riding with
            // the block it follows (see the grouping above); anything else
            // must belong to the block's own unit.
            if c.kind != 0
                && owner_of(&c.symbol, c.kind).is_some()
                && owner_of(&c.symbol, c.kind).as_deref() != Some(u.as_str())
            {
                ok = false;
            }
        }
        if !has_define {
            ok = false;
        }
    }
    if blocks.len() != clo_units.len() {
        ok = false;
    }
    // Assembly keeps only the preamble, the unit blocks and the tail, so a
    // chunk between the first and the last block that no unit owns would
    // be silently dropped; fall back to a blob instead.
    // Assembly keeps only the preamble, the unit blocks and the tail, so a
    // chunk between the first and the last block that no block claims would
    // be silently dropped; fall back to a blob instead.
    let in_blocks: BTreeSet<usize> = blocks.iter().flat_map(|(_, ix)| ix.iter().copied()).collect();
    if let (Some(lo), Some(hi)) = (in_blocks.iter().next(), in_blocks.iter().next_back()) {
        if (*lo..=*hi).any(|i| !in_blocks.contains(&i)) {
            ok = false;
        }
    }
    if !ok {
        return Ok(SplitIr {
            preamble: String::new(),
            units: vec![(String::new(), ir.to_string())],
            tail: String::new(),
        });
    }
    let first = blocks.first().map(|(_, ix)| ix[0]).unwrap_or(0);
    let last = blocks
        .last()
        .and_then(|(_, ix)| ix.last().copied())
        .unwrap_or(0);
    let preamble_end = chunks.get(first).map(|c| c.start).unwrap_or(ir.len());
    let tail_start = chunks.get(last).map(|c| c.end).unwrap_or(ir.len());
    let mut units = Vec::new();
    for (u, ix) in &blocks {
        let s = chunks[ix[0]].start;
        let e = chunks[*ix.last().expect("non-empty block")].end;
        units.push((u.clone(), ir[s..e].to_string()));
    }
    Ok(SplitIr {
        preamble: ir[..preamble_end].to_string(),
        units,
        tail: ir[tail_start..].to_string(),
    })
}

/// Reassemble an emission from its unit texts (the link step; unit order
/// is the emission order the split recorded).
fn assemble_ir(split: &SplitIr, units: &[(String, String)]) -> String {
    let mut out = String::new();
    out.push_str(&split.preamble);
    for (i, (_, text)) in split.units.iter().enumerate() {
        let text = units
            .get(i)
            .map(|(_, t)| t.as_str())
            .unwrap_or(text.as_str());
        out.push_str(text);
    }
    out.push_str(&split.tail);
    out
}

// ---------------------------------------------------------- the cache store

fn object_name(symbol: &str) -> String {
    if symbol.is_empty() {
        "unit.blob".to_string()
    } else {
        format!("{}.ll", interface::content_hash(symbol))
    }
}

fn read_object(dir: &Path, symbol: &str) -> Option<String> {
    std::fs::read_to_string(dir.join(object_name(symbol))).ok()
}

fn write_object(dir: &Path, symbol: &str, text: &str) -> Result<()> {
    let path = dir.join(object_name(symbol));
    std::fs::write(&path, text).map_err(|e| Error::plain(format!("{}: {e}", path.display())))
}

/// Read the object cache index (keyed on declaration hashes: the first
/// column is the owning declaration's `decl_hash`).
pub fn read_cache_index(cache_dir: &Path) -> Vec<CacheRow> {
    let mut out = Vec::new();
    let Ok(text) = std::fs::read_to_string(cache_dir.join("index.tsv")) else {
        return out;
    };
    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 4 {
            continue;
        }
        out.push(CacheRow {
            decl_hash: cols[0].to_string(),
            object_hash: cols[1].to_string(),
            symbol: cols[2].to_string(),
            decl: cols[3].to_string(),
        });
    }
    out
}

fn read_index(path: &Path) -> BTreeMap<String, CacheEntry> {
    let mut out = BTreeMap::new();
    for row in read_cache_index(path.parent().unwrap_or(Path::new("."))) {
        out.insert(
            row.symbol.clone(),
            CacheEntry {
                decl: row.decl,
                decl_hash: row.decl_hash,
                object_hash: row.object_hash,
            },
        );
    }
    out
}

fn write_index(path: &Path, index: &BTreeMap<String, CacheEntry>) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| Error::plain(format!("{}: {e}", dir.display())))?;
    }
    let mut text = String::new();
    for (symbol, e) in index {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            e.decl_hash, e.object_hash, symbol, e.decl
        ));
    }
    std::fs::write(path, text).map_err(|e| Error::plain(format!("{}: {e}", path.display())))
}
