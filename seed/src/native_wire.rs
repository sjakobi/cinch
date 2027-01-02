//! Definition-site source syntax for native compile-time execution, and the
//! declaration headers a consumer's checker imports instead of the source
//! (design/interface-checking.md section 3.3).
//! This interchange format is neither typed Core nor private import authority.
//! The consuming compiler reconstructs admitted syntax and checks it normally.
use crate::ast::{self, Decl, Pat, RefKind, Term, Type};
use crate::interface::{self, JsonValue as J, ResolvedScheme};
use crate::lexer::Span;
use std::collections::{BTreeMap, BTreeSet};

mod bodies;
pub(crate) mod effects;
pub(crate) use bodies::{equations as body_equations, instance_methods};
mod headers;
mod meta;
mod terms;
mod types;
pub(crate) use types::Decoder;
use types::{params_syntax, type_syntax};

type R<T> = Result<T, String>;
type Resolver<'a> = &'a dyn Fn(RefKind, &[&str]) -> Option<String>;

/// The table schema: 2 adds the declaration headers and records each row's
/// spans in the interface's provenance table.
pub(crate) const SCHEMA: u64 = 2;

#[derive(Clone, Debug)]
pub(crate) struct NativeBinding {
    pub identity: String,
    pub resolved: ResolvedScheme,
    pub mutator: bool,
}

fn err(message: &str) -> String { format!("native module: {message}") }
fn node(tag: &str, fields: impl IntoIterator<Item = J>) -> J {
    J::Arr(std::iter::once(J::from(tag)).chain(fields).collect())
}
fn parts(value: &J) -> R<(&str, &[J])> {
    match value {
        J::Arr(items) => match items.split_first() {
            Some((J::Str(tag), fields)) => Ok((tag, fields)),
            _ => Err(err("expected tagged syntax node")),
        },
        _ => Err(err("expected syntax array")),
    }
}
fn array(value: &J) -> R<&[J]> { match value { J::Arr(v) => Ok(v), _ => Err(err("expected array")) } }
fn text(value: &J) -> R<&str> { match value { J::Str(v) => Ok(v), _ => Err(err("expected string")) } }
fn boolean(value: &J) -> R<bool> { match value { J::Bool(v) => Ok(*v), _ => Err(err("expected boolean")) } }
fn object<'a>(value: &'a J, keys: &[&str]) -> R<&'a BTreeMap<String, J>> {
    let J::Obj(fields) = value else { return Err(err("expected object")) };
    if fields.len() != keys.len() || keys.iter().any(|key| !fields.contains_key(*key)) {
        return Err(err("unexpected or missing object field"));
    }
    Ok(fields)
}
fn local(value: &str) -> R<&str> {
    if value.is_empty() || value.contains('.') || value.chars().any(char::is_control) {
        Err(err("invalid lexical name"))
    } else { Ok(value) }
}
fn owned<'a>(home: &str, identity: &'a str) -> R<&'a str> {
    identity.strip_prefix(home).and_then(|v| v.strip_prefix('.'))
        .filter(|v| !v.is_empty()).ok_or_else(|| err("declaration outside defining module namespace"))
}
fn raw(identity: &str) -> R<String> {
    let encoded = identity.strip_prefix("i.").ok_or_else(|| err("global identity must use i. namespace"))?;
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut rest = encoded.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        if byte == b'$' {
            if tail.len() < 2 { return Err(err("truncated identity escape")) }
            let digit = |v: u8| match v { b'0'..=b'9' => Some(v - b'0'), b'a'..=b'f' => Some(v - b'a' + 10), _ => None };
            let a = digit(tail[0]).ok_or_else(|| err("noncanonical identity escape"))?;
            let b = digit(tail[1]).ok_or_else(|| err("noncanonical identity escape"))?;
            bytes.push(a * 16 + b);
            rest = &tail[2..];
        } else if byte.is_ascii_alphanumeric() || byte == b'_' {
            bytes.push(byte); rest = tail;
        } else { return Err(err("noncanonical identity character")) }
    }
    let decoded = String::from_utf8(bytes).map_err(|_| err("invalid UTF-8 identity"))?;
    if interface::interface_global(&decoded) != identity || !decoded.contains('.') {
        return Err(err("invalid canonical defining identity"));
    }
    Ok(decoded)
}
fn builtin(name: &str) -> bool {
    crate::types::Scalar::parse(name).is_some()
        || matches!(name, "True" | "False" | "Unit" | "Nat" | "Int" | "Bool" | "Bytes" | "String" | "Type" | "Effect" | "Prop" | "b.decide" | "b.Yes" | "b.No" | "b.Io" | "b.Dec" | "b.Fin" | "b.Vec" | "b.Box" | "b.Scope" | "b.Task" | "b.Represent" | "b.represent-to" | "b.represent-from")
}
fn spine(tag: &str, end: &str, values: impl IntoIterator<Item = J>) -> J {
    let values: Vec<_> = values.into_iter().collect();
    values.into_iter().rev().fold(node(end, []), |rest, value| node(tag, [value, rest]))
}
fn unspine<'a>(value: &'a J, tag: &str, end: &str) -> R<Vec<&'a J>> {
    let mut cursor = value;
    let mut result = Vec::new();
    loop {
        match parts(cursor)? {
            (t, []) if t == end => return Ok(result),
            (t, [head, tail]) if t == tag => { result.push(head); cursor = tail; },
            _ => return Err(err("invalid argument spine")),
        }
    }
}
/// Decode either a canonical flat JSON array `[item, ...]` (O(1) depth) or a
/// legacy right-nested cons-spine `[tag, head, tail]` / `[end]`.
fn unspine_or_flat<'a>(value: &'a J, tag: &str, end: &str) -> R<Vec<&'a J>> {
    let items = array(value)?;
    if matches!(items.first(), Some(J::Str(s)) if s == tag || s == end) {
        return unspine(value, tag, end);
    }
    Ok(items.iter().collect())
}
const NONZERO_REFINEMENT: &str = "i.algebra$2farithmetic$2eNonZero";

// These are language-owned decision syntax/constructors, not portable user
// functions. A captured ordinary or lexical binding must never become one.
fn kernel_value_reference(kind: RefKind, path: &ast::ConPath) -> Option<&'static str> {
    if kind != RefKind::Value || path.segments.len() != 1 { return None; }
    let name = &path.segments[0];
    if name.local_binding().is_some() || name.declaration_binding().is_some() { return None; }
    let identity = match name.text.as_str() {
        "decide" => "b.decide", "Yes" => "b.Yes", "No" => "b.No", _ => return None,
    };
    let matches = |binding: &ast::ResolvedName| binding.kind() == RefKind::Value
        && binding.module() == "<builtin>" && binding.name() == name.text;
    if name.resolved_binding().is_some_and(|binding| !matches(binding)) { return None; }
    if name.scoped_reference().is_some_and(|scope| !scope.candidates(kind).iter().all(matches)) { return None; }
    Some(identity)
}

// Inside decide, NonZero is predicate syntax. Outside it the same spelling
// remains the actual defining transparent refinement constructor.
fn decision_argument_document(mut value: J) -> J {
    if let J::Arr(application) = &mut value {
        if let [J::Str(tag), J::Arr(head), _] = application.as_mut_slice() {
            if tag == "EApp" {
                if let [J::Str(constructor), J::Str(identity), J::Arr(arguments)] = head.as_mut_slice() {
                    if constructor == "ECon" && identity == NONZERO_REFINEMENT
                        && matches!(arguments.as_slice(), [J::Str(end)] if end == "EArgsEnd") {
                        identity.clear();
                        identity.push_str("NonZero");
                    }
                }
            }
        }
    }
    value
}

