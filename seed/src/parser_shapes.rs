//! Structural shape and effect declarations. Expand before name resolution
//! so generated code takes the same visibility, usage and effect checks as
//! hand-written projections and updates.
use super::*;
use crate::interface::{Iface, JsonValue as J};
use std::collections::{BTreeMap, HashMap, HashSet};

type Fields = Vec<(Name, Type)>;
type Shapes = BTreeMap<String, Fields>;
type Rows = BTreeMap<String, EffectRow>;

fn path(label: &str, sp: Span) -> ConPath {
    ConPath {
        segments: vec![Name::new(label, sp)],
    }
}
fn head(t: &Type) -> Option<&str> {
    match t {
        Type::Con(p, _) if p.segments.len() == 1 => Some(&p.segments[0].text),
        _ => None,
    }
}
fn application(label: &str, args: Vec<Type>, sp: Span) -> Type {
    args.into_iter()
        .fold(Type::Con(path(label, sp), sp), |h, x| {
            Type::App(Box::new(h), Box::new(x), sp)
        })
}
fn variable(label: &str, sp: Span) -> Term {
    Term::Var(VarPath {
        quals: vec![],
        name: Name::new(label, sp),
    })
}
fn var(label: &str, sp: Span) -> Type {
    Type::Var(Name::new(label, sp), sp)
}
fn binder(label: &str, sp: Span) -> TypeBinder {
    TypeBinder {
        name: Name::new(label, sp),
        ann: None,
        specificity: Specificity::Specified,
        slot: None,
    }
}
fn pattern(label: &str, sp: Span) -> Pat {
    Pat::Var(Name::new(label, sp), sp)
}
fn arrow(a: Type, b: Type, span: Span) -> Type {
    Type::Fun {
        arg: Box::new(a),
        mult: None,
        res: Box::new(b),
        span,
    }
}
fn field(label: &str, ty: Type, span: Span) -> FieldDecl {
    FieldDecl::Field(FieldItem {
        name: Name::new(label, span),
        ty,
        span,
        erased: false,
        attrs: vec![],
    })
}

#[crate::grows_stack]
fn expand_fields(fields: &Fields, shapes: &Shapes, stack: &mut Vec<String>) -> Result<Fields> {
    let mut result = vec![];
    for (n, ty) in fields {
        if n.text == ".." {
            let name = head(ty).unwrap_or("");
            if stack.iter().any(|k| k == name) {
                return Err(Error::at(n.span, "cyclic shape"));
            }
            let source = shapes
                .get(name)
                .ok_or_else(|| Error::at(n.span, format!("unknown shape {name}")))?;
            stack.push(name.into());
            result.extend(expand_fields(source, shapes, stack)?);
            stack.pop();
        } else {
            result.push((n.clone(), ty.clone()));
        }
    }
    let mut seen = std::collections::HashSet::new();
    for (n, _) in &result {
        if !seen.insert(&n.text) {
            return Err(Error::at(
                n.span,
                format!("duplicate shape field {}", n.text),
            ));
        }
    }
    Ok(result)
}

#[crate::grows_stack]
fn expand_row(row: &EffectRow, rows: &Rows, stack: &mut Vec<String>) -> Result<EffectRow> {
    let mut out = EffectRow {
        labels: vec![],
        label_tys: vec![],
        tails: row.tails.clone(),
        span: row.span,
    };
    for (i, (p, args)) in row.labels.iter().enumerate() {
        if let Some(key) = p.segments[0].text.strip_prefix("..") {
            if stack.iter().any(|k| k == key) {
                return Err(Error::at(p.span(), "cyclic effect alias"));
            }
            let nested = rows
                .get(key)
                .ok_or_else(|| Error::at(p.span(), format!("unknown effect alias {key}")))?;
            stack.push(key.into());
            let item = expand_row(nested, rows, stack)?;
            stack.pop();
            if !item.tails.is_empty() {
                return Err(Error::at(p.span(), "effect alias must be closed"));
            }
            out.labels.extend(item.labels);
            out.label_tys.extend(item.label_tys);
        } else {
            out.labels.push((p.clone(), args.clone()));
            out.label_tys.push(row.label_tys.get(i).cloned().flatten());
        }
    }
    Ok(out)
}

