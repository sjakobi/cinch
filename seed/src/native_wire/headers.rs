//! Declaration headers in a native table (schema 2): everything a consumer's
//! checker reads from a module without its bodies. A row keeps every field
//! of its declaration, so an importer rebuilds the header the source path
//! collected (design/interface-checking.md section 3.3).
//!
//! ```text
//! DModule [attr] [attr] explicit-name import-count
//! DImport [segment] alias? [arg] [[name, as?]] [hidden]
//! DExport [XName name | XMember [segment] | XFull [segment] | XModule [segment]]
//! DFixity assoc prec [op]
//! DSig def modifier? type
//! DTransparent def ordinal modifier? equation
//! DTransparent def digest (an ordinary helper used by a specification)
//! DMachine def state init [action] fair strong_fair fair_each strong_fair_each [symmetry] limit? observe?
//! DWorld def ordinal null equation
//! DWorld method_def [equation] (empty for an inherited default)
//! DProp def [binder] type
//! DPrim def type spec? [PrimBody]
//! DData def [binder] kind? [[def, [attr], type]]
//! DOpenData def scope? [binder] kind? [ctor] [deriving]
//! DExtend ref [ctor]
//! DRecord def [binder] kind? ctor-def? [field]
//! DCodata def [binder] [field]
//! DTypeAlias def [binder] kind? type
//! DTypeFamily def [binder] kind? closed [[[type], type]]
//! DResolve named def? [param] [binder] target parent? [[label?, [[before, label]], guard, [sig], [equation]]]
//! DTypeInstance ref [type] type
//! DOpaque def [binder] kind
//! DEffect def [[name, kind?]] [[def, type, multishot]]
//! DAttributed [attr] row
//! attr  = [[segment], args?]
//! field = [name, [attr], erased, type]
//! arg   = MName [qualifier] name | MInt digits | MChar text | MUnit
//! ```
use super::types::{params_syntax, type_syntax, Decoder};
use super::{array, boolean, err, local, node, owned, parts, raw, text, Encoder, R, J};
use crate::ast::{self, Decl, Name};

