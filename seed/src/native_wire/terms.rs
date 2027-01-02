//! A lossless structural codec for the term syntax a header carries: class
//! default methods and deriving strategies (design/interface-checking.md
//! section 4.4). Like the type codec, every global reference is an `i.`
//! identity and every binder is local, so a reader needs no scope; every
//! span the syntax holds is recorded, in the order the decoder consumes it.
//!
//! ```text
//! term  = EL name | EG ref | EC ref | ELit kind text | EUnit
//!       | EApp t [t] | ELam [p] t | ELet [l] t | ELetrec [l] t
//!       | EIf t t t | ECase t [alt] | EAnn t type | EInfix [t] [ref]
//!       | ENeg t | ETuple [t] | EList [t] | EProj t field | ETyApp t type?
//!       | EInstance [param] [context] target [eq]
//! quoted target = QType type | QApply target target | QSplice term
//! quoted context = QBounds [obligation] | QSplice term
//! alt   = [p, guard?, t]
//! pat   = PVar name | PWild | PUnit | PLit kind text | PCon ref [p]
//!       | PAs name p | PTuple [p] | PList [p] | PCons p p
//! local = LSig name type | LEq name [p] t | LBind p t | LLazy p t
//! eq    = Eq [attr] name [p] guard? t [local]
//! ```
//!
//! A local is spelled by name only where it is bound: a reference to a
//! name in scope is `EL`, every other reference is resolved at the
//! definition site to its identity (`EG`/`EC`), so the consumer's own
//! declarations can never capture it.
use super::types::{bound_name, type_syntax};
use super::{array, err, node, parts, text, Decoder, Encoder, R, J};
use crate::ast::{self, Name, Pat, RefKind, Term};

fn literal_kind(term: &Term) -> Option<(&'static str, &str)> {
    Some(match term {
        Term::Int(v, _) => ("int", v),
        Term::Float(v, _) => ("float", v),
        Term::Str(v, _) => ("str", v),
        Term::Char(v, _) => ("char", v),
        Term::Sym(v, _) => ("sym", v),
        _ => return None,
    })
}