fn effects(t: &mut Type, rows: &Rows) -> Result<()> {
    match t {
        Type::Comp(row, _, _) => *row = expand_row(row, rows, &mut vec![])?,
        Type::App(h, value, sp) => {
            if let Some(row) = head(h).and_then(|k| rows.get(k)) {
                *t = Type::Comp(expand_row(row, rows, &mut vec![])?, value.clone(), *sp);
            }
        }
        _ => {}
    }
    Ok(())
}

#[derive(Clone)]
struct View {
    index: usize,
    labels: Vec<String>,
    key: String,
    update: bool,
}

fn shape(t: &Type, shapes: &Shapes) -> Result<Option<(Fields, Option<String>)>> {
    if let Type::Named(app, _) = t {
        if app.head.parts() == ["$shape"] {
            return Ok(Some((
                expand_fields(&app.fields, shapes, &mut vec![])?,
                app.rest.as_ref().map(|n| n.text.clone()),
            )));
        }
    }
    Ok(head(t)
        .and_then(|n| shapes.get(n))
        .map(|fields| (fields.clone(), None)))
}

fn signature(ty: &mut Type, shapes: &Shapes) -> Result<Vec<View>> {
    let mut views = Vec::new();
    let mut obligations = Vec::new();
    let (body, mut explicit) = match ty {
        Type::Forall(ps, body, _) => (body.as_mut(), Some(ps)),
        _ => (ty, None),
    };
    let mut current = &mut *body;
    let mut index = 0;
    while let Type::Fun { arg, res, .. } = current {
        if let Some((mut fields, tail)) = shape(arg, shapes)? {
            let sp = arg.span();
            fields.sort_by(|a, b| a.0.text.cmp(&b.0.text));
            let labels: Vec<_> = fields.iter().map(|(n, _)| n.text.clone()).collect();
            let key = labels.join("$");
            let row = format!("source${index}");
            let update = if let Some(rest) = tail {
                let Some((mut result, Some(name))) = shape(res, shapes)? else {
                    return Err(Error::at(sp, "open shape must preserve its row"));
                };
                result.sort_by(|a, b| a.0.text.cmp(&b.0.text));
                let same = fields.iter().zip(&result).all(|((x, a), (y, b))| {
                    x.text == y.text
                        && crate::type_expr::render(a, &mut Default::default()).ok()
                            == crate::type_expr::render(b, &mut Default::default()).ok()
                });
                if !same || result.len() != fields.len() || name != rest {
                    return Err(Error::at(sp, "open shape must preserve its row"));
                }
                **res = var(&row, sp);
                true
            } else {
                false
            };
            if let Some(ps) = &mut explicit {
                let mut p = binder(&row, sp);
                p.specificity = Specificity::Inferred;
                ps.insert(0, p);
            }
            **arg = var(&row, sp);
            let mut args = vec![var(&row, sp)];
            args.extend(fields.into_iter().map(|(_, ty)| ty));
            obligations.push(Oblig::Class(Constraint {
                name: None,
                class: path(&format!("View${key}"), sp),
                args,
                span: sp,
            }));
            views.push(View {
                labels,
                index,
                key,
                update,
            });
        }
        current = res;
        index += 1;
    }
    if !views.is_empty() {
        let sp = body.span();
        let old = std::mem::replace(body, Type::Unit(sp));
        *body = Type::Constraint(obligations, Box::new(old), sp);
    }
    Ok(views)
}

fn wrap(eq: &mut Equation, view: &View) {
    let sp = eq.span;
    // A point-free partial application already carries the constraint.
    let Some(pat) = eq.pats.get_mut(view.index) else {
        return;
    };
    let raw = format!("record${}", view.index);
    let formal = std::mem::replace(pat, pattern(&raw, sp));
    let old = std::mem::replace(&mut eq.body, Term::Unit(sp));
    eq.body = if view.update {
        Term::App(
            Box::new(variable(&format!("change${}", view.key), sp)),
            vec![
                Term::Lam(vec![formal], Box::new(old), sp),
                variable(&raw, sp),
            ],
            sp,
        )
    } else {
        let value = Term::App(
            Box::new(variable(&format!("view${}", view.key), sp)),
            vec![variable(&raw, sp)],
            sp,
        );
        Term::Let(
            vec![LocalDecl::Bind {
                pat: formal,
                body: value,
                span: sp,
            }],
            Box::new(old),
            sp,
        )
    };
}