struct Encoder<'a> {
    home: &'a str,
    resolve: Resolver<'a>,
    // Alpha-rename hygienic local identities by encounter order in world templates.
    world_locals: Option<std::cell::RefCell<Vec<ast::LocalBinding>>>,
    /// Spans recorded while encoding the current row, in visiting order.
    spans: std::cell::RefCell<Vec<Span>>,
    /// Set while a header row is encoded. A header may name a type or
    /// effect by the spelling the checker reads directly (`Type`, `IO`);
    /// body rows stay limited to identities and the kernel builtins the
    /// native evaluator implements.
    header: std::cell::Cell<bool>,
    /// Only meta syntax has contextual query and sink operators.
    meta_body: std::cell::Cell<bool>,
    /// A splice reads the surrounding meta expression, not binders in
    /// the syntax being constructed.
    splice_scope: Option<(&'a Encoder<'a>, &'a [String])>,
}
impl Encoder<'_> {
    fn global(&self, kind: RefKind, p: &ast::ConPath) -> R<String> {
        let parts = p.parts();
        let last = p.segments.last().ok_or_else(|| err("empty source path"))?;
        if last.local_binding().is_some() || last.declaration_binding().is_some() { return Err(err("nonportable lexical global handle")); }
        let ordinary = (self.resolve)(kind, &parts);
        let kernel = kernel_value_reference(kind, p);
        let refinement_constructor = kind == RefKind::Value
            && (ordinary.is_none() || ordinary.as_deref() == Some(NONZERO_REFINEMENT))
            && (self.resolve)(RefKind::Type, &parts).as_deref() == Some(NONZERO_REFINEMENT);
        // A header may keep a spelling the checker reads without a scope
        // lookup: a type the checker registers as builtin, an intrinsic
        // type (`Type`, `Ref`, `->`), or an effect label no declared effect
        // answers, which the checker treats as a symbolic label (`IO`).
        let spelled = (self.header.get() && ordinary.is_none() && kernel.is_none() && !refinement_constructor)
            .then_some(())
            .and_then(|()| match (kind, parts.as_slice()) {
                (RefKind::Type, [name]) if crate::check::intrinsic_type_spelling(name) => Some(name.to_string()),
                (RefKind::Effect, [name]) => Some(name.to_string()),
                _ => None,
            });
        let result = ordinary.or_else(|| kernel.map(String::from))
            .or_else(|| refinement_constructor.then(|| NONZERO_REFINEMENT.into()))
            .or(spelled)
            .ok_or_else(|| err(&format!("unresolved source reference {}", parts.join("/"))))?;
        // A header decodes a non-identity reference as a bare name, which
        // reads back the same only when it is the spelling the source wrote.
        let spelling = self.header.get() && !result.starts_with("i.");
        if spelling && (parts.len() != 1 || result != parts[0]) {
            return Err(err("a builtin reference whose identity is not its spelling"));
        }
        let matches_binding = |binding: &ast::ResolvedName| -> bool {
            if binding.kind() != kind && !(refinement_constructor && binding.kind() == RefKind::Type) { return false; }
            if binding.module() == "<builtin>" { return result == binding.name() || kernel == Some(result.as_str()); }
            raw(&result).is_ok_and(|id| id == format!("{}.{}", binding.module(), binding.name())
                || (kind == RefKind::Value && id.starts_with(&format!("{}.", binding.module())) && id.ends_with(&format!(".{}", binding.name()))))
        };
        if last.resolved_binding().is_some_and(|binding| !matches_binding(binding)) {
            return Err(err("captured reference differs from ordinary resolution"));
        }
        if last.scoped_reference().is_some_and(|scope| !scope.candidates(kind).iter().any(matches_binding)
            && !(refinement_constructor && scope.candidates(RefKind::Type).iter().any(matches_binding))
            && !((kernel.is_some() || spelling) && scope.candidates(kind).is_empty())) {
            return Err(err("captured reference has no portable defining authority"));
        }
        if spelling { local(&result)?; } else if !builtin(&result) { raw(&result)?; }
        Ok(result)
    }
    fn definition(&self, member: &str) -> J { interface::interface_global(&format!("{}.{}", self.home, member)).into() }
    #[crate::grows_stack]
    fn pat(&self, pattern: &Pat, locals: &mut Vec<String>) -> R<J> {
        if !self.header.get() { self.at(pattern.span()); }
        if let Pat::Var(n, _) | Pat::As(n, _, _) = pattern {
            if n.local_binding().is_some() || n.declaration_binding().is_some() { return Err(err("nonportable lexical pattern handle")); }
        }
        Ok(match pattern {
            Pat::Var(n, _) => { local(&n.text)?; if locals.contains(&n.text) { return Err(err("duplicate pattern binder")); } locals.push(n.text.clone()); node("PVar", [(&n.text).into()]) },
            Pat::Wild(_) => node("PWild", []),
            Pat::Unit(_) => node("PTuple", [J::Arr(Vec::new())]),
            Pat::Int(v, _) => node("PLitInt", [v.into()]),
            Pat::Str(v, _) => node("PLitStr", [v.into()]),
            Pat::Sym(v, _) => node("PLitSym", [v.into()]),
            Pat::Con(p, args, _) => node("PCon", [self.global(RefKind::Value, p)?.into(), spine("PArg", "PArgsEnd", args.iter().map(|p| self.pat(p, locals)).collect::<R<Vec<_>>>()?)]),
            Pat::As(n, p, _) => { local(&n.text)?; if locals.contains(&n.text) { return Err(err("duplicate pattern binder")); } locals.push(n.text.clone()); node("PAs", [(&n.text).into(), self.pat(p, locals)?]) },
            Pat::Tuple(args, _) => node("PTuple", [J::Arr(args.iter().map(|p| self.pat(p, locals)).collect::<R<Vec<_>>>()?)]),
            Pat::List(args, _) => node("PList", [J::Arr(args.iter().map(|p| self.pat(p, locals)).collect::<R<Vec<_>>>()?)]),
            Pat::Cons(a, b, _) => node("PCons", [self.pat(a, locals)?, self.pat(b, locals)?]),
            Pat::Record { .. } => return Err(err("unsupported record pattern")),
            Pat::Splice(..) => return Err(err("unsupported pattern splice")),
        })
    }
    #[crate::grows_stack]
    fn term(&self, term: &Term, locals: &[String]) -> R<J> {
        // The native wire uses binary spines, even when the parser
        // grouped several arguments in one source application.
        if !self.header.get() {
            let count = match term {
                Term::App(_, args, _) => args.len(),
                Term::Infix(_, ops, _) => ops.len(),
                _ => 1,
            };
            for _ in 0..count { self.at(term.span()); }
        }
        if let Term::Var(v) = term {
            if v.name.local_binding().is_some() || v.name.declaration_binding().is_some() { return Err(err("nonportable lexical expression handle")); }
        }
        Ok(match term {
            Term::Var(v) if v.quals.is_empty() && locals.contains(&v.name.text) => node("EVar", [v.name.text.as_str().into()]),
            Term::Var(v) => node("EVar", [self.global(RefKind::Value, &ast::ConPath { segments: v.quals.iter().cloned().chain(std::iter::once(v.name.clone())).collect() })?.into()]),
            Term::Con(p) => node("ECon", [self.global(RefKind::Value, p)?.into(), node("EArgsEnd", [])]),
            Term::Unit(_) => node("EUnit", []),
            Term::Int(v, _) => node("ELitInt", [v.into()]),
            Term::Float(v, _) => node("ELitFloat", [v.into()]),
            Term::Str(v, _) => node("ELitStr", [v.into()]),
            Term::Char(v, _) => node("ELitChar", [v.into()]),
            Term::Sym(v, _) => node("ELitSym", [v.into()]),
            Term::App(f, args, _) => {
                let mut result = self.term(f, locals)?;
                if args.len() == 1 && matches!(parts(&result), Ok(("EVar", [J::Str(identity)])) if identity == "b.decide") {
                    node("EApp", [result, decision_argument_document(self.term(&args[0], locals)?)])
                } else {
                    for arg in args { result = node("EApp", [result, self.term(arg, locals)?]); }
                    result
                }
            },
            Term::Lam(patterns, body, _) => self.lambda(patterns, body, locals)?,
            Term::Let(decls, body, _) | Term::Letrec(decls, body, _) => {
                let recursive = matches!(term, Term::Letrec(..));
                let (bindings, bound) = self.locals(decls, locals, recursive)?;
                node(if recursive { "ELetRec" } else { "ELocalGroup" }, [bindings, self.term(body, &bound)?])
            },
            Term::If { cond, then, els, cond_attrs, then_attrs, else_attrs, .. } if cond_attrs.is_empty() && then_attrs.is_empty() && else_attrs.is_empty() => node("EIf", [self.term(cond, locals)?, self.term(then, locals)?, self.term(els, locals)?]),
            Term::Case(subject, alts, _) => {
                let mut rows = Vec::with_capacity(alts.len());
                for alt in alts {
                    let ast::Alt::Arm(alt) = alt else { return Err(err("unsupported splice alternative")); };
                    if !self.header.get() { self.at(alt.span); }
                    if !alt.attrs.is_empty() || !alt.guard_attrs.is_empty() { return Err(err("unsupported alternative attributes")); }
                    let mut bound = Vec::new();
                    let pattern = self.pat(&alt.pat, &mut bound)?;
                    bound.extend_from_slice(locals);
                    let body = self.term(&alt.body, &bound)?;
                    let body = match &alt.guard { Some(g) => node("EGuarded", [self.term(g, &bound)?, body]), None => body };
                    rows.push(node("EAlt", [pattern, body]));
                }
                node("ECase", [self.term(subject, locals)?, J::Arr(rows)])
            },
            Term::Ann(value, ty, _) => node("EAnn", [self.term(value, locals)?, self.ty(ty)?]),
            Term::Neg(value, _) => node("ENeg", [self.term(value, locals)?]),
            Term::Tuple(values, _) | Term::List(values, _) => node(if matches!(term, Term::Tuple(..)) { "ETuple" } else { "EList" }, [J::Arr(values.iter().map(|v| self.term(v, locals)).collect::<R<Vec<_>>>()?)]),
            Term::Infix(values, ops, _) if values.len() == ops.len() + 1 => {
                let mut values = values.iter();
                let mut result = self.term(values.next().ok_or_else(|| err("empty infix term"))?, locals)?;
                for (op, rhs) in ops.iter().zip(values) {
                    if !self.header.get() { self.at(op.span); }
                    let name = self.global(RefKind::Value, &ast::ConPath { segments: vec![op.clone()] })?;
                    result = node("EBin", [name.into(), result, self.term(rhs, locals)?]);
                }
                result
            },
            Term::Proj(value, field, _) => {
                let value = self.term(value, locals)?;
                if !self.header.get() { self.at(field.span); }
                node("EProject", [value, field.text.as_str().into()])
            }
            Term::ProjSplice { .. } => return Err(err("unsupported projection splice")),
            Term::Record { con, spread: Some(base), fields, .. } => {
                let ctor = match con {
                    Some(p) => self.global(RefKind::Value, p)?,
                    None => String::new(),
                };
                let original = self.term(base, locals)?;
                // Record provenance in source order before building the spine.
                let mut updates = Vec::with_capacity(fields.len());
                for field in fields {
                    let ast::RecordFieldInit::Field { path, value, .. } = field else {
                        return Err(err("unsupported record field splice"));
                    };
                    let mut labels = Vec::with_capacity(path.len());
                    for segment in path {
                        let ast::OpticSeg::Field(label) = segment else { return Err(err("unsupported record path")); };
                        if !self.header.get() { self.at(label.span); }
                        labels.push(local(&label.text)?.into());
                    }
                    if labels.is_empty() { return Err(err("empty update path")); }
                    let pun;
                    let rhs = match (value, path.as_slice()) {
                        (Some(v), _) => v,
                        (None, [ast::OpticSeg::Field(label)]) => {
                            pun = Term::Var(ast::VarPath { quals: vec![], name: label.clone() });
                            &pun
                        }
                        _ => return Err(err("invalid record pun")),
                    };
                    updates.push((J::Arr(labels), node("ERecordInitValue", [self.term(rhs, locals)?])));
                }
                let rest = updates.into_iter().rev().fold(node("EArgsEnd", []), |tail, (path, rhs)| {
                    node("ERecordInit", [path, rhs, tail])
                });
                node("ERecord", [ctor.into(), node("ERecordSpread", [original, rest])])
            }
            Term::Record { con: Some(p), spread: None, fields, .. } => {
                let mut rows = Vec::with_capacity(fields.len());
                for f in fields {
                    let ast::RecordFieldInit::Field { path, value, .. } = f else {
                        return Err(err("unsupported record field splice"));
                    };
                    if path.len() != 1 { return Err(err("unsupported deep record field initializer")); }
                    let ast::OpticSeg::Field(label) = &path[0] else { return Err(err("unsupported record path")); };
                    let pun_term;
                    let value = match value {
                        Some(v) => v,
                        None => {
                            pun_term = Term::Var(ast::VarPath { quals: Vec::new(), name: label.clone() });
                            &pun_term
                        }
                    };
                    if !self.header.get() { self.at(label.span); }
                    rows.push(node("ERecordField", [local(&label.text)?.into(), self.term(value, locals)?]));
                }
                node("ERecord", [self.global(RefKind::Value, p)?.into(), J::Arr(rows)])
            },
            _ => return Err(err("unsupported native source expression")),
        })
    }
    #[crate::grows_stack]
    fn lambda(&self, patterns: &[Pat], body: &Term, outer: &[String]) -> R<J> {
        let mut bound = Vec::new();
        let patterns = patterns.iter().map(|p| self.pat(p, &mut bound)).collect::<R<Vec<_>>>()?;
        bound.extend_from_slice(outer);
        Ok(node("ELam", [J::Arr(patterns), self.term(body, &bound)?]))
    }
    #[crate::grows_stack]
    fn locals(&self, decls: &[ast::LocalDecl], outer: &[String], recursive: bool) -> R<(J, Vec<String>)> {
        let mut bound = outer.to_vec();
        if recursive {
            let mut declared = BTreeSet::new();
            for decl in decls {
                let member = match decl {
                    ast::LocalDecl::Eq { name, .. } => Some(&name.text),
                    ast::LocalDecl::Sig { .. } => None,
                    ast::LocalDecl::Lazy { pat: Pat::Var(name, _), .. } => Some(&name.text),
                    _ => return Err(err("unsupported recursive local pattern")),
                };
                if let Some(member) = member {
                    if !declared.insert(local(member)?) { return Err(err("multiple recursive local clauses are not portable")); }
                    bound.push(member.clone());
                }
            }
        }
        let memo_scope = terms::memo_scope(decls, &mut bound, recursive);
        let mut rows = Vec::with_capacity(decls.len());
        for decl in decls {
            if !self.header.get() {
                let span = match decl {
                    ast::LocalDecl::Sig { span, .. } | ast::LocalDecl::Eq { span, .. }
                    | ast::LocalDecl::Bind { span, .. } | ast::LocalDecl::Lazy { span, .. } => *span,
                };
                self.at(span);
            }
            match decl {
                ast::LocalDecl::Sig { name, ty, .. } => rows.push(node("ELocalSignature", [local(&name.text)?.into(), self.ty(ty)?])),
                ast::LocalDecl::Eq { name, pats, body, .. } => {
                    if !self.header.get() && !pats.is_empty() { self.at(name.span); }
                    let value = if pats.is_empty() { self.term(body, &bound)? } else { self.lambda(pats, body, &bound)? };
                    if !self.header.get() { self.at(name.span); }
                    rows.push(node("ELocalStrict", [node("PVar", [local(&name.text)?.into()]), value]));
                    if !recursive { bound.push(name.text.clone()); }
                },
                ast::LocalDecl::Bind { pat, body, .. } | ast::LocalDecl::Lazy { pat, body, .. } => {
                    let memo = matches!(decl, ast::LocalDecl::Lazy { .. });
                    let scope = if memo { memo_scope.as_deref().unwrap_or(&bound) } else { &bound };
                    let value = self.term(body, scope)?;
                    let mut bindings = Vec::new();
                    let pattern = self.pat(pat, &mut bindings)?;
                    if memo {
                        let Pat::Var(n, _) = pat else { return Err(err("memo pattern is not a variable")) };
                        rows.push(node("ELocalMemo", [local(&n.text)?.into(), value]));
                    } else {
                        rows.push(node("ELocalStrict", [pattern, value]));
                        bound.extend(bindings);
                    }
                },
            }
        }
        Ok((J::Arr(rows), bound))
    }
    fn clauses(&self, equations: &[&ast::Equation], outer: &[String]) -> R<J> {
        let mut clauses = Vec::new();
        for eq in equations {
            if !eq.attrs.is_empty() { return Err(err("unsupported clause attributes")); }
            self.at(eq.span);
            self.at(eq.name.span);
            let mut locals = outer.to_vec();
            let patterns = eq.pats.iter().map(|p| self.pat(p, &mut locals)).collect::<R<Vec<_>>>()?;
            // A guarded equation checks its `where` group once, before
            // choosing the branch. Its names scope over both expressions.
            let clause = |scope: &[String]| -> R<J> {
                let body = self.term(&eq.body, scope)?;
                Ok(match &eq.guard {
                    Some(g) => node("EGuarded", [self.term(g, scope)?, body]),
                    None => body,
                })
            };
            let body = if eq.locals.is_empty() {
                clause(&locals)?
            } else {
                self.at(eq.span);
                let (bindings, bound) = self.locals(&eq.locals, &locals, false)?;
                node("ELocalGroup", [bindings, clause(&bound)?])
            };
            clauses.push(J::Arr(vec![J::Arr(patterns), body]));
        }
        if clauses.is_empty() { return Err(err("empty function clauses")); }
        Ok(J::Arr(clauses))
    }
}