impl Encoder<'_> {
    // Never use source spelling to match a generated binder. An identically
    // named free variable must still go through nominal resolution.
    fn lexical_name(&self, n: &ast::Name) -> R<String> {
        if n.declaration_binding().is_some() {
            return Err(err("nonportable declaration handle"));
        }
        let Some(binding) = n.local_binding() else {
            if n.text.starts_with("#world-local-") {
                return Err(err("reserved world template binder"));
            }
            return Ok(n.text.clone());
        };
        let Some(locals) = &self.world_locals else {
            return Err(err("nonportable lexical handle"));
        };
        let mut locals = locals.borrow_mut();
        let ordinal = locals.iter().position(|key| key == binding).unwrap_or_else(|| {
            locals.push(binding.clone());
            locals.len() - 1
        });
        Ok(format!("#world-local-{ordinal}"))
    }

    fn reference_value(&self, path: &ast::ConPath) -> R<J> {
        self.reference(RefKind::Value, path)
    }

    /// One equation of a class default (or any portable clause carried
    /// with its header).
    pub(super) fn equation(&self, eq: &ast::Equation) -> R<J> {
        self.equation_in(eq, Vec::new())
    }

    fn equation_in(&self, eq: &ast::Equation, mut scope: Vec<String>) -> R<J> {
        self.at(eq.span);
        let attrs = self.attributes(&eq.attrs)?;
        self.at(eq.name.span);
        let pats = eq.pats.iter().map(|p| self.pattern(p, &mut scope)).collect::<R<Vec<_>>>()?;
        let locals = self.local_decls(&eq.locals, &mut scope, false)?;
        let guard = match &eq.guard { Some(g) => self.carried_term(g, &scope)?, None => J::Null };
        let body = self.carried_term(&eq.body, &scope)?;
        Ok(node("Eq", [attrs, eq.name.text.as_str().into(), J::Arr(pats), guard, body, locals]))
    }

    #[crate::grows_stack]
    fn pattern(&self, pattern: &Pat, scope: &mut Vec<String>) -> R<J> {
        Ok(match pattern {
            Pat::Var(n, span) => {
                let name = self.lexical_name(n)?;
                self.at(*span);
                self.at(n.span);
                scope.push(name.clone());
                node("PVar", [name.into()])
            }
            Pat::Wild(span) => { self.at(*span); node("PWild", []) }
            Pat::Unit(span) => { self.at(*span); node("PUnit", []) }
            Pat::Int(v, span) | Pat::Str(v, span) | Pat::Sym(v, span) => {
                self.at(*span);
                let kind = match pattern { Pat::Int(..) => "int", Pat::Str(..) => "str", _ => "sym" };
                node("PLit", [kind.into(), v.as_str().into()])
            }
            Pat::Con(path, args, span) => {
                self.at(*span);
                let reference = self.reference_value(path)?;
                let args = args.iter().map(|p| self.pattern(p, scope)).collect::<R<Vec<_>>>()?;
                node("PCon", [reference, J::Arr(args)])
            }
            Pat::As(n, inner, span) => {
                self.at(*span);
                self.at(n.span);
                let name = self.lexical_name(n)?;
                scope.push(name.clone());
                node("PAs", [name.into(), self.pattern(inner, scope)?])
            }
            Pat::Tuple(items, span) | Pat::List(items, span) => {
                self.at(*span);
                let tag = if matches!(pattern, Pat::Tuple(..)) { "PTuple" } else { "PList" };
                node(tag, [J::Arr(items.iter().map(|p| self.pattern(p, scope)).collect::<R<Vec<_>>>()?)])
            }
            Pat::Cons(head, tail, span) => {
                self.at(*span);
                node("PCons", [self.pattern(head, scope)?, self.pattern(tail, scope)?])
            }
            Pat::Record { .. } => return Err(err("record patterns in a carried body")),
            Pat::Splice(..) => return Err(err("pattern splices in a carried body")),
        })
    }

    #[crate::grows_stack]
    fn local_decls(&self, decls: &[ast::LocalDecl], scope: &mut Vec<String>, recursive: bool) -> R<J> {
        if recursive {
            scope.extend(decls.iter().filter_map(local_name).map(str::to_owned));
        }
        let memo = memo_scope(decls, scope, recursive);
        let mut rows = Vec::with_capacity(decls.len());
        for decl in decls {
            let visible = match decl {
                ast::LocalDecl::Lazy { .. } => memo.as_deref().unwrap_or(scope),
                _ => scope.as_slice(),
            };
            rows.push(self.local_decl(decl, visible)?);
            if !recursive { strict_binders(decl, scope); }
        }
        Ok(J::Arr(rows))
    }

    #[crate::grows_stack]
    fn local_decl(&self, decl: &ast::LocalDecl, scope: &[String]) -> R<J> {
        Ok(match decl {
            ast::LocalDecl::Sig { name, ty, span } => {
                self.at(*span);
                self.at(name.span);
                node("LSig", [name.text.as_str().into(), self.ty(ty)?])
            }
            ast::LocalDecl::Eq { name, pats, body, span } => {
                self.at(*span);
                self.at(name.span);
                let mut inner = scope.to_vec();
                let pats = pats.iter().map(|p| self.pattern(p, &mut inner)).collect::<R<Vec<_>>>()?;
                node("LEq", [name.text.as_str().into(), J::Arr(pats), self.carried_term(body, &inner)?])
            }
            ast::LocalDecl::Bind { pat, body, span } | ast::LocalDecl::Lazy { pat, body, span } => {
                self.at(*span);
                let mut binders = Vec::new();
                let pattern = self.pattern(pat, &mut binders)?;
                let body = self.carried_term(body, scope)?;
                let tag = if matches!(decl, ast::LocalDecl::Bind { .. }) { "LBind" } else { "LLazy" };
                node(tag, [pattern, body])
            }
        })
    }

    /// The constructed syntax has its own binders. Its splices return
    /// to the exact enclosing encoder, including any meta operators
    /// and outer quotation. Both use the same stream of locations.
    fn in_quote_scope(&self, scope: &[String], f: impl FnOnce(&Encoder<'_>) -> R<J>) -> R<J> {
        let quoted = Encoder {
            home: self.home, resolve: self.resolve, header: self.header.clone(),
            meta_body: Default::default(), world_locals: None, splice_scope: Some((self, scope)),
            spans: std::cell::RefCell::new(self.spans.take()),
        };
        let result = f(&quoted);
        self.spans.replace(quoted.spans.into_inner());
        result
    }

    pub(super) fn splice_expression(&self, body: &Term) -> R<J> {
        let (outer, scope) = self.splice_scope.ok_or_else(|| err("splice outside a quotation"))?;
        self.spans.swap(&outer.spans);
        let result = outer.carried_term(body, scope);
        self.spans.swap(&outer.spans);
        result
    }

    fn quoted_values(&self, declarations: &[ast::Decl]) -> R<J> {
        // Sibling names are owned by the new declaration group, not by
        // the module which will eventually receive the declarations.
        let mut names = Vec::new();
        for decl in declarations {
            let name = match decl {
                ast::Decl::ValueSig { name, modifier: None, .. } => name,
                ast::Decl::Equation { eq, modifier: None } => &eq.name,
                _ => return Err(err("unsupported quoted value declaration")),
            };
            if name.splice_expr().is_some() || name.splice_hole().is_some() {
                return Err(err("dynamic quoted declaration name"));
            }
            if !names.contains(&name.text) { names.push(name.text.clone()); }
        }
        let rows = declarations.iter().map(|decl| match decl {
            ast::Decl::ValueSig { name, ty, span, .. } => {
                self.at(*span);
                self.at(name.span);
                Ok(node("QSig", [name.text.as_str().into(), self.ty(ty)?]))
            }
            ast::Decl::Equation { eq, .. } => self.equation_in(eq, names.clone()),
            _ => unreachable!(),
        }).collect::<R<Vec<_>>>()?;
        Ok(node("EValues", [J::Arr(rows)]))
    }

    /// The type being built has its own binders. Expressions in its
    /// splices instead close over the deriver's lexical environment.
    #[crate::grows_stack]
    fn quote_target(&self, ty: &ast::Type) -> R<J> {
        Ok(match ty {
            ast::Type::Splice(term, span) => {
                self.at(*span);
                node("QSplice", [self.splice_expression(term)?])
            }
            ast::Type::App(head, operand, span) => {
                self.at(*span);
                node("QApply", [self.quote_target(head)?, self.quote_target(operand)?])
            }
            _ => node("QType", [self.ty(ty)?]),
        })
    }

    fn quote_instance(&self, inst: &ast::InstDecl) -> R<J> {
        if inst.named || inst.name.is_some() || !inst.forall_binders.is_empty()
            || !inst.method_sigs.is_empty() || !inst.repr_builders.is_empty()
            || !inst.repr_justifies.is_empty() || !inst.repr_specializes.is_empty() {
            return Err(err("unsupported quoted instance header"));
        }
        self.at(inst.span);
        let params = self.segments(&inst.params);
        let bounds = inst.ctx.iter().map(|bound| Ok(match bound {
            ast::Oblig::Splice(term, span) => {
                self.at(*span);
                node("QSplice", [self.splice_expression(term)?])
            }
            _ => node("QBounds", [self.bounds(std::slice::from_ref(bound))?]),
        })).collect::<R<Vec<_>>>()?;
        let target = self.quote_target(&inst.target)?;
        let methods = inst.methods.iter().map(|eq| self.equation(eq)).collect::<R<Vec<_>>>()?;
        Ok(node("EInstance", [params, J::Arr(bounds), target, J::Arr(methods)]))
    }

    #[crate::grows_stack]
    pub(super) fn carried_term(&self, term: &Term, scope: &[String]) -> R<J> {
        Ok(match term {
            Term::QuoteBlock { kind, body, span } => {
                self.at(*span);
                self.in_quote_scope(scope, |quoted| match (kind, body) {
                    (ast::QuoteKind::Instance, ast::QuoteBody::Instance(inst)) => quoted.quote_instance(inst),
                    (ast::QuoteKind::Value, ast::QuoteBody::Decls(decls)) => quoted.quoted_values(decls),
                    (ast::QuoteKind::Value, ast::QuoteBody::Value(value)) =>
                        Ok(node("EValue", [quoted.carried_term(value, &[])?])),
                    (ast::QuoteKind::Type, ast::QuoteBody::Type(ty)) =>
                        Ok(node("ETypeQuote", [quoted.ty(ty)?])),
                    _ => Err(err("unsupported quoted declaration group")),
                })?
            }
            Term::Quote { body, span } => {
                self.at(*span);
                node("ECode", [self.in_quote_scope(scope, |quoted| quoted.carried_term(body, &[]))?])
            }
            Term::Splice { kind, body, span } => {
                self.at(*span);
                let tag = match kind {
                    ast::SpliceKind::Term => "ESplice",
                    ast::SpliceKind::Args => "EArgsSplice",
                    _ => return Err(err("unsupported quotation splice")),
                };
                node(tag, [self.splice_expression(body)?])
            }
            Term::TableQuery { table, kind, span } => {
                self.at(*span);
                self.query(table, kind, scope)?
            }
            Term::Record { con, spread: None, fields, span } if self.meta_body.get() => {
                self.at(*span);
                let path = con.as_ref().map_or(J::Null, |cp| self.segments(&cp.segments));
                node("ERecord", [path, self.row_fields(fields, scope)?])
            }
            Term::Record { con: Some(path), spread: None, fields, span } => {
                self.at(*span);
                node("EBoundRecord", [self.reference_value(path)?, self.row_fields(fields, scope)?])
            }
            Term::Do { provider: None, stmts, span } => {
                self.at(*span);
                let mut inner = scope.to_vec();
                let mut rows = Vec::with_capacity(stmts.len());
                for stmt in stmts {
                    rows.push(match stmt {
                        ast::DoStmt::Bind { pat, term, fallible, span } => {
                            self.at(*span);
                            let term = self.carried_term(term, &inner)?;
                            node("Bind", [term, self.pattern(pat, &mut inner)?, (*fallible).into()])
                        }
                        ast::DoStmt::Using { pat, term, close, span } => {
                            self.at(*span);
                            let term = self.carried_term(term, &inner)?;
                            let close = match close {
                                Some(close) => self.carried_term(close, &inner)?,
                                None => J::Null,
                            };
                            node("Using", [term, self.pattern(pat, &mut inner)?, close])
                        }
                        ast::DoStmt::Expr { term, span } => {
                            self.at(*span);
                            node("Expr", [self.carried_term(term, &inner)?])
                        }
                        ast::DoStmt::Let { decls, span } => {
                            self.at(*span);
                            node("Let", [self.local_decls(decls, &mut inner, false)?])
                        }
                        ast::DoStmt::Splice { .. } => return Err(err("a spliced statement in a carried body")),
                    });
                }
                node("EDo", [J::Arr(rows)])
            }
            Term::Var(path) if self.meta_body.get() && path.quals.is_empty()
                && matches!(path.name.text.as_str(), "insert" | "guard" | "count" | "any?" | "none?" | "join" | "pure")
                && path.name.resolved_binding().is_none() => {
                self.at(path.name.span);
                node("EL", [path.name.text.as_str().into()])
            }
            Term::Var(path) => {
                let name = self.lexical_name(&path.name)?;
                if path.quals.is_empty() && scope.contains(&name) {
                    self.at(path.name.span);
                    node("EL", [name.into()])
                } else {
                    let segments = path.quals.iter().cloned().chain(std::iter::once(path.name.clone())).collect();
                    node("EG", [self.reference_value(&ast::ConPath { segments })?])
                }
            }
            // A bare registry relation in a rule is parsed as a
            // constructor, unlike a keyed query. Preserve its namespace
            // for the same table resolution the source rule uses.
            Term::Con(path) if self.meta_body.get()
                && path.segments.first().is_some_and(|n| matches!(n.text.as_str(),
                    "compiler" | "meta" | "attr" | "snapshot" | "world" | "package" | "local"))
                && path.segments.len() > 1
                && (self.resolve)(RefKind::Value, &path.parts()).is_none()
                && path.segments.iter().all(|n| n.resolved_binding().is_none()
                    && n.local_binding().is_none() && n.declaration_binding().is_none()) =>
                node("ERelation", [self.segments(&path.segments)]),
            Term::Con(path) => node("EC", [self.reference_value(path)?]),
            Term::Unit(span) => { self.at(*span); node("EUnit", []) }
            Term::App(head, args, span) => {
                self.at(*span);
                let head = self.carried_term(head, scope)?;
                node("EApp", [head, J::Arr(args.iter().map(|a| self.carried_term(a, scope)).collect::<R<Vec<_>>>()?)])
            }
            Term::Lam(pats, body, span) => {
                self.at(*span);
                let mut inner = scope.to_vec();
                let pats = pats.iter().map(|p| self.pattern(p, &mut inner)).collect::<R<Vec<_>>>()?;
                node("ELam", [J::Arr(pats), self.carried_term(body, &inner)?])
            }
            Term::Let(decls, body, span) | Term::Letrec(decls, body, span) => {
                self.at(*span);
                let recursive = matches!(term, Term::Letrec(..));
                let mut inner = scope.to_vec();
                let rows = self.local_decls(decls, &mut inner, recursive)?;
                let tag = if recursive { "ELetrec" } else { "ELet" };
                node(tag, [rows, self.carried_term(body, &inner)?])
            }
            Term::If { cond, then, els, cond_attrs, then_attrs, else_attrs, span } => {
                if !cond_attrs.is_empty() || !then_attrs.is_empty() || !else_attrs.is_empty() {
                    return Err(err("attributes on a carried conditional"));
                }
                self.at(*span);
                node("EIf", [self.carried_term(cond, scope)?, self.carried_term(then, scope)?, self.carried_term(els, scope)?])
            }
            Term::Case(subject, alts, span) => {
                self.at(*span);
                let subject = self.carried_term(subject, scope)?;
                let mut rows = Vec::with_capacity(alts.len());
                for alt in alts {
                    let ast::Alt::Arm(arm) = alt else { return Err(err("a spliced alternative in a carried body")) };
                    if !arm.attrs.is_empty() || !arm.guard_attrs.is_empty() {
                        return Err(err("attributes on a carried alternative"));
                    }
                    self.at(arm.span);
                    let mut inner = scope.to_vec();
                    let pattern = self.pattern(&arm.pat, &mut inner)?;
                    let guard = match &arm.guard { Some(g) => self.carried_term(g, &inner)?, None => J::Null };
                    rows.push(J::Arr(vec![pattern, guard, self.carried_term(&arm.body, &inner)?]));
                }
                node("ECase", [subject, J::Arr(rows)])
            }
            Term::Ann(value, ty, span) => {
                self.at(*span);
                node("EAnn", [self.carried_term(value, scope)?, self.ty(ty)?])
            }
            Term::Infix(values, ops, span) => {
                self.at(*span);
                let values = values.iter().map(|v| self.carried_term(v, scope)).collect::<R<Vec<_>>>()?;
                let ops = ops.iter().map(|op| self.reference_value(&ast::ConPath { segments: vec![op.clone()] })).collect::<R<Vec<_>>>()?;
                node("EInfix", [J::Arr(values), J::Arr(ops)])
            }
            Term::Neg(value, span) => { self.at(*span); node("ENeg", [self.carried_term(value, scope)?]) }
            Term::Tuple(items, span) | Term::List(items, span) => {
                self.at(*span);
                let tag = if matches!(term, Term::Tuple(..)) { "ETuple" } else { "EList" };
                node(tag, [J::Arr(items.iter().map(|v| self.carried_term(v, scope)).collect::<R<Vec<_>>>()?)])
            }
            Term::Proj(value, field, span) => {
                self.at(*span);
                let value = self.carried_term(value, scope)?;
                self.at(field.span);
                node("EProj", [value, field.text.as_str().into()])
            }
            Term::TypeApp(head, arg, span) => {
                self.at(*span);
                let head = self.carried_term(head, scope)?;
                let arg = match arg {
                    ast::TypeArg::Ty(ty) => self.ty(ty)?,
                    ast::TypeArg::Wild(wild) => { self.at(*wild); J::Null }
                };
                node("ETyApp", [head, arg])
            }
            other => match literal_kind(other) {
                Some((kind, value)) => {
                    self.at(term_span(other));
                    node("ELit", [kind.into(), value.into()])
                }
                None => return Err(err("this expression form is not carried with a header yet")),
            },
        })
    }
}