fn project(labels: &[String], name: &str, sp: Span) -> Vec<RecordFieldInit> {
    labels
        .iter()
        .map(|label| RecordFieldInit::Field {
            path: vec![OpticSeg::Field(Name::new(label, sp))],
            value: Some(Term::Proj(
                Box::new(variable(name, sp)),
                Name::new(label, sp),
                sp,
            )),
            span: sp,
        })
        .collect()
}

fn generate(view: View, sp: Span, decls: &[Decl], out: &mut Vec<Decl>) {
    let labels = view.labels;
    let key = view.key;
    let class = format!("View${key}");
    let shape = format!("Shape${key}");
    let read = format!("view${key}");
    let write = format!("change${key}");
    let params: Vec<_> = (0..labels.len())
        .map(|i| binder(&format!("value{i}"), sp))
        .collect();
    let data_type = |data: &str, ps: &[TypeBinder]| {
        application(data, ps.iter().map(|p| var(&p.name.text, sp)).collect(), sp)
    };
    let result = data_type(&shape, &params);
    let mut methods = vec![(
        Name::new(&read, sp),
        arrow(var("record", sp), result.clone(), sp),
    )];
    if view.update {
        methods.push((
            Name::new(&write, sp),
            arrow(
                arrow(result.clone(), result, sp),
                arrow(var("record", sp), var("record", sp), sp),
                sp,
            ),
        ));
    }
    let mut ps = vec![binder("record", sp)];
    ps.extend(params.clone());
    let fields = labels
        .iter()
        .zip(&params)
        .map(|(n, p)| field(n, var(&p.name.text, sp), sp))
        .collect();
    let carrier = Decl::Data(DataDecl {
        name: Name::new(&shape, sp),
        params,
        mult: None,
        opaque: false,
        kind: None,
        body: DataBody::Record { ctor: None, fields },
        deriving: vec![],
        span: sp,
    });
    out.push(Decl::Signature(SigDecl {
        name: Name::new(&class, sp),
        params: ps,
        methods,
        type_members: vec![],
        member_decls: vec![],
        defaults: vec![],
        laws: vec![],
        span: sp,
    }));
    adapters(
        "",
        &key,
        view.update,
        sp,
        decls.iter().chain(std::iter::once(&carrier)),
        out,
    );
    out.push(carrier);
}

fn adapters<'a>(
    prefix: &str,
    key: &str,
    update: bool,
    sp: Span,
    records: impl Iterator<Item = &'a Decl>,
    out: &mut Vec<Decl>,
) {
    let labels: Vec<_> = key.split('$').map(str::to_string).collect();
    let class = format!("{prefix}View${key}");
    let shape = format!("{prefix}Shape${key}");
    let read = format!("view${key}");
    let write = format!("change${key}");
    let data_type = |data: &str, ps: &[TypeBinder]| {
        application(data, ps.iter().map(|p| var(&p.name.text, sp)).collect(), sp)
    };
    for d in records {
        let Decl::Data(data) = d else { continue };
        let DataBody::Record { ctor, fields } = &data.body else {
            continue;
        };
        if data.opaque || data.mult.is_some() {
            continue;
        }
        let Some(types) = labels
            .iter()
            .map(|label| {
                fields
                    .iter()
                    .filter_map(FieldDecl::as_field)
                    .find(|f| f.name.text == *label && !f.erased && f.attrs.is_empty())
                    .map(|f| f.ty.clone())
            })
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        let mut args = vec![data_type(&data.name.text, &data.params)];
        args.extend(types);
        let method = |name: &str, pats, body| Equation {
            name: Name::new(name, sp),
            pats,
            body,
            guard: None,
            locals: vec![],
            attrs: vec![],
            span: sp,
        };
        let read_body = || Term::Record {
            con: Some(path(&shape, sp)),
            spread: None,
            fields: project(&labels, "raw", sp),
            span: sp,
        };
        let mut methods = vec![method(&read, vec![pattern("raw", sp)], read_body())];
        if update {
            let changed = Term::App(Box::new(variable("transform", sp)), vec![read_body()], sp);
            let record = Term::Record {
                con: Some(path(&ctor.as_ref().unwrap_or(&data.name).text, sp)),
                spread: Some(Box::new(variable("raw", sp))),
                fields: project(&labels, "updated", sp),
                span: sp,
            };
            let body = Term::Let(
                vec![LocalDecl::Bind {
                    pat: pattern("updated", sp),
                    body: changed,
                    span: sp,
                }],
                Box::new(record),
                sp,
            );
            methods.push(method(
                &write,
                vec![pattern("transform", sp), pattern("raw", sp)],
                body,
            ));
        }
        out.push(Decl::Instance(InstDecl {
            resolve_ladder: None,
            resolve_rank: 0,
            named: false,
            name: Some(Name::new(
                format!("View${key}${prefix}{}", data.name.text),
                sp,
            )),
            params: data.params.iter().map(|p| p.name.clone()).collect(),
            forall_binders: vec![],
            ctx: vec![],
            target: application(&class, args, sp),
            methods,
            method_sigs: vec![],
            method_attrs: Vec::new(),
            repr_builders: vec![],
            repr_justifies: vec![],
            repr_specializes: vec![],
            span: sp,
        }));
    }
}