impl Encoder<'_> {
    #[crate::grows_stack]
    fn law(&self, ty: &Type, locals: &[String]) -> R<J> {
        Ok(match ty {
            Type::Forall(params, body, _) => node("LawForall", [self.params(params)?, self.law(body, locals)?]),
            Type::Constraint(bounds, body, _) => node("LawUsing", [self.bounds(bounds)?, self.law(body, locals)?]),
            Type::DepFun(n, domain, None, body, _) if !matches!(body.as_ref(), Type::Comp(..)) => {
                let mut bound = locals.to_vec(); bound.push(local(&n.text)?.into());
                node("LawArrow", [n.text.as_str().into(), self.ty(domain)?, self.law(body, &bound)?])
            },
            Type::Fun { arg, mult: None, res, .. } if !matches!(res.as_ref(), Type::Comp(..)) => node("LawArrow", [J::Null, self.ty(arg)?, self.law(res, locals)?]),
            _ => {
                let mut arguments = Vec::new();
                let mut head = ty;
                while let Type::App(f, argument, _) = head { arguments.push(&**argument); head = f; }
                arguments.reverse();
                if !matches!(head, Type::Con(p, _) if p.parts().last() == Some(&"Eq")) || arguments.len() != 2 {
                    return Err(err("unsupported class law proposition"));
                }
                node("LawEquation", [self.operand(arguments[0], locals)?, self.operand(arguments[1], locals)?])
            },
        })
    }
    #[crate::grows_stack]
    fn operand(&self, ty: &Type, locals: &[String]) -> R<J> {
        Ok(match ty {
            Type::Var(n, _) if locals.contains(&n.text) => node("EVar", [n.text.as_str().into()]),
            Type::Con(p, _) => node("EVar", [self.global(RefKind::Value, p)?.into()]),
            Type::Var(n, _) => node("EVar", [self.global(RefKind::Value, &ast::ConPath { segments: vec![n.clone()] })?.into()]),
            Type::App(f, a, _) => node("EApp", [self.operand(f, locals)?, self.operand(a, locals)?]),
            Type::Num(n, _) => node("ELitInt", [n.into()]),
            Type::Infix(values, ops, _) if values.len() == ops.len() + 1 => {
                let mut values = values.iter();
                let mut result = self.operand(values.next().ok_or_else(|| err("empty law operand"))?, locals)?;
                for (op, rhs) in ops.iter().zip(values) {
                    result = node("EBin", [self.global(RefKind::Value, &ast::ConPath { segments: vec![op.clone()] })?.into(), result, self.operand(rhs, locals)?]);
                }
                result
            },
            _ => return Err(err("unsupported class law operand")),
        })
    }
    #[crate::grows_stack]
    fn proof_expression(&self, term: &Term) -> R<J> {
        match term {
            Term::Var(path) if path.quals.is_empty()
                && matches!(path.name.text.as_str(), "verify" | "verify-lrat" | "verify-compiled-lrat")
                && path.name.resolved_binding().is_none() && path.name.local_binding().is_none()
                && path.name.scoped_reference().is_none() && path.name.declaration_binding().is_none() =>
                Ok(node("EVar", [path.name.text.as_str().into()])),
            Term::App(head, args, _) => {
                let mut result = self.proof_expression(head)?;
                for argument in args { result = node("EApp", [result, self.term(argument, &[])?]); }
                Ok(result)
            },
            _ => self.term(term, &[]),
        }
    }
    fn justification(&self, term: &Term) -> R<J> {
        if let Ok(proof) = self.proof_expression(term) { return Ok(node("RewriteTerm", [proof])); }
        let (head, arguments) = match term {
            Term::App(head, args, _) => (&**head, args.as_slice()),
            other => (other, &[][..]),
        };
        let Term::Var(path) = head else { return Err(err("unsupported primitive justification")); };
        if path.quals.is_empty() { return Err(err("unresolved primitive justification")); }
        let owner_path = path.quals.iter().map(|part| part.text.as_str()).collect::<Vec<_>>();
        let owner = (self.resolve)(RefKind::Type, &owner_path).ok_or_else(|| err("unresolved primitive law owner"))?;
        raw(&owner)?;
        Ok(node("RewriteLaw", [owner.into(), local(&path.name.text)?.into(),
            J::Arr(arguments.iter().map(|argument| self.term(argument, &[])).collect::<R<Vec<_>>>()?)]))
    }
    fn primitive_body(&self, body: &ast::PrimBody) -> R<J> {
        self.at(body.span);
        self.at(body.family.span);
        self.at(body.fragment_span);
        let when = body.when.iter().map(|atom| {
            self.at(atom.span());
            condition_document(atom)
        }).collect::<R<Vec<_>>>()?;
        let proof = match &body.justify {
            Some(proof) => { self.at(proof.span()); self.justification(proof)? }
            None => J::Null,
        };
        let uses = body.uses.iter().map(|use_site| {
            self.at(use_site.span);
            self.at(use_site.name.span);
            let path = ast::ConPath { segments: vec![use_site.name.clone()] };
            let identity = self.global(RefKind::Value, &path)?;
            raw(&identity)?;
            Ok(J::Arr(vec![identity.into(), self.ty(&use_site.ty)?]))
        }).collect::<R<Vec<_>>>()?;
        Ok(node("PrimBody", [
            local(&body.family.text)?.into(), body.fragment.as_str().into(), body.unverified.into(),
            J::Arr(when), proof, J::Arr(uses),
            J::Arr(body.immarg.iter().map(|(index, span)| { self.at(*span); J::Num(*index) }).collect()),
        ]))
    }

    fn declarations(
        &self,
        module: &ast::Module,
        unsupported: &mut BTreeSet<String>,
        headers: &mut BTreeSet<String>,
    ) -> R<Vec<(J, Vec<Span>, usize)>> {
        let mut result = Vec::new();
        self.declarations_stream(module, unsupported, headers, |row, spans, index| {
            result.push((row, spans, index));
            Ok(())
        })?;
        Ok(result)
    }

    /// Emit every row with the spans recorded while encoding it and its
    /// position in the module's source order (the module row, its imports,
    /// then its declarations). A header that cannot be encoded is named in
    /// `headers`; a declaration whose portable body cannot be encoded is
    /// named in `unsupported`.
    fn declarations_stream(
        &self,
        module: &ast::Module,
        unsupported: &mut BTreeSet<String>,
        headers: &mut BTreeSet<String>,
        mut emit: impl FnMut(J, Vec<Span>, usize) -> R<()>,
    ) -> R<()> {
        let declarations = &module.decls;
        self.spans.take();
        let row = self.module_row(module)?;
        emit(row, self.spans.take(), 0)?;
        let mut index = 1;
        for import in &module.imports {
            match self.import_row(import) {
                Ok(row) => emit(row, self.spans.take(), index)?,
                Err(_) => {
                    self.spans.take();
                    headers.insert(format!("{}: import {}", self.home, import.path.segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("/")));
                }
            }
            index += 1;
        }
        let mut functions: BTreeMap<&str, Vec<&ast::Equation>> = BTreeMap::new();
        let mut sig_binders: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let mut mutators = BTreeSet::new();
        // Modifiers normally appear only on the signature. A clause
        // without a modifier still belongs to the same transparent item.
        let mut transparent = BTreeSet::new();
        for decl in declarations {
            let mut inner = decl;
            while let Decl::Attributed { attrs, inner: next } = inner {
                for attr in attrs {
                    if attr.path.len() == 1 && attr.path[0].text == "mutator" && attr.args.is_none() {
                        match &**next {
                            Decl::ValueSig { name, .. } => { mutators.insert(name.text.clone()); },
                            Decl::Equation { eq, .. } => { mutators.insert(eq.name.text.clone()); },
                            _ => return Err(err("mutator attribute does not name a function")),
                        }
                    }
                }
                inner = next;
            }
            match inner {
                Decl::ValueSig { modifier: Some(m), .. }
                | Decl::Equation { modifier: Some(m), .. } if matches!(m.text.as_str(), "spec" | "stage" | "macro") => {
                    if let Some(member) = declaration_member(inner) { transparent.insert(member); }
                }
                _ => {}
            }
            match inner {
                Decl::Equation { eq, modifier: None } => {
                    functions.entry(&eq.name.text).or_default().push(eq);
                }
                Decl::ValueSig { name, ty, modifier: None, .. } => {
                    collect_ast_constraint_binders(ty, sig_binders.entry(&name.text).or_default());
                }
                _ => {}
            }
        }
        let declaration_name = |member: &str| self.definition(member);
        let mut clause_counts = BTreeMap::<&str, u64>::new();
        let mut meta_ordinal = 0;
        for decl in declarations {
            let clause = declaration_member(decl).filter(|name| transparent.contains(name))
                .map(|name| clause_counts.entry(name).or_default());
            self.header.set(true);
            let header = self.header_row(decl, clause, &mut meta_ordinal);
            self.header.set(false);
            match header {
                Ok(Some(row)) => emit(row, self.spans.take(), index)?,
                Ok(None) => { self.spans.take(); }
                Err(reason) => {
                    self.spans.take();
                    let label = header_label(self.home, decl);
                    headers.insert(if matches!(decl, Decl::Meta(_)) {
                        format!("{label}: {}", reason.trim_start_matches("native module: "))
                    } else { label });
                }
            }
            let source_index = index;
            index += 1;
            let mut inner = decl;
            let mut attributes_supported = true;
            while let Decl::Attributed { attrs, inner: next } = inner {
                // Temporal annotations are preserved by the attributed
                // header. Their ordinary predicate bodies are also needed
                // for exploration and the machine's contract commitment.
                attributes_supported &= attrs.iter().all(|a| a.path.len() == 1 && match a.path[0].text.as_str() {
                    "mutator" => a.args.is_none(),
                    "invariant" | "deadlock-free" | "stable" | "liveness" | "recurrence"
                    | "refines" | "measure" | "diverges" | "decreases" | "inline"
                    | "noinline" | "no-alloc" | "no-panic" | "no-escape" | "in-place"
                    | "global-heap" | "warn" | "deny"
                    | "cold" | "hot" | "allow" | "deprecated" | "must-use" | "unroll"
                    | "simp" | "simplify" | "rewrite" | "total" | "test" | "safe"
                    | "when" => matches!(&**next, Decl::ValueSig { .. }),
                    _ => false,
                });
                inner = next;
            }
            // Body rows carry their own provenance, outside the body hash.
            let emitted: R<Option<J>> = (|| Ok(match inner {
                Decl::ValueSig { name, .. } if transparent.contains(name.text.as_str()) => None,
                Decl::Equation { eq, .. } if transparent.contains(eq.name.text.as_str()) => None,
                Decl::Prop(_) | Decl::Meta(_) | Decl::Foreign(_) | Decl::Machine(_) => None,
                Decl::ValueSig { modifier: None, .. } | Decl::Data(_) | Decl::Codata(_) if attributes_supported => None,
                Decl::Equation { eq, modifier: None } if attributes_supported => {
                    if let Some(clauses) = functions.remove(eq.name.text.as_str()) {
                        let extra = sig_binders.get(eq.name.text.as_str()).map(Vec::as_slice).unwrap_or(&[]);
                        Some(node("DFun", [declaration_name(&eq.name.text), self.clauses(&clauses, extra)?]))
                    } else { None }
                },
                Decl::Signature(class) if attributes_supported => {
                    if !class.member_decls.is_empty() || !class.type_members.is_empty() { return Err(err("unsupported associated class declarations")); }
                    let mut members = Vec::new();
                    for (method, ty) in &class.methods {
                        members.push(node("DMethod", [local(&method.text)?.into(), self.definition(&format!("{}.{}", class.name.text, method.text)), self.ty(ty)?]));
                    }
                    let mut defaults: BTreeMap<&str, Vec<&ast::Equation>> = BTreeMap::new();
                    for eq in &class.defaults { defaults.entry(&eq.name.text).or_default().push(eq); }
                    for (label, clauses) in defaults { members.push(node("DFun", [label.into(), self.clauses(&clauses, &[])?])); }
                    for (law, ty) in &class.laws { members.push(node("DLaw", [local(&law.text)?.into(), self.law(ty, &[])?])); }
                    Some(node("DClass", [self.definition(&class.name.text), self.params(&class.params)?, J::Arr(members)]))
                },
                Decl::Instance(instance) if attributes_supported => {
                    let params = instance.params.iter().map(|n| ast::TypeBinder { slot: None, name: n.clone(), ann: None, specificity: ast::Specificity::Specified }).collect::<Vec<_>>();
                    let target = if instance.ctx.is_empty() {
                        self.ty(&instance.target)?
                    } else {
                        node("TUsing", [self.bounds(&instance.ctx)?, self.ty(&instance.target)?])
                    };
                    let mut members = Vec::new();
                    for (label, ty) in &instance.method_sigs { members.push(node("DSig", [local(&label.text)?.into(), self.ty(ty)?])); }
                    let mut methods: BTreeMap<&str, Vec<&ast::Equation>> = BTreeMap::new();
                    for eq in &instance.methods { methods.entry(&eq.name.text).or_default().push(eq); }
                    for (label, clauses) in methods { members.push(node("DFun", [local(label)?.into(), self.clauses(&clauses, &[])?])); }
                    let inst_name = instance.name.as_ref().map(|n| n.text.clone()).unwrap_or_else(|| format!("_inst_{}_{}", instance.span.line(), instance.span.col()));
                    Some(node("DInstance", [(!instance.named).into(), self.definition(&inst_name), self.params(&params)?, target, J::Arr(members)]))
                },
                Decl::Prim(_) => None,
                Decl::Import(_) | Decl::Export(_) | Decl::Fixity(_)
                | Decl::TypeFamily(_) | Decl::TypeInstance(_) | Decl::OpenData(_) | Decl::Extend(_) => None,
                _ => return Err(err("unsupported native declaration")),
            }))();
            match emitted {
                Ok(Some(row)) => emit(row, self.spans.take(), source_index)?,
                Ok(None) => { self.spans.take(); },
                Err(_) => {
                    self.spans.take();
                    if let Some(member) = declaration_member(inner) { unsupported.insert(format!("{}.{}", self.home, member)); }
                },
            }
        }
        for member in mutators {
            if !unsupported.contains(&format!("{}.{}", self.home, member)) {
                emit(node("DMutator", [declaration_name(&member)]), Vec::new(), index)?;
            }
        }
        Ok(())
    }
}

fn collect_ast_constraint_binders(ty: &ast::Type, out: &mut Vec<String>) {
    let mut cur = ty;
    loop {
        match cur {
            ast::Type::Forall(_, body, _) => cur = body,
            ast::Type::Constraint(bounds, body, _) => {
                for bound in bounds {
                    if let ast::Oblig::Class(c) = bound {
                        if let Some(name) = &c.name {
                            out.push(name.text.clone());
                        }
                    }
                }
                cur = body;
            }
            _ => break,
        }
    }
}

fn collect_wire_constraint_binders(row: &J, out: &mut BTreeMap<String, BTreeSet<String>>) -> R<()> {
    let mut cur = row;
    while let ("DAttributed", [_, inner]) = parts(cur)? {
        cur = inner;
    }
    let ("DSig", [def, _, ty_node]) = parts(cur)? else {
        return Ok(());
    };
    let identity = raw(text(def)?)?;
    let mut ty = ty_node;
    let mut binders = BTreeSet::new();
    loop {
        match parts(ty)? {
            ("TForall", [_, body]) => ty = body,
            ("TUsing", [bounds, body]) => {
                for bound in array(bounds)? {
                    if let ("OClass", [J::Str(label), ..]) = parts(bound)? {
                        binders.insert(local(label)?.into());
                    }
                }
                ty = body;
            }
            _ => break,
        }
    }
    if !binders.is_empty() {
        out.insert(identity, binders);
    }
    Ok(())
}

/// How a header that could not be encoded is named in `unsupported_headers`.
fn header_label(home: &str, decl: &Decl) -> String {
    let mut inner = decl;
    while let Decl::Attributed { inner: next, .. } = inner { inner = next; }
    let kind = match inner {
        Decl::Import(_) => "import",
        Decl::Export(_) => "export",
        Decl::Module(_) => "module",
        Decl::Signature(_) => "class",
        Decl::Instance(_) => "instance",
        Decl::Resolve(_) => "resolve instance",
        Decl::Data(_) => "data",
        Decl::Codata(_) => "codata",
        Decl::TypeAlias(_) => "type alias",
        Decl::OpenData(_) => "open data",
        Decl::Extend(_) => "extend",
        Decl::Meta(_) => "meta",
        Decl::ValueSig { .. } => "signature",
        Decl::Equation { .. } => "equation",
        Decl::Foreign(_) => "foreign",
        Decl::Static(_) => "static",
        Decl::Prim(_) => "prim",
        Decl::Prop(_) => "prop",
        Decl::TypeFamily(_) => "type family",
        Decl::TypeInstance(_) => "type instance",
        Decl::OpaqueType(_) => "opaque type",
        Decl::Fixity(_) => "fixity",
        Decl::Effect(_) => "effect",
        Decl::Machine(_) => "machine",
        Decl::Attributed { .. } => "attributed",
    };
    match declaration_member(inner) {
        Some(member) => format!("{home}.{member} ({kind})"),
        None => format!("{home}: {kind}"),
    }
}
fn condition_document(term: &Term) -> R<J> {
    crate::core::WhenAtom::lower(term).map_err(|error| err(&error.message))?;
    #[crate::grows_stack]
    fn syntax(term: &Term) -> R<J> {
        Ok(match term {
            Term::Var(path) if path.quals.is_empty() => node("EVar", [local(&path.name.text)?.into()]),
            Term::Con(path) => node("ECon", [path.parts().join("/").into(), node("EArgsEnd", [])]),
            Term::Int(value, _) => node("ELitInt", [value.into()]),
            Term::App(head, args, _) => {
                let mut result = syntax(head)?;
                for argument in args { result = node("EApp", [result, syntax(argument)?]); }
                result
            },
            _ => return Err(err("unsupported primitive target predicate")),
        })
    }
    syntax(term)
}
fn condition_term(value: &J, span: ast::Span) -> R<Term> {
    #[crate::grows_stack]
    fn syntax(value: &J, span: ast::Span) -> R<Term> {
        Ok(match parts(value)? {
            ("EVar", [label]) => Term::Var(ast::VarPath { quals: Vec::new(), name: ast::Name::new(local(text(label)?)?, span) }),
            ("ECon", [label, tail]) if matches!(parts(tail)?, ("EArgsEnd", [])) => {
                let label = text(label)?;
                let segments = label.split('/').map(|part| local(part).map(|part| ast::Name::new(part, span))).collect::<R<Vec<_>>>()?;
                Term::Con(ast::ConPath { segments })
            },
            ("ELitInt", [literal]) if integer(text(literal)?) => Term::Int(text(literal)?.into(), span),
            ("EApp", [head, argument]) => {
                let head = syntax(head, span)?;
                let argument = syntax(argument, span)?;
                match head {
                    Term::App(head, mut arguments, _) => { arguments.push(argument); Term::App(head, arguments, span) },
                    head => Term::App(Box::new(head), vec![argument], span),
                }
            },
            _ => return Err(err("malformed primitive target predicate")),
        })
    }
    syntax(value, span)
}

fn condition(value: &J) -> R<()> {
    crate::core::WhenAtom::lower(&condition_term(value, ast::Span::new(1, 1))?).map_err(|error| err(&error.message))?;
    Ok(())
}
#[crate::grows_stack]
fn proof_expression(value: &J) -> R<()> {
    match parts(value)? {
        ("EVar", [label]) if matches!(text(label)?, "verify" | "verify-lrat" | "verify-compiled-lrat") => Ok(()),
        ("EApp", [head, argument]) => { proof_expression(head)?; expression(argument, &BTreeSet::new()) },
        _ => expression(value, &BTreeSet::new()),
    }
}
fn justification(value: &J) -> R<()> {
    match parts(value)? {
        ("RewriteTerm", [proof]) => proof_expression(proof),
        ("RewriteLaw", [owner, member, arguments]) => {
            raw(text(owner)?)?;
            local(text(member)?)?;
            for argument in array(arguments)? { expression(argument, &BTreeSet::new())?; }
            Ok(())
        },
        _ => Err(err("malformed primitive justification")),
    }
}
fn primitive_body(value: &J) -> R<()> {
    let ("PrimBody", [family, fragment, unsafe_body, conditions, proof, uses, immediate]) = parts(value)? else {
        return Err(err("malformed primitive body"));
    };
    local(text(family)?)?;
    text(fragment)?;
    boolean(unsafe_body)?;
    for predicate in array(conditions)? { condition(predicate)?; }
    if !matches!(proof, J::Null) { justification(proof)?; }
    let mut names = BTreeSet::new();
    for use_site in array(uses)? {
        let [identity, annotation] = array(use_site)? else { return Err(err("malformed primitive uses entry")) };
        let identity = raw(text(identity)?)?;
        if !names.insert(identity) { return Err(err("duplicate primitive uses binding")); }
        type_syntax(annotation)?;
    }
    let mut indices = BTreeSet::new();
    for index in array(immediate)? {
        let J::Num(index) = index else { return Err(err("primitive immarg is not a natural number")) };
        if !indices.insert(index) { return Err(err("duplicate primitive immarg index")); }
    }
    Ok(())
}