fn term_span(term: &Term) -> ast::Span {
    match term {
        Term::Int(_, s) | Term::Float(_, s) | Term::Str(_, s) | Term::Bytes(_, s) | Term::Char(_, s) | Term::Sym(_, s) => *s,
        _ => unreachable!("literal spans only"),
    }
}

fn strict_binders(decl: &ast::LocalDecl, scope: &mut Vec<String>) {
    match decl {
        ast::LocalDecl::Eq { name, .. } => scope.push(name.text.clone()),
        ast::LocalDecl::Bind { pat, .. } => pattern_binders(pat, scope),
        _ => {}
    }
}

/// A plain group pre-binds its cells, evaluates strict bindings in
/// order, then checks memo bodies with every strict binding in scope.
pub(super) fn memo_scope(decls: &[ast::LocalDecl], scope: &mut Vec<String>, recursive: bool) -> Option<Vec<String>> {
    if recursive { return None; }
    let before = scope.len();
    for decl in decls {
        if let ast::LocalDecl::Lazy { pat, .. } = decl { pattern_binders(pat, scope); }
    }
    if scope.len() == before { return None; }
    let mut all = scope.clone();
    for decl in decls { strict_binders(decl, &mut all); }
    Some(all)
}

fn local_name(decl: &ast::LocalDecl) -> Option<&str> {
    match decl {
        ast::LocalDecl::Eq { name, .. } => Some(&name.text),
        ast::LocalDecl::Lazy { pat: Pat::Var(name, _), .. } => Some(&name.text),
        _ => None,
    }
}