// Use only selected, unqualified source imports. Resolve the resulting
// projections as ordinary source in the caller's scope.
// Only visible record constructors supply field evidence. The checked
// interface carries labels and constructor field types separately.
fn package_record(t: &crate::interface::TypeExport, import: &Import) -> Option<Decl> {
    let sp = import.span;
    if t.kind != "record"
        || t.exposure != "full"
        || t.name.starts_with("Shape$")
        || selected(import, &t.name)? != t.name
    {
        return None;
    }
    let [ctor] = t.ctors.as_slice() else {
        return None;
    };
    if ctor.private || ctor.erased.iter().any(|e| *e) || ctor.fields.len() != t.fields.len() {
        return None;
    }
    let fields = t
        .fields
        .iter()
        .zip(&ctor.fields)
        .map(|(label, text)| Some(field(label, read_type(text, sp).ok()?, sp)))
        .collect::<Option<Vec<_>>>()?;
    Some(Decl::Data(DataDecl {
        name: Name::new(&t.name, sp),
        mult: None,
        kind: None,
        opaque: false,
        params: t.params.iter().map(|name| binder(name, sp)).collect(),
        body: DataBody::Record {
            ctor: Some(Name::new(&ctor.name, sp)),
            fields,
        },
        deriving: vec![],
        span: sp,
    }))
}

pub(crate) fn generated_name(name: &str) -> bool {
    ["Shape$", "View$", "view$", "change$"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

fn local_record(d: &Decl) -> bool {
    matches!(d, Decl::Data(data) if matches!(data.body, DataBody::Record { .. }) && !data.name.text.starts_with("Shape$"))
}

// Index the generated contracts once. The class's second method, when
// present, rebuilds the caller's record after a row-preserving update.
fn public_views<'a>(
    modules: &'a [Module],
    packages: &'a HashMap<String, Iface>,
) -> HashMap<&'a str, Vec<(&'a str, bool)>> {
    let mut views = HashMap::<_, Vec<_>>::new();
    for m in modules {
        if packages.contains_key(&m.name.text) {
            continue;
        }
        for d in &m.decls {
            let Decl::Signature(sig) = d else { continue };
            let Some(key) = sig.name.text.strip_prefix("View$") else {
                continue;
            };
            if public(&m.decls, &sig.name.text) {
                views
                    .entry(m.name.text.as_str())
                    .or_default()
                    .push((key, sig.methods.len() > 1));
            }
        }
    }
    for (name, pkg) in packages {
        for sig in &pkg.exports.signatures {
            let Some(key) = sig.name.strip_prefix("View$") else {
                continue;
            };
            if sig.exports.contains(&sig.name) {
                views
                    .entry(name.as_str())
                    .or_default()
                    .push((key, sig.methods.len() > 1));
            }
        }
    }
    views
}