#[crate::grows_stack]
fn declaration_member(decl: &Decl) -> Option<&str> {
    Some(match decl {
        Decl::ValueSig { name, .. } => &name.text,
        Decl::Equation { eq, .. } => &eq.name.text,
        Decl::Data(d) => &d.name.text,
        Decl::Codata(d) => &d.name.text,
        Decl::OpenData(d) => &d.name.text,
        Decl::TypeAlias(d) => &d.name.text,
        Decl::Signature(d) => &d.name.text,
        Decl::Instance(d) => d.name.as_ref().map(|n| n.text.as_str())?,
        Decl::Prim(d) => &d.name.text,
        Decl::OpaqueType(d) => &d.name.text,
        Decl::TypeFamily(d) => &d.name.text,
        Decl::Prop(d) => &d.name.text,
        Decl::Meta(ast::MetaDecl::Table { name, .. } | ast::MetaDecl::Lattice { name, .. }
            | ast::MetaDecl::Attr { name, .. } | ast::MetaDecl::Rule { name, .. }
            | ast::MetaDecl::Lint { name, .. } | ast::MetaDecl::Snapshot { name, .. }
            | ast::MetaDecl::FnSig { name, .. }) => &name.text,
        Decl::Meta(ast::MetaDecl::FnEq { eq }) => &eq.name.text,
        Decl::Foreign(d) => &d.name.text,
        Decl::Attributed { inner, .. } => return declaration_member(inner),
        _ => return None,
    })
}

/// Use the same identity-bound clause on both sides of a primitive
/// receipt. Debug output includes spans and whether a name has already
/// been resolved, neither of which is part of the specification.
pub(crate) fn spec_equation_hash(home: &str, eq: &ast::Equation, resolve: Resolver<'_>) -> R<String> {
    let encoder = Encoder {
        home, resolve, spans: Default::default(), header: std::cell::Cell::new(true),
        meta_body: Default::default(), world_locals: None, splice_scope: None,
    };
    Ok(interface::content_hash(&encoder.equation(eq)?.to_canonical_string()))
}

/// Include the binder order in the specification identity. Swapping the
/// two arguments of a subtraction changes its meaning without editing the body.
pub(crate) fn inline_spec_hash(home: &str, lambda: &ast::Term, resolve: Resolver<'_>) -> R<String> {
    let encoder = Encoder {
        home, resolve, spans: Default::default(), header: std::cell::Cell::new(true),
        meta_body: Default::default(), world_locals: None, splice_scope: None,
    };
    Ok(interface::content_hash(&encoder.carried_term(lambda, &[])?.to_canonical_string()))
}

/// The declaration decoder preserves bindings but discards aliases.
/// Hash the admitted syntax itself, never a second lookup by bare name.
pub(crate) fn packaged_spec_hash(iface: &interface::Iface, member: &str, inline: bool) -> R<String> {
    let Some(J::Obj(table)) = iface.exports.extra.get("native_module") else {
        return Err(err("missing specification declaration table"));
    };
    let id = interface::interface_global(&format!("{}.{member}", iface.module));
    let mut found = None;
    for mut row in array(&table["declarations"])? {
        while let ("DAttributed", [_, inner]) = parts(row)? { row = inner; }
        let term = match parts(row)? {
            ("DPrim", [J::Str(def), _, spec, _]) if inline && def == &id => spec,
            ("DTransparent", [J::Str(def), _, _, equation]) if !inline && def == &id => equation,
            _ => continue,
        };
        if found.replace(term).is_some() { return Err(err("ambiguous primitive specification")); }
    }
    let term = found.ok_or_else(|| err("missing primitive specification"))?;
    Ok(interface::content_hash(&term.to_canonical_string()))
}

pub(crate) type WorldMethods = BTreeMap<String, Vec<ast::Equation>>;

/// A method is checked under its instance, not as an ordinary top-level
/// equation. Its declaration row names the exact exported dictionary slot.
pub(crate) fn world_methods(iface: &interface::Iface) -> R<WorldMethods> {
    let mut methods = WorldMethods::new();
    let Some(J::Obj(fields)) = iface.exports.extra.get("native_module") else { return Ok(methods) };
    let mut origins = None;
    for (index, row) in array(&fields["declarations"])?.iter().enumerate() {
        let ("DWorld", [def, J::Arr(clauses)]) = parts(row)? else { continue };
        let id = raw(text(def)?)?;
        if !iface.exports.instances.iter().any(|inst| inst.methods.contains(&id)) {
            return Err(err(&format!("unknown world method `{id}`")));
        }
        if origins.is_none() {
            let document = iface.provenance.as_ref().ok_or_else(|| err("missing world method provenance"))?;
            origins = Some(provenance_rows(document)?.1);
        }
        let origin = origins.and_then(|rows| rows.get(index))
            .ok_or_else(|| err("missing world method location"))?;
        let (_, spans) = provenance_row(origin)?;
        let mut decoder = Decoder::new(&spans);
        let equations = clauses.iter().map(|clause| decoder.equation(clause)).collect::<R<Vec<_>>>()?;
        decoder.finish()?;
        if methods.insert(id, equations).is_some() { return Err(err("duplicate world method")); }
    }
    Ok(methods)
}

/// A helper's implementation is available for staging regardless of
/// transparency. Only a contract-bound body may also support unfolding.
pub(crate) fn transparent_equations(iface: &interface::Iface, name: &str) -> R<Option<Vec<ast::Equation>>> {
    let Some(J::Obj(table)) = iface.exports.extra.get("native_module") else { return Ok(None) };
    let id = interface::interface_global(&format!("{}.{name}", iface.module));
    let rows = array(&table["declarations"])?;
    if !rows.iter().any(|row| matches!(parts(row), Ok(("DTransparent", [J::Str(def), _])) if def == &id)) {
        return Ok(None);
    }
    body_equations(iface, name).map(Some)
}

/// Checked body dependencies are known after ordinary declarations
/// have been encoded (and may already have been spilled to disk).
pub(crate) fn add_body_contracts<'a>(
    home: &str,
    equations: impl Iterator<Item = (usize, &'a ast::Equation)>,
    methods: Option<&WorldMethods>,
    helpers: Option<&BTreeSet<String>>,
    resolve: Resolver<'_>,
    table: &mut J,
    provenance: &mut RowProvenance,
) -> R<()> {
    let encoder = Encoder {
        home, resolve, spans: Default::default(), header: std::cell::Cell::new(true),
        meta_body: Default::default(), world_locals: Some(Default::default()), splice_scope: None,
    };
    let J::Obj(fields) = table else { return Err(err("invalid world template table")) };
    let Some(J::Arr(rows)) = fields.get_mut("declarations") else { return Err(err("missing declarations")) };
    let mut index = provenance.iter().map(|(i, _)| *i).max().unwrap_or(0);
    let mut ordered: Vec<_> = rows.drain(..).zip(provenance.drain(..)).collect();
    let mut unsupported = BTreeSet::new();
    if let Some(helpers) = helpers {
        // Keep one copy of the syntax. The commitment binds the exact
        // ordered clauses, including global identities but not locations.
        let mut missing = helpers.clone();
        let count = ordered.len();
        for i in 0..count {
            let row = &ordered[i].0;
            let ("DFun", [def, _]) = parts(row)? else { continue };
            let id = raw(text(def)?)?;
            if !missing.remove(owned(home, &id)?) { continue; }
            let marker = node("DTransparent", [def.clone(), interface::content_hash(&row.to_canonical_string()).into()]);
            index += 1;
            ordered.push((marker, (index, Vec::new())));
        }
        for name in missing {
            unsupported.insert(format!("{home}.{name}: specification helper"));
        }
    }
    for (ordinal, eq) in equations {
        let member = &eq.name.text;
        let result = encoder.equation(eq);
        let Ok(body) = result else {
            // Source checking does not depend on wire coverage. Refuse
            // the incomplete package only when a consumer imports it.
            encoder.spans.take();
            unsupported.insert(format!("{home}.{member}: open-type template ({})", result.unwrap_err()));
            continue;
        };
        let row = node("DWorld", [encoder.definition(member), J::Num(ordinal as u64), J::Null, body]);
        index += 1;
        ordered.push((row, (index, encoder.spans.take())));
    }
    for (id, clauses) in methods.into_iter().flatten() {
        let encoded = clauses.iter().map(|eq| encoder.equation(eq)).collect::<R<Vec<_>>>();
        let spans = encoder.spans.take();
        let Ok(encoded) = encoded else {
            unsupported.insert(format!("{id}: open-type method template ({})", encoded.unwrap_err()));
            continue;
        };
        index += 1;
        let row = node("DWorld", [interface::interface_global(id).into(), J::Arr(encoded)]);
        ordered.push((row, (index, spans)));
    }
    ordered.sort_by(|a, b| a.0.cmp(&b.0));
    for (row, origin) in ordered {
        rows.push(row);
        provenance.push(origin);
    }
    if !unsupported.is_empty() {
        let Some(J::Arr(missing)) = fields.get_mut("unsupported_headers") else { return Err(err("missing header inventory")) };
        missing.extend(unsupported.into_iter().map(J::from));
        missing.sort();
        missing.dedup();
    }
    Ok(())
}

/// One module's encoded rows, each with the spans recorded while encoding it
/// and its position in source order; the members whose portable bodies could
/// not be encoded; and the declarations whose headers could not.
pub(crate) type EncodedRows = (Vec<(J, Vec<Span>, usize)>, BTreeSet<String>, BTreeSet<String>);

/// Each surviving row's source position and spans, aligned with the
/// table's (sorted) `declarations`.
pub(crate) type RowProvenance = Vec<(usize, Vec<Span>)>;

/// `resolve` is the ordinary checker's definition-site lookup. It returns
/// canonical interface-global identities (or an actual builtin spelling).
pub(crate) fn encode(module: &ast::Module, identity: &str, source_hash: &str, bindings: &[NativeBinding], resolve: Resolver<'_>) -> R<(J, RowProvenance)> {
    let (rows, unsupported, headers) = encode_decls(module, identity, resolve)?;
    let (declarations, provenance) = rows.into_iter().map(|(row, spans, index)| (row, (spans, index))).unzip();
    finish_encode(identity, source_hash, declarations, provenance, unsupported, headers, bindings)
}

fn parameterized(module: &ast::Module, identity: &str, unsupported: &mut BTreeSet<String>, headers: &mut BTreeSet<String>) {
    for decl in &module.decls {
        if let Some(member) = declaration_member(decl) { unsupported.insert(format!("{identity}.{member}")); }
    }
    headers.insert(format!("{identity}: module parameters"));
}

/// Phase 1 of [`encode`]: lower `module.decls` into canonical native wire
/// declaration rows using only header-level name resolution, so the caller may
/// release `module.decls` before typechecking bodies.
pub(crate) fn encode_decls(module: &ast::Module, identity: &str, resolve: Resolver<'_>) -> R<EncodedRows> {
    if module.name.text != identity { return Err(err("module identity mismatch")); }
    let encoder = Encoder { home: identity, resolve, spans: Default::default(), header: Default::default(), meta_body: Default::default(), world_locals: None, splice_scope: None };
    let mut unsupported = BTreeSet::new();
    let mut headers = BTreeSet::new();
    let rows = if module.params.is_empty() {
        encoder.declarations(module, &mut unsupported, &mut headers)?
    } else {
        parameterized(module, identity, &mut unsupported, &mut headers);
        Vec::new()
    };
    Ok((rows, unsupported, headers))
}

/// Streaming variant of [`encode_decls`] that writes the canonical JSON array
/// of declaration rows directly to `writer`, encoding and dropping one
/// declaration at a time so large modules never materialize a whole-module
/// `Vec<JsonValue>` in RAM. The rows' spans and source positions stay in
/// memory, in the order the rows were written.
pub(crate) fn encode_decls_to_writer(
    module: &ast::Module,
    identity: &str,
    resolve: Resolver<'_>,
    writer: &mut impl std::io::Write,
    scratch: &mut String,
) -> R<(usize, BTreeSet<String>, BTreeSet<String>, Vec<(Vec<Span>, usize)>)> {
    if module.name.text != identity { return Err(err("module identity mismatch")); }
    let encoder = Encoder { home: identity, resolve, spans: Default::default(), header: Default::default(), meta_body: Default::default(), world_locals: None, splice_scope: None };
    let mut unsupported = BTreeSet::new();
    let mut headers = BTreeSet::new();
    let mut provenance = Vec::new();
    let mut written: usize = 0;
    writer.write_all(b"[").map_err(|e| err(&format!("spill write failed: {e}")))?;
    written += 1;
    let mut first = true;
    if module.params.is_empty() {
        encoder.declarations_stream(module, &mut unsupported, &mut headers, |row, spans, index| {
            scratch.clear();
            if !first {
                scratch.push(',');
            }
            first = false;
            row.write_canonical(scratch);
            let bytes = scratch.as_bytes();
            writer.write_all(bytes).map_err(|e| err(&format!("spill write failed: {e}")))?;
            written += bytes.len();
            provenance.push((spans, index));
            Ok(())
        })?;
    } else {
        parameterized(module, identity, &mut unsupported, &mut headers);
    }
    writer.write_all(b"]").map_err(|e| err(&format!("spill write failed: {e}")))?;
    written += 1;
    if scratch.capacity() > 1024 * 1024 {
        scratch.clear();
        scratch.shrink_to_fit();
    }
    Ok((written, unsupported, headers, provenance))
}