#[crate::grows_stack]
fn pattern_binders(pattern: &Pat, out: &mut Vec<String>) {
    match pattern {
        Pat::Var(n, _) => out.push(n.text.clone()),
        Pat::As(n, inner, _) => { out.push(n.text.clone()); pattern_binders(inner, out); }
        Pat::Con(_, args, _) | Pat::Tuple(args, _) | Pat::List(args, _) => {
            for arg in args { pattern_binders(arg, out); }
        }
        Pat::Cons(head, tail, _) => { pattern_binders(head, out); pattern_binders(tail, out); }
        _ => {}
    }
}

fn reference_syntax(value: &J) -> R<()> {
    super::types::reference_syntax(value)
}

/// Validate one carried equation.
pub(super) fn equation_syntax(value: &J) -> R<()> {
    let ("Eq", [attrs, name, pats, guard, body, locals]) = parts(value)? else { return Err(err("expected an equation")) };
    super::headers::attributes_syntax(attrs)?;
    text(name)?;
    for p in array(pats)? { pattern_syntax(p)?; }
    for l in array(locals)? { local_syntax(l)?; }
    if !matches!(guard, J::Null) { term_syntax(guard)?; }
    term_syntax(body)
}

#[crate::grows_stack]
fn pattern_syntax(value: &J) -> R<()> {
    match parts(value)? {
        ("PVar", [name]) => { text(name)?; }
        ("PWild" | "PUnit", []) => {}
        ("PLit", [kind, v]) => { if !matches!(text(kind)?, "int" | "str" | "sym") { return Err(err("invalid pattern literal")); } text(v)?; }
        ("PCon", [reference, args]) => { reference_syntax(reference)?; for a in array(args)? { pattern_syntax(a)?; } }
        ("PAs", [name, inner]) => { text(name)?; pattern_syntax(inner)?; }
        ("PTuple" | "PList", [items]) => { for i in array(items)? { pattern_syntax(i)?; } }
        ("PCons", [head, tail]) => { pattern_syntax(head)?; pattern_syntax(tail)?; }
        _ => return Err(err("malformed carried pattern")),
    }
    Ok(())
}