pub(crate) fn imported_views(
    modules: &[Module],
    packages: &HashMap<String, Iface>,
) -> Option<Vec<Module>> {
    let mut expanded = None;
    let headers = public_views(modules, packages);
    for (i, m) in modules.iter().enumerate() {
        let mut added = vec![];
        for d in &m.decls {
            let Decl::Signature(sig) = d else { continue };
            let Some(key) = sig.name.text.strip_prefix("View$") else {
                continue;
            };
            for import in &m.imports {
                if import.alias.is_some() {
                    continue;
                }
                let path = import.path.parts().join("/");
                let Some(source) = modules
                    .iter()
                    .find(|other| other.name.text == path && !packages.contains_key(&path))
                else {
                    if let Some(pkg) = packages.get(&path) {
                        let records = pkg
                            .exports
                            .types
                            .iter()
                            .filter_map(|t| package_record(t, import))
                            .collect::<Vec<_>>();
                        adapters(
                            "",
                            key,
                            sig.methods.len() > 1,
                            sig.span,
                            records.iter(),
                            &mut added,
                        );
                    }
                    continue;
                };
                let selected = source.decls.iter().filter(|d| {
                    let Decl::Data(data) = d else { return false };
                    let label = &data.name.text;
                    !label.starts_with("Shape$") &&
                        !import.hidden.iter().any(|h| h.text == *label) &&
                        (import.members.is_empty() || import.members.iter().any(|item| item.as_name.is_none() && item.name.text == *label)) &&
                        source.decls.iter().filter_map(|d| if let Decl::Export(e) = d { Some(e) } else { None })
                            .all(|e| e.items.iter().any(|item| matches!(item, ExportItem::Full(p) if p.parts() == [label.as_str()])))
                });
                adapters(
                    "",
                    key,
                    sig.methods.len() > 1,
                    sig.span,
                    selected,
                    &mut added,
                );
            }
        }
        // The defining module owns the class and its carrier. Build only
        // the missing instances for records declared here, using a fresh
        // qualifier so equal field sets in two APIs remain distinct.
        let mut extra_imports = vec![];
        if !headers.is_empty()
            && !packages.contains_key(&m.name.text)
            && m.decls.iter().any(local_record)
        {
            let mut seen = HashSet::new();
            for (index, import) in m.imports.iter().enumerate() {
                let home = import.path.parts().join("/");
                let Some(views) = headers.get(home.as_str()) else {
                    continue;
                };
                if !import.args.is_empty() || !seen.insert(home) {
                    continue;
                }
                let qualifier = format!("ShapeOwner${index}");
                let prefix = format!("{qualifier}$");
                let mut members = vec![];
                for &(key, update) in views {
                    let before = added.len();
                    adapters(
                        &prefix,
                        key,
                        update,
                        import.span,
                        m.decls.iter().filter(|d| local_record(d)),
                        &mut added,
                    );
                    if added.len() == before {
                        continue;
                    }
                    for source in [format!("View${key}"), format!("Shape${key}")] {
                        members.push(ImportMember {
                            as_name: Some(Name::new(format!("{prefix}{source}"), import.span)),
                            name: Name::new(source, import.span),
                        });
                    }
                }
                if !members.is_empty() {
                    extra_imports.push(Import {
                        path: import.path.clone(),
                        alias: Some(Name::new(qualifier, import.span)),
                        members,
                        hidden: vec![],
                        args: vec![],
                        span: import.span,
                    });
                }
            }
        }
        if !added.is_empty() {
            let ready = &mut expanded.get_or_insert_with(|| modules.to_vec())[i];
            ready
                .decls
                .extend(extra_imports.iter().cloned().map(Decl::Import));
            ready.imports.extend(extra_imports);
            ready.decls.extend(added);
        }
    }
    expanded
}

// Named contracts are expanded after target selection, once both source
// imports and packed interfaces are available. Keep anonymous local views
// on the parser's fast path for consumers of standalone syntax.
pub(super) fn lower(decls: Vec<Decl>) -> Result<Vec<Decl>> {
    if decls
        .iter()
        .any(|d| matches!(d, Decl::Import(_)) || alias(d).is_some())
    {
        return Ok(decls);
    }
    expand(decls, Shapes::new(), Rows::new(), &mut vec![])
}

