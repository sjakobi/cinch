//! Declaration-group capabilities. Public spellings select a member of an
//! already possessed group; only opaque identities select its references.
use crate::ast::*;
use crate::{Error, Result};
use std::collections::HashMap;

#[crate::grows_stack]
fn binding_sites(decls: &mut [Decl], visit: &mut impl FnMut(&mut Name, &[RefKind])) {
    use RefKind::{Type, Value};
    for decl in decls {
        match decl {
            Decl::Attributed { inner, .. } => binding_sites(std::slice::from_mut(inner), visit),
            Decl::Module(m) => {
                visit(&mut m.name, &[Type]);
                binding_sites(&mut m.decls, visit);
            }
            Decl::ValueSig { name, .. } => visit(name, &[Value]),
            Decl::Equation { eq, .. } => visit(&mut std::sync::Arc::make_mut(eq).name, &[Value]),
            Decl::Data(data) => match &mut data.body {
                DataBody::Ctors(ctors) => {
                    visit(&mut data.name, &[Type]);
                    for ctor in ctors { visit(&mut ctor.name, &[Value]); }
                }
                DataBody::Record { ctor, .. } => {
                    if let Some(ctor_name) = ctor {
                        visit(&mut data.name, &[Type]);
                        visit(ctor_name, &[Value]);
                    } else {
                        visit(&mut data.name, &[Type, Value]);
                    }
                }
            },
            Decl::Codata(codata) => visit(&mut codata.name, &[Type]),
            Decl::TypeAlias(alias) => visit(&mut alias.name, &[Type]),
            Decl::OpenData(open) => {
                visit(&mut open.name, &[Type]);
                for ctor in &mut open.ctors { visit(&mut ctor.name, &[Value]); }
            }
            Decl::Extend(ext) => {
                for ctor in &mut ext.ctors { visit(&mut ctor.name, &[Value]); }
            }
            Decl::OpaqueType(opaque) => visit(&mut opaque.name, &[Type]),
            Decl::Prop(prop) => visit(&mut prop.name, &[Type, Value]),
            Decl::TypeFamily(tf) => visit(&mut tf.name, &[Type]),
            Decl::Foreign(foreign) => visit(&mut foreign.name, &[Value]),
            Decl::Static(st) => visit(&mut st.name, &[Value]),
            Decl::Prim(primitive) => visit(&mut primitive.name, &[Value]),
            Decl::Effect(effect) => {
                visit(&mut effect.name, &[RefKind::Effect]);
                for (name, _) in &mut effect.ops { visit(name, &[Value]); }
            }
            _ => {}
        }
    }
}

/// Bind a quotation's declarations before preparing its body or inserting
/// captured trees. Signatures/equations share a handle; record type and
/// constructor occupy two namespaces with the same public name.
pub(crate) fn bind_group(decls: &mut [Decl]) -> Vec<(RefKind, Name)> {
    let mut members: HashMap<(RefKind, String), Name> = HashMap::new();
    let mut old = HashMap::new();
    binding_sites(decls, &mut |name, kinds| {
        let binding = kinds.iter().find_map(|kind| members.get(&(*kind, name.text.clone())))
            .and_then(|name| name.declaration_binding()).cloned()
            .unwrap_or_else(LocalBinding::fresh);
        if let Some(previous) = name.declaration_binding() { old.insert(previous.clone(), binding.clone()); }
        *name = name.with_declaration_binding(binding);
        for kind in kinds { members.insert((*kind, name.text.clone()), name.clone()); }
    });
    remap_group(decls, &old);
    members.into_iter().map(|((kind, _), name)| (kind, name)).collect()
}

/// Each insertion or instantiation gets new owned handles. Captures of a
/// different group are absent from this map and keep their original owner.
pub(crate) fn freshen_group(decls: &mut [Decl]) {
    instantiate_group(decls);
}

fn instantiate_group(decls: &mut [Decl]) -> HashMap<LocalBinding, LocalBinding> {
    let mut mapping = HashMap::new();
    binding_sites(decls, &mut |name, _| {
        if let Some(binding) = name.declaration_binding() {
            mapping.entry(binding.clone()).or_insert_with(LocalBinding::fresh);
        }
    });
    remap_group(decls, &mapping);
    mapping
}

