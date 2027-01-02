//! AST syntax objects shared by quotations and library-authored templates.
//!
//! A template is hygienically prepared before captured trees enter it. The
//! types keep that order explicit, preserve the captures' source spans, and
//! refuse invalid capture indices before the AST substitution routine runs.

use crate::ast::{self, Decl, HygCx, HygScope, LocalDecl, Term};
use crate::{Error, Result};
use std::sync::Arc;

pub(crate) mod declarations;
pub(crate) mod tokens;

#[derive(Clone, Debug)]
struct SyntaxScopeInner {
    module: String,
    values: Vec<ast::Name>,
    globals: Option<Arc<ast::GlobalScope>>,
    dictionaries: Option<Vec<ast::LocalBinding>>,
    declarations: Vec<(ast::RefKind, ast::Name)>,
}

/// The descriptive source module and explicitly available lexical binders.
/// A module spelling grants no global or private-name authority. Token
/// captures receive the caller's fixities separately from the template's.
#[derive(Clone, Debug)]
pub struct SyntaxScope(Arc<SyntaxScopeInner>);

impl SyntaxScope {
    pub(crate) fn from_names(module: impl Into<String>, values: Vec<ast::Name>) -> Self {
        Self(Arc::new(SyntaxScopeInner {
            module: module.into(),
            values,
            globals: None,
            dictionaries: None,
            declarations: Vec::new(),
        }))
    }
    #[crate::grows_stack]
    pub fn new(module: impl Into<String>) -> Self {
        Self(Arc::new(SyntaxScopeInner {
            module: module.into(),
            values: Vec::new(),
            globals: None,
            dictionaries: None,
            declarations: Vec::new(),
        }))
    }
    pub fn module(&self) -> &str {
        &self.0.module
    }

    pub(crate) fn with_globals(mut self, globals: Arc<ast::GlobalScope>) -> Self {
        let inner = Arc::make_mut(&mut self.0);
        inner.module = globals.module().into();
        inner.globals = Some(match &inner.dictionaries {
            Some(dictionaries) if !globals.has_dictionary_bindings() => Arc::new((*globals).clone().with_dictionary_bindings(dictionaries.clone())),
            _ => globals,
        });
        self
    }

    pub(crate) fn with_dictionary_bindings(mut self, dictionaries: Vec<ast::LocalBinding>) -> Self {
        Arc::make_mut(&mut self.0).dictionaries = Some(dictionaries);
        self
    }

    pub(crate) fn with_declarations(mut self, declarations: Vec<(ast::RefKind, ast::Name)>) -> Self {
        Arc::make_mut(&mut self.0).declarations = declarations;
        self
    }

    /// Token groups can retain their checked value names before their macro
    /// invocation is elaborated. Retain those names while attaching the actual
    /// invocation's dictionary capabilities, which exist only at elaboration.
    pub(crate) fn with_lexical_names(mut self, values: Vec<ast::Name>) -> Self {
        Arc::make_mut(&mut self.0).values = values;
        self
    }

    /// Introduce a new lexical binder. A module tag alone grants no existing
    /// local binding: only this returned scope can resolve the new handle.
    pub fn bind_value(&self, spelling: impl Into<String>, span: ast::Span) -> (Self, ScopedValue) {
        let name = ast::Name::bound(spelling, span, ast::LocalBinding::fresh());
        let mut scope = self.clone();
        Arc::make_mut(&mut scope.0).values.push(name.clone());
        (
            scope,
            ScopedValue {
                name,
                outer: self.clone(),
            },
        )
    }

    /// Deliberately introduce a library-authored binder in this source's
    /// lexical scope. The source's global authority and fixities stay its own.
    pub(crate) fn under_binding(&self, binding: &ScopedValue) -> Self {
        let mut scope = self.clone();
        Arc::make_mut(&mut scope.0).values.push(binding.name.clone());
        scope
    }

    /// Capture a reference now, before moving it beneath other binders.
    pub fn reference(&self, spelling: &str, span: ast::Span) -> Result<CapturedTerm> {
        let mut name = self
            .0
            .values
            .iter()
            .rev()
            .find(|n| n.text == spelling)
            .cloned()
            .ok_or_else(|| {
                Error::at(
                    span,
                    format!("no lexical syntax binding `{spelling}` in this scope"),
                )
            })?;
        name.span = span;
        Ok(CapturedTerm::new(
            Term::Var(ast::VarPath {
                quals: vec![],
                name,
            }),
            self.clone(),
        ))
    }
}