pub(crate) fn alias(d: &Decl) -> Option<(&str, Span)> {
    match d {
        Decl::Data(data) => Some((data.name.text.strip_prefix("$shape$")?, data.span)),
        Decl::TypeAlias(a) => Some((a.name.text.strip_prefix("$effects$")?, a.span)),
        _ => None,
    }
}

fn selected<'a>(import: &'a Import, name: &'a str) -> Option<&'a str> {
    if import.alias.is_some() || import.hidden.iter().any(|h| h.text == name) {
        return None;
    }
    if import.members.is_empty() {
        return Some(name);
    }
    let item = import.members.iter().find(|item| item.name.text == name)?;
    Some(item.as_name.as_ref().map_or(name, |n| n.text.as_str()))
}

fn public(ds: &[Decl], name: &str) -> bool {
    let mut implicit = true;
    for d in ds {
        if let Decl::Export(e) = d {
            implicit = false;
            if e.items.iter().any(|item| {
                matches!(item, ExportItem::Name(n) if n.text == name)
                    || matches!(item, ExportItem::Full(p) if p.parts() == [name])
            }) {
                return true;
            }
        }
    }
    implicit
}

fn read_type(text: &str, span: Span) -> Result<Type> {
    crate::type_expr::read(text, &FixityTable::new(), span, &Default::default())
}

fn import_aliases(
    import: &Import,
    contracts: &[J],
    shapes: &mut Shapes,
    rows: &mut Rows,
) -> Result<()> {
    let sp = import.span;
    let invalid = || Error::at(sp, "invalid structural alias contract");
    for contract in contracts {
        let J::Obj(entry) = contract else {
            return Err(invalid());
        };
        let Some(J::Str(name)) = entry.get("name") else {
            return Err(invalid());
        };
        let Some(local) = selected(import, name) else {
            continue;
        };
        match (entry.get("fields"), entry.get("effects")) {
            (Some(J::Arr(fields)), None) => {
                let mut fs = vec![];
                for f in fields {
                    let J::Obj(item) = f else {
                        return Err(invalid());
                    };
                    let (Some(J::Str(label)), Some(J::Str(ty))) =
                        (item.get("name"), item.get("type"))
                    else {
                        return Err(invalid());
                    };
                    fs.push((Name::new(label, sp), read_type(ty, sp)?));
                }
                if shapes.insert(local.to_owned(), fs).is_some() {
                    return Err(Error::at(sp, "ambiguous shape import"));
                }
            }
            (None, Some(J::Str(row))) => {
                let Type::Fun { res, .. } = read_type(&format!("Int -> {row} Int"), sp)? else {
                    return Err(invalid());
                };
                let Type::Comp(effects, _, _) = *res else {
                    return Err(invalid());
                };
                if rows.insert(local.to_owned(), effects).is_some() {
                    return Err(Error::at(sp, "ambiguous effect import"));
                }
            }
            _ => return Err(invalid()),
        }
    }
    Ok(())
}

pub(crate) fn prepare(
    modules: &[Module],
    packages: &HashMap<String, Iface>,
) -> Result<(Option<Vec<Module>>, HashMap<String, Vec<J>>)> {
    let mut contracts = HashMap::new();
    let mut expanded = None;
    let mut pending = modules
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            !packages.contains_key(&m.name.text)
                && (!m.imports.is_empty() || m.decls.iter().any(|d| alias(d).is_some()))
        })
        .collect::<Vec<_>>();
    let mut providers: HashSet<_> = pending
        .iter()
        .filter(|(_, m)| m.decls.iter().any(|d| alias(d).is_some()))
        .map(|(_, m)| m.name.text.as_str())
        .collect();
    while !pending.is_empty() {
        // Leave import-cycle diagnostics to the ordinary resolver.
        let i = pending
            .iter()
            .position(|(_, m)| {
                providers.is_empty()
                    || !m
                        .imports
                        .iter()
                        .any(|imp| providers.contains(imp.path.parts().join("/").as_str()))
            })
            .unwrap_or(0);
        let (index, m) = pending.remove(i);
        providers.remove(m.name.text.as_str());
        let mut shapes = Shapes::new();
        let mut rows = Rows::new();
        for imp in &m.imports {
            let home = imp.path.parts().join("/");
            let imported = contracts.get(&home).or_else(|| {
                match packages
                    .get(&home)?
                    .exports
                    .extra
                    .get("structural_aliases")?
                {
                    J::Arr(xs) => Some(xs),
                    _ => None,
                }
            });
            if let Some(xs) = imported {
                import_aliases(imp, xs, &mut shapes, &mut rows)?;
            }
        }
        let mut exported = vec![];
        let ready = expand(m.decls.clone(), shapes, rows, &mut exported)?;
        if !exported.is_empty() {
            contracts.insert(m.name.text.clone(), exported);
        }
        expanded.get_or_insert_with(|| modules.to_vec())[index].decls = ready;
    }
    Ok((expanded, contracts))
}

