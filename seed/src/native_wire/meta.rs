//! Relational declarations in the header table. Table paths are syntax
//! resolved by the defining module's meta registry, not ordinary values.
//! Local binders and ordinary references use the same codec as defaults.
use super::types::{params_syntax, type_syntax, Decoder};
use super::terms::{equation_syntax, term_syntax};
use super::{array, boolean, err, local, node, parts, text, Encoder, J, R};
use crate::ast::{self, FactPayload, MetaDecl as M, TableQueryKind, TableScope};

impl Encoder<'_> {
    fn table_ref(&self, table: &ast::TableRef) -> J {
        self.at(table.span);
        let scope = match table.scope {
            None => J::Null,
            Some(TableScope::Local) => "local".into(),
            Some(TableScope::Package) => "package".into(),
            Some(TableScope::World) => "world".into(),
        };
        node("Table", [scope, self.segments(&table.path.segments)])
    }

    pub(super) fn row_fields(&self, fields: &[ast::RecordFieldInit], scope: &[String]) -> R<J> {
        Ok(J::Arr(fields.iter().map(|field| {
            let ast::RecordFieldInit::Field { path, value, span } = field else { return Err(err("spliced row field")) };
            self.at(*span);
            let path = path.iter().map(|part| {
                let ast::OpticSeg::Field(name) = part else { return Err(err("expected a field path")) };
                self.at(name.span);
                Ok(J::from(name.text.as_str()))
            }).collect::<R<Vec<_>>>()?;
            let value = match value { Some(t) => self.carried_term(t, scope)?, None => J::Null };
            Ok(J::Arr(vec![J::Arr(path), value]))
        }).collect::<R<_>>()?))
    }

    pub(super) fn query(&self, table: &ast::TableRef, kind: &TableQueryKind, scope: &[String]) -> R<J> {
        let table = self.table_ref(table);
        Ok(match kind {
            TableQueryKind::Keyed(fields) => node("EQuery", [table, self.row_fields(fields, scope)?]),
            TableQueryKind::LatticeIndex(keys) => node("EProbe", [table, self.carried_terms(keys, scope)?]),
        })
    }

    fn carried_terms(&self, terms: &[ast::Term], scope: &[String]) -> R<J> {
        Ok(J::Arr(terms.iter().map(|t| self.carried_term(t, scope)).collect::<R<_>>()?))
    }

    pub(super) fn meta_decl(&self, decl: &M) -> R<J> {
        self.at(decl.span());
        let row = match decl {
            M::Table { name, fields, .. } => node("TableDecl", [self.named(name), self.fields(fields)?]),
            M::Lattice { name, params, ty, .. } => node("Lattice", [self.named(name), self.params(params)?, self.ty(ty)?]),
            M::Attr { name, params, payload, targets, .. } => node("Attr", [self.named(name), self.params(params)?,
                self.optional_type(payload)?, self.segments(targets)]),
            M::Rule { scoped, name, ty, body, .. } => node("Rule", [self.named(name), (*scoped).into(),
                self.optional_type(ty)?, self.carried_term(body, &[])?]),
            M::Lint { scoped, name, body, .. } => node("Lint", [self.named(name), (*scoped).into(), self.carried_term(body, &[])?]),
            M::Test { name, body, .. } => node("Test", [name.into(), self.carried_term(body, &[])?]),
            M::FnSig { name, ty, .. } => node("FnSig", [self.named(name), self.ty(ty)?]),
            M::FnEq { eq } => node("FnEq", [self.equation(eq)?]),
            M::Fact { scoped, table, payload, .. } => {
                let table = self.table_ref(table);
                let payload = match payload {
                    FactPayload::Row(fields) => node("Row", [self.row_fields(fields, &[])?]),
                    FactPayload::LatticeCell { keys, value } => node("Cell", [self.carried_terms(keys, &[])?, self.carried_term(value, &[])?]),
                };
                node("Fact", [(*scoped).into(), table, payload])
            }
            M::UseMeta { path, args, alias, .. } => {
                let path = self.segments(&path.segments);
                let args = self.carried_terms(args, &[])?;
                let alias = match alias { Some(n) => { self.at(n.span); n.text.as_str().into() } None => J::Null };
                node("Use", [path, args, alias])
            }
            M::Snapshot { name, options, table, .. } => {
                // The input expression runs only at the producer. Replay
                // uses the typed rows frozen beside this declaration.
                let name = self.named(name);
                let options = options.iter().map(|(key, value)| {
                    self.at(key.span);
                    Ok(J::Arr(vec![key.text.as_str().into(), self.carried_term(value, &[])?]))
                }).collect::<R<Vec<_>>>()?;
                let table = table.as_ref().map_or(J::Null, |t| self.segments(&t.segments));
                node("Snapshot", [name, J::Arr(options), table])
            }
            M::Insert { table, rows, .. } => {
                node("Insert", [self.carried_term(table, &[])?, self.carried_term(rows, &[])?])
            }
        };
        Ok(row)
    }
}