impl PartialEq for SyntaxScope {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
            || (self.0.module == other.0.module
                && self.0.globals == other.0.globals
                && self.0.dictionaries == other.0.dictionaries
                && self.0.declarations.len() == other.0.declarations.len()
                && self.0.declarations.iter().zip(&other.0.declarations).all(|((ak, a), (bk, b))|
                    ak == bk && a.text == b.text && a.declaration_binding() == b.declaration_binding())
                && self.0.values.len() == other.0.values.len()
                && self
                    .0
                    .values
                    .iter()
                    .zip(&other.0.values)
                    .all(|(a, b)| a.text == b.text && a.local_binding() == b.local_binding()))
    }
}
impl Eq for SyntaxScope {}

/// A newly introduced binder and its structural introduction operation.
/// Wrapping existing syntax never retargets references inside that syntax.
#[derive(crate::StackClone, Debug)]
pub struct ScopedValue {
    name: ast::Name,
    outer: SyntaxScope,
}

impl ScopedValue {
    pub fn name(&self) -> &ast::Name {
        &self.name
    }

    pub fn reference(&self) -> CapturedTerm {
        CapturedTerm::new(
            Term::Var(ast::VarPath {
                quals: Vec::new(),
                name: self.name.clone(),
            }),
            self.outer.under_binding(self),
        )
    }

    pub fn let_in(&self, value: CapturedTerm, body: CapturedTerm) -> CapturedTerm {
        let span = self.name.span;
        CapturedTerm::new(
            Term::Let(
                vec![LocalDecl::Bind {
                    pat: ast::Pat::Var(self.name.clone(), span),
                    body: value.into_datum(),
                    span,
                }],
                Box::new(body.into_datum()),
                span,
            ),
            self.outer.clone(),
        )
    }

    /// Bind this handle in a lambda's body without recapturing that body.
    /// References captured outside the handle keep their original identity.
    pub fn lambda(&self, body: CapturedTerm) -> CapturedTerm {
        let span = self.name.span;
        CapturedTerm::new(
            Term::Lam(
                vec![ast::Pat::Var(self.name.clone(), span)],
                Box::new(body.into_datum()),
                span,
            ),
            self.outer.clone(),
        )
    }
}

/// Caller syntax is a tree, not text to be interpolated and reparsed under
/// the template's binders. Its names and source spans survive substitution.
#[derive(Clone, Debug)]
pub struct CapturedTerm {
    datum: Term,
    scope: SyntaxScope,
}

impl CapturedTerm {
    /// Preserve an existing tree's bindings. To resolve raw parsed names in a
    /// lexical scope, use `capture` or `parse` instead.
    pub fn new(datum: Term, scope: SyntaxScope) -> Self {
        Self { datum, scope }
    }

    pub fn capture(datum: &Term, scope: SyntaxScope) -> Result<Self> {
        let datum = ast::capture_term_in_declarations(datum, &scope.0.values, scope.0.globals.clone(), &scope.0.declarations)?;
        Ok(Self::new(datum, scope))
    }
    pub fn datum(&self) -> &Term {
        &self.datum
    }
    pub fn scope(&self) -> &SyntaxScope {
        &self.scope
    }
    pub fn into_datum(self) -> Term {
        self.datum
    }

    pub fn parse(
        tokens: &[crate::lexer::Token],
        scope: SyntaxScope,
        fixities: &crate::parser::FixityTable,
    ) -> Result<Self> {
        Self::capture(&crate::parser::parse_term_tokens(tokens, fixities)?, scope)
    }
}

/// A type tree captured with the same namespace and phase rules as native
/// quotation annotations. Construction never resolves a printed type name in
/// the declaration's eventual insertion scope.
#[derive(Clone, Debug)]
pub struct CapturedType {
    datum: ast::Type,
    scope: SyntaxScope,
}