fn remap_group(decls: &mut [Decl], mapping: &HashMap<LocalBinding, LocalBinding>) {
    visit_names(decls, &mut |name, _| {
        if let Some(binding) = name.declaration_binding().and_then(|old| mapping.get(old)) {
            *name = name.with_declaration_binding(binding.clone());
        }
    });
}

pub(crate) fn rename_group(decls: &[Decl], source: &str, target: &str) -> Result<Vec<Decl>> {
    let mut decls = decls.to_vec();
    freshen_group(&mut decls);
    let mut selected = Vec::new();
    binding_sites(&mut decls, &mut |name, _| {
        if name.text == source {
            if let Some(binding) = name.declaration_binding() { selected.push(binding.clone()); }
        }
    });
    if selected.is_empty() {
        return Err(Error::plain(format!("`{source}` is not an owned member of this declaration group")));
    }
    visit_names(&mut decls, &mut |name, _| {
        if name.declaration_binding().is_some_and(|binding| selected.contains(binding)) {
            name.text = target.to_string();
        }
    });
    Ok(decls)
}

pub(crate) fn group_members(decls: &[Decl]) -> Vec<(RefKind, Name)> {
    let mut members = Vec::new();
    binding_sites(&mut decls.to_vec(), &mut |name, kinds| {
        if name.declaration_binding().is_some() {
            for kind in kinds { members.push((*kind, name.clone())); }
        }
    });
    members
}

/// Substitute an owned placeholder with members of another possessed group.
/// The resulting references retain the context's handles; composing both
/// groups before emit freshens their anchors and cross-references together.
pub(crate) fn link_group(source: &str, target: &str, context: &[Decl], template: &[Decl]) -> Result<Vec<Decl>> {
    let mut result = template.to_vec();
    let instantiated = instantiate_group(&mut result);
    let source_members: Vec<_> = group_members(&result).into_iter().filter(|(_, name)| name.text == source).collect();
    if source_members.is_empty() { return Err(Error::plain(format!("`{source}` is not an owned member of this declaration group"))); }
    let mut target_members = HashMap::new();
    for (kind, mut name) in group_members(context).into_iter().filter(|(_, name)| name.text == target) {
        // Context and template can share owned declarations. In that case
        // their targets must follow the copied anchors, rather than retain
        // handles belonging to the uninstantiated input group.
        if let Some(binding) = name.declaration_binding().and_then(|old| instantiated.get(old)) {
            name = name.with_declaration_binding(binding.clone());
        }
        if target_members.get(&kind).is_some_and(|previous: &Name| previous.declaration_binding() != name.declaration_binding()) {
            return Err(Error::plain(format!("ambiguous owned declaration member `{target}`")));
        }
        target_members.insert(kind, name);
    }
    let mut mapping = HashMap::new();
    let mut selected = Vec::new();
    for (kind, name) in source_members {
        let target = target_members.get(&kind).ok_or_else(|| Error::plain(format!("`{target}` has no owned {kind:?} member for `{source}`")))?;
        let binding = name.declaration_binding().unwrap().clone();
        selected.push(binding.clone());
        mapping.insert((binding, kind), target.clone());
    }
    let original = group_members(&result);
    remove_members(&mut result, &selected);
    visit_names(&mut result, &mut |name, kind| {
        let Some(binding) = name.declaration_binding() else { return };
        let destination = mapping.get(&(binding.clone(), kind)).or_else(|| {
            // Export names can denote a type without a value of that name.
            let mut candidates = mapping.iter().filter(|((old, _), _)| old == binding).map(|(_, name)| name);
            let only = candidates.next()?;
            if candidates.next().is_none() { Some(only) } else { None }
        });
        if let Some(destination) = destination {
            let mut replacement = destination.with_declaration_binding(destination.declaration_binding().unwrap().clone());
            replacement.span = name.span;
            *name = replacement;
        }
    });
    let remaining = group_members(&result);
    let removed: Vec<_> = original.iter().filter(|(_, old)| !remaining.iter().any(|(_, new)| new.declaration_binding() == old.declaration_binding()))
        .filter_map(|(_, name)| name.declaration_binding().cloned()).collect();
    let mut dangling = None;
    visit_names(&mut result, &mut |name, _| {
        if name.declaration_binding().is_some_and(|binding| removed.contains(binding)) {
            dangling = Some(Error::at(name.span, format!("linking `{source}` leaves an unbound owned member `{}`", name.text)));
        }
    });
    if let Some(error) = dangling { return Err(error); }
    Ok(result)
}