/// Phase 2 of [`encode`]: filter pre-encoded declaration rows against the
/// finalized interface bindings and assemble the validated native module table.
/// `provenance` is parallel to `declarations`; the result's provenance is
/// parallel to the table's sorted rows.
pub(crate) fn finish_encode(
    identity: &str,
    source_hash: &str,
    declarations: Vec<J>,
    provenance: Vec<(Vec<Span>, usize)>,
    mut unsupported: BTreeSet<String>,
    headers: BTreeSet<String>,
    bindings: &[NativeBinding],
) -> R<(J, RowProvenance)> {
    if declarations.len() != provenance.len() { return Err(err("row provenance is not parallel to the rows")); }
    let portable: BTreeSet<_> = bindings.iter().map(|b| b.identity.as_str()).collect();
    for declaration in &declarations {
        if let ("DFun", [member, _]) = parts(declaration)? {
            let id = raw(text(member)?)?;
            if !portable.contains(id.as_str()) { unsupported.insert(id); }
        }
    }
    let mut rows: Vec<(J, (usize, Vec<Span>))> = declarations
        .into_iter()
        .zip(provenance)
        .map(|(row, (spans, index))| (row, (index, spans)))
        .filter(|(row, _)| {
            let Ok((tag, fields)) = parts(row) else { return false };
            if matches!(tag, "DFun" | "DMutator") {
                if let Some(J::Str(member)) = fields.first() {
                    return raw(member).is_ok_and(|id| !unsupported.contains(&id));
                }
            }
            true
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let (declarations, provenance): (Vec<J>, RowProvenance) = rows.into_iter().unzip();
    let functions: BTreeSet<_> = declarations.iter().filter_map(|row| match parts(row).ok()? {
        ("DFun", [J::Str(member), _]) => raw(member).ok(),
        _ => None,
    }).collect();
    let mut binding_rows = Vec::new();
    let mut seen = BTreeSet::new();
    for binding in bindings {
        owned(identity, &binding.identity)?;
        if !seen.insert(&binding.identity) { return Err(err("duplicate native binding")); }
        if unsupported.contains(&binding.identity) || !functions.contains(&binding.identity) { continue; }
        binding_rows.push(J::obj([
            ("identity", binding.identity.as_str().into()),
            ("resolved", interface::native_resolved_json(&binding.resolved)),
            ("mutator", binding.mutator.into()),
        ]));
    }
    binding_rows.sort();
    let table = J::obj([
        ("schema", J::Num(SCHEMA)), ("module", identity.into()), ("source_hash", source_hash.into()),
        ("declarations", J::Arr(declarations)), ("bindings", J::Arr(binding_rows)),
        ("unsupported", J::Arr(unsupported.into_iter().map(J::from).collect())),
        ("unsupported_headers", J::Arr(headers.into_iter().map(J::from).collect())),
    ]);
    validate_native_module(&table, identity, source_hash)?;
    Ok((table, provenance))
}

const TABLE_KEYS: [&str; 7] = ["schema", "module", "source_hash", "declarations", "bindings", "unsupported", "unsupported_headers"];

/// Runtime names that syntax produced by this module can introduce
/// into a consumer. A splice's input runs at compile time, not in the
/// produced expression. Only a bound global can be a numeric root.
pub(crate) fn quoted_values(table: &J) -> R<BTreeSet<String>> {
    #[crate::grows_stack]
    fn visit(value: &J, quoted: bool, home: &str, roots: &mut BTreeSet<String>) -> R<()> {
        let J::Arr(items) = value else { return Ok(()) };
        let quoted = match items.as_slice() {
            [J::Str(tag), J::Str(def)] if quoted && tag == "EG" && def.starts_with("i.") => {
                let id = raw(def)?;
                if id.split_once('.').is_some_and(|(owner, _)| owner == home) {
                    roots.insert(id);
                }
                return Ok(());
            }
            [J::Str(tag), ..] if matches!(tag.as_str(), "EValues" | "EInstance" | "EValue" | "ECode") => true,
            [J::Str(tag), ..] if matches!(tag.as_str(), "ESplice" | "EArgsSplice" | "QSplice" | "TSplice") => false,
            _ => quoted,
        };
        for item in items { visit(item, quoted, home, roots)?; }
        Ok(())
    }
    let fields = object(table, &TABLE_KEYS)?;
    let home = text(&fields["module"])?;
    let mut roots = BTreeSet::new();
    for row in array(&fields["declarations"])? {
        let mut inner = row;
        while let ("DAttributed", [_, next]) = parts(inner)? { inner = next; }
        if matches!(parts(inner)?.0, "DMeta" | "DTransparent" | "DWorld" | "DSignature") {
            visit(inner, false, home, &mut roots)?;
        }
    }
    Ok(roots)
}

/// References to other modules in the surviving validated syntax, not
/// literals, attributes or the module's own definitions. Returned
/// identities borrow the table.
pub(crate) fn referenced_globals(table: &J) -> R<BTreeSet<&str>> {
    #[crate::grows_stack]
    fn visit<'a>(value: &'a J, home: &str, references: &mut BTreeSet<&'a str>) {
        match value {
            J::Arr(items) => {
                match items.first() {
                    Some(J::Str(tag)) if matches!(tag.as_str(),
                        "ELitStr" | "ELitSym" | "ELitChar" | "PLitStr" | "PLitSym" | "PLitChar" | "TStr" | "DModule") => return,
                    // ABI labels, foreign symbols and test titles are
                    // arbitrary strings, even when they look like globals.
                    Some(J::Str(tag)) if tag == "DForeign" && items.len() == 6 => {
                        visit(&items[5], home, references);
                        return;
                    }
                    Some(J::Str(tag)) if tag == "Test" && items.len() == 3 => {
                        visit(&items[2], home, references);
                        return;
                    }
                    Some(J::Str(tag)) if tag == "DAttributed" => {
                        if let Some(row) = items.get(2) { visit(row, home, references); }
                        return;
                    }
                    _ => {}
                }
                for item in items { visit(item, home, references); }
            }
            J::Str(identity) if identity.starts_with("i.") => {
                if raw(identity).is_ok_and(|id| id.split_once('.').is_some_and(|(owner, _)| owner != home)) {
                    references.insert(identity);
                }
            }
            _ => {}
        }
    }
    let fields = object(table, &TABLE_KEYS)?;
    let home = text(&fields["module"])?;
    let mut references = BTreeSet::new();
    for declaration in array(&fields["declarations"])? { visit(declaration, home, &mut references); }
    Ok(references)
}

/// Reconstruct a conditional method's guarded arithmetic from its defining
/// clause, independently of the exported summary. Only a single unguarded
/// equation over distinct parameter names can supply this projection.
pub(crate) fn guarded_method(
    table: &J, instance: &str, method: &str, is_subtract: impl Fn(&str) -> bool,
) -> Option<interface::GuardedNatBody> {
    use interface::GuardedNatExpr as Expr;
    fn expression(
        term: &J, names: &[&str], is_subtract: &impl Fn(&str) -> bool, depth: usize,
    ) -> Option<Expr> {
        if depth > 64 { return None }
        match parts(term).ok()? {
            ("EVar", [J::Str(name)]) => Some(Expr::Argument(
                names.iter().position(|n| *n == name.as_str())? as u64,
            )),
            ("EApp", [left, b]) => {
                let ("EApp", [head, a]) = parts(left).ok()? else { return None };
                let ("EVar", [J::Str(id)]) = parts(head).ok()? else { return None };
                if !is_subtract(&raw(id).ok()?) { return None }
                Some(Expr::Subtract(
                    Box::new(expression(a, names, is_subtract, depth + 1)?),
                    Box::new(expression(b, names, is_subtract, depth + 1)?),
                ))
            }
            _ => None,
        }
    }
    let J::Obj(fields) = table else { return None };
    let identity = interface::interface_global(instance);
    for row in array(fields.get("declarations")?).ok()? {
        let ("DInstance", [_, J::Str(id), _, _, members]) = parts(row).ok()? else { continue };
        if id != &identity { continue }
        for member in array(members).ok()? {
            let ("DFun", [J::Str(name), J::Arr(clauses)]) = parts(member).ok()? else { continue };
            if name != method { continue }
            let [J::Arr(clause)] = clauses.as_slice() else { return None };
            let [J::Arr(args), body] = clause.as_slice() else { return None };
            let mut names = Vec::with_capacity(args.len());
            for arg in args {
                let ("PVar", [J::Str(name)]) = parts(arg).ok()? else { return None };
                let name = local(name).ok()?;
                if names.contains(&name) { return None }
                names.push(name);
            }
            return Some(interface::GuardedNatBody {
                parameters: args.len() as u64, root: expression(body, &names, &is_subtract, 0)?,
            });
        }
    }
    None
}

/// The portable statement is the signature row, including its attributes.
/// Source positions are carried separately and do not identify a theorem.
pub(crate) fn logical_statements(table: &J, mut visit: impl FnMut(String, &str, &J)) -> R<()> {
    let parsed;
    let table = match table {
        J::CanonicalBodyRow(encoded) => {
            parsed = interface::parse_json(encoded).map_err(|e| e.to_string())?;
            &parsed
        }
        other => other,
    };
    let fields = object(table, &TABLE_KEYS)?;
    for row in array(&fields["declarations"])? {
        let mut inner = row;
        while let ("DAttributed", [_, next]) = parts(inner)? { inner = next; }
        match parts(inner)? {
            ("DSig", [def, J::Str(kind), _]) if matches!(kind.as_str(), "proof" | "corec proof" | "spec" | "corec") =>
                visit(raw(text(def)?)?, kind, row),
            ("DMachine", [def, ..]) => visit(raw(text(def)?)?, "machine", row),
            ("DPrim", [def, ..]) => {
                let mut contract = row.clone();
                project_primitive(&mut contract);
                visit(raw(text(def)?)?, "prim", &contract);
            }
            _ => {}
        }
    }
    Ok(())
}

/// A native table split into its contract part (headers, class, instance,
/// primitive and mutator rows, schema and module) and its implementation
/// part: the portable function bodies, their checked schemes, the members
/// whose bodies are not portable, and the source hash. The contract hash
/// covers the first, `Iface::body_hash` the second (decision 3).
pub(crate) fn split_implementation(table: &J) -> (J, J) {
    let parsed;
    let table = match table {
        J::CanonicalBodyRow(text) => {
            parsed = interface::parse_json(text).unwrap_or(J::Null);
            &parsed
        }
        other => other,
    };
    let J::Obj(fields) = table else { return (table.clone(), J::Null) };
    let mut contract = BTreeMap::new();
    let mut body = BTreeMap::new();
    for (key, value) in fields {
        match (key.as_str(), value) {
            ("source_hash" | "bindings" | "unsupported", _) => {
                body.insert(key.clone(), value.clone());
            }
            ("declarations", J::Arr(rows)) => {
                let mut headers = Vec::new();
                let mut bodies = Vec::new();
                for row in rows {
                    if matches!(parts(row), Ok(("DFun" | "DWorld", _))) {
                        bodies.push(row.clone());
                        continue;
                    }
                    let mut header = row.clone();
                    if project_primitive(&mut header) {
                        bodies.push(row.clone());
                    }
                    headers.push(header);
                }
                contract.insert(key.clone(), J::Arr(headers));
                body.insert(key.clone(), J::Arr(bodies));
            }
            _ => {
                contract.insert(key.clone(), value.clone());
            }
        }
    }
    (J::Obj(contract), J::Obj(body))
}

/// Target fragments are implementation for a justified or verified
/// primitive. Keep the target, conditions, ABI and justification in the
/// contract. An assumed plan (including a verification downgrade) also
/// records its body digest in assumptions.primitives.
fn project_primitive(row: &mut J) -> bool {
    let J::Arr(fields) = row else { return false };
    match fields.as_mut_slice() {
        [J::Str(tag), _, inner] if tag == "DAttributed" => project_primitive(inner),
        [J::Str(tag), _, _, _, J::Arr(bodies)] if tag == "DPrim" => {
            if !bodies.iter().all(|body| matches!(parts(body),
                Ok(("PrimBody", [_, _, J::Bool(false), _, proof, _, _])) if !matches!(proof, J::Null)
            )) { return false; }
            for body in bodies {
                if let J::Arr(items) = body { items[2] = J::Null; }
            }
            true
        }
        _ => false,
    }
}

/// The interface's provenance table: the module's display path and, for
/// each row of its native table, the row's source position and the spans
/// its syntax carries. Outside the contract hash: moving a declaration
/// changes positions, never meaning.
pub(crate) fn provenance_document(file: &str, rows: &RowProvenance) -> J {
    J::obj([
        ("schema", J::Num(1)),
        ("file", file.into()),
        ("rows", J::Arr(rows.iter().map(|(index, spans)| {
            J::Arr(vec![
                J::Num(*index as u64),
                J::Arr(spans.iter().map(|span| J::Arr(vec![J::Num(span.line().into()), J::Num(span.col().into())])).collect()),
            ])
        }).collect())),
    ])
}

fn coordinate(value: &J) -> R<u32> {
    let J::Num(n) = value else { return Err(err("invalid provenance number")) };
    u32::try_from(*n).map_err(|_| err("invalid provenance number"))
}

fn origin_parts(row: &J) -> R<(usize, &[J])> {
    let [index, spans] = array(row)? else { return Err(err("invalid provenance row")) };
    Ok((coordinate(index)? as usize, array(spans)?))
}

fn source_span(value: &J) -> R<Span> {
    let [line, col] = array(value)? else { return Err(err("invalid provenance span")) };
    Ok(Span::new(coordinate(line)?, coordinate(col)?))
}

fn provenance_row(row: &J) -> R<(usize, Vec<Span>)> {
    let (index, spans) = origin_parts(row)?;
    Ok((index, spans.iter().map(source_span).collect::<R<_>>()?))
}

fn provenance_rows(document: &J) -> R<(&str, &[J])> {
    let fields = object(document, &["schema", "file", "rows"])?;
    if fields["schema"] != J::Num(1) { return Err(err("unsupported provenance schema")); }
    Ok((text(&fields["file"])?, array(&fields["rows"])?))
}

/// Called by the interface parser: the provenance table is well formed and
/// has one row per native table row.
pub(crate) fn validate_provenance(document: &J, table: &J) -> R<()> {
    let (_, rows) = provenance_rows(document)?;
    let fields = object(table, &TABLE_KEYS)?;
    if rows.len() != array(&fields["declarations"])?.len() { return Err(err("provenance is not parallel to the native table")); }
    // Admission validates every coordinate, but ordinary bodies should
    // not allocate decoded span vectors until the evaluator asks for one.
    for row in rows {
        for span in origin_parts(row)?.1 { source_span(span)?; }
    }
    Ok(())
}

/// A dependency module rebuilt from its interface for checking: its imports
/// and header declarations in source order, carrying the recorded spans.
/// Bodies are not rebuilt; the module's contract supplies them.
pub(crate) struct HeaderModule {
    pub(crate) module: ast::Module,
    /// The display path diagnostics name the module by.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) file: String,
}

/// Rebuild the header module a native table describes. Fails when any
/// header of the module could not be recorded: checking against a partial
/// header set would silently resolve names differently from the source.
pub(crate) fn decode_module(table: &J, provenance: &J, parent_module: Option<String>) -> R<HeaderModule> {
    let fields = object(table, &TABLE_KEYS)?;
    let home = text(&fields["module"])?;
    let missing = array(&fields["unsupported_headers"])?;
    if !missing.is_empty() {
        let names = missing.iter().map(text).collect::<R<Vec<_>>>()?.join(", ");
        return Err(format!("module {home} cannot be checked from its interface: unsupported declarations {names}"));
    }
    let (file, provenance) = provenance_rows(provenance)?;
    let declarations = array(&fields["declarations"])?;
    if provenance.len() != declarations.len() { return Err(err("provenance is not parallel to the native table")); }
    let mut rows = Vec::new();
    for (row, origin) in declarations.iter().zip(provenance) {
        let (tag, args) = parts(row)?;
        if !headers::is_header(tag) || matches!((tag, args), ("DWorld", [_, J::Arr(_)]) | ("DTransparent", [_, _])) {
            continue;
        }
        let (index, spans) = origin_parts(origin)?;
        rows.push((index, row, spans));
    }
    rows.sort_by_key(|(index, _, _)| *index);
    let mut rows = rows.into_iter();
    let Some((0, first, spans)) = rows.next() else { return Err(err("native table has no module row")) };
    let mut locations = spans.iter().map(source_span).collect::<R<Vec<_>>>()?;
    let mut decoder = Decoder::new(&locations);
    let header = decoder.module_row(first)?;
    decoder.finish()?;
    let mut imports = Vec::with_capacity(header.imports);
    let mut decls = Vec::new();
    let mut clause_counts = BTreeMap::<&str, u64>::new();
    let mut meta_ordinal = 0;
    for (index, row, spans) in rows {
        let (tag, _) = parts(row)?;
        if tag == "DModule" { return Err(err("duplicate module row")); }
        locations.clear();
        for span in spans { locations.push(source_span(span)?); }
        let mut decoder = Decoder::new(&locations);
        if index <= header.imports {
            imports.push(decoder.import(row)?);
        } else {
            let mut inner = row;
            while let ("DAttributed", [_, child]) = parts(inner)? { inner = child; }
            if let ("DMeta", [J::Num(ordinal), _]) = parts(inner)? {
                if *ordinal != meta_ordinal { return Err(err("meta declaration order disagrees with provenance")); }
                meta_ordinal += 1;
            }
            if let ("DTransparent" | "DWorld", [def, J::Num(ordinal), ..]) = parts(inner)? {
                let next = clause_counts.entry(text(def)?).or_default();
                if *ordinal != *next { return Err(err("transparent clause order disagrees with provenance")); }
                *next += 1;
            }
            decls.push(decoder.header(home, row)?);
        }
        decoder.finish()?;
    }
    if imports.len() != header.imports { return Err(err("module-level imports differ from the module row")); }
    Ok(HeaderModule {
        module: ast::Module {
            inner_attrs: header.inner_attrs,
            attrs: header.attrs,
            name: ast::Name::new(home, header.name_span),
            explicit_name: header.explicit_name,
            parent_module,
            params: Vec::new(),
            imports,
            decls,
            span: header.span,
        },
        file: file.to_string(),
    })
}

/// Only a spread may omit its constructor. Initializer values must already
/// be explicit so replay cannot resolve a pun against the caller's scope.
type UpdateFields<'a> = (&'a J, Vec<(&'a [J], &'a J)>);
fn record_update(fields: &J) -> R<Option<UpdateFields<'_>>> {
    if !matches!(array(fields)?.first(), Some(J::Str(tag)) if tag == "ERecordSpread") {
        return Ok(None);
    }
    let (_, [base, tail]) = parts(fields)? else { return Err(err("invalid record spread")); };
    let mut updates = Vec::new();
    let mut cursor = tail;
    loop {
        match parts(cursor)? {
            ("EArgsEnd", []) => return Ok(Some((base, updates))),
            ("ERecordInit", [path, value, rest]) => {
                let path = array(path)?;
                if path.is_empty() { return Err(err("empty update path")); }
                for label in path { local(text(label)?)?; }
                let ("ERecordInitValue", [rhs]) = parts(value)? else { return Err(err("invalid update value")); };
                updates.push((path, rhs));
                cursor = rest;
            }
            _ => return Err(err("invalid record update")),
        }
    }
}