// An unsigned top-level partial can inherit the remaining signature when
// the consumed arguments have plain, closed types. The generated signature
// is still checked against the equation in the ordinary way.
fn partial_signatures(ds: &[Decl], shapes: &Shapes) -> Result<Vec<Decl>> {
    let signatures = ds
        .iter()
        .filter_map(|d| match d {
            Decl::ValueSig { name, ty, .. } => Some((name.text.as_str(), ty)),
            _ => None,
        })
        .collect::<BTreeMap<_, _>>();
    let mut inferred = vec![];
    'decls: for d in ds {
        let Decl::Equation { eq, .. } = d else {
            continue;
        };
        if !eq.pats.is_empty()
            || !eq.locals.is_empty()
            || eq.guard.is_some()
            || signatures.contains_key(eq.name.text.as_str())
        {
            continue;
        }
        let Term::App(f, args, _) = &eq.body else {
            continue;
        };
        let Term::Var(v) = &**f else { continue };
        if !v.quals.is_empty() {
            continue;
        }
        let Some(mut ty) = signatures.get(v.name.text.as_str()).copied() else {
            continue;
        };
        for _ in args {
            let Type::Fun { arg, res, .. } = ty else {
                continue 'decls;
            };
            if head(arg).is_none() {
                continue 'decls;
            }
            ty = res;
        }
        let Type::Fun { arg, .. } = ty else { continue };
        if shape(arg, shapes)?.is_some() {
            inferred.push(Decl::ValueSig {
                name: eq.name.clone(),
                modifier: None,
                ty: ty.clone(),
                span: eq.span,
            });
        }
    }
    Ok(inferred)
}