impl Encoder<'_> {
    pub(super) fn attributes(&self, attrs: &[ast::Attribute]) -> R<J> {
        Ok(J::Arr(attrs.iter().map(|a| {
            self.at(a.span);
            let path = a.path.iter().map(|n| {
                self.at(n.span);
                J::from(n.text.as_str())
            }).collect();
            Ok(J::Arr(vec![J::Arr(path), a.args.as_deref().map_or(J::Null, J::from)]))
        }).collect::<R<Vec<_>>>()?))
    }

    pub(super) fn named(&self, name: &Name) -> J {
        self.at(name.span);
        self.definition(&name.text)
    }

    pub(super) fn segments(&self, names: &[Name]) -> J {
        J::Arr(names.iter().map(|n| {
            self.at(n.span);
            J::from(n.text.as_str())
        }).collect())
    }

    pub(super) fn optional_type(&self, ty: &Option<ast::Type>) -> R<J> {
        match ty { Some(ty) => self.ty(ty), None => Ok(J::Null) }
    }

    fn family_patterns(&self, patterns: &[ast::Type]) -> R<J> {
        Ok(J::Arr(patterns.iter().map(|ty| self.ty(ty)).collect::<R<_>>()?))
    }

    fn constructors(&self, ctors: &[ast::CtorDecl]) -> R<J> {
        Ok(J::Arr(ctors.iter().map(|c| {
            if c.splice.is_some() { return Err(err("spliced constructors are quotation syntax")); }
            self.at(c.span);
            let attrs = self.attributes(&c.attrs)?;
            let def = self.named(&c.name);
            Ok(J::Arr(vec![def, attrs, self.ty(&c.ty)?]))
        }).collect::<R<Vec<_>>>()?))
    }

    pub(super) fn fields(&self, fields: &[ast::FieldDecl]) -> R<J> {
        Ok(J::Arr(fields.iter().map(|field| {
            let ast::FieldDecl::Field(field) = field else { return Err(err("unsupported spliced field")) };
            self.at(field.span);
            let attrs = self.attributes(&field.attrs)?;
            self.at(field.name.span);
            Ok(J::Arr(vec![local(&field.name.text)?.into(), attrs, field.erased.into(), self.ty(&field.ty)?]))
        }).collect::<R<Vec<_>>>()?))
    }

    /// Deriving clauses without strategies: the consumer's own deriver
    /// regenerates the instance headers from the type, as the source path
    /// does. A strategy is a compile-time expression (slice 6).
    fn deriving(&self, items: &[ast::DerivingItem]) -> R<J> {
        Ok(J::Arr(items.iter().map(|item| {
            if item.strategy.is_some() { return Err(err("deriving strategies are imported with compile-time evaluation")); }
            self.at(item.span);
            self.reference(ast::RefKind::Type, &item.class)
        }).collect::<R<Vec<_>>>()?))
    }

    fn typed_names(&self, rows: &[(Name, ast::Type)]) -> R<J> {
        Ok(J::Arr(rows.iter().map(|(name, ty)| {
            self.at(name.span);
            Ok(J::Arr(vec![name.text.as_str().into(), self.ty(ty)?]))
        }).collect::<R<Vec<_>>>()?))
    }

    pub(super) fn module_row(&self, module: &ast::Module) -> R<J> {
        self.at(module.span);
        self.at(module.name.span);
        Ok(node("DModule", [
            self.attributes(&module.inner_attrs)?,
            self.attributes(&module.attrs)?,
            module.explicit_name.into(),
            J::Num(module.imports.len() as u64),
        ]))
    }

    pub(super) fn import_row(&self, import: &ast::Import) -> R<J> {
        self.at(import.span);
        let path = self.segments(&import.path.segments);
        let alias = match &import.alias { Some(n) => { self.at(n.span); J::from(n.text.as_str()) } None => J::Null };
        let args = J::Arr(import.args.iter().map(|arg| match arg {
            ast::ModuleArg::Name { quals, name } => {
                let quals = self.segments(quals);
                self.at(name.span);
                node("MName", [quals, name.text.as_str().into()])
            }
            ast::ModuleArg::Int(digits, span) => { self.at(*span); node("MInt", [digits.as_str().into()]) }
            ast::ModuleArg::Char(value, span) => { self.at(*span); node("MChar", [value.as_str().into()]) }
            ast::ModuleArg::Unit(span) => { self.at(*span); node("MUnit", []) }
        }).collect());
        let members = J::Arr(import.members.iter().map(|m| {
            self.at(m.name.span);
            let as_name = match &m.as_name { Some(n) => { self.at(n.span); J::from(n.text.as_str()) } None => J::Null };
            J::Arr(vec![m.name.text.as_str().into(), as_name])
        }).collect());
        let hidden = self.segments(&import.hidden);
        Ok(node("DImport", [path, alias, args, members, hidden]))
    }

    /// The header row of one declaration, or `None` for a declaration with
    /// no header (an equation: its signature is the header).
    #[crate::grows_stack]
    pub(super) fn header_row(&self, decl: &Decl, clause_count: Option<&mut u64>, meta_ordinal: &mut u64) -> R<Option<J>> {
        Ok(Some(match decl {
            Decl::Attributed { attrs, inner } => {
                let attrs = self.attributes(attrs)?;
                match self.header_row(inner, clause_count, meta_ordinal)? {
                    Some(row) => node("DAttributed", [attrs, row]),
                    None => return Ok(None),
                }
            }
            Decl::Equation { eq, modifier } => {
                let Some(count) = clause_count else { return Ok(None) };
                // Rows are sorted for hashing. Clause order is semantic,
                // unlike the source position retained in provenance.
                let ordinal = *count;
                *count += 1;
                let modifier = match modifier { Some(m) => { self.at(m.span); J::from(m.text.as_str()) } None => J::Null };
                node("DTransparent", [self.definition(&eq.name.text), J::Num(ordinal), modifier, self.equation(eq)?])
            }
            Decl::Meta(decl) => {
                self.meta_body.set(true);
                let result = self.meta_decl(decl);
                self.meta_body.set(false);
                // Meta clauses and activations are ordered. Provenance
                // alone is not hashed, so retain their relative order.
                let row = node("DMeta", [J::Num(*meta_ordinal), result?]);
                *meta_ordinal += 1;
                row
            }
            Decl::Machine(m) => {
                if !m.props.is_empty() { return Err(err("unhoisted machine properties")); }
                self.at(m.span);
                let def = self.named(&m.name);
                let state = self.ty(&m.state)?;
                let init = self.carried_term(&m.init, &[])?;
                // Keep the visible action label for fairness, separately
                // from the definition selected by the machine's imports.
                let actions = m.actions.iter().map(|name| {
                    let path = ast::ConPath { segments: vec![name.clone()] };
                    Ok(J::Arr(vec![name.text.as_str().into(), self.reference(ast::RefKind::Value, &path)?]))
                }).collect::<R<Vec<_>>>()?;
                let fairness = [&m.fair, &m.strong_fair, &m.fair_each, &m.strong_fair_each]
                    .map(|names| self.segments(names));
                let symmetry = m.symmetry.iter().map(|p| self.reference(ast::RefKind::Type, p)).collect::<R<Vec<_>>>()?;
                let limit = m.max_states.map_or(J::Null, |n| J::Num(n as u64));
                let observe = match &m.observe { Some(t) => self.carried_term(t, &[])?, None => J::Null };
                let [fair, strong, each, strong_each] = fairness;
                node("DMachine", [def, state, init, J::Arr(actions), fair, strong, each, strong_each,
                    J::Arr(symmetry), limit, observe])
            }
            Decl::Foreign(f) => {
                self.at(f.span);
                node("DForeign", [f.is_import.into(), (&f.abi).into(), (&f.symbol).into(), self.named(&f.name), self.ty(&f.ty)?])
            }
            Decl::Prim(primitive) => {
                self.at(primitive.span);
                let def = self.named(&primitive.name);
                let ty = self.ty(&primitive.ty)?;
                let spec = match &primitive.spec {
                    None => J::Null,
                    Some(term @ ast::Term::Var(path)) => {
                        self.at(path.span());
                        self.term(term, &[])?
                    }
                    Some(term @ ast::Term::Lam(..)) => self.carried_term(term, &[])?,
                    _ => return Err(err("primitive specification must name a function or be a lambda")),
                };
                let bodies = primitive.bodies.iter().map(|body| self.primitive_body(body)).collect::<R<Vec<_>>>()?;
                node("DPrim", [def, ty, spec, J::Arr(bodies)])
            }
            Decl::Prop(prop) => {
                self.at(prop.span);
                node("DProp", [self.named(&prop.name), self.params(&prop.params)?, self.ty(&prop.body)?])
            }
            Decl::Import(import) => self.import_row(import)?,
            Decl::Export(export) => {
                self.at(export.span);
                node("DExport", [J::Arr(export.items.iter().map(|item| match item {
                    ast::ExportItem::Name(n) => { self.at(n.span); node("XName", [n.text.as_str().into()]) }
                    ast::ExportItem::Member(path) => node("XMember", [self.segments(&path.segments)]),
                    ast::ExportItem::Full(path) => node("XFull", [self.segments(&path.segments)]),
                    ast::ExportItem::Module(path) => node("XModule", [self.segments(&path.segments)]),
                }).collect())])
            }
            Decl::Fixity(fixity) => {
                self.at(fixity.span);
                let assoc = match fixity.assoc { ast::Assoc::Left => "left", ast::Assoc::Right => "right", ast::Assoc::None => "none" };
                node("DFixity", [assoc.into(), J::Num(fixity.prec as u64), self.segments(&fixity.ops)])
            }
            Decl::ValueSig { name, modifier, ty, span } => {
                self.at(*span);
                let def = self.named(name);
                let modifier = match modifier { Some(m) => { self.at(m.span); J::from(m.text.as_str()) } None => J::Null };
                node("DSig", [def, modifier, self.ty(ty)?])
            }
            Decl::Data(data) => {
                self.at(data.span);
                let def = self.named(&data.name);
                let params = self.params(&data.params)?;
                let kind = self.optional_type(&data.kind)?;
                let has_mods = data.mult.is_some() || data.opaque;
                let mult_j = match &data.mult {
                    Some(m) => { self.at(m.span); J::from(m.text.as_str()) }
                    None => J::Null,
                };
                match &data.body {
                    ast::DataBody::Ctors(ctors) => if has_mods {
                        node("DData", [def, params, kind, self.constructors(ctors)?, self.deriving(&data.deriving)?, mult_j, data.opaque.into()])
                    } else {
                        node("DData", [def, params, kind, self.constructors(ctors)?, self.deriving(&data.deriving)?])
                    },
                    ast::DataBody::Record { ctor, fields } => {
                        let ctor = match ctor { Some(c) => self.named(c), None => J::Null };
                        if has_mods {
                            node("DRecord", [def, params, kind, ctor, self.fields(fields)?, self.deriving(&data.deriving)?, mult_j, data.opaque.into()])
                        } else {
                            node("DRecord", [def, params, kind, ctor, self.fields(fields)?, self.deriving(&data.deriving)?])
                        }
                    }
                }
            }
            Decl::OpenData(data) => {
                self.at(data.span);
                let def = self.named(&data.name);
                let scope = match data.scope {
                    None => J::Null,
                    Some(ast::OpenScope::Local) => "local".into(),
                    Some(ast::OpenScope::Package) => "package".into(),
                    Some(ast::OpenScope::World) => "world".into(),
                };
                node("DOpenData", [def, scope, self.params(&data.params)?, self.optional_type(&data.kind)?,
                    self.constructors(&data.ctors)?, self.deriving(&data.deriving)?])
            }
            Decl::Extend(extension) => {
                self.at(extension.span);
                node("DExtend", [self.reference(ast::RefKind::Type, &extension.target)?, self.constructors(&extension.ctors)?])
            }
            Decl::Codata(codata) => {
                self.at(codata.span);
                let def = self.named(&codata.name);
                node("DCodata", [def, self.params(&codata.params)?, self.fields(&codata.fields)?, self.deriving(&codata.deriving)?])
            }
            Decl::TypeAlias(alias) => {
                self.at(alias.span);
                let def = self.named(&alias.name);
                let params = self.params(&alias.params)?;
                let kind = self.optional_type(&alias.kind)?;
                node("DTypeAlias", [def, params, kind, self.ty(&alias.rhs)?])
            }
            Decl::TypeFamily(family) => {
                self.at(family.span);
                let def = self.named(&family.name);
                let params = self.params(&family.params)?;
                let kind = self.optional_type(&family.return_kind)?;
                // The head is the enclosing definition. Keep the equations
                // nested: the table sorts rows, but the first matching rule wins.
                let equations = family.eqs.iter().map(|eq| {
                    if eq.head.text != family.name.text { return Err(err("wrong type family equation head")); }
                    self.at(eq.span);
                    self.at(eq.head.span);
                    Ok(J::Arr(vec![self.family_patterns(&eq.lhs_args)?, self.ty(&eq.rhs)?]))
                }).collect::<R<Vec<_>>>()?;
                node("DTypeFamily", [def, params, kind, family.closed.into(), J::Arr(equations)])
            }
            Decl::TypeInstance(inst) => {
                self.at(inst.span);
                let family = self.reference(ast::RefKind::Type, &inst.family)?;
                node("DTypeInstance", [family, self.family_patterns(&inst.lhs_args)?, self.ty(&inst.rhs)?])
            }
            Decl::OpaqueType(opaque) => {
                self.at(opaque.span);
                let def = self.named(&opaque.name);
                let params = self.params(&opaque.params)?;
                if let Some(m) = &opaque.mult {
                    self.at(m.span);
                    node("DOpaque", [def, params, self.ty(&opaque.kind)?, J::from(m.text.as_str())])
                } else {
                    node("DOpaque", [def, params, self.ty(&opaque.kind)?])
                }
            }
            Decl::Effect(effect) => {
                self.at(effect.span);
                let def = self.named(&effect.name);
                if !effect.param_kinds.is_empty() && effect.param_kinds.len() != effect.params.len() {
                    return Err(err("effect parameter kinds are not parallel to its parameters"));
                }
                let params = J::Arr(effect.params.iter().enumerate().map(|(i, p)| {
                    self.at(p.span);
                    let kind = effect.param_kinds.get(i).cloned().flatten().map_or(J::Null, J::from);
                    J::Arr(vec![p.text.as_str().into(), kind])
                }).collect());
                let kinds_given = (!effect.param_kinds.is_empty()).into();
                if effect.op_multishot.len() != effect.ops.len() {
                    return Err(err("effect operation flags are not parallel to its operations"));
                }
                let ops = effect.ops.iter().zip(&effect.op_multishot).map(|((name, ty), multishot)| {
                    let def = self.named(name);
                    Ok(J::Arr(vec![def, self.ty(ty)?, (*multishot).into()]))
                }).collect::<R<Vec<_>>>()?;
                node("DEffect", [def, params, kinds_given, J::Arr(ops)])
            }
            Decl::Signature(class) => {
                if !class.type_members.is_empty() || !class.member_decls.is_empty() {
                    return Err(err("associated class members are imported with families"));
                }
                self.at(class.span);
                let def = self.named(&class.name);
                let params = self.params(&class.params)?;
                let methods = self.typed_names(&class.methods)?;
                let defaults = J::Arr(class.defaults.iter().map(|eq| self.equation(eq)).collect::<R<Vec<_>>>()?);
                let laws = self.typed_names(&class.laws)?;
                node("DSignature", [def, params, methods, defaults, laws])
            }
            Decl::Resolve(policy) => {
                self.at(policy.span);
                let name = policy.name.as_ref().map_or(J::Null, |n| self.named(n));
                let params = self.segments(&policy.params);
                let binders = self.params(&policy.forall_binders)?;
                let target = self.ty(&policy.target)?;
                let parent = self.optional_type(&policy.extending)?;
                // An extending module reorders and specializes these clauses;
                // storing only the final ranks would lose the inherited edges.
                let clauses = policy.clauses.iter().map(|clause| {
                    self.at(clause.span);
                    let label = clause.name.as_ref().map_or(J::Null, |n| {
                        self.at(n.span);
                        J::from(n.text.as_str())
                    });
                    let order = clause.order.iter().map(|edge| {
                        let (before, name) = match edge {
                            ast::ResolveOrderRel::Before(n) => (true, n),
                            ast::ResolveOrderRel::After(n) => (false, n),
                        };
                        self.at(name.span);
                        J::Arr(vec![before.into(), name.text.as_str().into()])
                    }).collect();
                    let guard = self.ty(&clause.guard)?;
                    let sigs = self.typed_names(&clause.method_sigs)?;
                    let methods = clause.methods.iter().map(|eq| self.equation(eq)).collect::<R<Vec<_>>>()?;
                    Ok(J::Arr(vec![label, J::Arr(order), guard, sigs, J::Arr(methods)]))
                }).collect::<R<Vec<_>>>()?;
                node("DResolve", [policy.named.into(), name, params, binders, target, parent, J::Arr(clauses)])
            }
            Decl::Instance(inst) => {
                if !inst.repr_builders.is_empty() || !inst.repr_justifies.is_empty() || !inst.repr_specializes.is_empty() {
                    return Err(err("representation instances are imported with sealed facts"));
                }
                self.at(inst.span);
                let name = match &inst.name { Some(n) => self.named(n), None => J::Null };
                let params = self.segments(&inst.params);
                let binders = self.params(&inst.forall_binders)?;
                let ctx = self.bounds(&inst.ctx)?;
                let target = self.ty(&inst.target)?;
                let sigs = self.typed_names(&inst.method_sigs)?;
                node("DInstanceHead", [inst.named.into(), name, params, binders, ctx, target, sigs])
            }
            _ => return Err(err("declaration header is not importable yet")),
        }))
    }
}