/// Replace an owned opaque type slot with an already captured source tree.
/// The slot grants authority only over its own references; names inside the
/// replacement retain the caller's scope, including private nominal types.
pub(crate) fn specialize_type(source: &str, replacement: &Type, template: &[Decl]) -> Result<Vec<Decl>> {
    let mut result = template.to_vec();
    let instantiated = instantiate_group(&mut result);
    let mut replacement = replacement.clone();
    remap_type(&mut replacement, &instantiated);
    #[crate::grows_stack]
    fn slots(decls: &[Decl], source: &str, found: &mut Vec<LocalBinding>) -> Result<()> {
        for decl in decls {
            match decl {
                Decl::Attributed { inner, .. } => slots(std::slice::from_ref(inner), source, found)?,
                Decl::OpaqueType(opaque) if opaque.name.text == source => {
                    if !opaque.params.is_empty() {
                        return Err(Error::at(opaque.span, "a declaration type slot must have no parameters"));
                    }
                    if let Some(binding) = opaque.name.declaration_binding() { found.push(binding.clone()); }
                }
                _ => {}
            }
        }
        Ok(())
    }
    let mut selected = Vec::new();
    slots(&result, source, &mut selected)?;
    if selected.is_empty() {
        return Err(Error::plain(format!("`{source}` is not an owned opaque type slot")));
    }
    remove_members(&mut result, &selected);
    for decl in &mut result {
        decl.visit_types_mut(&mut |ty| {
            if let Type::Con(path, _) = ty {
                if path.segments.last().and_then(Name::declaration_binding).is_some_and(|binding| selected.contains(binding)) {
                    *ty = replacement.clone();
                }
            }
        });
    }
    let mut dangling = None;
    visit_names(&mut result, &mut |name, _| {
        if name.declaration_binding().is_some_and(|binding| selected.contains(binding)) {
            dangling = Some(Error::at(name.span, "a specialized type slot cannot remain in a declaration name or export"));
        }
    });
    if let Some(error) = dangling { return Err(error); }
    Ok(result)
}

fn remap_type(ty: &mut Type, mapping: &HashMap<LocalBinding, LocalBinding>) {
    ty.visit_mut(&mut |node| type_node(node, &mut |name, _| {
        if let Some(binding) = name.declaration_binding().and_then(|old| mapping.get(old)) {
            *name = name.with_declaration_binding(binding.clone());
        }
    }));
}

#[crate::grows_stack]
fn remove_members(decls: &mut Vec<Decl>, selected: &[LocalBinding]) {
    let chosen = |name: &Name| name.declaration_binding().is_some_and(|binding| selected.contains(binding));
    decls.retain_mut(|declaration| {
        match declaration {
            Decl::Attributed { inner, .. } => {
                let mut nested = vec![(**inner).clone()];
                remove_members(&mut nested, selected);
                if let Some(declaration) = nested.pop() { **inner = declaration; true } else { false }
            }
            Decl::Module(m) => {
                if chosen(&m.name) { return false; }
                remove_members(&mut m.decls, selected);
                true
            }
            Decl::Data(data) => {
                if chosen(&data.name) { return false; }
                if let DataBody::Ctors(ctors) = &mut data.body {
                    ctors.retain(|ctor| !chosen(&ctor.name));
                }
                true
            }
            Decl::Codata(codata) => !chosen(&codata.name),
            Decl::TypeAlias(alias) => !chosen(&alias.name),
            Decl::OpenData(open) => {
                if chosen(&open.name) { return false; }
                open.ctors.retain(|ctor| !chosen(&ctor.name));
                true
            }
            Decl::Extend(ext) => {
                ext.ctors.retain(|ctor| !chosen(&ctor.name));
                true
            }
            Decl::OpaqueType(opaque) => !chosen(&opaque.name),
            Decl::Prop(prop) => !chosen(&prop.name),
            Decl::Foreign(foreign) => !chosen(&foreign.name),
            Decl::Static(st) => !chosen(&st.name),
            Decl::Prim(primitive) => !chosen(&primitive.name),
            Decl::Effect(effect) => {
                if chosen(&effect.name) { return false; }
                effect.ops.retain(|(name, _)| !chosen(name)); true
            }
            Decl::ValueSig { name, .. } => !chosen(name),
            Decl::Equation { eq, .. } => !chosen(&eq.name),
            _ => true,
        }
    });
}