#[crate::grows_stack]
fn local_syntax(value: &J) -> R<()> {
    match parts(value)? {
        ("LSig", [name, ty]) => { text(name)?; type_syntax(ty)?; }
        ("LEq", [name, pats, body]) => { text(name)?; for p in array(pats)? { pattern_syntax(p)?; } term_syntax(body)?; }
        ("LBind" | "LLazy", [p, body]) => { pattern_syntax(p)?; term_syntax(body)?; }
        _ => return Err(err("malformed carried local")),
    }
    Ok(())
}

#[crate::grows_stack]
pub(super) fn term_syntax(value: &J) -> R<()> {
    match parts(value)? {
        (tag @ ("EQuery" | "EProbe"), [table, args]) => super::meta::query_syntax(tag, table, args)?,
        ("ERelation", [path]) => super::meta::path_syntax(path)?,
        ("ECode" | "EValue" | "ESplice" | "EArgsSplice", [body]) => term_syntax(body)?,
        ("ETypeQuote", [ty]) => type_syntax(ty)?,
        ("EValues", [rows]) => {
            for row in array(rows)? {
                match parts(row)? {
                    ("QSig", [name, ty]) => { super::local(text(name)?)?; type_syntax(ty)?; }
                    _ => equation_syntax(row)?,
                }
            }
        }
        ("EInstance", [params, bounds, target, methods]) => {
            #[crate::grows_stack]
            fn quoted_type(value: &J) -> R<()> {
                match parts(value)? {
                    ("QSplice", [term]) => term_syntax(term),
                    ("QType", [ty]) => super::types::type_syntax(ty),
                    ("QApply", [head, operand]) => { quoted_type(head)?; quoted_type(operand) }
                    _ => Err(err("invalid quoted instance target")),
                }
            }
            for name in array(params)? { super::local(text(name)?)?; }
            for bound in array(bounds)? {
                match parts(bound)? {
                    ("QSplice", [term]) => term_syntax(term)?,
                    ("QBounds", [items]) => super::types::bounds_syntax(items)?,
                    _ => return Err(err("invalid quoted instance context")),
                }
            }
            quoted_type(target)?;
            for method in array(methods)? { equation_syntax(method)?; }
        }
        ("EBoundRecord", [path, fields]) => {
            super::raw(text(path)?)?;
            super::meta::fields_syntax(fields)?;
        }
        ("ERecord", [path, fields]) => {
            if !matches!(path, J::Null) { super::meta::path_syntax(path)?; }
            super::meta::fields_syntax(fields)?;
        }
        ("EDo", [stmts]) => {
            for stmt in array(stmts)? {
                match parts(stmt)? {
                    ("Bind", [rhs, pat, flag]) => { term_syntax(rhs)?; pattern_syntax(pat)?; super::boolean(flag)?; }
                    ("Using", [rhs, pat, close]) => {
                        term_syntax(rhs)?;
                        pattern_syntax(pat)?;
                        if !matches!(close, J::Null) { term_syntax(close)?; }
                    }
                    ("Expr", [term]) => term_syntax(term)?,
                    ("Let", [decls]) => { for decl in array(decls)? { local_syntax(decl)?; } }
                    _ => return Err(err("malformed carried do statement")),
                }
            }
        }
        ("EL", [name]) => { text(name)?; }
        ("EG" | "EC", [reference]) => reference_syntax(reference)?,
        ("ELit", [kind, v]) => {
            if !matches!(text(kind)?, "int" | "float" | "str" | "char" | "sym") { return Err(err("invalid literal kind")); }
            text(v)?;
        }
        ("EUnit", []) => {}
        ("EApp", [head, args]) => { term_syntax(head)?; for a in array(args)? { term_syntax(a)?; } }
        ("ELam", [pats, body]) => { for p in array(pats)? { pattern_syntax(p)?; } term_syntax(body)?; }
        ("ELet" | "ELetrec", [decls, body]) => { for d in array(decls)? { local_syntax(d)?; } term_syntax(body)?; }
        ("EIf", [c, t, e]) => { term_syntax(c)?; term_syntax(t)?; term_syntax(e)?; }
        ("ECase", [subject, alts]) => {
            term_syntax(subject)?;
            for alt in array(alts)? {
                let [p, guard, body] = array(alt)? else { return Err(err("malformed carried alternative")) };
                pattern_syntax(p)?;
                if !matches!(guard, J::Null) { term_syntax(guard)?; }
                term_syntax(body)?;
            }
        }
        ("EAnn", [v, ty]) => { term_syntax(v)?; type_syntax(ty)?; }
        ("EInfix", [values, ops]) => {
            let values = array(values)?;
            let ops = array(ops)?;
            if values.len() != ops.len() + 1 { return Err(err("malformed carried infix chain")); }
            for v in values { term_syntax(v)?; }
            for op in ops { reference_syntax(op)?; }
        }
        ("ENeg", [v]) => term_syntax(v)?,
        ("ETuple" | "EList", [items]) => { for i in array(items)? { term_syntax(i)?; } }
        ("EProj", [v, field]) => { term_syntax(v)?; text(field)?; }
        ("ETyApp", [head, arg]) => { term_syntax(head)?; if !matches!(arg, J::Null) { type_syntax(arg)?; } }
        _ => return Err(err("malformed carried term")),
    }
    Ok(())
}