fn optional_text(value: &J) -> R<Option<&str>> {
    match value { J::Null => Ok(None), other => text(other).map(Some) }
}

#[crate::grows_stack]
pub(super) fn attributes_syntax(value: &J) -> R<()> {
    for attr in array(value)? {
        let [path, args] = array(attr)? else { return Err(err("invalid attribute")) };
        let path = array(path)?;
        if path.is_empty() { return Err(err("attribute without a name")); }
        for segment in path { text(segment)?; }
        optional_text(args)?;
    }
    Ok(())
}

fn open_scope(value: &J) -> R<Option<ast::OpenScope>> {
    Ok(match optional_text(value)? {
        None => None,
        Some("local") => Some(ast::OpenScope::Local),
        Some("package") => Some(ast::OpenScope::Package),
        Some("world") => Some(ast::OpenScope::World),
        _ => return Err(err("invalid open data scope")),
    })
}

fn constructors_syntax(ctors: &J, mut define: impl FnMut(&'static str, &J) -> R<()>) -> R<()> {
    for ctor in array(ctors)? {
        let [def, attrs, ty] = array(ctor)? else { return Err(err("invalid constructor")) };
        define("ctor", def)?;
        attributes_syntax(attrs)?;
        type_syntax(ty)?;
    }
    Ok(())
}

pub(super) fn fields_syntax(value: &J) -> R<()> {
    let mut seen = std::collections::BTreeSet::new();
    for field in array(value)? {
        let [name, attrs, erased, ty] = array(field)? else { return Err(err("invalid field")) };
        if !seen.insert(local(text(name)?)?) { return Err(err("duplicate field")); }
        attributes_syntax(attrs)?;
        boolean(erased)?;
        type_syntax(ty)?;
    }
    Ok(())
}

pub(super) fn segments_syntax(value: &J) -> R<()> {
    for segment in array(value)? { text(segment)?; }
    Ok(())
}

/// Validate one header row; returns the identities it defines, with the
/// namespace each occupies.
#[crate::grows_stack]
pub(super) fn header_syntax(value: &J, home: &str, defined: &mut Vec<(&'static str, String)>) -> R<()> {
    let mut define = |namespace: &'static str, def: &J| -> R<()> {
        let id = raw(text(def)?)?;
        owned(home, &id)?;
        defined.push((namespace, id));
        Ok(())
    };
    match parts(value)? {
        ("DModule", [inner, outer, explicit, imports]) => {
            attributes_syntax(inner)?; attributes_syntax(outer)?; boolean(explicit)?;
            if !matches!(imports, J::Num(_)) { return Err(err("invalid import count")); }
        }
        ("DImport", [path, alias, args, members, hidden]) => {
            segments_syntax(path)?;
            optional_text(alias)?;
            for arg in array(args)? {
                match parts(arg)? {
                    ("MName", [quals, name]) => { segments_syntax(quals)?; text(name)?; }
                    ("MInt" | "MChar", [value]) => { text(value)?; }
                    ("MUnit", []) => {}
                    _ => return Err(err("invalid module argument")),
                }
            }
            for member in array(members)? {
                let [name, as_name] = array(member)? else { return Err(err("invalid import member")) };
                text(name)?;
                optional_text(as_name)?;
            }
            segments_syntax(hidden)?;
        }
        ("DExport", [items]) => {
            for item in array(items)? {
                match parts(item)? {
                    ("XName", [name]) => { text(name)?; }
                    ("XMember" | "XFull" | "XModule", [path]) => segments_syntax(path)?,
                    _ => return Err(err("invalid export item")),
                }
            }
        }
        ("DFixity", [assoc, prec, ops]) => {
            if !matches!(text(assoc)?, "left" | "right" | "none") { return Err(err("invalid associativity")); }
            let J::Num(prec) = prec else { return Err(err("invalid precedence")) };
            if *prec > u8::MAX as u64 { return Err(err("invalid precedence")); }
            segments_syntax(ops)?;
        }
        ("DSig", [def, modifier, ty]) => { define("value-signature", def)?; optional_text(modifier)?; type_syntax(ty)?; }
        ("DMachine", [def, state, init, actions, fair, strong, each, strong_each, symmetry, limit, observe]) => {
            define("machine", def)?;
            type_syntax(state)?;
            super::terms::term_syntax(init)?;
            for action in array(actions)? {
                let [label, target] = array(action)? else { return Err(err("invalid machine action")) };
                local(text(label)?)?;
                raw(text(target)?)?;
            }
            for list in [fair, strong, each, strong_each] {
                for name in array(list)? { local(text(name)?)?; }
            }
            for ty in array(symmetry)? { raw(text(ty)?)?; }
            if !matches!(limit, J::Null | J::Num(_)) { return Err(err("invalid machine state limit")); }
            if !matches!(observe, J::Null) { super::terms::term_syntax(observe)?; }
        }
        ("DWorld", [def, J::Arr(clauses)]) => {
            let id = raw(text(def)?)?;
            let (instance, method) = owned(home, &id)?.split_once('.').ok_or_else(|| err("missing method owner"))?;
            local(instance)?;
            local(method)?;
            for clause in clauses {
                super::terms::equation_syntax(clause)?;
                let ("Eq", [_, name, ..]) = parts(clause)? else { return Err(err("invalid world method")) };
                if text(name)? != method { return Err(err("world method has the wrong head")); }
            }
        }
        ("DTransparent", [def, digest]) => {
            local(owned(home, &raw(text(def)?)?)?)?;
            text(digest)?;
        }
        (tag @ ("DTransparent" | "DWorld"), [def, J::Num(_), modifier, equation]) => {
            if tag == "DWorld" && modifier != &J::Null { return Err(err("modified world equation")); }
            let identity = raw(text(def)?)?;
            let member = owned(home, &identity)?;
            optional_text(modifier)?;
            super::terms::equation_syntax(equation)?;
            let ("Eq", [_, name, ..]) = parts(equation)? else { return Err(err("invalid transparent equation")) };
            if text(name)? != member { return Err(err("transparent equation has the wrong head")); }
        }
        ("DMeta", [J::Num(_), row]) => super::meta::declaration_syntax(row, define)?,
        ("DForeign", [import, abi, symbol, def, ty]) => {
            define(if boolean(import)? { "value-definition" } else { "foreign-export" }, def)?;
            text(abi)?;
            text(symbol)?;
            type_syntax(ty)?;
        }
        ("DPrim", [def, ty, spec, bodies]) => {
            define("value-definition", def)?;
            type_syntax(ty)?;
            if !matches!(spec, J::Null) {
                match parts(spec)? {
                    ("ELam", _) => super::terms::term_syntax(spec)?,
                    ("EVar", [_]) => super::expression(spec, &std::collections::BTreeSet::new())?,
                    _ => return Err(err("unsupported primitive specification")),
                }
            }
            let bodies = array(bodies)?;
            if bodies.is_empty() { return Err(err("primitive has no target body")); }
            for body in bodies { super::primitive_body(body)?; }
        }
        ("DProp", [def, params, body]) => {
            define("proposition", def)?;
            params_syntax(params)?;
            type_syntax(body)?;
        }
        ("DData", [def, params, kind, ctors, deriving])
        | ("DData", [def, params, kind, ctors, deriving, _, _])
        | ("DOpenData", [def, _, params, kind, ctors, deriving]) => {
            if let ("DOpenData", [_, scope, ..]) = parts(value)? { open_scope(scope)?; }
            if let ("DData", [_, _, _, _, _, mult, opaque]) = parts(value)? {
                optional_text(mult)?;
                boolean(opaque)?;
            }
            deriving_syntax(deriving)?;
            define("type-definition", def)?;
            params_syntax(params)?;
            if !matches!(kind, J::Null) { type_syntax(kind)?; }
            constructors_syntax(ctors, define)?;
        }
        ("DExtend", [target, ctors]) => {
            raw(text(target)?)?;
            constructors_syntax(ctors, define)?;
        }
        ("DRecord", [def, params, kind, ctor, fields, deriving])
        | ("DRecord", [def, params, kind, ctor, fields, deriving, _, _]) => {
            if let ("DRecord", [_, _, _, _, _, _, mult, opaque]) = parts(value)? {
                optional_text(mult)?;
                boolean(opaque)?;
            }
            deriving_syntax(deriving)?;
            define("type-definition", def)?;
            params_syntax(params)?;
            if !matches!(kind, J::Null) { type_syntax(kind)?; }
            if !matches!(ctor, J::Null) { define("ctor", ctor)?; }
            fields_syntax(fields)?;
        }
        ("DCodata", [def, params, fields, deriving]) => {
            define("type-definition", def)?; params_syntax(params)?; fields_syntax(fields)?; deriving_syntax(deriving)?;
        }
        ("DSignature", [def, params, methods, defaults, laws]) => {
            define("class-header", def)?;
            params_syntax(params)?;
            typed_names_syntax(methods)?;
            for eq in array(defaults)? { super::terms::equation_syntax(eq)?; }
            typed_names_syntax(laws)?;
        }
        ("DResolve", [named, name, params, binders, target, parent, clauses]) => {
            boolean(named)?;
            if !matches!(name, J::Null) { define("resolve-header", name)?; }
            segments_syntax(params)?;
            params_syntax(binders)?;
            type_syntax(target)?;
            if !matches!(parent, J::Null) { type_syntax(parent)?; }
            for clause in array(clauses)? {
                let [label, order, guard, sigs, methods] = array(clause)? else { return Err(err("invalid resolve clause")) };
                if let Some(name) = optional_text(label)? { local(name)?; }
                for edge in array(order)? {
                    let [before, name] = array(edge)? else { return Err(err("invalid resolve edge")) };
                    boolean(before)?;
                    local(text(name)?)?;
                }
                type_syntax(guard)?;
                typed_names_syntax(sigs)?;
                for eq in array(methods)? { super::terms::equation_syntax(eq)?; }
            }
        }
        ("DInstanceHead", [named, name, params, binders, ctx, target, sigs]) => {
            boolean(named)?;
            if !matches!(name, J::Null) { define("instance-header", name)?; }
            segments_syntax(params)?;
            params_syntax(binders)?;
            super::types::bounds_syntax(ctx)?;
            type_syntax(target)?;
            typed_names_syntax(sigs)?;
        }
        ("DTypeAlias", [def, params, kind, rhs]) => {
            define("type-definition", def)?;
            params_syntax(params)?;
            if !matches!(kind, J::Null) { type_syntax(kind)?; }
            type_syntax(rhs)?;
        }
        ("DTypeFamily", [def, params, kind, closed, equations]) => {
            define("type-definition", def)?;
            params_syntax(params)?;
            if !matches!(kind, J::Null) { type_syntax(kind)?; }
            let equations = array(equations)?;
            if !boolean(closed)? && !equations.is_empty() { return Err(err("equations inside an open type family")); }
            let arity = array(params)?.len();
            for equation in equations {
                let [args, rhs] = array(equation)? else { return Err(err("invalid type family equation")) };
                let args = array(args)?;
                if args.len() != arity { return Err(err("wrong type family equation arity")); }
                for arg in args { type_syntax(arg)?; }
                type_syntax(rhs)?;
            }
        }
        ("DTypeInstance", [family, args, rhs]) => {
            raw(text(family)?)?;
            for arg in array(args)? { type_syntax(arg)?; }
            type_syntax(rhs)?;
        }
        ("DOpaque", [def, params, kind]) => { define("type-definition", def)?; params_syntax(params)?; type_syntax(kind)?; }
        ("DOpaque", [def, params, kind, mult]) => { define("type-definition", def)?; params_syntax(params)?; type_syntax(kind)?; optional_text(mult)?; }
        ("DEffect", [def, params, kinds_given, ops]) => {
            define("effect", def)?;
            let kinds_given = boolean(kinds_given)?;
            for param in array(params)? {
                let [name, kind] = array(param)? else { return Err(err("invalid effect parameter")) };
                local(text(name)?)?;
                if !kinds_given && !matches!(kind, J::Null) { return Err(err("effect parameter kind without kinds")); }
                optional_text(kind)?;
            }
            for op in array(ops)? {
                let [def, ty, multishot] = array(op)? else { return Err(err("invalid effect operation")) };
                define("value-signature", def)?;
                type_syntax(ty)?;
                boolean(multishot)?;
            }
        }
        ("DAttributed", [attrs, row]) => {
            attributes_syntax(attrs)?;
            if matches!(parts(row)?, ("DModule" | "DAttributed", _)) { return Err(err("misplaced attribute wrapper")); }
            header_syntax(row, home, defined)?;
        }
        _ => return Err(err("unsupported or malformed header row")),
    }
    Ok(())
}

/// Whether a row is a header row (as opposed to a body or class row).
pub(super) fn is_header(tag: &str) -> bool {
    matches!(tag, "DModule" | "DImport" | "DExport" | "DFixity" | "DSig" | "DData" | "DRecord"
        | "DCodata" | "DTypeAlias" | "DTypeFamily" | "DTypeInstance" | "DOpaque" | "DEffect"
        | "DAttributed" | "DSignature" | "DResolve" | "DInstanceHead" | "DOpenData" | "DExtend" | "DTransparent" | "DWorld" | "DProp"
        | "DPrim" | "DMeta" | "DForeign" | "DMachine")
}

fn deriving_syntax(value: &J) -> R<()> {
    for class in array(value)? { super::types::reference_syntax(class)?; }
    Ok(())
}

fn typed_names_syntax(value: &J) -> R<()> {
    for row in array(value)? {
        let [name, ty] = array(row)? else { return Err(err("invalid typed name")) };
        text(name)?;
        type_syntax(ty)?;
    }
    Ok(())
}

pub(crate) struct ModuleRow {
    pub(crate) inner_attrs: Vec<ast::Attribute>,
    pub(crate) attrs: Vec<ast::Attribute>,
    pub(crate) explicit_name: bool,
    pub(crate) name_span: ast::Span,
    pub(crate) span: ast::Span,
    pub(crate) imports: usize,
}

impl Decoder<'_> {
    pub(super) fn attributes(&mut self, value: &J) -> R<Vec<ast::Attribute>> {
        array(value)?.iter().map(|attr| {
            let [path, args] = array(attr)? else { return Err(err("invalid attribute")) };
            let span = self.span()?;
            let path = array(path)?.iter().map(|s| self.name(s)).collect::<R<Vec<_>>>()?;
            Ok(ast::Attribute { path, args: optional_text(args)?.map(str::to_string), span, resolved_heap: None })
        }).collect()
    }

    pub(super) fn definition(&mut self, home: &str, def: &J) -> R<Name> {
        let span = self.span()?;
        let id = raw(text(def)?)?;
        Ok(Name::new(owned(home, &id)?, span))
    }

    pub(super) fn segments(&mut self, value: &J) -> R<Vec<Name>> {
        array(value)?.iter().map(|s| self.name(s)).collect()
    }

    pub(super) fn optional_type(&mut self, value: &J) -> R<Option<ast::Type>> {
        match value { J::Null => Ok(None), ty => Ok(Some(self.ty(ty)?)) }
    }

    fn prim_body(&mut self, row: &J) -> R<ast::PrimBody> {
        let ("PrimBody", [family, fragment, unsafe_body, conditions, proof, uses, immediate]) = parts(row)? else {
            return Err(err("malformed primitive body"));
        };
        let span = self.span()?;
        let family = self.name(family)?;
        let fragment_span = self.span()?;
        let when = array(conditions)?.iter().map(|atom| super::condition_term(atom, self.span()?)).collect::<R<_>>()?;
        let justify = if matches!(proof, J::Null) {
            None
        } else {
            let path = match parts(proof)? {
                ("RewriteLaw", [owner, member, arguments]) if array(arguments)?.is_empty() => {
                    let span = self.span()?;
                    let signature = super::types::bound_name(ast::RefKind::Type, text(owner)?, span)?;
                    ast::VarPath { quals: vec![signature], name: Name::new(text(member)?, span) }
                }
                ("RewriteTerm", [expression]) => {
                    let ("EVar", [word]) = parts(expression)? else { return Err(err("unsupported primitive justification")); };
                    let name = if matches!(text(word)?, "verify" | "verify-lrat" | "verify-compiled-lrat") {
                        self.name(word)?
                    } else {
                        raw(text(word)?)?;
                        super::types::bound_name(ast::RefKind::Value, text(word)?, self.span()?)?
                    };
                    ast::VarPath { quals: Vec::new(), name }
                }
                _ => return Err(err("unsupported primitive law application")),
            };
            Some(ast::Term::Var(path))
        };
        let uses = array(uses)?.iter().map(|item| {
            let [symbol, ty] = array(item)? else { return Err(err("invalid primitive use")); };
            let span = self.span()?;
            let name = super::types::bound_name(ast::RefKind::Value, text(symbol)?, self.span()?)?;
            Ok(ast::PrimUse { name, ty: self.ty(ty)?, span })
        }).collect::<R<_>>()?;
        let immarg = array(immediate)?.iter().map(|n| {
            let J::Num(index) = n else { return Err(err("invalid primitive immediate")); };
            Ok((*index, self.span()?))
        }).collect::<R<_>>()?;
        Ok(ast::PrimBody { family, fragment: text(fragment)?.into(), fragment_span, when, justify,
            uses, immarg, unverified: boolean(unsafe_body)?, span })
    }

    fn constructors(&mut self, home: &str, value: &J) -> R<Vec<ast::CtorDecl>> {
        array(value)?.iter().map(|ctor| {
            let [def, attrs, ty] = array(ctor)? else { return Err(err("invalid constructor")) };
            let span = self.span()?;
            let attrs = self.attributes(attrs)?;
            let name = self.definition(home, def)?;
            Ok(ast::CtorDecl { attrs, name, ty: self.ty(ty)?, span, splice: None })
        }).collect()
    }

    pub(super) fn fields(&mut self, value: &J) -> R<Vec<ast::FieldDecl>> {
        array(value)?.iter().map(|field| {
            let [name, attrs, erased, ty] = array(field)? else { return Err(err("invalid field")) };
            let span = self.span()?;
            let attrs = self.attributes(attrs)?;
            let name = self.name(name)?;
            Ok(ast::FieldDecl::Field(ast::FieldItem { attrs, name, ty: self.ty(ty)?, erased: boolean(erased)?, span }))
        }).collect()
    }

    fn deriving(&mut self, value: &J) -> R<Vec<ast::DerivingItem>> {
        array(value)?.iter().map(|class| {
            let span = self.span()?;
            Ok(ast::DerivingItem { class: self.reference(ast::RefKind::Type, class)?, strategy: None, span })
        }).collect()
    }

    fn typed_names(&mut self, value: &J) -> R<Vec<(Name, ast::Type)>> {
        array(value)?.iter().map(|row| {
            let [name, ty] = array(row)? else { return Err(err("invalid typed name")) };
            let name = self.name(name)?;
            Ok((name, self.ty(ty)?))
        }).collect()
    }

    /// The module row: its inner and outer attributes, explicit-name flag,
    /// name span, span, and how many module-level imports follow it.
    pub(crate) fn module_row(&mut self, value: &J) -> R<ModuleRow> {
        let ("DModule", [inner, outer, explicit, J::Num(imports)]) = parts(value)? else { return Err(err("expected module row")) };
        let span = self.span()?;
        let name_span = self.span()?;
        Ok(ModuleRow {
            inner_attrs: self.attributes(inner)?,
            attrs: self.attributes(outer)?,
            explicit_name: boolean(explicit)?,
            name_span,
            span,
            imports: usize::try_from(*imports).map_err(|_| err("invalid import count"))?,
        })
    }

    pub(crate) fn import(&mut self, value: &J) -> R<ast::Import> {
        let ("DImport", [path, alias, args, members, hidden]) = parts(value)? else { return Err(err("expected import row")) };
        let span = self.span()?;
        let path = ast::ModPath { segments: self.segments(path)? };
        let alias = match alias { J::Null => None, n => Some(self.name(n)?) };
        let args = array(args)?.iter().map(|arg| Ok(match parts(arg)? {
            ("MName", [quals, name]) => {
                let quals = self.segments(quals)?;
                ast::ModuleArg::Name { quals, name: self.name(name)? }
            }
            ("MInt", [digits]) => ast::ModuleArg::Int(text(digits)?.to_string(), self.span()?),
            ("MChar", [value]) => ast::ModuleArg::Char(text(value)?.to_string(), self.span()?),
            ("MUnit", []) => ast::ModuleArg::Unit(self.span()?),
            _ => return Err(err("invalid module argument")),
        })).collect::<R<Vec<_>>>()?;
        let members = array(members)?.iter().map(|member| {
            let [name, as_name] = array(member)? else { return Err(err("invalid import member")) };
            let name = self.name(name)?;
            let as_name = match as_name { J::Null => None, n => Some(self.name(n)?) };
            Ok(ast::ImportMember { name, as_name })
        }).collect::<R<Vec<_>>>()?;
        let hidden = self.segments(hidden)?;
        Ok(ast::Import { path, alias, args, members, hidden, span })
    }

    /// Rebuild one header declaration of `home`.
    #[crate::grows_stack]
    pub(crate) fn header(&mut self, home: &str, value: &J) -> R<Decl> {
        Ok(match parts(value)? {
            ("DAttributed", [attrs, row]) => {
                let attrs = self.attributes(attrs)?;
                Decl::Attributed { attrs, inner: Box::new(self.header(home, row)?) }
            }
            ("DImport", _) => Decl::Import(self.import(value)?),
            ("DExport", [items]) => {
                let span = self.span()?;
                let items = array(items)?.iter().map(|item| Ok(match parts(item)? {
                    ("XName", [name]) => ast::ExportItem::Name(self.name(name)?),
                    ("XMember", [path]) => ast::ExportItem::Member(ast::ConPath { segments: self.segments(path)? }),
                    ("XFull", [path]) => ast::ExportItem::Full(ast::ConPath { segments: self.segments(path)? }),
                    ("XModule", [path]) => ast::ExportItem::Module(ast::ModPath { segments: self.segments(path)? }),
                    _ => return Err(err("invalid export item")),
                })).collect::<R<Vec<_>>>()?;
                Decl::Export(ast::ExportDecl { items, span })
            }
            ("DFixity", [assoc, prec, ops]) => {
                let span = self.span()?;
                let assoc = match text(assoc)? { "left" => ast::Assoc::Left, "right" => ast::Assoc::Right, _ => ast::Assoc::None };
                let J::Num(prec) = prec else { return Err(err("invalid precedence")) };
                let prec = u8::try_from(*prec).map_err(|_| err("invalid precedence"))?;
                Decl::Fixity(ast::FixityDecl { assoc, prec, ops: self.segments(ops)?, span })
            }
            ("DSig", [def, modifier, ty]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let modifier = match modifier { J::Null => None, m => Some(self.name(m)?) };
                Decl::ValueSig { name, modifier, ty: self.ty(ty)?, span }
            }
            ("DTransparent" | "DWorld", [_, J::Num(_), modifier, equation]) => {
                let modifier = match modifier { J::Null => None, m => Some(self.name(m)?) };
                let eq = std::sync::Arc::new(self.equation(equation)?);
                Decl::Equation { eq, modifier }
            }
            ("DMeta", [J::Num(_), row]) => Decl::Meta(self.meta_decl(home, row)?),
            ("DMachine", [def, state, init, actions, fair, strong, each, strong_each, symmetry, limit, observe]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let state = self.ty(state)?;
                let init = self.term(init)?;
                let actions = array(actions)?.iter().map(|action| {
                    let [label, target] = array(action)? else { return Err(err("invalid machine action")) };
                    let mut name = super::types::bound_name(ast::RefKind::Value, text(target)?, self.span()?)?;
                    name.text = text(label)?.into();
                    Ok(name)
                }).collect::<R<Vec<_>>>()?;
                let fair = self.segments(fair)?;
                let strong_fair = self.segments(strong)?;
                let fair_each = self.segments(each)?;
                let strong_fair_each = self.segments(strong_each)?;
                let symmetry = array(symmetry)?.iter().map(|t| self.reference(ast::RefKind::Type, t)).collect::<R<Vec<_>>>()?;
                let max_states = match limit {
                    J::Null => None,
                    J::Num(n) => Some(usize::try_from(*n).map_err(|_| err("machine state limit overflow"))?),
                    _ => return Err(err("invalid machine state limit")),
                };
                let observe = match observe { J::Null => None, term => Some(self.term(term)?) };
                Decl::Machine(ast::MachineDecl { name, state, init, actions, fair, strong_fair,
                    fair_each, strong_fair_each, symmetry, max_states, observe, props: Vec::new(), span })
            }
            ("DForeign", [import, abi, symbol, def, ty]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                Decl::Foreign(ast::ForeignDecl { is_import: boolean(import)?, abi: text(abi)?.into(),
                    symbol: text(symbol)?.into(), name, ty: self.ty(ty)?, span })
            }
            ("DPrim", [def, ty, spec, bodies]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let ty = self.ty(ty)?;
                let spec = if matches!(spec, J::Null) {
                    None
                } else if matches!(parts(spec)?, ("ELam", _)) {
                    Some(self.term(spec)?)
                } else {
                    let ("EVar", [symbol]) = parts(spec)? else { return Err(err("unsupported primitive specification")) };
                    let name = super::types::bound_name(ast::RefKind::Value, text(symbol)?, self.span()?)?;
                    Some(ast::Term::Var(ast::VarPath { quals: Vec::new(), name }))
                };
                let bodies = array(bodies)?.iter().map(|row| self.prim_body(row)).collect::<R<Vec<_>>>()?;
                Decl::Prim(ast::PrimDecl { name, ty, spec, bodies, span })
            }
            ("DProp", [def, params, body]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                Decl::Prop(ast::PropDecl { name, params, body: self.ty(body)?, span })
            }
            ("DData", [def, params, kind, ctors, deriving]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let kind = self.optional_type(kind)?;
                let ctors = self.constructors(home, ctors)?;
                let deriving = self.deriving(deriving)?;
                Decl::Data(ast::DataDecl { name, mult: None, opaque: false, params, kind, body: ast::DataBody::Ctors(ctors), deriving, span })
            }
            ("DData", [def, params, kind, ctors, deriving, mult, opaque]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let kind = self.optional_type(kind)?;
                let mult = match mult {
                    J::Null => None,
                    m => {
                        let mspan = self.span()?;
                        Some(Name::new(text(m)?, mspan))
                    }
                };
                let opaque = boolean(opaque)?;
                let ctors = self.constructors(home, ctors)?;
                let deriving = self.deriving(deriving)?;
                Decl::Data(ast::DataDecl { name, mult, opaque, params, kind, body: ast::DataBody::Ctors(ctors), deriving, span })
            }
            ("DRecord", [def, params, kind, ctor, fields, deriving]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let kind = self.optional_type(kind)?;
                let ctor = match ctor { J::Null => None, c => Some(self.definition(home, c)?) };
                let fields = self.fields(fields)?;
                let deriving = self.deriving(deriving)?;
                Decl::Data(ast::DataDecl { name, mult: None, opaque: false, params, kind, body: ast::DataBody::Record { ctor, fields }, deriving, span })
            }
            ("DRecord", [def, params, kind, ctor, fields, deriving, mult, opaque]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let kind = self.optional_type(kind)?;
                let mult = match mult {
                    J::Null => None,
                    m => {
                        let mspan = self.span()?;
                        Some(Name::new(text(m)?, mspan))
                    }
                };
                let opaque = boolean(opaque)?;
                let ctor = match ctor { J::Null => None, c => Some(self.definition(home, c)?) };
                let fields = self.fields(fields)?;
                let deriving = self.deriving(deriving)?;
                Decl::Data(ast::DataDecl { name, mult, opaque, params, kind, body: ast::DataBody::Record { ctor, fields }, deriving, span })
            }
            ("DOpenData", [def, scope, params, kind, ctors, deriving]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let kind = self.optional_type(kind)?;
                let ctors = self.constructors(home, ctors)?;
                let deriving = self.deriving(deriving)?;
                Decl::OpenData(ast::OpenDataDecl { name, scope: open_scope(scope)?, params, kind, ctors, deriving, span })
            }
            ("DExtend", [target, ctors]) => {
                let span = self.span()?;
                let target = self.reference(ast::RefKind::Type, target)?;
                Decl::Extend(ast::ExtendDecl { target, ctors: self.constructors(home, ctors)?, span })
            }
            ("DCodata", [def, params, fields, deriving]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let fields = self.fields(fields)?;
                Decl::Codata(ast::CodataDecl { name, params, fields, deriving: self.deriving(deriving)?, span })
            }
            ("DTypeAlias", [def, params, kind, rhs]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let kind = self.optional_type(kind)?;
                Decl::TypeAlias(ast::TypeAliasDecl { name, params, kind, rhs: self.ty(rhs)?, span })
            }
            ("DTypeFamily", [def, params, kind, closed, equations]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let return_kind = self.optional_type(kind)?;
                let eqs = array(equations)?.iter().map(|equation| {
                    let [args, rhs] = array(equation)? else { return Err(err("invalid type family equation")) };
                    let span = self.span()?;
                    let head = Name::new(name.text.clone(), self.span()?);
                    let lhs_args = self.types(args)?;
                    Ok(ast::TypeFamilyEq { head, lhs_args, rhs: self.ty(rhs)?, span })
                }).collect::<R<Vec<_>>>()?;
                Decl::TypeFamily(ast::TypeFamilyDecl { name, params, return_kind, closed: boolean(closed)?, eqs, span })
            }
            ("DTypeInstance", [family, args, rhs]) => {
                let span = self.span()?;
                let family = self.reference(ast::RefKind::Type, family)?;
                let lhs_args = self.types(args)?;
                Decl::TypeInstance(ast::TypeInstanceDecl { family, lhs_args, rhs: self.ty(rhs)?, span })
            }
            ("DOpaque", [def, params, kind]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                Decl::OpaqueType(ast::OpaqueTypeDecl { name, mult: None, params, kind: self.ty(kind)?, span })
            }
            ("DOpaque", [def, params, kind, mult]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let kind = self.ty(kind)?;
                let mult = match mult {
                    J::Null => None,
                    m => {
                        let mspan = self.span()?;
                        Some(Name::new(text(m)?, mspan))
                    }
                };
                Decl::OpaqueType(ast::OpaqueTypeDecl { name, mult, params, kind, span })
            }
            ("DEffect", [def, params, kinds_given, ops]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let mut names = Vec::new();
                let mut kinds = Vec::new();
                for param in array(params)? {
                    let [label, kind] = array(param)? else { return Err(err("invalid effect parameter")) };
                    names.push(self.name(label)?);
                    kinds.push(optional_text(kind)?.map(str::to_string));
                }
                if !boolean(kinds_given)? { kinds.clear(); }
                let mut out_ops = Vec::new();
                let mut multishot = Vec::new();
                for op in array(ops)? {
                    let [def, ty, flag] = array(op)? else { return Err(err("invalid effect operation")) };
                    let label = self.definition(home, def)?;
                    out_ops.push((label, self.ty(ty)?));
                    multishot.push(boolean(flag)?);
                }
                Decl::Effect(ast::EffectDecl { name, params: names, param_kinds: kinds, ops: out_ops, op_multishot: multishot, span })
            }
            ("DSignature", [def, params, methods, defaults, laws]) => {
                let span = self.span()?;
                let name = self.definition(home, def)?;
                let params = self.params(params)?;
                let methods = self.typed_names(methods)?;
                let defaults = array(defaults)?.iter().map(|eq| self.equation(eq)).collect::<R<Vec<_>>>()?;
                let laws = self.typed_names(laws)?;
                Decl::Signature(ast::SigDecl { name, params, type_members: Vec::new(), member_decls: Vec::new(), methods, defaults, laws, span })
            }
            ("DResolve", [named, name, params, binders, target, parent, clauses]) => {
                let span = self.span()?;
                let name = match name { J::Null => None, n => Some(self.definition(home, n)?) };
                let params = self.segments(params)?;
                let forall_binders = self.params(binders)?;
                let target = self.ty(target)?;
                let extending = self.optional_type(parent)?;
                let clauses = array(clauses)?.iter().map(|clause| {
                    let [label, order, guard, sigs, methods] = array(clause)? else { return Err(err("invalid resolve clause")) };
                    let span = self.span()?;
                    let name = match label { J::Null => None, n => Some(self.name(n)?) };
                    let order = array(order)?.iter().map(|edge| {
                        let [before, name] = array(edge)? else { return Err(err("invalid resolve edge")) };
                        let name = self.name(name)?;
                        Ok(if boolean(before)? { ast::ResolveOrderRel::Before(name) } else { ast::ResolveOrderRel::After(name) })
                    }).collect::<R<Vec<_>>>()?;
                    let guard = self.ty(guard)?;
                    let method_sigs = self.typed_names(sigs)?;
                    let methods = array(methods)?.iter().map(|eq| self.equation(eq)).collect::<R<Vec<_>>>()?;
                    Ok(ast::ResolveClause { name, order, guard, method_sigs, methods, span })
                }).collect::<R<Vec<_>>>()?;
                Decl::Resolve(ast::ResolveDecl { named: boolean(named)?, name, params, forall_binders, target, extending, clauses, span })
            }
            ("DInstanceHead", [named, name, params, binders, ctx, target, sigs]) => {
                let span = self.span()?;
                let name = match name { J::Null => None, n => Some(self.definition(home, n)?) };
                let params = self.segments(params)?;
                let forall_binders = self.params(binders)?;
                let ctx = self.bounds(ctx)?;
                let target = self.ty(target)?;
                let method_sigs = self.typed_names(sigs)?;
                Decl::Instance(ast::InstDecl {
                    named: boolean(named)?, name, params, forall_binders, ctx, target,
                    methods: Vec::new(), method_sigs,
                    method_attrs: Vec::new(),
                    repr_builders: Vec::new(), repr_justifies: Vec::new(), repr_specializes: Vec::new(),
                    resolve_ladder: None, resolve_rank: 0,
                    span,
                })
            }
            _ => return Err(err("unsupported or malformed header row")),
        })
    }
}