// This walk changes no spelling unless its caller possesses that exact
// declaration handle. Field labels and ordinary binders grant no authority.
fn path(path: &mut ConPath, kind: RefKind, visit: &mut impl FnMut(&mut Name, RefKind)) {
    if let Some(name) = path.segments.last_mut() { visit(name, kind); }
}

#[crate::grows_stack]
fn type_node(ty: &mut Type, visit: &mut impl FnMut(&mut Name, RefKind)) {
    match ty {
        Type::Comp(row, _, _) => {
            for (label, _) in &mut row.labels { path(label, RefKind::Effect, visit); }
        }
        Type::Con(con, _) => path(con, RefKind::Type, visit),
        Type::Var(name, _) => visit(name, RefKind::Value),
        Type::Infix(_, ops, _) => for name in ops { visit(name, RefKind::Value); },
        Type::Constraint(obligations, _, _) => for obligation in obligations {
            match obligation {
                Oblig::Class(class) => path(&mut class.class, RefKind::Type, visit),
                Oblig::Preserves { method, .. } => visit(method, RefKind::Value),
                Oblig::Splice(tm, _) => term(tm, visit),
                Oblig::Pred(_) => {}
            }
        },
        Type::SpliceConstraint(tm, _, _) | Type::Splice(tm, _) => term(tm, visit),
        _ => {}
    }
}

pub(crate) fn visit_names(decls: &mut [Decl], visit: &mut impl FnMut(&mut Name, RefKind)) {
    for decl in decls {
        decl.visit_types_mut(&mut |ty| type_node(ty, visit));
        declaration(decl, visit);
    }
}

#[crate::grows_stack]
fn pattern(pat: &mut Pat, visit: &mut impl FnMut(&mut Name, RefKind)) {
    match pat {
        Pat::Con(con, pats, _) => {
            path(con, RefKind::Value, visit);
            for pat in pats { pattern(pat, visit); }
        }
        Pat::Record { con, fields, .. } => {
            path(con, RefKind::Value, visit);
            for f in fields {
                match f {
                    PatRecordField::Field(field, opt_pat) => match opt_pat {
                        Some(pat) => pattern(pat, visit),
                        None => visit(field, RefKind::Value),
                    },
                    PatRecordField::Splice(tm, _) => term(tm, visit),
                }
            }
        }
        Pat::As(_, pat, _) => pattern(pat, visit),
        Pat::Tuple(pats, _) | Pat::List(pats, _) => for pat in pats { pattern(pat, visit); },
        Pat::Cons(head, tail, _) => { pattern(head, visit); pattern(tail, visit); }
        Pat::Splice(tm, _) => term(tm, visit),
        Pat::Var(..) | Pat::Wild(..) | Pat::Int(..) | Pat::Str(..) | Pat::Sym(..) | Pat::Unit(..) => {}
    }
}

#[crate::grows_stack]
fn local(decl: &mut LocalDecl, visit: &mut impl FnMut(&mut Name, RefKind)) {
    match decl {
        LocalDecl::Sig { .. } => {}
        LocalDecl::Eq { pats, body, .. } => {
            for pat in pats { pattern(pat, visit); }
            term(body, visit);
        }
        LocalDecl::Bind { pat, body, .. } | LocalDecl::Lazy { pat, body, .. } => {
            pattern(pat, visit);
            term(body, visit);
        }
    }
}

#[crate::grows_stack]
fn statement(stmt: &mut DoStmt, visit: &mut impl FnMut(&mut Name, RefKind)) {
    match stmt {
        DoStmt::Bind { pat, term: body, .. } => { pattern(pat, visit); term(body, visit); }
        DoStmt::Using { pat, term: body, close, .. } => {
            pattern(pat, visit);
            term(body, visit);
            if let Some(close) = close { term(close, visit); }
        }
        DoStmt::Expr { term: body, .. } | DoStmt::Splice { body, .. } => term(body, visit),
        DoStmt::Let { decls, .. } => for decl in decls { local(decl, visit); },
    }
}

#[crate::grows_stack]
fn equation(eq: &mut Equation, visit: &mut impl FnMut(&mut Name, RefKind)) {
    visit(&mut eq.name, RefKind::Value);
    for pat in &mut eq.pats { pattern(pat, visit); }
    for decl in &mut eq.locals { local(decl, visit); }
    for expression in eq.terms_mut() { term(expression, visit); }
}