impl CapturedType {
    pub fn capture(datum: &ast::Type, scope: SyntaxScope) -> Result<Self> {
        Self::in_declaration(datum, scope, &[], &[])
    }
    pub(crate) fn in_declaration(
        datum: &ast::Type, scope: SyntaxScope, own_types: &[String], preceding_fields: &[String],
    ) -> Result<Self> {
        let datum = ast::capture_type_in_declaration_scope(datum, &scope.0.values, scope.0.globals.clone(), own_types, preceding_fields, &scope.0.declarations)?;
        Ok(Self { datum, scope })
    }
    pub fn datum(&self) -> &ast::Type { &self.datum }
    pub fn scope(&self) -> &SyntaxScope { &self.scope }
    pub fn into_datum(self) -> ast::Type { self.datum }
}

/// Parsed template syntax with explicit capture slots. Authoring uses an AST
/// quotation; there is no identifier discovery or replacement in strings.
#[derive(Clone, Debug)]
pub struct TermTemplate {
    datum: Term,
    captures: usize,
    scope: SyntaxScope,
}

impl TermTemplate {
    pub fn new(datum: Term, captures: usize, scope: SyntaxScope) -> Result<Self> {
        validate_slots(&datum, captures)?;
        Ok(Self {
            datum,
            captures,
            scope,
        })
    }

    pub fn prepare(self, cx: &mut HygCx<'_>) -> Result<PreparedTerm> {
        let datum = ast::hyg_term(&self.datum, cx, &mut HygScope::new())?;
        Ok(PreparedTerm {
            datum,
            captures: self.captures,
            scope: self.scope,
        })
    }
}

/// Only a prepared template accepts captures. This uses the native quotation
/// binding walk; copied syntax is never passed through that walk.
#[derive(Clone, Debug)]
pub struct PreparedTerm {
    datum: Term,
    captures: usize,
    scope: SyntaxScope,
}

impl PreparedTerm {
    /// Compiler provenance stamping changes spans, without reconstructing
    /// names or exposing the template to a text renderer.
    pub(crate) fn stamp(&mut self, apply: impl FnOnce(&mut Term)) {
        apply(&mut self.datum);
    }

    pub fn substitute(self, captures: &[CapturedTerm]) -> Result<CapturedTerm> {
        if captures.len() != self.captures {
            return Err(Error::at(
                self.datum.span(),
                format!(
                    "syntax template expects {} captures, received {}",
                    self.captures,
                    captures.len()
                ),
            ));
        }
        validate_slots(&self.datum, captures.len())?;
        let values: Vec<_> = captures.iter().map(|value| value.datum.clone()).collect();
        Ok(CapturedTerm::new(
            ast::subst_holes(&self.datum, &values),
            self.scope,
        ))
    }
}

fn validate_slots(term: &Term, count: usize) -> Result<()> {
    walk_term(term, &mut |node| {
        if let Term::SpliceHole { idx, span, .. } = node {
            if *idx >= count {
                return Err(Error::at(
                    *span,
                    format!("syntax capture {idx} is outside {count} capture slots"),
                ));
            }
        }
        Ok(())
    })
}