impl Decoder<'_> {
    fn value_path(&mut self, reference: &J) -> R<ast::ConPath> {
        self.reference(RefKind::Value, reference)
    }

    pub(crate) fn equation(&mut self, value: &J) -> R<ast::Equation> {
        let ("Eq", [attrs, name, pats, guard, body, locals]) = parts(value)? else { return Err(err("expected an equation")) };
        let span = self.span()?;
        let attrs = self.attributes(attrs)?;
        let name = self.name(name)?;
        let pats = array(pats)?.iter().map(|p| self.pattern(p)).collect::<R<Vec<_>>>()?;
        let locals = array(locals)?.iter().map(|l| self.local_decl(l)).collect::<R<Vec<_>>>()?;
        let guard = match guard { J::Null => None, g => Some(self.term(g)?) };
        let body = self.term(body)?;
        Ok(ast::Equation { attrs, name, pats, guard, body, locals, span })
    }

    #[crate::grows_stack]
    fn pattern(&mut self, value: &J) -> R<Pat> {
        Ok(match parts(value)? {
            ("PVar", [name]) => {
                let span = self.span()?;
                Pat::Var(self.name(name)?, span)
            }
            ("PWild", []) => Pat::Wild(self.span()?),
            ("PUnit", []) => Pat::Unit(self.span()?),
            ("PLit", [kind, v]) => {
                let span = self.span()?;
                let v = text(v)?.to_string();
                match text(kind)? { "int" => Pat::Int(v, span), "str" => Pat::Str(v, span), _ => Pat::Sym(v, span) }
            }
            ("PCon", [reference, args]) => {
                let span = self.span()?;
                let path = self.value_path(reference)?;
                let args = array(args)?.iter().map(|a| self.pattern(a)).collect::<R<Vec<_>>>()?;
                Pat::Con(path, args, span)
            }
            ("PAs", [name, inner]) => {
                let span = self.span()?;
                let name = self.name(name)?;
                Pat::As(name, Box::new(self.pattern(inner)?), span)
            }
            ("PTuple", [items]) => { let span = self.span()?; Pat::Tuple(self.patterns(items)?, span) }
            ("PList", [items]) => { let span = self.span()?; Pat::List(self.patterns(items)?, span) }
            ("PCons", [head, tail]) => {
                let span = self.span()?;
                let head = self.pattern(head)?;
                Pat::Cons(Box::new(head), Box::new(self.pattern(tail)?), span)
            }
            _ => return Err(err("malformed carried pattern")),
        })
    }

    fn patterns(&mut self, items: &J) -> R<Vec<Pat>> {
        array(items)?.iter().map(|p| self.pattern(p)).collect()
    }

    #[crate::grows_stack]
    fn local_decl(&mut self, value: &J) -> R<ast::LocalDecl> {
        Ok(match parts(value)? {
            ("LSig", [name, ty]) => {
                let span = self.span()?;
                let name = self.name(name)?;
                ast::LocalDecl::Sig { name, ty: self.ty(ty)?, span }
            }
            ("LEq", [name, pats, body]) => {
                let span = self.span()?;
                let name = self.name(name)?;
                let pats = self.patterns(pats)?;
                ast::LocalDecl::Eq { name, pats, body: self.term(body)?, span }
            }
            ("LBind", [p, body]) => {
                let span = self.span()?;
                let pat = self.pattern(p)?;
                ast::LocalDecl::Bind { pat, body: self.term(body)?, span }
            }
            ("LLazy", [p, body]) => {
                let span = self.span()?;
                let pat = self.pattern(p)?;
                ast::LocalDecl::Lazy { pat, body: self.term(body)?, span }
            }
            _ => return Err(err("malformed carried local")),
        })
    }

    pub(super) fn terms(&mut self, items: &J) -> R<Vec<Term>> {
        array(items)?.iter().map(|t| self.term(t)).collect()
    }

    #[crate::grows_stack]
    fn quote_target(&mut self, value: &J) -> R<ast::Type> {
        Ok(match parts(value)? {
            ("QType", [ty]) => self.ty(ty)?,
            ("QSplice", [term]) => {
                let span = self.span()?;
                ast::Type::Splice(Box::new(self.term(term)?), span)
            }
            ("QApply", [head, operand]) => {
                let span = self.span()?;
                ast::Type::App(Box::new(self.quote_target(head)?), Box::new(self.quote_target(operand)?), span)
            }
            _ => return Err(err("invalid quoted instance target")),
        })
    }

    #[crate::grows_stack]
    pub(crate) fn term(&mut self, value: &J) -> R<Term> {
        Ok(match parts(value)? {
            ("EValues", [rows]) => {
                let span = self.span()?;
                let decls = array(rows)?.iter().map(|row| Ok(match parts(row)? {
                    ("QSig", [name, ty]) => {
                        let span = self.span()?;
                        ast::Decl::ValueSig { name: self.name(name)?, modifier: None, ty: self.ty(ty)?, span }
                    }
                    _ => ast::Decl::Equation { eq: std::sync::Arc::new(self.equation(row)?), modifier: None },
                })).collect::<R<Vec<_>>>()?;
                Term::QuoteBlock { kind: ast::QuoteKind::Value, body: ast::QuoteBody::Decls(decls), span }
            }
            ("EValue", [value]) => {
                let span = self.span()?;
                Term::QuoteBlock { kind: ast::QuoteKind::Value,
                    body: ast::QuoteBody::Value(Box::new(self.term(value)?)), span }
            }
            ("ETypeQuote", [ty]) => {
                let span = self.span()?;
                Term::QuoteBlock { kind: ast::QuoteKind::Type,
                    body: ast::QuoteBody::Type(Box::new(self.ty(ty)?)), span }
            }
            ("ECode", [value]) => {
                let span = self.span()?;
                Term::Quote { body: Box::new(self.term(value)?), span }
            }
            (tag @ ("ESplice" | "EArgsSplice"), [value]) => {
                let span = self.span()?;
                let kind = if tag == "ESplice" { ast::SpliceKind::Term } else { ast::SpliceKind::Args };
                Term::Splice { kind, body: Box::new(self.term(value)?), span }
            }
            ("EInstance", [params, bounds, target, methods]) => {
                let span = self.span()?;
                let instance_span = self.span()?;
                let params = self.segments(params)?;
                let mut ctx = Vec::new();
                for bound in array(bounds)? {
                    match parts(bound)? {
                        ("QSplice", [term]) => {
                            let at = self.span()?;
                            ctx.push(ast::Oblig::Splice(Box::new(self.term(term)?), at));
                        }
                        ("QBounds", [items]) => ctx.extend(self.bounds(items)?),
                        _ => return Err(err("invalid quoted instance context")),
                    }
                }
                let target = self.quote_target(target)?;
                let methods = array(methods)?.iter().map(|eq| self.equation(eq)).collect::<R<Vec<_>>>()?;
                let inst = ast::InstDecl {
                    named: false, name: None, params, forall_binders: Vec::new(), ctx, target,
                    methods, method_sigs: Vec::new(),
                    method_attrs: Vec::new(), repr_builders: Vec::new(),
                    repr_justifies: Vec::new(), repr_specializes: Vec::new(), resolve_ladder: None, resolve_rank: 0, span: instance_span,
                };
                Term::QuoteBlock { kind: ast::QuoteKind::Instance, body: ast::QuoteBody::Instance(Box::new(inst)), span }
            }
            (tag @ ("EQuery" | "EProbe"), [table, args]) => self.query(tag, table, args)?,
            ("ERelation", [path]) => Term::Con(ast::ConPath { segments: self.segments(path)? }),
            ("EBoundRecord", [path, fields]) => {
                let span = self.span()?;
                let con = Some(self.value_path(path)?);
                Term::Record { con, spread: None, fields: self.row_fields(fields)?, span }
            }
            ("ERecord", [path, fields]) => {
                let span = self.span()?;
                let con = match path { J::Null => None, _ => Some(ast::ConPath { segments: self.segments(path)? }) };
                Term::Record { con, spread: None, fields: self.row_fields(fields)?, span }
            }
            ("EDo", [rows]) => {
                let span = self.span()?;
                let stmts = array(rows)?.iter().map(|row| {
                    let span = self.span()?;
                    Ok(match parts(row)? {
                        ("Bind", [term, pat, flag]) => ast::DoStmt::Bind {
                            term: self.term(term)?, pat: self.pattern(pat)?, fallible: super::boolean(flag)?, span,
                        },
                        ("Using", [term, pat, close]) => ast::DoStmt::Using {
                            term: self.term(term)?,
                            pat: self.pattern(pat)?,
                            close: match close { J::Null => None, close => Some(self.term(close)?) },
                            span,
                        },
                        ("Expr", [term]) => ast::DoStmt::Expr { term: self.term(term)?, span },
                        ("Let", [items]) => ast::DoStmt::Let { decls: array(items)?.iter()
                            .map(|item| self.local_decl(item)).collect::<R<_>>()?, span },
                        _ => return Err(err("malformed carried do statement")),
                    })
                }).collect::<R<Vec<_>>>()?;
                Term::Do { provider: None, stmts, span }
            }
            ("EL", [name]) => Term::Var(ast::VarPath { quals: Vec::new(), name: self.name(name)? }),
            ("EG", [reference]) => {
                let span = self.span()?;
                let name = bound_name(RefKind::Value, text(reference)?, span)?;
                Term::Var(ast::VarPath { quals: Vec::new(), name })
            }
            ("EC", [reference]) => Term::Con(self.value_path(reference)?),
            ("ELit", [kind, v]) => {
                let span = self.span()?;
                let v = text(v)?.to_string();
                match text(kind)? {
                    "int" => Term::Int(v, span),
                    "float" => Term::Float(v, span),
                    "str" => Term::Str(v, span),
                    "char" => Term::Char(v, span),
                    _ => Term::Sym(v, span),
                }
            }
            ("EUnit", []) => Term::Unit(self.span()?),
            ("EApp", [head, args]) => {
                let span = self.span()?;
                let head = self.term(head)?;
                Term::App(Box::new(head), self.terms(args)?, span)
            }
            ("ELam", [pats, body]) => {
                let span = self.span()?;
                let pats = self.patterns(pats)?;
                Term::Lam(pats, Box::new(self.term(body)?), span)
            }
            ("ELet", [decls, body]) | ("ELetrec", [decls, body]) => {
                let span = self.span()?;
                let recursive = parts(value)?.0 == "ELetrec";
                let decls = array(decls)?.iter().map(|d| self.local_decl(d)).collect::<R<Vec<_>>>()?;
                let body = Box::new(self.term(body)?);
                if recursive { Term::Letrec(decls, body, span) } else { Term::Let(decls, body, span) }
            }
            ("EIf", [c, t, e]) => {
                let span = self.span()?;
                let cond = Box::new(self.term(c)?);
                let then = Box::new(self.term(t)?);
                let els = Box::new(self.term(e)?);
                Term::If { cond, then, els, cond_attrs: Default::default(), then_attrs: Default::default(), else_attrs: Default::default(), span }
            }
            ("ECase", [subject, alts]) => {
                let span = self.span()?;
                let subject = self.term(subject)?;
                let alts = array(alts)?.iter().map(|alt| {
                    let [p, guard, body] = array(alt)? else { return Err(err("malformed carried alternative")) };
                    let span = self.span()?;
                    let pat = self.pattern(p)?;
                    let guard = match guard { J::Null => None, g => Some(self.term(g)?) };
                    let body = self.term(body)?;
                    Ok(ast::Alt::Arm(ast::AltArm { attrs: Vec::new(), pat, guard, guard_attrs: Vec::new(), body, span }))
                }).collect::<R<Vec<_>>>()?;
                Term::Case(Box::new(subject), alts, span)
            }
            ("EAnn", [v, ty]) => {
                let span = self.span()?;
                let v = self.term(v)?;
                Term::Ann(Box::new(v), Box::new(self.ty(ty)?), span)
            }
            ("EInfix", [values, ops]) => {
                let span = self.span()?;
                let values = self.terms(values)?;
                let ops = array(ops)?.iter().map(|op| {
                    let span = self.span()?;
                    bound_name(RefKind::Value, text(op)?, span)
                }).collect::<R<Vec<Name>>>()?;
                Term::Infix(values, ops, span)
            }
            ("ENeg", [v]) => { let span = self.span()?; Term::Neg(Box::new(self.term(v)?), span) }
            ("ETuple", [items]) => { let span = self.span()?; Term::Tuple(self.terms(items)?, span) }
            ("EList", [items]) => { let span = self.span()?; Term::List(self.terms(items)?, span) }
            ("EProj", [v, field]) => {
                let span = self.span()?;
                let v = self.term(v)?;
                Term::Proj(Box::new(v), self.name(field)?, span)
            }
            ("ETyApp", [head, arg]) => {
                let span = self.span()?;
                let head = self.term(head)?;
                let arg = match arg { J::Null => ast::TypeArg::Wild(self.span()?), ty => ast::TypeArg::Ty(self.ty(ty)?) };
                Term::TypeApp(Box::new(head), arg, span)
            }
            _ => return Err(err("malformed carried term")),
        })
    }
}