#[crate::grows_stack]
fn optic_segs(segs: &mut [OpticSeg], visit: &mut impl FnMut(&mut Name, RefKind)) {
    for seg in segs {
        if let OpticSeg::Ix(idx, _) = seg {
            term(idx, visit);
        }
    }
}

#[crate::grows_stack]
fn field_inits(fields: &mut [RecordFieldInit], visit: &mut impl FnMut(&mut Name, RefKind)) {
    for f in fields {
        match f {
            RecordFieldInit::Field { path, value, .. } => {
                optic_segs(path, visit);
                if let Some(v) = value {
                    term(v, visit);
                }
            }
            RecordFieldInit::Splice(tm, _) => term(tm, visit),
        }
    }
}

#[crate::grows_stack]
fn instance_decl(instance: &mut InstDecl, visit: &mut impl FnMut(&mut Name, RefKind)) {
    if let Some(name) = &mut instance.name {
        visit(name, RefKind::Value);
    }
    for eq in &mut instance.methods { equation(eq, visit); }
}

#[crate::grows_stack]
fn term(body: &mut Term, visit: &mut impl FnMut(&mut Name, RefKind)) {
    match body {
        Term::Var(var) => visit(&mut var.name, RefKind::Value),
        Term::Con(con) => path(con, RefKind::Value, visit),
        Term::App(head, args, _) => { term(head, visit); for arg in args { term(arg, visit); } }
        Term::Lam(pats, body, _) => { for pat in pats { pattern(pat, visit); } term(body, visit); }
        Term::Ann(body, _, _) | Term::Neg(body, _) | Term::Proj(body, _, _)
        | Term::CpsWrap(body, _) | Term::Quote { body, .. } | Term::Splice { body, .. }
        | Term::TypeApp(body, _, _) | Term::Forget { value: body, .. } => term(body, visit),
        Term::ProjSplice { base, field_expr, .. } => {
            term(base, visit);
            term(field_expr, visit);
        }
        Term::Optic(segs, _) => optic_segs(segs, visit),
        Term::Let(decls, body, _) | Term::Letrec(decls, body, _) => {
            for decl in decls { local(decl, visit); } term(body, visit);
        }
        Term::If { cond, then, els, .. } => { term(cond, visit); term(then, visit); term(els, visit); }
        Term::Case(scrutinee, alts, _) => {
            term(scrutinee, visit);
            for alt in alts {
                match alt {
                    Alt::Arm(arm) => {
                        pattern(&mut arm.pat, visit);
                        if let Some(guard) = &mut arm.guard { term(guard, visit); }
                        term(&mut arm.body, visit);
                    }
                    Alt::Splice(tm, _) => term(tm, visit),
                }
            }
        }
        Term::Narrow { value, witness, .. } => { term(value, visit); term(witness, visit); }
        Term::Infix(terms, ops, _) => {
            for name in ops { visit(name, RefKind::Value); }
            for body in terms { term(body, visit); }
        }
        Term::Tuple(terms, _) | Term::List(terms, _) => for body in terms { term(body, visit); },
        Term::Map(entries, _) => for (key, value) in entries { term(key, visit); term(value, visit); },
        Term::Range(start, step, end, _) => {
            term(start, visit); if let Some(step) = step { term(step, visit); } term(end, visit);
        }
        Term::Record { con, spread, fields, .. } => {
            if let Some(con) = con { path(con, RefKind::Value, visit); }
            if let Some(sp) = spread { term(sp, visit); }
            field_inits(fields, visit);
        }
        Term::Do { provider, stmts, .. } => {
            if let Some(p) = provider { path(p, RefKind::Type, visit); }
            for stmt in stmts { statement(stmt, visit); }
        }
        Term::Handle(body, handler, _) => { term(body, visit); term(handler, visit); }
        Term::TryCatch { body, arms, .. } => {
            term(body, visit);
            for arm in arms {
                if let Some(ty) = &mut arm.error_ty { type_node(ty, visit); }
                pattern(&mut arm.pat, visit);
                if let Some(guard) = &mut arm.guard { term(guard, visit); }
                term(&mut arm.body, visit);
            }
        }
        Term::Handler(handler) => {
            path(&mut handler.effect, RefKind::Effect, visit);
            if let Some((ret_pat, ret_body)) = &mut handler.ret_clause {
                pattern(ret_pat, visit);
                term(ret_body, visit);
            }
            for clause in &mut handler.clauses {
                visit(&mut clause.op, RefKind::Value);
                for pat in &mut clause.pats { pattern(pat, visit); }
                term(&mut clause.body, visit);
            }
        }
        Term::With { value, body, .. } => { term(value, visit); term(body, visit); }
        Term::WithRepr { ty, body, .. } => { type_node(ty, visit); term(body, visit); }
        Term::CapApply { head, supplies, .. } => {
            term(head, visit);
            for (_, value) in supplies {
                if let Some(t) = value.as_term_mut() { term(t, visit); }
                if let Some(ty) = value.as_type_mut() { type_node(ty, visit); }
            }
        }
        Term::QuoteBlock { body, .. } => match body {
            QuoteBody::Decls(decls) => for decl in decls { declaration(decl, visit); },
            QuoteBody::Type(ty) => type_node(ty, visit),
            QuoteBody::Instance(inst) => instance_decl(inst, visit),
            QuoteBody::Value(tm) => term(tm, visit),
        },
        Term::TableQuery { table, kind, .. } => {
            path(&mut table.path, RefKind::Type, visit);
            match kind {
                TableQueryKind::Keyed(fields) => field_inits(fields, visit),
                TableQueryKind::LatticeIndex(keys) => for k in keys { term(k, visit); },
            }
        }
        Term::MacroCall { path, args, .. } => {
            visit(&mut path.name, RefKind::Value);
            if let Some(names) = &mut args.lexical {
                for name in names { visit(name, RefKind::Value); }
            }
            if let Some(declarations) = &mut args.declarations {
                for (kind, name) in declarations { visit(name, *kind); }
            }
        }
        Term::Int(..) | Term::Float(..) | Term::Str(..) | Term::Bytes(..) | Term::Char(..) | Term::Sym(..) | Term::Unit(..)
        | Term::Hole(..) | Term::SeqOp(..) | Term::SpliceHole { .. } => {}
    }
}