#[crate::grows_stack]
fn walk_optic_segs(segs: &[ast::OpticSeg], visit: &mut impl FnMut(&Term) -> Result<()>) -> Result<()> {
    for seg in segs {
        if let ast::OpticSeg::Ix(idx, _) = seg {
            walk_term(idx, visit)?;
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn walk_field_inits(fields: &[ast::RecordFieldInit], visit: &mut impl FnMut(&Term) -> Result<()>) -> Result<()> {
    for field in fields {
        match field {
            ast::RecordFieldInit::Field { path, value, .. } => {
                walk_optic_segs(path, visit)?;
                if let Some(value) = value {
                    walk_term(value, visit)?;
                }
            }
            ast::RecordFieldInit::Splice(tm, _) => walk_term(tm, visit)?,
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn walk_pat(pat: &ast::Pat, visit: &mut impl FnMut(&Term) -> Result<()>) -> Result<()> {
    match pat {
        ast::Pat::Con(_, ps, _) | ast::Pat::Tuple(ps, _) | ast::Pat::List(ps, _) => {
            for p in ps {
                walk_pat(p, visit)?;
            }
        }
        ast::Pat::As(_, inner, _) => walk_pat(inner, visit)?,
        ast::Pat::Cons(h, t, _) => {
            walk_pat(h, visit)?;
            walk_pat(t, visit)?;
        }
        ast::Pat::Record { fields, .. } => {
            for f in fields {
                match f {
                    ast::PatRecordField::Field(_, Some(p)) => walk_pat(p, visit)?,
                    ast::PatRecordField::Field(_, None) => {}
                    ast::PatRecordField::Splice(tm, _) => walk_term(tm, visit)?,
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// Complete read-only traversal of expression positions, including nested
/// declaration quotations. It also supports later syntax provenance queries.
#[crate::grows_stack]
pub fn walk_term(term: &Term, visit: &mut impl FnMut(&Term) -> Result<()>) -> Result<()> {
    visit(term)?;
    match term {
        Term::Var(_)
        | Term::Con(_)
        | Term::Int(..)
        | Term::Float(..)
        | Term::Str(..) | Term::Bytes(..)
        | Term::Char(..)
        | Term::Sym(..)
        | Term::Unit(_)
        | Term::Hole(_)
        | Term::SeqOp(..)
        | Term::SpliceHole { .. }
        | Term::MacroCall { .. } => {}
        Term::App(head, args, _) => {
            walk_term(head, visit)?;
            for arg in args {
                walk_term(arg, visit)?;
            }
        }
        Term::Lam(pats, body, _) => {
            for pat in pats {
                walk_pat(pat, visit)?;
            }
            walk_term(body, visit)?;
        }
        Term::Ann(body, _, _)
        | Term::Neg(body, _)
        | Term::Proj(body, _, _)
        | Term::CpsWrap(body, _)
        | Term::Quote { body, .. }
        | Term::Splice { body, .. }
        | Term::TypeApp(body, _, _)
        | Term::Forget { value: body, .. } => walk_term(body, visit)?,
        Term::ProjSplice { base, field_expr, .. } => {
            walk_term(base, visit)?;
            walk_term(field_expr, visit)?;
        }
        Term::Optic(segs, _) => walk_optic_segs(segs, visit)?,
        Term::Let(decls, body, _) | Term::Letrec(decls, body, _) => {
            for decl in decls {
                walk_local(decl, visit)?;
            }
            walk_term(body, visit)?;
        }
        Term::If {
            cond, then, els, ..
        } => {
            walk_term(cond, visit)?;
            walk_term(then, visit)?;
            walk_term(els, visit)?;
        }
        Term::Case(scrutinee, alts, _) => {
            walk_term(scrutinee, visit)?;
            for alt in alts {
                match alt {
                    ast::Alt::Arm(arm) => {
                        walk_pat(&arm.pat, visit)?;
                        if let Some(guard) = &arm.guard {
                            walk_term(guard, visit)?;
                        }
                        walk_term(&arm.body, visit)?;
                    }
                    ast::Alt::Splice(tm, _) => walk_term(tm, visit)?,
                }
            }
        }
        Term::Narrow { value, witness, .. } => {
            walk_term(value, visit)?;
            walk_term(witness, visit)?;
        }
        Term::Infix(values, _, _) | Term::Tuple(values, _) | Term::List(values, _) => {
            for value in values {
                walk_term(value, visit)?;
            }
        }
        Term::Map(entries, _) => {
            for (key, value) in entries {
                walk_term(key, visit)?;
                walk_term(value, visit)?;
            }
        }
        Term::Range(start, step, end, _) => {
            walk_term(start, visit)?;
            if let Some(step) = step {
                walk_term(step, visit)?;
            }
            walk_term(end, visit)?;
        }
        Term::Record { spread, fields, .. } => {
            if let Some(sp) = spread {
                walk_term(sp, visit)?;
            }
            walk_field_inits(fields, visit)?;
        }
        Term::Do { stmts, .. } => {
            for statement in stmts {
                match statement {
                    ast::DoStmt::Bind { pat, term, .. } => {
                        walk_pat(pat, visit)?;
                        walk_term(term, visit)?;
                    }
                    ast::DoStmt::Using { pat, term, close, .. } => {
                        walk_pat(pat, visit)?;
                        walk_term(term, visit)?;
                        if let Some(close) = close { walk_term(close, visit)?; }
                    }
                    ast::DoStmt::Expr { term, .. } => walk_term(term, visit)?,
                    ast::DoStmt::Let { decls, .. } => {
                        for decl in decls {
                            walk_local(decl, visit)?;
                        }
                    }
                    ast::DoStmt::Splice { body, .. } => walk_term(body, visit)?,
                }
            }
        }
        Term::Handle(body, handler, _) => {
            walk_term(body, visit)?;
            walk_term(handler, visit)?;
        }
        Term::TryCatch { body, arms, .. } => {
            walk_term(body, visit)?;
            for arm in arms {
                walk_pat(&arm.pat, visit)?;
                if let Some(guard) = &arm.guard {
                    walk_term(guard, visit)?;
                }
                walk_term(&arm.body, visit)?;
            }
        }
        Term::Handler(handler) => {
            if let Some((ret_pat, ret_body)) = &handler.ret_clause {
                walk_pat(ret_pat, visit)?;
                walk_term(ret_body, visit)?;
            }
            for clause in &handler.clauses {
                for pat in &clause.pats {
                    walk_pat(pat, visit)?;
                }
                walk_term(&clause.body, visit)?;
            }
        }
        Term::With { value, body, .. } => {
            walk_term(value, visit)?;
            walk_term(body, visit)?;
        }
        Term::WithRepr { body, .. } => {
            walk_term(body, visit)?;
        }
        Term::CapApply { head, supplies, .. } => {
            walk_term(head, visit)?;
            for (_, value) in supplies {
                if let Some(t) = value.as_term() {
                    walk_term(t, visit)?;
                }
            }
        }
        Term::QuoteBlock { body, .. } => match body {
            ast::QuoteBody::Decls(decls) => {
                for decl in decls {
                    walk_decl(decl, visit)?;
                }
            }
            ast::QuoteBody::Type(_) => {}
            ast::QuoteBody::Instance(inst) => {
                for eq in &inst.methods {
                    walk_equation(eq, visit)?;
                }
            }
            ast::QuoteBody::Value(tm) => walk_term(tm, visit)?,
        },
        Term::TableQuery { kind, .. } => match kind {
            ast::TableQueryKind::Keyed(fields) => walk_field_inits(fields, visit)?,
            ast::TableQueryKind::LatticeIndex(keys) => {
                for k in keys {
                    walk_term(k, visit)?;
                }
            }
        },
    }
    Ok(())
}

#[crate::grows_stack]
fn walk_local(decl: &LocalDecl, visit: &mut impl FnMut(&Term) -> Result<()>) -> Result<()> {
    match decl {
        LocalDecl::Sig { .. } => Ok(()),
        LocalDecl::Eq { pats, body, .. } => {
            for p in pats {
                walk_pat(p, visit)?;
            }
            walk_term(body, visit)
        }
        LocalDecl::Bind { pat, body, .. }
        | LocalDecl::Lazy { pat, body, .. } => {
            walk_pat(pat, visit)?;
            walk_term(body, visit)
        }
    }
}

#[crate::grows_stack]
fn walk_equation(eq: &ast::Equation, visit: &mut impl FnMut(&Term) -> Result<()>) -> Result<()> {
    for p in &eq.pats {
        walk_pat(p, visit)?;
    }
    for term in eq.terms() { walk_term(term, visit)?; }
    for local in &eq.locals {
        walk_local(local, visit)?;
    }
    Ok(())
}

#[crate::grows_stack]
fn walk_field_decls(fields: &[ast::FieldDecl], visit: &mut impl FnMut(&Term) -> Result<()>) -> Result<()> {
    for f in fields {
        if let ast::FieldDecl::Splice(tm, _) = f {
            walk_term(tm, visit)?;
        }
    }
    Ok(())
}

#[crate::grows_stack]
fn walk_decl(decl: &Decl, visit: &mut impl FnMut(&Term) -> Result<()>) -> Result<()> {
    match decl {
        Decl::Module(m) => {
            for d in &m.decls {
                walk_decl(d, visit)?;
            }
        }
        Decl::Attributed { inner, .. } => walk_decl(inner, visit)?,
        Decl::Equation { eq, .. } => walk_equation(eq, visit)?,
        Decl::Signature(signature) => {
            for eq in &signature.defaults {
                walk_equation(eq, visit)?;
            }
        }
        Decl::Instance(instance) => {
            for eq in &instance.methods {
                walk_equation(eq, visit)?;
            }
        }
        Decl::Resolve(resolve) => {
            for clause in &resolve.clauses {
                for eq in &clause.methods { walk_equation(eq, visit)?; }
            }
        }
        Decl::Data(data) => {
            if let ast::DataBody::Record { fields, .. } = &data.body {
                walk_field_decls(fields, visit)?;
            }
        }
        Decl::Codata(codata) => walk_field_decls(&codata.fields, visit)?,
        Decl::Meta(meta) => match meta {
            ast::MetaDecl::Table { fields, .. } => walk_field_decls(fields, visit)?,
            ast::MetaDecl::Rule { body, .. }
            | ast::MetaDecl::Lint { body, .. }
            | ast::MetaDecl::Test { body, .. } => walk_term(body, visit)?,
            ast::MetaDecl::FnEq { eq } => walk_equation(eq, visit)?,
            ast::MetaDecl::Fact { payload, .. } => match payload {
                ast::FactPayload::Row(fields) => walk_field_inits(fields, visit)?,
                ast::FactPayload::LatticeCell { keys, value } => {
                    for k in keys {
                        walk_term(k, visit)?;
                    }
                    walk_term(value, visit)?;
                }
            },
            ast::MetaDecl::UseMeta { args, .. } => {
                for a in args {
                    walk_term(a, visit)?;
                }
            }
            ast::MetaDecl::Snapshot { options, source, .. } => {
                for (_, v) in options {
                    walk_term(v, visit)?;
                }
                if let Some(s) = source {
                    walk_term(s, visit)?;
                }
            }
            ast::MetaDecl::Insert { table, rows, .. } => {
                walk_term(table, visit)?;
                walk_term(rows, visit)?;
            }
            ast::MetaDecl::Lattice { .. }
            | ast::MetaDecl::Attr { .. }
            | ast::MetaDecl::FnSig { .. } => {}
        },
        Decl::Machine(machine) => {
            walk_term(&machine.init, visit)?;
            if let Some(obs) = &machine.observe {
                walk_term(obs, visit)?;
            }
        }
        Decl::Prim(prim) => {
            for body in &prim.bodies {
                for when in &body.when {
                    walk_term(when, visit)?;
                }
                if let Some(justify) = &body.justify {
                    walk_term(justify, visit)?;
                }
            }
        }
        Decl::Import(_)
        | Decl::Export(_)
        | Decl::Fixity(_)
        | Decl::OpaqueType(_)
        | Decl::Foreign(_)
        | Decl::Static(_)
        | Decl::TypeAlias(_)
        | Decl::OpenData(_)
        | Decl::Extend(_)
        | Decl::Prop(_)
        | Decl::TypeFamily(_)
        | Decl::TypeInstance(_)
        | Decl::Effect(_)
        | Decl::ValueSig { .. } => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Span;

    #[test]
    fn template_validates_multislot_and_quote_block_holes() {
        let s = Span::new(0, 0);
        let template = Term::QuoteBlock {
            kind: ast::QuoteKind::Value,
            body: ast::QuoteBody::Value(Box::new(Term::Do {
                provider: None,
                stmts: vec![
                    ast::DoStmt::Splice {
                        body: Term::SpliceHole { kind: ast::SpliceKind::Stmts, idx: 0, span: s },
                        span: s,
                    },
                    ast::DoStmt::Expr {
                        term: Term::SpliceHole { kind: ast::SpliceKind::Term, idx: 1, span: s },
                        span: s,
                    },
                ],
                span: s,
            })),
            span: s,
        };
        let compiled = TermTemplate::new(template, 2, SyntaxScope::new("test")).expect("valid template");
        let mut counter = 0usize;
        let mut fresh = |base: &str| {
            counter += 1;
            format!("{base}_{counter}")
        };
        let resolve = |_site: &ast::RefSite| None;
        let mut cx = HygCx {
            resolve: &resolve,
            fresh: &mut fresh,
            own_values: vec![],
            own_types: vec![],
            owned_declarations: vec![],
        };
        let prepared = compiled.prepare(&mut cx).expect("prepare succeeds");
        let scope = SyntaxScope::new("test");
        let c0 = CapturedTerm::new(Term::Int("1".into(), s), scope.clone());
        let c1 = CapturedTerm::new(Term::Int("2".into(), s), scope.clone());
        let out = prepared.clone().substitute(&[c0, c1]).expect("valid 2-slot fill");
        assert!(matches!(out.datum, Term::QuoteBlock { .. }));
        let err = prepared.substitute(&[CapturedTerm::new(Term::Int("1".into(), s), scope)]).unwrap_err();
        assert!(err.message.contains("expects 2 captures, received 1"));
    }
}