fn expand(
    mut decls: Vec<Decl>,
    mut shapes: Shapes,
    mut rows: Rows,
    exported: &mut Vec<J>,
) -> Result<Vec<Decl>> {
    for d in &decls {
        match d {
            Decl::Data(data) if data.name.text.starts_with("$shape$") => {
                if let DataBody::Record { fields, .. } = &data.body {
                    let pairs = fields
                        .iter()
                        .filter_map(FieldDecl::as_field)
                        .map(|f| (f.name.clone(), f.ty.clone()))
                        .collect();
                    if shapes
                        .insert(data.name.text[7..].to_string(), pairs)
                        .is_some()
                    {
                        return Err(Error::at(data.span, "duplicate shape"));
                    }
                }
            }
            Decl::TypeAlias(a) if a.name.text.starts_with("$effects$") => {
                if let Type::Comp(row, _, _) = &a.rhs {
                    if rows
                        .insert(a.name.text[9..].to_string(), row.clone())
                        .is_some()
                    {
                        return Err(Error::at(a.span, "duplicate effect alias"));
                    }
                }
            }
            _ => {}
        }
    }

    for row in rows.values() {
        if !row.tails.is_empty() {
            return Err(Error::at(row.span, "effect alias must be closed"));
        }
        expand_row(row, &rows, &mut vec![])?;
    }
    let resolved = shapes
        .iter()
        .map(|(k, fs)| Ok((k.clone(), expand_fields(fs, &shapes, &mut vec![])?)))
        .collect::<Result<Shapes>>()?;
    let mut markers = vec![];
    for d in &decls {
        let Some((name, span)) = alias(d) else {
            continue;
        };
        if !public(&decls, name) {
            continue;
        }
        let render = |t: &Type| crate::type_expr::render(t, &mut Default::default());
        let data = match d {
            Decl::Data(_) => {
                let fields = resolved[name]
                    .iter()
                    .map(|(n, t)| {
                        Ok(J::obj([
                            ("name", J::Str(n.text.clone())),
                            ("type", J::Str(render(t)?)),
                        ]))
                    })
                    .collect::<Result<Vec<_>>>()?;
                ("fields", J::Arr(fields))
            }
            _ => {
                let row = expand_row(&rows[name], &rows, &mut vec![])?;
                let text = crate::type_expr::render_row(&row, &mut Default::default())?;
                ("effects", J::Str(text))
            }
        };
        exported.push(J::obj([("name", J::Str(name.into())), data]));
        // A constructorless name participates in normal import selection,
        // hiding and duplicate checks without introducing a runtime value.
        markers.push(Decl::Data(DataDecl {
            name: Name::new(name, span),
            mult: None,
            kind: None,
            opaque: false,
            params: vec![],
            body: DataBody::Ctors(vec![]),
            deriving: vec![],
            span,
        }));
    }
    decls.retain(|d| alias(d).is_none());
    decls.extend(markers);
    decls.extend(partial_signatures(&decls, &resolved)?);
    let mut functions = BTreeMap::new();
    let mut views = BTreeMap::new();
    for d in &mut decls {
        if !rows.is_empty() {
            let mut status = Ok(());
            d.visit_types_mut(&mut |t| {
                if status.is_ok() {
                    status = effects(t, &rows)
                }
            });
            status?;
        }
        if let Decl::Data(DataDecl {
            body: DataBody::Record { fields, .. },
            ..
        }) = d
        {
            if fields
                .iter()
                .any(|f| f.as_field().is_some_and(|item| item.name.text == ".."))
            {
                let mut all = vec![];
                for f in std::mem::take(fields) {
                    if let Some(item) = f.as_field().filter(|item| item.name.text == "..") {
                        let group = resolved
                            .get(head(&item.ty).unwrap_or(""))
                            .ok_or_else(|| Error::at(item.span, "unknown shape"))?;
                        all.extend(
                            group
                                .iter()
                                .map(|(n, ty)| field(&n.text, ty.clone(), n.span)),
                        );
                    } else {
                        all.push(f);
                    }
                }
                *fields = all;
            }
        }
        if let Decl::ValueSig { name, ty, span, .. } = d {
            let groups = signature(ty, &resolved)?;
            if groups.is_empty() {
                continue;
            }
            for view in &groups {
                let (prior, _) = views
                    .entry(view.key.clone())
                    .or_insert((view.clone(), *span));
                prior.update |= view.update;
            }
            functions.insert(name.text.clone(), groups);
        }
    }
    if views.is_empty() {
        return Ok(decls);
    }
    for d in &mut decls {
        if let Decl::Equation { eq, .. } = d {
            if let Some(groups) = functions.get(&eq.name.text) {
                for view in groups.iter().rev() {
                    wrap(std::sync::Arc::make_mut(eq), view);
                }
            }
        }
    }
    // Export the internal dependencies of public shape-taking functions.
    // These names contain '$' and cannot be written in source.
    let mut dependencies = vec![];
    for (key, (_, sp)) in &views {
        if functions.iter().any(|(name, groups)| {
            public(&decls, name) && groups.iter().any(|view| &view.key == key)
        }) {
            dependencies.push(ExportItem::Name(Name::new(format!("View${key}"), *sp)));
            dependencies.push(ExportItem::Full(path(&format!("Shape${key}"), *sp)));
        }
    }
    if let Some(Decl::Export(export)) = decls.iter_mut().find(|d| matches!(d, Decl::Export(_))) {
        export.items.extend(dependencies);
    }
    let mut generated = vec![];
    for (_, (view, sp)) in views {
        generate(view, sp, &decls, &mut generated);
    }
    decls.extend(generated);
    Ok(decls)
}