#[crate::grows_stack]
fn declaration(decl: &mut Decl, visit: &mut impl FnMut(&mut Name, RefKind)) {
    match decl {
        Decl::Attributed { inner, .. } => declaration(inner, visit),
        Decl::Resolve(resolve) => {
            if let Some(name) = &mut resolve.name { visit(name, RefKind::Value); }
            for clause in &mut resolve.clauses {
                if let Some(name) = &mut clause.name { visit(name, RefKind::Value); }
                for eq in &mut clause.methods { equation(eq, visit); }
            }
        }
        Decl::Module(m) => {
            visit(&mut m.name, RefKind::Type);
            for d in &mut m.decls { declaration(d, visit); }
        }
        Decl::ValueSig { name, .. } => visit(name, RefKind::Value),
        Decl::Equation { eq, .. } => equation(std::sync::Arc::make_mut(eq), visit),
        Decl::Data(data) => match &mut data.body {
            DataBody::Ctors(ctors) => {
                visit(&mut data.name, RefKind::Type);
                for ctor in ctors { visit(&mut ctor.name, RefKind::Value); }
            }
            DataBody::Record { ctor, fields } => {
                visit(&mut data.name, RefKind::Type);
                if let Some(c) = ctor { visit(c, RefKind::Value); }
                for f in fields {
                    if let FieldDecl::Splice(tm, _) = f { term(tm, visit); }
                }
            }
        },
        Decl::Codata(codata) => {
            visit(&mut codata.name, RefKind::Type);
            for f in &mut codata.fields {
                if let FieldDecl::Splice(tm, _) = f { term(tm, visit); }
            }
        }
        Decl::TypeAlias(alias) => visit(&mut alias.name, RefKind::Type),
        Decl::OpenData(open) => {
            visit(&mut open.name, RefKind::Type);
            for ctor in &mut open.ctors { visit(&mut ctor.name, RefKind::Value); }
        }
        Decl::Extend(ext) => {
            path(&mut ext.target, RefKind::Type, visit);
            for ctor in &mut ext.ctors { visit(&mut ctor.name, RefKind::Value); }
        }
        Decl::Meta(meta) => match meta {
            MetaDecl::Table { fields, .. } => {
                for f in fields {
                    if let FieldDecl::Splice(tm, _) = f { term(tm, visit); }
                }
            }
            MetaDecl::Rule { body, .. } | MetaDecl::Lint { body, .. } | MetaDecl::Test { body, .. } => term(body, visit),
            MetaDecl::FnEq { eq } => equation(std::sync::Arc::make_mut(eq), visit),
            MetaDecl::Fact { table, payload, .. } => {
                path(&mut table.path, RefKind::Type, visit);
                match payload {
                    FactPayload::Row(fields) => field_inits(fields, visit),
                    FactPayload::LatticeCell { keys, value } => {
                        for k in keys { term(k, visit); }
                        term(value, visit);
                    }
                }
            }
            MetaDecl::UseMeta { args, .. } => for a in args { term(a, visit); },
            MetaDecl::Snapshot { options, source, .. } => {
                for (_, val) in options { term(val, visit); }
                if let Some(s) = source { term(s, visit); }
            }
            MetaDecl::Insert { table, rows, .. } => {
                term(table, visit);
                term(rows, visit);
            }
            MetaDecl::Lattice { .. } | MetaDecl::Attr { .. } | MetaDecl::FnSig { .. } => {}
        },
        Decl::Signature(signature) => {
            visit(&mut signature.name, RefKind::Type);
            for (name, _) in signature.methods.iter_mut().chain(&mut signature.laws) { visit(name, RefKind::Value); }
            for eq in &mut signature.defaults { equation(eq, visit); }
            for decl in &mut signature.member_decls { declaration(decl, visit); }
        }
        Decl::Instance(instance) => instance_decl(instance, visit),
        Decl::Foreign(foreign) => visit(&mut foreign.name, RefKind::Value),
        Decl::Static(st) => visit(&mut st.name, RefKind::Value),
        Decl::OpaqueType(opaque) => visit(&mut opaque.name, RefKind::Type),
        Decl::Prop(prop) => visit(&mut prop.name, RefKind::Type),
        Decl::TypeFamily(tf) => visit(&mut tf.name, RefKind::Type),
        Decl::TypeInstance(..) => {}
        Decl::Effect(effect) => {
            visit(&mut effect.name, RefKind::Effect);
            for (name, _) in &mut effect.ops { visit(name, RefKind::Value); }
        }
        Decl::Export(export) => for item in &mut export.items {
            match item {
                ExportItem::Name(name) => visit(name, RefKind::Value),
                ExportItem::Member(con) => path(con, RefKind::Value, visit),
                // `T (..)` names a type: its constructors are derived, so
                // only the type is a reference.
                ExportItem::Full(con) => path(con, RefKind::Type, visit),
                ExportItem::Module(_) => {}
            }
        },
        Decl::Fixity(fixity) => for name in &mut fixity.ops { visit(name, RefKind::Value); },
        Decl::Machine(machine) => {
            visit(&mut machine.name, RefKind::Type);
            term(&mut machine.init, visit);
            for a in &mut machine.actions { visit(a, RefKind::Value); }
            for s in &mut machine.symmetry { path(s, RefKind::Type, visit); }
            if let Some(obs) = &mut machine.observe { term(obs, visit); }
        }
        Decl::Prim(prim) => {
            visit(&mut prim.name, RefKind::Value);
            for body in &mut prim.bodies {
                for condition in &mut body.when { term(condition, visit); }
                if let Some(body) = &mut body.justify { term(body, visit); }
            }
        },
        Decl::Import(..) => {}
    }
}