fn scope(value: &J) -> R<Option<TableScope>> {
    if matches!(value, J::Null) { return Ok(None); }
    Ok(Some(match text(value)? {
        "local" => TableScope::Local,
        "package" => TableScope::Package,
        "world" => TableScope::World,
        _ => return Err(err("invalid table scope")),
    }))
}

pub(super) fn path_syntax(path: &J) -> R<()> {
    let parts = array(path)?;
    if parts.is_empty() { return Err(err("empty meta path")); }
    for part in parts { local(text(part)?)?; }
    Ok(())
}

fn table_syntax(value: &J) -> R<()> {
    let ("Table", [visibility, path]) = parts(value)? else { return Err(err("malformed table path")) };
    scope(visibility)?;
    path_syntax(path)
}

pub(super) fn fields_syntax(fields: &J) -> R<()> {
    for field in array(fields)? {
        let [path, value] = array(field)? else { return Err(err("malformed row field")) };
        path_syntax(path)?;
        if !matches!(value, J::Null) { term_syntax(value)?; }
    }
    Ok(())
}

pub(super) fn query_syntax(tag: &str, table: &J, terms: &J) -> R<()> {
    table_syntax(table)?;
    if tag == "EQuery" { fields_syntax(terms)?; }
    else { for key in array(terms)? { term_syntax(key)?; } }
    Ok(())
}