fn global_name(value: &J) -> R<()> {
    let name = text(value)?;
    if !builtin(name) { raw(name)?; }
    Ok(())
}
fn integer(value: &str) -> bool {
    let digits = value.strip_prefix('-').unwrap_or(value);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}
#[crate::grows_stack]
fn pattern(value: &J, bound: &mut BTreeSet<String>) -> R<()> {
    match parts(value)? {
        ("PWild" | "PArgsEnd", []) => {},
        ("PVar", [label]) => {
            let label = local(text(label)?)?;
            if !bound.insert(label.into()) { return Err(err("duplicate pattern binder")); }
        },
        ("PLitInt", [literal]) => { if !integer(text(literal)?) { return Err(err("invalid pattern integer")); } },
        ("PLitStr" | "PLitSym", [literal]) => { text(literal)?; },
        ("PLitChar", [literal]) => { if text(literal)?.chars().count() != 1 { return Err(err("invalid character pattern")); } },
        ("PTuple" | "PList", [args]) => {
            for arg in unspine_or_flat(args, "PArg", "PArgsEnd")? { pattern(arg, bound)?; }
        },
        ("PCon", [ctor, args]) => { global_name(ctor)?; for arg in unspine(args, "PArg", "PArgsEnd")? { pattern(arg, bound)?; } },
        ("PAs", [label, body]) => {
            let label = local(text(label)?)?;
            if !bound.insert(label.into()) { return Err(err("duplicate as-pattern binder")); }
            pattern(body, bound)?;
        },
        ("PCons" | "PArg", [head, tail]) => { pattern(head, bound)?; pattern(tail, bound)?; },
        ("PAnn", [body, annotation]) => { pattern(body, bound)?; type_syntax(annotation)?; },
        ("PFamilyCon", [fallback, candidate, args]) => {
            vector_pair(fallback, candidate)?;
            for arg in unspine(args, "PArg", "PArgsEnd")? { pattern(arg, bound)?; }
        },
        _ => return Err(err("unsupported or malformed pattern node")),
    }
    Ok(())
}
fn vector_pair(fallback: &J, candidate: &J) -> R<()> {
    let fallback = raw(text(fallback)?)?;
    if !matches!((fallback.as_str(), text(candidate)?), ("data/core.Nil", "b.Vec.Nil") | ("data/core.Cons", "b.Vec.Cons")) {
        return Err(err("invalid compiler constructor alternative"));
    }
    Ok(())
}
fn patterns(values: &J, outer: &BTreeSet<String>) -> R<BTreeSet<String>> {
    let mut bound = BTreeSet::new();
    for value in array(values)? { pattern(value, &mut bound)?; }
    bound.extend(outer.iter().cloned());
    Ok(bound)
}
#[crate::grows_stack]
fn decision_argument(value: &J, bound: &BTreeSet<String>) -> R<()> {
    match parts(value)? {
        ("EApp", [head, input]) if matches!(parts(head), Ok(("ECon", [J::Str(identity), end])) if identity == "NonZero" && matches!(parts(end), Ok(("EArgsEnd", [])))) =>
            expression(input, bound),
        _ => expression(value, bound),
    }
}

#[crate::grows_stack]
fn expression(value: &J, bound: &BTreeSet<String>) -> R<()> {
    match parts(value)? {
        ("EUnit", []) => {},
        ("EVar", [value]) => { if !bound.contains(text(value)?) { global_name(value)?; } },
        ("ELitInt", [literal]) => { if !integer(text(literal)?) { return Err(err("invalid integer literal")); } },
        ("ELitFloat", [literal]) => { let n = text(literal)?.parse::<f64>().map_err(|_| err("invalid float literal"))?; if !n.is_finite() { return Err(err("nonfinite float literal")); } },
        ("ELitStr" | "ELitSym", [literal]) => { text(literal)?; },
        ("ELitChar", [literal]) => { if text(literal)?.chars().count() != 1 { return Err(err("invalid character literal")); } },
        ("ENeg", [value]) => expression(value, bound)?,
        ("EApp", [head, input]) if matches!(parts(head), Ok(("EVar", [J::Str(identity)])) if identity == "b.decide") => {
            expression(head, bound)?;
            decision_argument(input, bound)?;
        },
        ("EApp" | "EGuarded", [a, b]) => { expression(a, bound)?; expression(b, bound)?; },
        ("EAnn", [value, annotation]) => { expression(value, bound)?; type_syntax(annotation)?; },
        ("ELam", [pats, value]) => expression(value, &patterns(pats, bound)?)?,
        ("EIf", [condition, yes, no]) => { expression(condition, bound)?; expression(yes, bound)?; expression(no, bound)?; },
        ("EBin", [operator, a, b]) => { global_name(operator)?; expression(a, bound)?; expression(b, bound)?; },
        ("ECon", [ctor, args]) => { global_name(ctor)?; for arg in unspine(args, "EArg", "EArgsEnd")? { expression(arg, bound)?; } },
        ("ETuple" | "EList" | "ERange" | "EMap", [args]) => {
            let arguments = unspine_or_flat(args, "EArg", "EArgsEnd")?;
            let tag = parts(value)?.0;
            if tag == "ERange" && !matches!(arguments.len(), 2 | 3) { return Err(err("invalid range arity")); }
            if tag == "EMap" && arguments.len() % 2 != 0 { return Err(err("invalid map arity")); }
            for arg in arguments { expression(arg, bound)?; }
        },
        ("ECase", [subject, alternatives]) => {
            expression(subject, bound)?;
            let items = array(alternatives)?;
            if matches!(items.first(), Some(J::Str(s)) if s == "EAlt" || s == "EAltsEnd") {
                let mut cursor = alternatives;
                loop {
                    match parts(cursor)? {
                        ("EAltsEnd", []) => break,
                        ("EAlt", [pat, body, rest]) => {
                            let mut locals = BTreeSet::new(); pattern(pat, &mut locals)?;
                            locals.extend(bound.iter().cloned()); expression(body, &locals)?; cursor = rest;
                        },
                        _ => return Err(err("invalid case alternatives")),
                    }
                }
            } else {
                for alt in items {
                    match parts(alt)? {
                        ("EAlt", [pat, body]) => {
                            let mut locals = BTreeSet::new(); pattern(pat, &mut locals)?;
                            locals.extend(bound.iter().cloned()); expression(body, &locals)?;
                        },
                        _ => return Err(err("invalid case alternatives")),
                    }
                }
            }
        },
        ("ELet", [bindings, body]) => {
            let mut scope = bound.clone();
            let items = array(bindings)?;
            if matches!(items.first(), Some(J::Str(s)) if s == "EBinding" || s == "EBindingsEnd") {
                let mut cursor = bindings;
                loop {
                    match parts(cursor)? {
                        ("EBindingsEnd", []) => break,
                        ("EBinding", [label, value, rest]) => { expression(value, &scope)?; scope.insert(local(text(label)?)?.into()); cursor = rest; },
                        _ => return Err(err("invalid let binding")),
                    }
                }
            } else {
                for row in items {
                    match parts(row)? {
                        ("EBinding", [label, value]) => { expression(value, &scope)?; scope.insert(local(text(label)?)?.into()); },
                        _ => return Err(err("invalid let binding")),
                    }
                }
            }
            expression(body, &scope)?;
        },
        ("ELocalGroup" | "ELetRec", [bindings, body]) => {
            let scope = local_group(bindings, bound, parts(value)?.0 == "ELetRec")?;
            expression(body, &scope)?;
        },
        ("EProject", [value, label]) => { expression(value, bound)?; local(text(label)?)?; },
        ("ERecord", [ctor, fields]) => {
            if let Some((base, updates)) = record_update(fields)? {
                if text(ctor)? != "" { global_name(ctor)?; }
                expression(base, bound)?;
                for (_, rhs) in updates { expression(rhs, bound)?; }
                return Ok(());
            }
            global_name(ctor)?;
            let items = array(fields)?;
            let mut seen = BTreeSet::new();
            if matches!(items.first(), Some(J::Str(s)) if s == "ERecordField" || s == "EArgsEnd") {
                let mut cursor = fields;
                loop {
                    match parts(cursor)? {
                        ("EArgsEnd", []) => break,
                        ("ERecordField", [label, value, rest]) => {
                            let label = local(text(label)?)?;
                            if !seen.insert(label) { return Err(err("duplicate record field")); }
                            expression(value, bound)?; cursor = rest;
                        },
                        _ => return Err(err("invalid record field")),
                    }
                }
            } else {
                for row in items {
                    match parts(row)? {
                        ("ERecordField", [label, value]) => {
                            let label = local(text(label)?)?;
                            if !seen.insert(label) { return Err(err("duplicate record field")); }
                            expression(value, bound)?;
                        },
                        _ => return Err(err("invalid record field")),
                    }
                }
            }
        },
        ("EFamilyCon", [fallback, candidate, args]) => {
            vector_pair(fallback, candidate)?;
            for arg in unspine(args, "EArg", "EArgsEnd")? { expression(arg, bound)?; }
        },
        _ => return Err(err("unsupported or malformed expression node")),
    }
    Ok(())
}
#[crate::grows_stack]
fn local_group(value: &J, outer: &BTreeSet<String>, recursive: bool) -> R<BTreeSet<String>> {
    let mut scope = outer.clone();
    let items = array(value)?;
    let legacy = matches!(
        items.first(),
        Some(J::Str(s)) if matches!(s.as_str(), "ELocalEnd" | "ELocalStrict" | "ELocalMemo" | "ELocalSignature")
    );
    if legacy {
        if recursive {
            let mut cursor = value;
            let mut declared = BTreeSet::new();
            loop {
                match parts(cursor)? {
                    ("ELocalEnd", []) => break,
                    ("ELocalStrict", [pat, _, rest]) => { let mut names = BTreeSet::new(); pattern(pat, &mut names)?; for n in names { if !declared.insert(n.clone()) { return Err(err("duplicate recursive binding")); } scope.insert(n); } cursor = rest; },
                    ("ELocalMemo", [label, _, rest]) => { let n = local(text(label)?)?; if !declared.insert(n.into()) { return Err(err("duplicate recursive memo binding")); } scope.insert(n.into()); cursor = rest; },
                    ("ELocalSignature", [_, _, rest]) => cursor = rest,
                    _ => return Err(err("invalid recursive local group")),
                }
            }
        }
        let mut cursor = value;
        let mut signatures = BTreeSet::new();
        loop {
            match parts(cursor)? {
                ("ELocalEnd", []) => break,
                ("ELocalStrict", [pat, value, rest]) => { expression(value, &scope)?; let mut names = BTreeSet::new(); pattern(pat, &mut names)?; scope.extend(names); cursor = rest; },
                ("ELocalMemo", [label, value, rest]) => { expression(value, &scope)?; scope.insert(local(text(label)?)?.into()); cursor = rest; },
                ("ELocalSignature", [label, ty, rest]) => { if !signatures.insert(local(text(label)?)?) { return Err(err("duplicate local signature")); } type_syntax(ty)?; cursor = rest; },
                _ => return Err(err("invalid local group")),
            }
        }
        if signatures.iter().any(|n| !scope.contains(*n)) { return Err(err("orphan local signature")); }
        return Ok(scope);
    }
    if recursive {
        let mut declared = BTreeSet::new();
        for row in items {
            match parts(row)? {
                ("ELocalStrict", [pat, _]) => { let mut names = BTreeSet::new(); pattern(pat, &mut names)?; for n in names { if !declared.insert(n.clone()) { return Err(err("duplicate recursive binding")); } scope.insert(n); } },
                ("ELocalMemo", [label, _]) => { let n = local(text(label)?)?; if !declared.insert(n.into()) { return Err(err("duplicate recursive memo binding")); } scope.insert(n.into()); },
                ("ELocalSignature", [_, _]) => {},
                _ => return Err(err("invalid recursive local group")),
            }
        }
    }
    if !recursive {
        for row in items {
            if let ("ELocalMemo", [label, _]) = parts(row)? {
                scope.insert(local(text(label)?)?.into());
            }
        }
    }
    let mut signatures = BTreeSet::new();
    let mut memo_bodies = Vec::new();
    for row in items {
        match parts(row)? {
            ("ELocalStrict", [pat, value]) => { expression(value, &scope)?; let mut names = BTreeSet::new(); pattern(pat, &mut names)?; scope.extend(names); },
            ("ELocalMemo", [_, value]) => memo_bodies.push(value),
            ("ELocalSignature", [label, ty]) => { if !signatures.insert(local(text(label)?)?) { return Err(err("duplicate local signature")); } type_syntax(ty)?; },
            _ => return Err(err("invalid local group")),
        }
    }
    for body in memo_bodies { expression(body, &scope)?; }
    if signatures.iter().any(|n| !scope.contains(*n)) { return Err(err("orphan local signature")); }
    Ok(scope)
}
fn clauses(value: &J, outer: &BTreeSet<String>) -> R<()> {
    let rows = array(value)?;
    if rows.is_empty() { return Err(err("function has no clauses")); }
    for clause in rows {
        let [pats, body] = array(clause)? else { return Err(err("invalid clause arity")) };
        expression(body, &patterns(pats, outer)?)?;
    }
    Ok(())
}
#[crate::grows_stack]
fn law(value: &J, outer: &BTreeSet<String>) -> R<()> {
    match parts(value)? {
        ("LawForall", [params, body]) => {
            params_syntax(params)?;
            if array(params)?.is_empty() { return Err(err("empty law quantifier")); }
            law(body, outer)?;
        },
        ("LawUsing", [bounds, body]) => {
            let mut scope = outer.clone();
            for bound in array(bounds)? {
                if let ("OClass", [J::Str(label), ..]) = parts(bound)? {
                    if !scope.insert(local(label)?.into()) { return Err(err("duplicate law context binder")); }
                }
            }
            types::bounds_syntax(bounds)?;
            law(body, &scope)?;
        },
        ("LawArrow", [label, domain, body]) => {
            type_syntax(domain)?;
            let mut scope = outer.clone();
            if !matches!(label, J::Null) { scope.insert(local(text(label)?)?.into()); }
            law(body, &scope)?;
        },
        ("LawEquation", [a, b]) => { expression(a, outer)?; expression(b, outer)?; },
        _ => return Err(err("unsupported or malformed law")),
    }
    Ok(())
}