#[cfg(test)]
mod owned_effect_tests {
    use super::*;

    #[test]
    fn effect_and_type_names_with_the_same_spelling_have_distinct_handles() {
        let span = Span::new(1, 1);
        let mut declarations = vec![
            Decl::Data(DataDecl { name: Name::new("Event", span), mult: None, opaque: false, params: vec![], kind: None, body: DataBody::Ctors(vec![]), deriving: vec![], span }),
            Decl::Effect(EffectDecl { name: Name::new("Event", span), params: vec![], param_kinds: vec![], ops: vec![], op_multishot: vec![], span }),
        ];
        let members = bind_group(&mut declarations);
        let datatype = members.iter().find(|(kind, _)| *kind == RefKind::Type).unwrap().1.declaration_binding().unwrap();
        let effect = members.iter().find(|(kind, _)| *kind == RefKind::Effect).unwrap().1.declaration_binding().unwrap();
        assert_ne!(datatype, effect);
        let renamed = rename_group(&declarations, "Event", "Renamed").unwrap();
        let members = group_members(&renamed);
        assert_eq!(members.len(), 2);
        assert!(members.iter().all(|(_, name)| name.text == "Renamed"));
        assert_ne!(members[0].1.declaration_binding(), members[1].1.declaration_binding());
    }
}