pub(super) fn declaration_syntax(row: &J, mut define: impl FnMut(&'static str, &J) -> R<()>) -> R<()> {
    match parts(row)? {
        ("TableDecl", [def, fields]) => { define("meta-table", def)?; super::headers::fields_syntax(fields)?; }
        ("Lattice", [def, params, ty]) => { define("meta-table", def)?; params_syntax(params)?; type_syntax(ty)?; }
        ("Attr", [def, params, ty, targets]) => {
            define("meta-attribute", def)?;
            params_syntax(params)?;
            if !matches!(ty, J::Null) { type_syntax(ty)?; }
            super::headers::segments_syntax(targets)?;
        }
        ("Rule", [def, scoped, ty, body]) => {
            define("meta-rule", def)?;
            boolean(scoped)?;
            if !matches!(ty, J::Null) { type_syntax(ty)?; }
            term_syntax(body)?;
        }
        ("Lint", [def, scoped, body]) => { define("meta-rule", def)?; boolean(scoped)?; term_syntax(body)?; }
        ("Test", [name, body]) => { text(name)?; term_syntax(body)?; }
        ("FnSig", [def, ty]) => { define("meta-fn", def)?; type_syntax(ty)?; }
        ("FnEq", [body]) => equation_syntax(body)?,
        ("Fact", [scoped, table, payload]) => {
            boolean(scoped)?;
            table_syntax(table)?;
            match parts(payload)? {
                ("Row", [fields]) => fields_syntax(fields)?,
                ("Cell", [keys, value]) => { for k in array(keys)? { term_syntax(k)?; } term_syntax(value)?; }
                _ => return Err(err("malformed fact payload")),
            }
        }
        ("Snapshot", [def, options, table]) => {
            define("meta-snapshot", def)?;
            for option in array(options)? {
                let [key, value] = array(option)? else { return Err(err("malformed snapshot option")) };
                local(text(key)?)?;
                term_syntax(value)?;
            }
            if !matches!(table, J::Null) { path_syntax(table)?; }
        }
        ("Use", [path, args, alias]) => {
            path_syntax(path)?;
            for arg in array(args)? { term_syntax(arg)?; }
            if !matches!(alias, J::Null) { local(text(alias)?)?; }
        }
        ("Insert", [table, rows]) => {
            term_syntax(table)?;
            term_syntax(rows)?;
        }
        _ => return Err(err("malformed meta declaration")),
    }
    Ok(())
}

impl Decoder<'_> {
    fn table_ref(&mut self, value: &J) -> R<ast::TableRef> {
        let ("Table", [visibility, path]) = parts(value)? else { return Err(err("malformed table reference")) };
        let span = self.span()?;
        Ok(ast::TableRef { scope: scope(visibility)?, path: ast::ConPath { segments: self.segments(path)? }, span })
    }

    pub(super) fn row_fields(&mut self, value: &J) -> R<Vec<ast::RecordFieldInit>> {
        array(value)?.iter().map(|row| {
            let [path, value] = array(row)? else { return Err(err("malformed row field")) };
            let span = self.span()?;
            let path = self.segments(path)?.into_iter().map(ast::OpticSeg::Field).collect();
            let value = match value { J::Null => None, term => Some(self.term(term)?) };
            Ok(ast::RecordFieldInit::Field { path, value, span })
        }).collect()
    }

    pub(super) fn query(&mut self, tag: &str, table: &J, args: &J) -> R<ast::Term> {
        let span = self.span()?;
        let table = self.table_ref(table)?;
        let kind = if tag == "EQuery" { TableQueryKind::Keyed(self.row_fields(args)?) }
            else { TableQueryKind::LatticeIndex(self.terms(args)?) };
        Ok(ast::Term::TableQuery { table, kind, span })
    }

    pub(super) fn meta_decl(&mut self, home: &str, value: &J) -> R<M> {
        let span = self.span()?;
        Ok(match parts(value)? {
            ("TableDecl", [def, fields]) => M::Table { name: self.definition(home, def)?, fields: self.fields(fields)?, span },
            ("Lattice", [def, params, ty]) => M::Lattice { name: self.definition(home, def)?, params: self.params(params)?, ty: self.ty(ty)?, span },
            ("Attr", [def, params, ty, targets]) => M::Attr { name: self.definition(home, def)?, params: self.params(params)?,
                payload: self.optional_type(ty)?, targets: self.segments(targets)?, span },
            ("Rule", [def, scoped, ty, body]) => M::Rule { scoped: boolean(scoped)?, name: self.definition(home, def)?,
                ty: self.optional_type(ty)?, body: self.term(body)?, span },
            ("Lint", [def, scoped, body]) => M::Lint { scoped: boolean(scoped)?, name: self.definition(home, def)?, body: self.term(body)?, span },
            ("Test", [name, body]) => M::Test { name: text(name)?.into(), body: self.term(body)?, span },
            ("FnSig", [def, ty]) => M::FnSig { name: self.definition(home, def)?, ty: self.ty(ty)?, span },
            ("FnEq", [body]) => M::FnEq { eq: std::sync::Arc::new(self.equation(body)?) },
            ("Fact", [scoped, table, payload]) => {
                let table = self.table_ref(table)?;
                let payload = match parts(payload)? {
                    ("Row", [fields]) => FactPayload::Row(self.row_fields(fields)?),
                    ("Cell", [keys, value]) => FactPayload::LatticeCell { keys: self.terms(keys)?, value: self.term(value)? },
                    _ => return Err(err("malformed fact payload")),
                };
                M::Fact { scoped: boolean(scoped)?, table, payload, span }
            }
            ("Snapshot", [def, options, table]) => {
                let name = self.definition(home, def)?;
                let options = array(options)?.iter().map(|option| {
                    let [key, value] = array(option)? else { return Err(err("malformed snapshot option")) };
                    Ok((self.name(key)?, self.term(value)?))
                }).collect::<R<Vec<_>>>()?;
                let table = match table {
                    J::Null => None,
                    path => Some(ast::ConPath { segments: self.segments(path)? }),
                };
                M::Snapshot { name, options, table, source: None, span }
            }
            ("Use", [path, args, alias]) => M::UseMeta {
                path: ast::ModPath { segments: self.segments(path)? }, args: self.terms(args)?,
                alias: match alias { J::Null => None, n => Some(self.name(n)?) }, span,
            },
            ("Insert", [table, rows]) => M::Insert {
                table: self.term(table)?,
                rows: self.term(rows)?,
                span,
            },
            _ => return Err(err("malformed meta declaration")),
        })
    }
}