#[derive(Default)]
struct Declarations {
    names: BTreeSet<(String, String)>,
    functions: BTreeSet<String>,
    markers: BTreeSet<String>,
    sig_binders: BTreeMap<String, BTreeSet<String>>,
}
#[crate::grows_stack]
fn declarations(value: &J, home: &str, scope: Option<&str>, state: &mut Declarations) -> R<()> {
    let nested = scope.is_some();
    if !nested {
        for row in array(value)? {
            collect_wire_constraint_binders(row, &mut state.sig_binders)?;
        }
    }
    let empty_binders = BTreeSet::new();
    for row in array(value)? {
        let (tag, fields) = parts(row)?;
        if !nested && headers::is_header(tag) {
            let mut defined = Vec::new();
            headers::header_syntax(row, home, &mut defined)?;
            for (namespace, identity) in defined {
                if !state.names.insert((namespace.into(), identity)) { return Err(err("duplicate declaration")); }
            }
            continue;
        }
        let member = match (tag, fields) {
            ("DMutator", [member]) => member,
            ("DSig" | "DFun" | "DLaw", [member, _]) => member,
            ("DMethod" | "DClass", [member, _, _]) => member,
            ("DInstance", [_, member, _, _, _]) => member,
            _ => return Err(err("unsupported or malformed declaration")),
        };
        let member = text(member)?;
        let identity = if nested && !member.starts_with("i.") { local(member)?.to_string() } else { let id = raw(member)?; owned(home, &id)?; id };
        if !state.names.insert((tag.into(), identity.clone())) { return Err(err("duplicate declaration")); }
        let namespace = match tag {
            "DClass" => Some("type-definition"),
            "DFun" | "DInstance" => Some("value-definition"),
            _ => None,
        };
        if let Some(namespace) = namespace {
            if !state.names.insert((namespace.into(), identity.clone())) { return Err(err("duplicate defining identity")); }
        }
        match (tag, fields) {
            ("DSig", [_, annotation]) if nested => type_syntax(annotation)?,
            ("DFun", [_, body]) => {
                let outer = if nested { &empty_binders } else { state.sig_binders.get(&identity).unwrap_or(&empty_binders) };
                clauses(body, outer)?;
                if !nested { state.functions.insert(identity); }
            },
            ("DLaw", [_, proposition]) if nested => law(proposition, &BTreeSet::new())?,
            ("DMutator", [_]) if !nested => { state.markers.insert(identity); },
            ("DMethod", [label, symbol, annotation]) if nested => {
                let label = local(text(label)?)?;
                let id = raw(text(symbol)?)?;
                if id != format!("{}.{}", scope.unwrap(), label) { return Err(err("method identity differs from its defining class slot")); }
                type_syntax(annotation)?;
            },
            ("DClass", [_, params, members]) => { params_syntax(params)?; declarations(members, home, Some(&identity), &mut Declarations::default())?; },
            ("DInstance", [flag, _, params, target, members]) => { boolean(flag)?; params_syntax(params)?; type_syntax(target)?; declarations(members, home, Some(&identity), &mut Declarations::default())?; },
            _ => return Err(err("declaration not valid in this scope")),
        }
    }
    Ok(())
}

/// Called by the real `.cinchif` parser, before any interface is admitted.
/// Structural validity is deliberately not a claim that a body typechecks:
/// the consuming compiler must re-elaborate and compare its actual schemes.
pub(crate) fn validate_native_module(table: &J, module: &str, source_hash: &str) -> R<()> {
    let fields = object(table, &TABLE_KEYS)?;
    if fields["schema"] != J::Num(SCHEMA) || text(&fields["module"])? != module || text(&fields["source_hash"])? != source_hash {
        return Err(err("schema, defining module, or source hash mismatch"));
    }
    let mut state = Declarations::default();
    declarations(&fields["declarations"], module, None, &mut state)?;
    let rows = array(&fields["declarations"])?;
    let mut commitments = BTreeMap::new();
    for row in rows {
        if let ("DTransparent", [def, digest]) = parts(row)? {
            if commitments.insert(text(def)?, text(digest)?).is_some() {
                return Err(err("duplicate specification helper"));
            }
        }
    }
    if !commitments.is_empty() {
        for row in rows {
            let ("DFun", [def, _]) = parts(row)? else { continue };
            if let Some(digest) = commitments.remove(text(def)?) {
                if interface::content_hash(&row.to_canonical_string()) != digest {
                    return Err(err(&format!("specification helper `{}` differs from its contract", raw(text(def)?)?)));
                }
            }
        }
        if !commitments.is_empty() { return Err(err("missing specification helper body")); }
    }
    let mut unsupported = BTreeSet::new();
    for identity in array(&fields["unsupported"])? {
        let identity = text(identity)?;
        owned(module, identity)?;
        if !unsupported.insert(identity) { return Err(err("duplicate unsupported identity")); }
    }
    let mut headers = BTreeSet::new();
    for label in array(&fields["unsupported_headers"])? {
        if !headers.insert(text(label)?) { return Err(err("duplicate unsupported header")); }
    }
    let mut bindings = BTreeSet::new();
    let mut marked = BTreeSet::new();
    for row in array(&fields["bindings"])? {
        let fields = object(row, &["identity", "resolved", "mutator"])?;
        let identity = text(&fields["identity"])?;
        owned(module, identity)?;
        if !bindings.insert(identity.to_string()) || unsupported.contains(identity) || !state.functions.contains(identity) {
            return Err(err("duplicate, unsupported, or bodyless native binding"));
        }
        interface::native_resolved_from_json(&fields["resolved"]).map_err(|error| err(&error.to_string()))?;
        if boolean(&fields["mutator"])? { marked.insert(identity.to_string()); }
    }
    if marked != state.markers { return Err(err("mutator marker differs from binding contract")); }
    if state.functions != bindings { return Err(err("native function lacks its actual checked scheme")); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::LazyLock;

    static INTERFACES: LazyLock<Vec<crate::interface::Iface>> = LazyLock::new(|| {
        crate::driver::check_sources_ifaces(
            crate::cinch_corpus::source("src_native_wire", "interfaces"),
            "<native-wire-contract-test>",
        ).expect("real checked native declarations").1
    });
    fn iface(module: &str) -> &'static crate::interface::Iface {
        INTERFACES.iter().find(|i| i.module == module).expect("real defining interface")
    }
    fn table(module: &str) -> J {
        iface(module).exports.extra.get("native_module").expect("production exporter table").clone()
    }
    fn rows(table: &J, key: &str) -> Vec<J> {
        let J::Obj(table) = table else { panic!("module table") };
        array(&table[key]).unwrap().to_vec()
    }

    #[test]
    fn native_wire_actual_nonzero_decision_bodies_roundtrip() {
        let original = iface("data/non-zero");
        let decoded = crate::interface::Iface::from_json(&original.to_json()).expect("independent decision artifact parser");
        assert_eq!(decoded.exports.extra["native_module"], original.exports.extra["native_module"]);
        let native = table("data/non-zero");
        let declarations = rows(&native, "declarations");
        let bindings = rows(&native, "bindings");
        for expected in ["data/non-zero.non-zero", "data/non-zero.nat"] {
            assert!(declarations.iter().any(|row| matches!(parts(row), Ok(("DFun", [J::Str(identity), _])) if raw(identity).as_deref() == Ok(expected))),
                "missing actual checked decision body {expected}: {native:?}");
            assert!(bindings.iter().any(|row| matches!(row, J::Obj(fields) if fields.get("identity") == Some(&J::from(expected)))),
                "missing complete actual decision binding {expected}");
        }
        #[crate::grows_stack]
        fn references(value: &J, identity: &str) -> bool {
            match value {
                J::Arr(fields) => matches!(fields.as_slice(), [J::Str(tag), J::Str(name), _] if matches!(tag.as_str(), "PCon" | "ECon") && name == identity)
                    || fields.iter().any(|field| references(field, identity)),
                J::Obj(fields) => fields.values().any(|field| references(field, identity)),
                _ => false,
            }
        }
        assert!(references(&native, "b.Yes"));
        assert!(references(&native, "b.No"));
        assert!(!references(&native, "b.Dec.Yes"));
        assert!(!references(&native, "b.Dec.No"));
        validate_native_module(&native, "data/non-zero", &original.source_hash).unwrap();
        assert!(global_name(&J::from("b.Dec.Forged")).is_err());
        assert!(expression(&node("ECon", ["NonZero".into(), node("EArgsEnd", [])]), &BTreeSet::new()).is_err());
    }

    #[test]
    fn native_wire_actual_property_and_mutate_tables_roundtrip() {
        for module in ["effect/test/property", "effect/test/mutate", "main"] {
            let original = iface(module);
            let decoded = crate::interface::Iface::from_json(&original.to_json()).expect("independent artifact parser");
            assert_eq!(decoded.exports.extra["native_module"], original.exports.extra["native_module"]);
            assert_eq!(decoded.iface_hash(), original.iface_hash());
            validate_native_module(&table(module), module, &original.source_hash).unwrap();
        }
        let property = table("effect/test/property");
        let declarations = rows(&property, "declarations");
        assert!(declarations.iter().any(|d| matches!(parts(d), Ok(("DClass", [J::Str(id), _, _])) if raw(id).as_deref() == Ok("effect/test/property.MutateValue"))));
        assert!(declarations.iter().any(|d| matches!(parts(d), Ok(("DInstance", _)))));
        assert!(rows(&property, "bindings").iter().any(|b| matches!(b, J::Obj(fields) if fields["identity"] == J::from("effect/test/property.perturb-finite"))));
        let mutate = table("effect/test/mutate");
        let bindings = rows(&mutate, "bindings");
        for plugin in ["default-mutators", "swap-non-comm", "rebracket-non-assoc", "duplicate-non-idempotent", "flip-comparison", "flip-boolean-branch"] {
            assert!(bindings.iter().any(|b| matches!(b, J::Obj(fields) if fields["identity"] == J::from(format!("effect/test/mutate.{plugin}")) && fields["mutator"] == J::Bool(true))), "{plugin} must carry its actual checked body and scheme");
        }
        assert!(bindings.iter().any(|b| matches!(b, J::Obj(fields) if fields["identity"] == J::from("effect/test/mutate.values"))));
        let local = iface("main");
        assert!(!local.exports.values.iter().any(|v| v.name == "helper"));
        assert!(!local.exports.types.iter().any(|t| t.name == "Hidden"));
        let private_declarations = rows(&table("main"), "declarations");
        assert!(private_declarations.iter().any(|d| matches!(parts(d), Ok(("DData", [J::Str(id), ..])) if raw(id).as_deref() == Ok("main.Hidden"))));
        assert!(private_declarations.iter().any(|d| matches!(parts(d), Ok(("DFun", [J::Str(id), _])) if raw(id).as_deref() == Ok("main.helper"))));
    }

    /// Every module whose headers were all recorded rebuilds from its table
    /// and provenance, consuming exactly the recorded spans, with its
    /// declarations in source order.
    #[test]
    fn native_wire_header_modules_rebuild_from_the_base_closure() {
        #[crate::grows_stack]
        fn start(decl: &Decl) -> (u32, u32) {
            let span = match decl {
                Decl::Attributed { inner, .. } => return start(inner),
                Decl::ValueSig { span, .. } => *span,
                Decl::Data(d) => d.span,
                Decl::Codata(d) => d.span,
                Decl::TypeAlias(d) => d.span,
                Decl::OpaqueType(d) => d.span,
                Decl::Effect(d) => d.span,
                Decl::Import(d) => d.span,
                Decl::Export(d) => d.span,
                Decl::Fixity(d) => d.span,
                Decl::Signature(d) => d.span,
                Decl::Instance(d) => d.span,
                Decl::Resolve(d) => d.span,
                Decl::Prim(d) => d.span,
                Decl::Equation { eq, .. } => eq.span,
                Decl::Prop(d) => d.span,
                Decl::TypeFamily(d) => d.span,
                Decl::TypeInstance(d) => d.span,
                Decl::OpenData(d) => d.span,
                Decl::Extend(d) => d.span,
                Decl::Meta(d) => d.span(),
                Decl::Foreign(d) => d.span,
                _ => panic!("not a header declaration"),
            };
            (span.line(), span.col())
        }
        let mut rebuilt = Vec::new();
        for iface in INTERFACES.iter() {
            let table = iface.exports.extra.get("native_module").expect("native table");
            let provenance = iface.provenance.as_ref().expect("every checked module records provenance");
            let complete = rows(table, "unsupported_headers").is_empty();
            match decode_module(table, provenance, None) {
                Ok(header) => {
                    assert!(complete, "{} decoded despite unsupported headers", iface.module);
                    assert_eq!(header.module.name.text, iface.module);
                    let header_rows = rows(table, "declarations").iter()
                        .filter(|row| parts(row).is_ok_and(|(tag, _)| headers::is_header(tag) && tag != "DModule"))
                        .count();
                    assert_eq!(header.module.imports.len() + header.module.decls.len(), header_rows, "{} rebuilds every header row", iface.module);
                    let positions = header.module.decls.iter().map(start).collect::<BTreeSet<_>>();
                    assert!(header.module.decls.len() < 2 || positions.len() > 1, "{} keeps its recorded positions", iface.module);
                    rebuilt.push(header);
                }
                Err(error) => assert!(!complete, "{} has every header but failed to decode: {error}", iface.module),
            }
        }
        assert!(rebuilt.iter().any(|header| header.module.name.text == "data/non-zero"), "data/non-zero headers are all supported");
        assert!(rebuilt.iter().any(|header| header.module.name.text == "prim/machine"),
            "signed division and remainder must keep their negated preconditions");
        let misplaced = rebuilt.iter()
            .filter(|header| header.module.name.text != "main" && !(header.file.starts_with("cinch/stdlib/") && header.file.ends_with(".cinch")))
            .map(|header| format!("{} at {}", header.module.name.text, header.file))
            .collect::<Vec<_>>();
        assert!(misplaced.is_empty(), "base modules name their package path: {misplaced:?}");
    }

    #[test]
    fn native_wire_base_contracts_keep_checked_alias_bounds_and_borrow_indices() {
        for name in crate::base_artifact::base_module_names() {
            let module = iface(&name);
            for value in &module.exports.values {
                assert!(value.resolved.is_some(), "{}: {} has no resolved scheme", value.symbol, value.scheme);
            }
        }
        let scheme = |module: &str, name: &str| {
            let value = iface(module).exports.values.iter().find(|v| v.name == name).unwrap();
            value.resolved.as_ref().unwrap_or_else(|| panic!("{module}.{name}: {}", value.scheme)).scheme.as_str()
        };
        let rem = scheme("data/nat", "rem");
        assert!(rem.contains("algebra/arithmetic.NonZero Nat") && rem.contains("cinch-result < d"), "{rem}");
        let get = scheme("data/bytes", "get");
        assert!(get.contains("b.bytesLen b") && get.contains("algebra/arithmetic.InRange 0) 255) Nat"), "{get}");
        for (name, carrier, limit) in [
            ("f32-to-i32", "F32", "2147483520"),
            ("f64-to-i32", "F64", "2147483647"),
            ("f64-to-i64", "F64", "9223372036854774784"),
            ("f64-to-u32", "F64", "4294967295"),
        ] {
            let range = scheme("data/machine", name);
            assert!(range.contains("algebra/arithmetic.InRange") && range.contains(carrier)
                && range.contains(limit), "{name}: {range}");
        }
        let div = scheme("prim/machine", "raw-sdiv-i16");
        assert!(div.contains("Not") && div.contains("-32768") && div.contains("-1") && div.contains("/= 0"), "{div}");
        let stream = scheme("data/producer", "vec-stream");
        assert!(stream.contains("n: Nat") && stream.contains("region: Region")
            && stream.contains("Ref region") && stream.contains("Vec n"), "{stream}");
    }

    #[test]
    fn native_wire_sealed_equalities_keep_global_heads_and_type_arguments() {
        for (module, name, heads) in [
            ("data/bool", "not-not", &["data/bool.not", "== b"][..]),
            ("data/bool", "and-false-left", &["data/bool.and", "False"][..]),
            ("data/list", "head-cons", &["data/list.head", "data/core.Cons", "data/core.Some", "@(a)"][..]),
            ("data/result", "either-err", &["data/result.either", "data/core.Err", "(f err)"][..]),
        ] {
            let owner = iface(module);
            let value = owner.exports.values.iter().find(|v| v.name == name).unwrap();
            let contract = value.resolved.as_ref().unwrap_or_else(|| panic!("{module}.{name}: {}", value.scheme));
            assert!(heads.iter().all(|head| contract.scheme.contains(head)) && !contract.scheme.contains("$a"),
                "{}", contract.scheme);
            assert!(owner.sealed.iter().any(|fact| fact.name == value.symbol && fact.sealed && fact.kind == "proof"));
        }
    }

    #[test]
    fn native_wire_meta_order_cannot_be_changed_by_provenance() {
        let reflect = iface("data/reflect");
        let native = table("data/reflect");
        let mut provenance = reflect.provenance.clone().unwrap();
        let J::Obj(fields) = &mut provenance else { unreachable!() };
        let J::Arr(positions) = fields.get_mut("rows").unwrap() else { unreachable!() };
        let declarations = rows(&native, "declarations");
        let mut meta = declarations.iter().zip(positions.iter_mut())
            .filter(|(row, _)| matches!(parts(row), Ok(("DMeta", _))))
            .map(|(_, pos)| {
                let J::Arr(pos) = pos else { unreachable!() };
                &mut pos[0]
            });
        std::mem::swap(meta.next().unwrap(), meta.next().unwrap());
        assert!(matches!(decode_module(&native, &provenance, None),
            Err(e) if e.contains("meta declaration order")), "positions may not reorder meta declarations");
    }

    #[test]
    fn native_wire_rejects_untrusted_malformed_and_inconsistent_metadata() {
        let original = iface("main");
        let valid = table("main");
        assert!(validate_native_module(&valid, "other", &original.source_hash).is_err());
        assert!(validate_native_module(&valid, "main", "different-admitted-source").is_err());
        let J::Obj(mut missing_body) = valid.clone() else { unreachable!() };
        let J::Arr(declarations) = missing_body.get_mut("declarations").unwrap() else { unreachable!() };
        declarations.retain(|d| !matches!(parts(d), Ok(("DFun", [J::Str(id), _])) if raw(id).as_deref() == Ok("main.plugin")));
        assert!(validate_native_module(&J::Obj(missing_body), "main", &original.source_hash).is_err());
        let J::Obj(mut missing_marker) = valid.clone() else { unreachable!() };
        let J::Arr(declarations) = missing_marker.get_mut("declarations").unwrap() else { unreachable!() };
        declarations.retain(|d| !matches!(parts(d), Ok(("DMutator", _))));
        assert!(validate_native_module(&J::Obj(missing_marker), "main", &original.source_hash).is_err());
        let J::Obj(mut duplicate) = valid.clone() else { unreachable!() };
        let J::Arr(declarations) = duplicate.get_mut("declarations").unwrap() else { unreachable!() };
        declarations.push(declarations[0].clone());
        assert!(validate_native_module(&J::Obj(duplicate), "main", &original.source_hash).is_err());
        for malformed in [
            node("DFun", [interface::interface_global("main.untrusted").into(), J::Arr(vec![J::Arr(vec![J::Arr(vec![]), node("EVar", ["not-in-scope".into()])])])]),
            node("DData", [interface::interface_global("other.Hidden").into(), J::Arr(vec![]), J::Null, J::Arr(vec![])]),
            node("DSig", [interface::interface_global("main.bad").into(), J::Null, node("TFun", [node("TArgsEnd", []), node("TName", ["Int".into()])])]),
            node("DFun", [interface::interface_global("main.bad").into()]),
        ] {
            let J::Obj(mut bad) = valid.clone() else { unreachable!() };
            let J::Arr(declarations) = bad.get_mut("declarations").unwrap() else { unreachable!() };
            declarations.push(malformed);
            assert!(validate_native_module(&J::Obj(bad), "main", &original.source_hash).is_err());
        }
        let mut untrusted = original.clone();
        let J::Obj(metadata) = untrusted.exports.extra.get_mut("native_module").unwrap() else { unreachable!() };
        metadata.insert("source_hash".into(), "forged".into());
        assert!(crate::interface::Iface::from_json(&untrusted.to_json()).is_err());
    }

    #[test]
    fn native_wire_real_char_primitives_retain_source_and_proof_syntax() {
        let original = iface("data/char");
        let table = table("data/char");
        let declarations = rows(&table, "declarations");
        let unsupported = rows(&table, "unsupported");
        for member in ["to-u32", "raw-u32-to-char"] {
            let identity = format!("data/char.{member}");
            assert!(!unsupported.contains(&J::from(&identity)), "actual primitive is transportable: {identity}");
            let declaration = declarations.iter().find(|row| matches!(parts(row),
                Ok(("DPrim", [J::Str(symbol), _, _, _])) if raw(symbol).as_deref() == Ok(identity.as_str())))
                .expect("actual public and private primitive declarations");
            let ("DPrim", [_, annotation, spec, bodies]) = parts(declaration).unwrap() else { unreachable!() };
            type_syntax(annotation).unwrap();
            assert_eq!(spec, &J::Null, "the actual Char primitives have no separate spec expression");
            let bodies = array(bodies).unwrap();
            assert_eq!(bodies.len(), 1);
            let ("PrimBody", [family, fragment, unsafe_body, when, proof, uses, immarg]) = parts(&bodies[0]).unwrap() else { unreachable!() };
            assert_eq!(family, &J::from("llvm"));
            assert!(!text(fragment).unwrap().trim().is_empty());
            assert_eq!(unsafe_body, &J::Bool(false));
            assert!(array(when).unwrap().is_empty());
            assert!(array(uses).unwrap().is_empty());
            assert!(array(immarg).unwrap().is_empty());
            assert_eq!(proof, &node("RewriteTerm", [node("EVar", ["verify".into()])]));
            primitive_body(&bodies[0]).unwrap();
            if member == "to-u32" {
                let ("TDepArrow" | "TArrow", [.., result]) = parts(annotation).unwrap() else { panic!("source arrow") };
                let ("TRefine", [_, _, predicate]) = parts(result).unwrap() else { panic!("actual source refinement") };
                #[crate::grows_stack]
                fn mentions(value: &J, needle: &str) -> bool {
                    match value {
                        J::Str(text) => text.ends_with(needle),
                        J::Arr(items) => items.iter().any(|item| mentions(item, needle)),
                        _ => false,
                    }
                }
                assert!(mentions(predicate, "&&"), "the refinement keeps its conjunction: {predicate:?}");
            }
        }
        assert!(!original.exports.values.iter().any(|value| value.name == "raw-u32-to-char"));
        let decoded = crate::interface::Iface::from_json(&original.to_json()).expect("DPrim accepted by real interface admission");
        assert_eq!(decoded.exports.extra["native_module"], table);
        assert_eq!(decoded.iface_hash(), original.iface_hash());
    }

    #[test]
    fn native_wire_primitive_validation_does_not_grant_proof_word_authority() {
        let table = table("data/char");
        let declarations = rows(&table, "declarations");
        let declaration = declarations.iter().find(|row| matches!(parts(row), Ok(("DPrim", _)))).unwrap();
        let ("DPrim", [_, _, _, bodies]) = parts(declaration).unwrap() else { unreachable!() };
        let source = &array(bodies).unwrap()[0];
        for malformed in [
            node("PrimBody", ["llvm".into()]),
            {
                let J::Arr(mut fields) = source.clone() else { unreachable!() };
                fields[3] = J::Num(1);
                J::Arr(fields)
            },
            {
                let J::Arr(mut fields) = source.clone() else { unreachable!() };
                fields[5] = J::Bool(true);
                J::Arr(fields)
            },
            {
                let J::Arr(mut fields) = source.clone() else { unreachable!() };
                fields[6] = J::Arr(vec![J::Arr(vec!["data/char.forged".into(), node("TName", ["I64".into()])])]);
                J::Arr(fields)
            },
            {
                let J::Arr(mut fields) = source.clone() else { unreachable!() };
                fields[7] = J::Arr(vec![J::Num(0), J::Num(0)]);
                J::Arr(fields)
            },
        ] { assert!(primitive_body(&malformed).is_err()); }
        let proof_word = node("EVar", ["verify".into()]);
        assert!(proof_expression(&proof_word).is_ok(), "only syntax, not checked proof evidence");
        assert!(expression(&proof_word, &BTreeSet::new()).is_err(), "proof word is not an ordinary executable global");
        assert!(condition(&node("EApp", [node("EVar", ["verify".into()]), node("EVar", ["darwin".into()])])).is_err());
    }

    fn json_depth(value: &J) -> usize {
        let mut max_depth = 0;
        let mut stack = vec![(value, 0usize)];
        while let Some((cur, depth)) = stack.pop() {
            if depth > max_depth { max_depth = depth; }
            match cur {
                J::Arr(items) => { for child in items { stack.push((child, depth + 1)); } }
                J::Obj(fields) => { for child in fields.values() { stack.push((child, depth + 1)); } }
                _ => {}
            }
        }
        max_depth
    }

    #[test]
    fn native_wire_flattens_large_sequences_to_constant_json_depth() {
        let mut src = String::from(crate::cinch_corpus::source("src_native_wire", "native_wire_flattens_large_sequences_to_constant_json_depth"));
        for i in 0..500 {
            if i > 0 { src.push_str(", "); }
            src.push_str(&i.to_string());
        }
        src.push_str(crate::cinch_corpus::source("src_native_wire", "native_wire_flattens_large_sequences_to_constant_json_depth_2"));
        for i in 0..300 {
            src.push_str(&format!("    {i} -> {}\n", i + 1));
        }
        src.push_str(crate::cinch_corpus::source("src_native_wire", "native_wire_flattens_large_sequences_to_constant_json_depth_3"));
        for i in 0..300 {
            if i == 0 {
                src.push_str("    v0 = x\n");
            } else {
                src.push_str(&format!("    v{i} = v{}\n", i - 1));
            }
        }
        src.push_str("  in v299\n");

        let ifaces = crate::driver::check_sources_ifaces(&src, "<flat-sequence-test>")
            .expect("large sequences must typecheck").1;
        let main_iface = ifaces.iter().find(|i| i.module == "Main").expect("Main interface");
        let native = main_iface.exports.extra.get("native_module").expect("native_module table");
        validate_native_module(native, "Main", &main_iface.source_hash).expect("large sequences must validate");
        let depth = json_depth(native);
        assert!(depth < 32, "expected O(1) JSON depth for 500-element list / 300-arm case / 300-binding let, got {depth}");

        // Legacy right-nested cons-spine encodings remain accepted for backwards compatibility.
        let legacy_list = node("EList", [
            node("EArg", [node("ELitInt", ["1".into()]), node("EArg", [node("ELitInt", ["2".into()]), node("EArgsEnd", [])])]),
        ]);
        let legacy_case = node("ECase", [
            node("ELitInt", ["1".into()]),
            node("EAlt", [node("PLitInt", ["1".into()]), node("ELitInt", ["2".into()]), node("EAltsEnd", [])]),
        ]);
        let legacy_local = node("ELocalGroup", [
            node("ELocalStrict", [node("PVar", ["a".into()]), node("ELitInt", ["1".into()]), node("ELocalEnd", [])]),
            node("EVar", ["a".into()]),
        ]);
        let empty = BTreeSet::new();
        assert!(expression(&legacy_list, &empty).is_ok());
        assert!(expression(&legacy_case, &empty).is_ok());
        assert!(expression(&legacy_local, &empty).is_ok());
    }

    #[test]
    fn named_constraint_binders_encode_into_portable_bodies() {
        let src = crate::cinch_corpus::source("src_native_wire", "named_constraint_binders_encode_into_portable_bodies");
        let ifaces = crate::driver::check_sources_ifaces(src, "<constraint-binder-test>")
            .expect("named constraint binder must check").1;
        let main_iface = ifaces.iter().find(|i| i.module == "Main").expect("Main interface");
        let native = main_iface.exports.extra.get("native_module").expect("native_module table");
        validate_native_module(native, "Main", &main_iface.source_hash).expect("native_module must validate");
        let eqs = body_equations(main_iface, "read-line").expect("read-line must carry portable body");
        assert_eq!(eqs.len(), 1);
    }
}