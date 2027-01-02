// Definition-site contracts for rank-one values and class dictionaries.
// Kernel regions and closed builtin effects retain their checked syntax.
// Class methods can also retain a bare, universally quantified effect row.
// Display spellings must never be used to guess a nominal's definition.

#[derive(Clone)]
struct DefinitionScheme {
    text: String,
    display: Option<String>,
    references: std::collections::BTreeSet<(String, String)>,
    con_params: Vec<(String, usize)>,
    measure_calls: std::collections::BTreeSet<String>,
    instance_header: Option<DefinitionInstanceHeader>,
    quantifiers: Vec<crate::interface::QuantifierExport>,
}

#[derive(Clone)]
struct DefinitionInstanceHeader {
    class: String,
    target: String,
    context: Vec<String>,
}

// Every portable predicate binder retains its actual checked carrier sort.
// Machine values may be compared as mathematical readings, but their
// arithmetic is an opaque computation and cannot be serialized as exact +/−/*.
#[derive(Clone, Copy, PartialEq, Eq)]
enum InterfaceIndexSort { Mathematical, Machine, Ieee, Bytes }

#[derive(Clone, Copy, PartialEq, Eq)]
enum SchemeSubject { Value, Proof, Instance }
#[derive(Default)]
struct InterfaceIndexScope {
    locals: std::collections::BTreeMap<String, InterfaceIndexSort>,
    propositions: std::collections::BTreeSet<String>,
    allow_measures: bool,
    measure_calls: std::cell::RefCell<std::collections::BTreeSet<String>>,
}

/// Preserve written usage in portable arrow syntax after the signature has been checked.
fn interface_arrow(mult: Option<&ast::Name>, checked: Option<Mult>, effects: &str) -> Option<String> {
    let eff = if effects.is_empty() {
        String::new()
    } else {
        format!(" {effects}")
    };
    match mult {
        None => Some(format!("->{eff}")),
        Some(name) => {
            let usage = Mult::parse(&name.text)?;
            if checked.is_some_and(|actual| actual != usage) { return None }
            Some(format!("{} ->{eff}", usage.spelling()?))
        }
    }
}

impl Checker {
    #[crate::grows_stack]
    fn interface_index_sort(&self, ty: &Ty, seen: &mut Vec<Ty>) -> Option<InterfaceIndexSort> {
        use InterfaceIndexSort::*;
        let direct = match ty {
            Ty::Nat | Ty::Int => Some(Mathematical),
            // Integer/code-point readings are mathematical inside predicates.
            // IEEE values retain classifier predicates, never exact index arithmetic.
            Ty::Prim(scalar) => Some(if scalar.is_float() { Ieee } else { Machine }),
            Ty::Bytes => Some(Bytes),
            _ => None,
        };
        if direct.is_some() { return direct }
        if !matches!(ty, Ty::Adt(..)) || seen.contains(ty) { return None }
        seen.push(ty.clone());
        self.refine_view(ty).and_then(|v| v.base)
            .and_then(|base| self.interface_index_sort(&base, seen))
    }

    fn bind_interface_index(&self, scope: &mut InterfaceIndexScope, name: &str, ty: &Ty) {
        if let Some(sort) = self.interface_index_sort(ty, &mut Vec::new()) {
            scope.locals.insert(name.to_string(), sort);
        }
    }

    fn interface_measure_signature(&self, identity: &str) -> Option<(Vec<InterfaceIndexSort>, InterfaceIndexSort)> {
        let value = self.lookup_qualified_by_fn_id(identity)?;
        let sc = &value.scheme;
        if !sc.params.is_empty() || !sc.evidence_params.is_empty() || !sc.idx_params.is_empty() || !sc.val_params.is_empty()
            || !sc.prop_params.is_empty() || !sc.region_params.is_empty() || !sc.row_params.is_empty()
            || !sc.ctx.is_empty() || !sc.obligs.is_empty() { return None }
        let convert = |ty: &Ty| match ty {
            Ty::Nat | Ty::Int => Some(InterfaceIndexSort::Mathematical),
            Ty::Prim(Scalar::I64) => Some(InterfaceIndexSort::Machine),
            _ => None,
        };
        let mut ty = &sc.ty;
        let mut parameters = Vec::new();
        while let Ty::Fun(domain, _, row, result) = ty {
            if !row.is_pure() { return None }
            parameters.push(convert(domain)?);
            ty = result;
        }
        let result = self.interface_index_sort(ty, &mut Vec::new())?;
        if matches!(result, InterfaceIndexSort::Bytes | InterfaceIndexSort::Ieee) { return None }
        Some((parameters, result))
    }

    #[crate::grows_stack]
    fn portable_index(&self, term: &ITerm, scope: &InterfaceIndexScope) -> Option<(ITerm, InterfaceIndexSort)> {
        use InterfaceIndexSort::*;
        Some(match term {
            ITerm::Var(n) => {
                let sort = *scope.locals.get(n.as_str())?;
                if sort == Bytes { return None }
                (term.clone(), sort)
            }
            ITerm::Num(_) => (term.clone(), Mathematical),
            ITerm::Bin(op, a, b) => {
                let (left, ls) = self.portable_index(a, scope)?;
                let (right, rs) = self.portable_index(b, scope)?;
                // Machine scalars (e.g. `I64` offsets in `bytes-load-u128-at`) are
                // read mathematically inside predicates (matching Stage 3's
                // `predicate-math-carrier`), so arithmetic over them stays portable.
                if matches!(ls, Bytes | Ieee) || matches!(rs, Bytes | Ieee) { return None }
                (ITerm::Bin(*op, Box::new(left), Box::new(right)), Mathematical)
            }
            ITerm::App(f, args) if matches!(&**f, ITerm::Fn(n) if n == BYTE_LENGTH_INDEX) => {
                let [ITerm::Var(n)] = args.as_slice() else { return None };
                if scope.locals.get(n.as_str()) != Some(&Bytes) { return None }
                (ITerm::app_fn("b.bytesLen", vec![ITerm::Var(*n)]), Mathematical)
            }
            ITerm::App(f, args) if scope.allow_measures => {
                let ITerm::Fn(identity) = &**f else { return None };
                let (parameters, result) = self.interface_measure_signature(identity)?;
                if parameters.len() != args.len() { return None }
                let mut arguments = Vec::new();
                for (argument, expected) in args.iter().zip(parameters) {
                    let (value, actual) = self.portable_index(argument, scope)?;
                    if actual != expected { return None }
                    arguments.push(value);
                }
                scope.measure_calls.borrow_mut().insert(identity.clone().to_string());
                (ITerm::app_fn(identity.clone(), arguments), result)
            }
            _ => return None,
        })
    }

    #[crate::grows_stack]
    fn portable_predicate(&self, term: &PTerm, scope: &InterfaceIndexScope, negation: bool) -> Option<PTerm> {
        Some(match term {
            PTerm::Lit(_) => term.clone(),
            PTerm::Var(name) if scope.propositions.contains(name) => term.clone(),
            PTerm::Cmp(op, a, b) => {
                let (left, ls) = self.portable_index(a, scope)?;
                let (right, rs) = self.portable_index(b, scope)?;
                if ls == InterfaceIndexSort::Ieee || rs == InterfaceIndexSort::Ieee { return None }
                PTerm::Cmp(*op, Box::new(left), Box::new(right))
            }
            PTerm::Eq(a, b) if negation => {
                let (left, ls) = self.portable_index(a, scope)?;
                let (right, rs) = self.portable_index(b, scope)?;
                if ls == InterfaceIndexSort::Ieee || rs == InterfaceIndexSort::Ieee { return None }
                PTerm::Eq(Box::new(left), Box::new(right))
            }
            PTerm::And(a, b) => PTerm::And(
                Box::new(self.portable_predicate(a, scope, negation)?),
                Box::new(self.portable_predicate(b, scope, negation)?)),
            PTerm::Or(a, b) => PTerm::Or(
                Box::new(self.portable_predicate(a, scope, negation)?),
                Box::new(self.portable_predicate(b, scope, negation)?)),
            PTerm::Not(p) if negation => PTerm::Not(Box::new(self.portable_predicate(p, scope, true)?)),
            PTerm::Pred(pf @ (PredFn::NonZero | PredFn::NotNaN | PredFn::Finite | PredFn::Positive | PredFn::NonNegative), value) => {
                PTerm::Pred(*pf, Box::new(self.portable_index(value, scope)?.0))
            }
            _ => return None,
        })
    }

    // Inspect supported kind syntax without calling conversion again:
    // metadata capture must not add new native inference constraints.
    #[crate::grows_stack]
    fn source_contract_kind(&self, kind: &ast::Type) -> Option<ParamKind> {
        match kind {
            ast::Type::Con(path, _) if path.parts().as_slice() == ["Type"] => Some(ParamKind::Type),
            ast::Type::Con(path, _) if path.parts().as_slice() == ["Row"] => Some(ParamKind::Row),
            ast::Type::Fun { arg, res, mult: None, .. }
                if !matches!(res.as_ref(), ast::Type::Comp(..))
                    && matches!(self.source_contract_kind(arg), Some(ParamKind::Type)) => {
                    match self.source_contract_kind(res)? {
                        ParamKind::Type => Some(ParamKind::Con(1)),
                        ParamKind::Con(n) => Some(ParamKind::Con(n + 1)),
                        _ => None,
                    }
                }
            _ => None,
        }
    }

    fn remember_interface_scheme(
        &mut self, module: &str, name: &str, source: &ast::Type,
        scheme: &Scheme, inherited: &[ast::TypeBinder],
    ) {
        self.remember_source_scheme(module, name, source, scheme, inherited, None, SchemeSubject::Value);
    }

    fn remember_interface_constructor(
        &mut self, module: &str, name: &str, source: &ast::Type,
        scheme: &Scheme, inherited: &[ast::TypeBinder],
    ) {
        // A constructor-local binder may be existential. Publishing it as
        // an ordinary universal would let a pattern's witness escape.
        if matches!(source, ast::Type::Forall(..)) { return }
        self.remember_source_scheme(module, name, source, scheme, inherited, None, SchemeSubject::Value);
    }

    fn remember_interface_instance(&mut self, source: &ast::InstDecl, info: &InstanceInfo, resolved: &ResolvedInstanceHeader) {
        // Conditional method preconditions and module arguments must not
        // disappear when an instance is imported as a dictionary factory.
        if !info.base
            && info.params.is_empty()
            && info.val_params.is_empty()
            && info.prop_params.is_empty()
            && info.row_params.is_empty()
            && info.region_params.is_empty()
            && info.ctx.is_empty()
            && !info.method_contracts.is_empty()
        {
            let head = Scheme::mono(Ty::Adt(info.target.class.clone().into(), info.target.args.clone()));
            self.remember_source_scheme(&info.module, &format!("@conditional-head:{}", info.name),
                &source.target, &head, &[], None, SchemeSubject::Instance);
        }
        if info.base || !info.method_obligs.is_empty()
            || info.ctx.iter().any(|c| matches!(c, InstCtx::Oblig(_))) { return }
        let mut scheme = Scheme::mono(Ty::Adt(info.target.class.clone().into(), info.target.args.clone()));
        scheme.params = info.params.clone();
        scheme.con_params = resolved.con_params.clone();
        scheme.val_params = info.val_params.clone();
        scheme.prop_params = info.prop_params.clone();
        scheme.row_params = info.row_params.clone();
        scheme.region_params = info.region_params.clone();
        scheme.quantifiers = resolved.quantifiers.clone();
        scheme.ctx = InstCtx::dicts(&info.ctx);
        let ty = if source.ctx.is_empty() {
            source.target.clone()
        } else {
            ast::Type::Constraint(source.ctx.clone(), Box::new(source.target.clone()), source.span)
        };
        self.remember_source_scheme(&info.module, &format!("@instance:{}", info.name),
            &ty, &scheme, &resolved.binders, None, SchemeSubject::Instance);
    }

    fn checked_conditional_method(
        &self, info: &InstanceInfo, definition: &InstanceDef, slot: usize, functions: &HashSet<&GlobalId>,
    ) -> Option<crate::interface::CheckedInstanceMethod> {
        if info.base || !info.params.is_empty() || !info.ctx.is_empty() { return None }
        if definition.tparams != 0 || definition.subdict_count != 0 { return None }
        let implementation = definition.methods.get(slot)?;
        let (_, method, scheme) = info.method_contracts.iter().find(|(index, _, _)| *index == slot)?;
        let body = if self.imported_modules.contains(&info.module) {
            // An imported implementation is not a local function. Its
            // signature and slot were reconstructed by check_instance.
            self.interface_method_schemes.get(implementation)?;
            let iface = self.fold_scx.as_ref()?.imported.get(&info.module)?;
            let table = iface.exports.extra.get("native_module")?;
            crate::native_wire::guarded_method(table, &definition.id.symbol(), method, |id| {
                self.lookup_qualified_by_fn_id(id).is_some_and(|value| {
                    matches!(value.kind, ValueKind::Prim(PrimOp::Nat(NatOp::Sub)))
                        && value_index_id(value) == id
                })
            }).filter(|body| Self::guarded_nat_arity(scheme) == Some(body.parameters as usize))
        } else {
            if !functions.contains(implementation) { return None }
            self.guarded_nat_body(implementation, scheme)
        };
        Some(crate::interface::CheckedInstanceMethod {
            head: self.resolved_interface_scheme(&info.module, &format!("@conditional-head:{}", info.name))?,
            implementation: implementation.to_string(),
            resolved: self.resolved_interface_scheme(&info.module, &format!("@conditional-method:{}:{slot}", info.name))?,
            body,
        })
    }

    fn remember_source_scheme(
        &mut self, module: &str, name: &str, source: &ast::Type,
        scheme: &Scheme, inherited: &[ast::TypeBinder], class: Option<&SigInfo>, subject: SchemeSubject,
    ) {
        let class_target = subject == SchemeSubject::Instance;
        if !scheme.evidence_params.is_empty() || !scheme.idx_params.is_empty()
            || scheme.val_params.iter().any(|(_, ty)| !matches!(ty, Ty::Nat | Ty::Int | Ty::Bytes)) { return }
        let mut references = std::collections::BTreeSet::new();
        let mut vars = Vec::new();
        let Some(mut prefix) = self.resolved_binders(inherited, scheme, &mut vars) else { return };
        if Self::has_explicit_top_forall(source) {
            // Regions inferred from a latent row need binders too, even when
            // the surface signature omitted an explicit forall (notably main).
            let mut explicit: Vec<String> = inherited.iter().map(|b| b.name.text.clone()).collect();
            let mut outer = source;
            loop {
                match outer {
                    ast::Type::Forall(binders, body, _) => {
                        explicit.extend(binders.iter().map(|b| b.name.text.clone()));
                        outer = body;
                    }
                    ast::Type::Constraint(_, body, _) => outer = body,
                    _ => break,
                }
            }
            for region in &scheme.region_params {
                if !explicit.contains(region) {
                    prefix.push(format!("{{{region}: Region}}"));
                    vars.push(region.clone().to_string());
                }
            }
        } else {
            let synced;
            let qs = if scheme.quantifiers.is_empty() {
                synced = scheme.clone().sync_legacy_quantifiers();
                &synced.quantifiers
            } else {
                &scheme.quantifiers
            };
            for q in qs {
                let qname = &q.name;
                if vars.contains(qname) {
                    continue;
                }
                let kind = match q.slot {
                    crate::types::QuantSlot::Region(_) => "Region".to_string(),
                    crate::types::QuantSlot::Row(_) => "Row".to_string(),
                    crate::types::QuantSlot::Prop(_) => "Prop".to_string(),
                    crate::types::QuantSlot::Val(i) => match scheme.val_params.get(i).map(|(_, c)| c) {
                        Some(ty @ (Ty::Nat | Ty::Int | Ty::Bytes)) => ty.to_string(),
                        _ => return,
                    },
                    crate::types::QuantSlot::Con(i) => {
                        let arity = scheme.con_params.get(i).map(|(_, n)| *n).unwrap_or(0);
                        vec!["Type"; arity + 1].join(" -> ")
                    }
                    crate::types::QuantSlot::Type(_) => "Type".to_string(),
                    crate::types::QuantSlot::Idx(_) => return,
                };
                prefix.push(if q.specificity == crate::types::Specificity::Inferred {
                    format!("{{{qname}: {kind}}}")
                } else {
                    format!("({qname}: {kind})")
                });
                vars.push(qname.clone());
            }
        }
        let mut context = Vec::new();
        let mut predicate_count = 0;

        if let Some(class) = class {
            references.insert((class.module.clone(), class.name.clone()));
            let args = class.params.iter().map(|p| format!(" {p}")).collect::<String>();
            let mut binder = "dict".to_string();
            while scheme.ctx.iter().skip(1).any(|(name, _)| name == &binder) { binder.push('_'); }
            context.push(format!("{binder}: {}.{}{args}", class.module, class.name));
        }
        // Hoist the scheme's outer binders and contexts into one forall.
        // A method's inherited parameters must not create a nested forall.
        let mut body = source;
        loop {
            match body {
                ast::Type::Forall(binders, next, _) => {
                    let Some(extra) = self.resolved_binders(binders, scheme, &mut vars) else { return };
                    prefix.extend(extra);
                    body = next;
                }
                ast::Type::Constraint(bounds, next, _) => {
                    for bound in bounds {
                        match bound {
                            ast::Oblig::Class(bound)
                                if bound.name.is_none() && self.lookup_sig(&bound.class).is_err() =>
                            {
                                predicate_count += 1;
                            }
                            ast::Oblig::Class(bound) => {
                                let Some(class) = self.resolved_source_constraint(bound, scheme, &vars, &mut references) else { return };
                                context.push(class);
                            }
                            ast::Oblig::Pred(_) => predicate_count += 1,
                            ast::Oblig::Preserves { .. } | ast::Oblig::Splice(..) => return,
                        }
                    }
                    body = next;
                }
                _ => break,
            }
        }
        if context.len() != scheme.ctx.len() || predicate_count != scheme.obligs.len() { return }
        let Some((predicates, measure_calls)) = self.resolved_numeric_preconditions(body, scheme) else { return };
        context.extend(predicates);
        let text = if class_target { self.resolved_source_class_type(body, scheme, &vars, &mut references) }
            else { self.resolved_checked_source_type(body, &scheme.ty, scheme, &vars, &mut references, &[], false) };
        // Equality over ordinary functions is a statement, not an
        // arithmetic refinement. Only explicit proofs carry a receipt for
        // that statement; never turn a call into a numeric measure here.
        let text = text.or_else(|| {
            if subject != SchemeSubject::Proof { return None }
            self.resolved_proof_equality(body, scheme, &vars, &mut references)
        });
        let Some(text) = text else { return };
        // Proof obligations use the existing positional display renderer.
        // Plain value displays share the checked owners and quantified kinds
        // while retaining the flat type applications used in public output.
        let display = if !class_target && class.is_none() && scheme.obligs.is_empty() {
            self.resolved_checked_source_type(body, &scheme.ty, scheme, &vars, &mut references, &[], true)
        } else {
            None
        };
        let instance_header = class_target.then(|| {
            // The checked class resolver emits its defining identity first.
            let class = text.split_once(' ').map_or(text.as_str(), |(owner, _)| owner);
            DefinitionInstanceHeader { class: class.to_owned(), target: text.clone(), context: context.clone() }
        });
        let render = |mut body| {
            if !context.is_empty() {
                if context.len() == 1 && !context[0].contains(": ") {
                    body = format!("{} => {body}", context[0]);
                } else {
                    body = format!("({}) => {body}", context.join(", "));
                }
            }
            if !prefix.is_empty() { body = format!("forall {}. {body}", prefix.join(" ")); }
            body
        };
        let text = render(text);
        let display = display.map(render);
        let synced;
        let qs = if scheme.quantifiers.is_empty() {
            synced = scheme.clone().sync_legacy_quantifiers();
            &synced.quantifiers
        } else {
            &scheme.quantifiers
        };
        let quantifiers = qs
            .iter()
            .map(|q| {
                let (slot_kind, slot_index) = match q.slot {
                    crate::types::QuantSlot::Type(i) => ("Type", i as u64),
                    crate::types::QuantSlot::Con(i) => ("Con", i as u64),
                    crate::types::QuantSlot::Idx(i) => ("Index", i as u64),
                    crate::types::QuantSlot::Val(i) => ("Val", i as u64),
                    crate::types::QuantSlot::Prop(i) => ("Prop", i as u64),
                    crate::types::QuantSlot::Row(i) => ("Row", i as u64),
                    crate::types::QuantSlot::Region(i) => ("Region", i as u64),
                };
                crate::interface::QuantifierExport {
                    name: q.name.clone(),
                    slot_kind: slot_kind.to_string(),
                    slot_index,
                    specific: q.specificity == crate::ast::Specificity::Specified,
                }
            })
            .collect();
        self.interface_source_schemes.insert((module.to_string(), name.to_string()), DefinitionScheme {
            text, display, references, con_params: scheme.con_params.clone(), measure_calls, instance_header, quantifiers,
        });
    }

    fn resolved_proof_equality(
        &self, mut source: &ast::Type, scheme: &Scheme, vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>,
    ) -> Option<String> {
        let mut checked = &scheme.ty;
        let mut scope = vars.to_vec();
        let mut args = Vec::new();
        let mut text = String::new();
        while let ast::Type::DepFun(name, domain, mult, result, _) = source {
            if scope.contains(&name.text) { return None }
            let (dom, usage, row, cod) = match checked {
                Ty::Fun(dom, usage, row, cod) | Ty::Pi { dom, mult: usage, eff: row, cod, .. } =>
                    (dom, usage, row, cod),
                _ => return None,
            };
            if !row.is_pure() { return None }
            let ty = self.resolved_checked_source_type(domain, dom, scheme, &scope, references, &args, false)?;
            let arrow = interface_arrow(mult.as_deref(), Some(*usage), "")?;
            text.push_str(&format!("(({}: {ty}) {arrow} ", name.text));
            scope.push(name.text.clone());
            args.push((Some(name.text.clone()), (**dom).clone()));
            checked = cod;
            source = result;
        }
        let Ty::Prp(predicate) = checked else { return None };
        let (left, right, prefix) = match &**predicate {
            PTerm::Cmp(crate::types::IdxCmp::Eq, a, b) => (a, b, false),
            PTerm::Eq(a, b) => (a, b, true),
            _ => return None,
        };
        let parameters = scheme.params.iter().map(|name| crate::interface::ParameterExport {
            name: name.clone(), kind: "Type".into(), implicit: false,
        }).collect::<Vec<_>>();
        let names = &scope[vars.len()..];
        if prefix { text.push_str("Eq "); }
        self.write_proof_operand(left, names, &parameters, references, &mut text)?;
        text.push_str(if prefix { " " } else { " == " });
        self.write_proof_operand(right, names, &parameters, references, &mut text)?;
        for _ in names { text.push(')'); }
        Some(text)
    }

    #[crate::grows_stack]
    fn write_proof_operand(
        &self, term: &ITerm, names: &[String], parameters: &[crate::interface::ParameterExport],
        references: &mut std::collections::BTreeSet<(String, String)>, out: &mut String,
    ) -> Option<()> {
        let global = |id: &str, out: &mut String| {
            match id {
                "True" | "<builtin>.True" => out.push_str("True"),
                "False" | "<builtin>.False" => out.push_str("False"),
                _ => {
                    let (module, _) = id.split_once('.')?;
                    if module == "<builtin>" { return None }
                    let value = self.lookup_qualified_by_fn_id(id)?;
                    if value_index_id(value) != id { return None }
                    out.push_str(id);
                }
            }
            Some(())
        };
        match term {
            ITerm::Var(var) => {
                let name = var.as_str();
                if let Some(index) = name.strip_prefix("$a") {
                    out.push_str(names.get(index.parse::<usize>().ok()?)?);
                } else if names.iter().any(|n| n == name) {
                    out.push_str(name);
                } else { return None }
            }
            ITerm::Num(n) => out.push_str(n.as_str()),
            ITerm::Fn(id) => global(id.as_str(), out)?,
            ITerm::Inst(call) if call.dictionaries.is_empty() && call.arguments.is_empty() => {
                let IndexHead::Function(id) = &call.head else { return None };
                out.push('(');
                global(id, out)?;
                for ty in &call.types {
                    out.push_str(" @(");
                    out.push_str(&self.interface_usage_field_refs(ty, parameters, true, references)?);
                    out.push(')');
                }
                out.push(')');
            }
            ITerm::App(head, arguments) => {
                out.push('(');
                self.write_proof_operand(head, names, parameters, references, out)?;
                for argument in arguments {
                    out.push(' ');
                    self.write_proof_operand(argument, names, parameters, references, out)?;
                }
                out.push(')');
            }
            _ => return None,
        }
        Some(())
    }

    #[crate::grows_stack]
    fn resolved_source_constraint(
        &self, bound: &ast::Constraint, scheme: &Scheme, vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>,
    ) -> Option<String> {
        let app = self.resolved_source_class_application(&bound.class, &bound.args, scheme, vars, references)?;
        match bound.name.as_ref() {
            Some(n) => Some(format!("{}: {app}", n.text)),
            None => Some(app),
        }
    }

    fn resolved_source_class_type(
        &self, source: &ast::Type, scheme: &Scheme, vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>,
    ) -> Option<String> {
        let mut head = source;
        let mut args = Vec::new();
        while let ast::Type::App(f, arg, _) = head { args.push((**arg).clone()); head = f; }
        args.reverse();
        let ast::Type::Con(class, _) = head else { return None };
        self.resolved_source_class_application(class, &args, scheme, vars, references)
    }

    #[crate::grows_stack]
    fn resolved_source_class_application(
        &self, path: &ast::ConPath, arguments: &[ast::Type], scheme: &Scheme, vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>,
    ) -> Option<String> {
        let class = self.lookup_sig(path).ok()?;
        if class.module == "<builtin>" {
            // Runtime capability and compiler-checked row properties are builtin.
            if arguments.len() != 1 { return None }
            if class.name == "Runtime" {
                let ast::Type::Var(region, _) = &arguments[0] else { return None };
                return (vars.contains(&region.text) && scheme.region_params.contains(&region.text))
                    .then(|| format!("Runtime {}", region.text));
            }
            if matches!(class.name.as_str(), "Direct" | "Concurrent" | "ParSafe") {
                if let ast::Type::Var(row_var, _) = &arguments[0] {
                    return (vars.contains(&row_var.text) && scheme.row_params.contains(&row_var.text))
                        .then(|| format!("{} {}", class.name, row_var.text));
                }
            }
            // Compiler-known obligations over one type (`Nonempty b`,
            // `Copy a`): the checker reads the bare name, so does the reader.
            if matches!(class.name.as_str(), "Nonempty" | "Copy" | "Share" | "Kernel" | "Boxed") {
                let argument = self.resolved_source_type(&arguments[0], scheme, vars, references, false)?;
                return Some(format!("{} {argument}", class.name));
            }
            if matches!(class.name.as_str(), "Apart" | "ReprInto") && arguments.len() == 2 {
                let a0 = self.resolved_source_type(&arguments[0], scheme, vars, references, false)?;
                let a1 = self.resolved_source_type(&arguments[1], scheme, vars, references, false)?;
                return Some(format!("{} {a0} {a1}", class.name));
            }
            return None;
        }
        if class.param_kinds.iter()
            .any(|k| !matches!(k, ParamKind::Type | ParamKind::Con(_) | ParamKind::Row)) { return None }
        references.insert((class.module.clone(), class.name.clone()));
        let args = arguments.iter().enumerate().map(|(index, ty)| {
            if matches!(class.param_kinds.get(index), Some(ParamKind::Row)) {
                self.resolved_source_row_argument(ty, scheme, vars, references)
            } else {
                self.resolved_source_type(ty, scheme, vars, references, false)
            }
        }).collect::<Option<Vec<_>>>()?;
        let args = args.iter().map(|t| format!(" {t}")).collect::<String>();
        Some(format!("{}.{}{args}", class.module, class.name))
    }

    fn resolved_source_row_argument(
        &self,
        source: &ast::Type,
        scheme: &Scheme,
        vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>,
    ) -> Option<String> {
        match source {
            ast::Type::Var(name, _) if vars.contains(&name.text) && scheme.row_params.contains(&name.text) => {
                Some(name.text.clone())
            }
            ast::Type::List(items, _) => {
                let labels = items.iter()
                    .map(|item| self.resolved_source_effect_label(item, scheme, vars, references))
                    .collect::<Option<Vec<_>>>()?;
                Some(format!("[{}]", labels.join(", ")))
            }
            other => self.resolved_source_type(other, scheme, vars, references, false),
        }
    }

    fn resolved_source_effect_label(
        &self,
        source: &ast::Type,
        scheme: &Scheme,
        vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>,
    ) -> Option<String> {
        let mut head = source;
        let mut args = Vec::new();
        while let ast::Type::App(f, arg, _) = head {
            args.push(arg.as_ref());
            head = f.as_ref();
        }
        args.reverse();
        let ast::Type::Con(path, _) = head else {
            return self.resolved_source_type(source, scheme, vars, references, false);
        };
        let head_text = self.effect_head(path, false).ok()?;
        let eff = self.effects.get(&head_text)?;
        references.insert((eff.module.clone(), eff.name.clone()));
        let name = format!("{}.{}", eff.module, eff.name);
        if args.is_empty() {
            Some(name)
        } else {
            let rendered = args.iter()
                .map(|arg| self.resolved_source_type(arg, scheme, vars, references, false))
                .collect::<Option<Vec<_>>>()?;
            Some(format!("{} {}", name, rendered.join(" ")))
        }
    }

    fn resolved_binders(&self, binders: &[ast::TypeBinder], scheme: &Scheme, vars: &mut Vec<String>) -> Option<Vec<String>> {
        let mut out = Vec::new();
        for binder in binders {
            let name = &binder.name.text;
            if vars.contains(name) { return None }
            // Explicit annotations were checked by the source checker;
            // inferred kinds come from its resulting scheme.
            let kind = if scheme.region_params.contains(name.into()) { "Region".to_string() }
                else if scheme.row_params.contains(name) { "Row".to_string() }
                else if scheme.prop_params.contains(name.into()) { "Prop".to_string() }
                else if let Some((_, carrier)) = scheme.val_params.iter().find(|(n, _)| n == name) {
                    match carrier { Ty::Nat | Ty::Int | Ty::Bytes => carrier.to_string(), _ => return None }
                } else if scheme.params.contains(name.into()) {
                    let arity = scheme.con_params.iter().find(|(n, _)| n == name).map(|(_, n)| *n).unwrap_or(0);
                    vec!["Type"; arity + 1].join(" -> ")
                } else { return None };
            out.push(if binder.is_inferred() { format!("{{{name}: {kind}}}") } else { format!("({name}: {kind})") });
            vars.push(name.clone());
        }
        Some(out)
    }

    #[crate::grows_stack]
    fn resolved_source_type(
        &self, source: &ast::Type, scheme: &Scheme, vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>, display: bool,
    ) -> Option<String> {
        Some(match source {
            ast::Type::Con(path, _) => {
                let parts = path.parts();
                let name = parts.join("/");
                if parts.len() == 1 && vars.contains(&name) { name }
                else if parts.as_slice() == ["->"] { "(->)".to_string() }
                else if matches!(parts.as_slice(), ["Runtime"] | ["Ref"] | ["Mut"] | ["In"] | ["Global"]) { name }
                else if parts.len() == 1 && (Scalar::parse(&name).is_some()
                    || matches!(name.as_str(), "Int" | "Nat" | "Bool" | "Unit" | "Bytes" | "Symbol" | "Array" | "Tensor" | "Columnar" | "TVar" | "MVarCell" | "AtomicCell" | "RwLockCell" | "ChannelCell" | "SelectCell" | "Managed" | "LocalManaged" | "Owned" | "Later" | "RawPtr" | "Borrowed" | "Retained" | "Out" | "MaybeNull" | "CVoid" | "%1" | "%aff")) { name }
                else {
                    let Ok(info) = self.lookup_type_path(path) else {
                        // A promoted constructor is not a nominal type.
                        // Its parent's contract carries its defining identity.
                        let ctor = self.lookup_promoted_ctor_path(path)?;
                        let parent = self.known_type(&ctor.parent_identity)?;
                        references.insert((parent.module.clone(), parent.name.clone()));
                        return Some(format!("{}.{}", ctor.module, ctor.name));
                    };
                    // Scope, Task, and In are owned kernel type constructors,
                    // not nominal declarations in a fabricated module. Resolve
                    // the actual declaration before recognizing them, so a
                    // source type with the same spelling retains its owner.
                    if info.module == "<builtin>" {
                        if matches!(info.name.as_str(), "Scope" | "Task" | "Dec" | "Vec" | "Fin" | "In") { info.name.clone() }
                        else { return None }
                    } else {
                        references.insert((info.module.clone(), info.name.clone()));
                        format!("{}.{}", info.module, info.name)
                    }
                }
            }
            ast::Type::Var(name, _) if vars.contains(&name.text) => name.text.clone(),
            // This source signature was already checked by Native.
            // Literal index syntax is retained; the consumer checks its
            // actual argument kind and numerical carrier.
            ast::Type::Num(number, _) => number.clone(),
            ast::Type::StrLit(s, _) => format!("{s:?}"),
            ast::Type::App(f, x, _) if !display => format!("({} {})",
                self.resolved_source_type(f, scheme, vars, references, display)?,
                self.resolved_source_type(x, scheme, vars, references, display)?),
            ast::Type::App(..) => {
                let mut head = source;
                let mut args = Vec::new();
                while let ast::Type::App(f, arg, _) = head {
                    args.push(self.resolved_source_type(arg, scheme, vars, references, display)?);
                    head = f;
                }
                args.push(self.resolved_source_type(head, scheme, vars, references, display)?);
                args.reverse();
                format!("({})", args.join(" "))
            }
            ast::Type::Fun { arg, res, mult, .. } => {
                let (effects, res) = match res.as_ref() {
                    ast::Type::Comp(row, inner, _) => (self.resolved_kernel_effect_row(row, scheme, vars)?, inner.as_ref()),
                    other => (String::new(), other),
                };
                format!("({} {} {})", self.resolved_source_type(arg, scheme, vars, references, display)?,
                    interface_arrow(mult.as_deref(), None, &effects)?, self.resolved_source_type(res, scheme, vars, references, display)?)
            },
            ast::Type::DepFun(name, domain, mult, result, _) => {
                if vars.contains(&name.text) { return None }
                let domain = self.resolved_source_type(domain, scheme, vars, references, display)?;
                let mut bound = vars.to_vec();
                bound.push(name.text.clone());
                let (effects, result) = match result.as_ref() {
                    ast::Type::Comp(row, inner, _) => (self.resolved_kernel_effect_row(row, scheme, &bound)?, inner.as_ref()),
                    other => (String::new(), other),
                };
                format!("(({}: {}) {} {})", name.text, domain, interface_arrow(mult.as_deref(), None, &effects)?,
                    self.resolved_source_type(result, scheme, &bound, references, display)?)
            }
            ast::Type::Comp(row, inner, _) => {
                let effects = self.resolved_kernel_effect_row(row, scheme, vars)?;
                let inner_text = self.resolved_source_type(inner, scheme, vars, references, display)?;
                format!("({effects} {inner_text})")
            }
            ast::Type::Unit(_) => "()".to_string(),
            ast::Type::Tuple(items, _) => format!("({})", items.iter()
                .map(|t| self.resolved_source_type(t, scheme, vars, references, display))
                .collect::<Option<Vec<_>>>()?.join(", ")),
            ast::Type::List(items, _) => format!("[{}]", items.iter()
                .map(|t| self.resolved_source_type(t, scheme, vars, references, display))
                .collect::<Option<Vec<_>>>()?.join(", ")),
            ast::Type::Proj(base, field, _) => format!(
                "({}.{})",
                self.resolved_source_type(base, scheme, vars, references, display)?,
                field.text
            ),
            ast::Type::Constraint(bounds, body, _) => {
                let mut ctx = Vec::new();
                for bound in bounds {
                    let ast::Oblig::Class(c) = bound else { return None };
                    ctx.push(self.resolved_source_constraint(c, scheme, vars, references)?);
                }
                let inner = self.resolved_source_type(body, scheme, vars, references, display)?;
                if ctx.len() == 1 && !ctx[0].contains(": ") {
                    format!("({} => {inner})", ctx[0])
                } else {
                    format!("(({}) => {inner})", ctx.join(", "))
                }
            }
            // Preserve the display contract, with an explicit refusal in
            // the consumer, rather than erasing an unsupported obligation.
            _ => return None,
        })
    }

    /// Find kernel MVar, Channel, and STM effects in checked types, including latent callback rows.
    #[crate::grows_stack]
    fn interface_type_mentions_cell_effect(ty: &Ty) -> bool {
        let row = |effects: &EffRow| effects.labels.iter().any(|label| matches!(label.head.as_str(), "MVar" | "Channel" | "STM"));
        match ty {
            Ty::Fun(domain, _, effects, result)
            | Ty::Pi { dom: domain, eff: effects, cod: result, .. } =>
                row(effects) || Self::interface_type_mentions_cell_effect(domain)
                    || Self::interface_type_mentions_cell_effect(result),
            Ty::Adt(_, args) | Ty::Tuple(args) => args.iter().any(Self::interface_type_mentions_cell_effect),
            Ty::App(head, args) => Self::interface_type_mentions_cell_effect(head)
                || args.iter().any(Self::interface_type_mentions_cell_effect),
            Ty::Thunk { eff, inner } | Ty::Lazy { eff, inner, .. } =>
                row(eff) || Self::interface_type_mentions_cell_effect(inner),
            Ty::Later { inner, .. } | Ty::Ref(_, inner) | Ty::Mut(_, inner)
            | Ty::Via(inner, _) | Ty::Ptr { pointee: inner, .. } => Self::interface_type_mentions_cell_effect(inner),
            Ty::Sigma { dom, cod, .. } => Self::interface_type_mentions_cell_effect(dom)
                || Self::interface_type_mentions_cell_effect(cod),
            Ty::Forall(scheme) => Self::interface_type_mentions_cell_effect(&scheme.ty),
            Ty::Qual(ctx, body) => ctx.iter().any(|(_, c)| c.args.iter().any(Self::interface_type_mentions_cell_effect))
                || Self::interface_type_mentions_cell_effect(body),
            Ty::Handler { label, input, output, eff, .. } => matches!(label.head.as_str(), "MVar" | "Channel" | "STM")
                || row(eff) || Self::interface_type_mentions_cell_effect(input)
                || Self::interface_type_mentions_cell_effect(output),
            _ => false,
        }
    }

    /// Serialize MVar, Channel, and STM only after the complete closed row agrees with checked semantic identities.
    ///
    /// Source-owned effects keep their qualified heads. Existing unsupported open rows and
    /// unpaired source-only rendering receive no new authority from this checked path.
    fn resolved_checked_kernel_effect_row(
        &self, source: &ast::EffectRow, checked: &EffRow, scheme: &Scheme, vars: &[String],
    ) -> Option<String> {
        let checked_cell_effect = checked.labels.iter().any(|label| matches!(label.head.as_str(), "MVar" | "Channel" | "STM"));
        let source_cell_effect = source.labels.iter().any(|(path, _)|
            matches!(self.effect_head(path, false).ok().as_deref(), Some("MVar" | "Channel" | "STM")));
        // A class projection may pass its own universally quantified row
        // through a continuation. Both the binder and its occurrence must
        // agree with the defining checked scheme.
        if let [tail] = source.tails.as_slice() {
            return match &checked.tail {
                crate::types::RowTail::Rigid(actual)
                    if source.labels.is_empty() && checked.labels.is_empty()
                        && actual.as_str() == tail.text && vars.contains(&tail.text)
                        && scheme.row_params.contains(&tail.text) => Some(format!("[..{actual}]")),
                _ => None,
            };
        }
        if !matches!(checked.tail, crate::types::RowTail::Closed) { return None }
        if !checked_cell_effect && !source_cell_effect {
            return self.resolved_kernel_effect_row(source, scheme, vars);
        }
        if !source.tails.is_empty() || !matches!(checked.tail, crate::types::RowTail::Closed) {
            return None;
        }
        let mut other = source.clone();
        other.labels.clear();
        let mut declared = Vec::new();
        for (path, arguments) in &source.labels {
            let parts = path.parts();
            let [name] = parts.as_slice() else { return None };
            let head = self.effect_head(path, false).ok()?;
            if head != *name { return None }
            let argument = match arguments.as_slice() {
                [] => None,
                // `IO r` is the retired spelling of `IO`: the checked label has no region.
                [_] if head.as_str() == "IO" => None,
                [region] => Some(region.text.clone()),
                _ => return None,
            };
            if matches!(head.as_str(), "MVar" | "Channel" | "STM") {
                if argument.is_some() { return None }
            } else {
                other.labels.push((path.clone(), arguments.clone()));
            }
            declared.push((head, argument));
        }
        // Reuse the existing closed-kernel and Region-kind checks for every other label.
        self.resolved_kernel_effect_row(&other, scheme, vars)?;
        declared.sort();
        declared.dedup();
        let mut actual: Vec<_> = checked.labels.iter()
            .map(|label| (label.head.to_string(), label.arg.as_ref().map(|arg| arg.to_string())))
            .collect();
        actual.sort();
        actual.dedup();
        if declared != actual { return None }
        let mut labels: Vec<_> = declared.into_iter().map(|(head, argument)| match argument {
            Some(region) => format!("{head} {region}"),
            None => head,
        }).collect();
        labels.sort();
        Some(format!("[{}]", labels.join(", ")))
    }

    fn resolved_checked_effect_row(
        &self, source: &ast::EffectRow, checked: &EffRow, scheme: &Scheme, vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>, display: bool,
    ) -> Option<String> {
        if let Some(kernel) = self.resolved_checked_kernel_effect_row(source, checked, scheme, vars) {
            return Some(kernel);
        }
        let mut tails = Vec::new();
        for name in &source.tails {
            if !vars.contains(&name.text) || !scheme.row_params.contains(&name.text) {
                return None;
            }
            tails.push(crate::types::RowTail::Rigid(name.text.clone().into()));
        }
        if crate::types::RowTail::join(tails) != checked.tail { return None; }
        let tail_str = (!source.tails.is_empty()).then(||
            source.tails.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(", .."));
        let mut labels = Vec::new();
        let mut declared_heads = Vec::new();
        let mut has_user_effect = false;
        for (i, (path, arguments)) in source.labels.iter().enumerate() {
            let head = self.effect_head(path, false).ok()?;
            if let Some(eff) = self.effects.get(&head) {
                has_user_effect = true;
                references.insert((eff.module.clone(), eff.name.clone()));
                let qualified = format!("{}.{}", eff.module, eff.name);
                if eff.type_param.is_some() {
                    let arg_text = if let Some(Some(ty_arg)) = source.label_tys.get(i) {
                        self.resolved_source_type(ty_arg, scheme, vars, references, display)?
                    } else if let [arg] = arguments.as_slice() {
                        if vars.contains(&arg.text) {
                            arg.text.clone()
                        } else {
                            let info = self.lookup_type(&[arg.text.as_str()]).ok()?;
                            if info.module == "<builtin>" {
                                info.name.clone()
                            } else {
                                references.insert((info.module.clone(), info.name.clone()));
                                format!("{}.{}", info.module, info.name)
                            }
                        }
                    } else {
                        return None;
                    };
                    declared_heads.push(head);
                    labels.push(format!("{qualified} {arg_text}"));
                } else if eff.region_param.is_some() {
                    let [region] = arguments.as_slice() else { return None };
                    if !vars.contains(&region.text) || !scheme.region_params.contains(&region.text) {
                        return None;
                    }
                    declared_heads.push(head);
                    labels.push(format!("{qualified} {}", region.text));
                } else if arguments.is_empty() {
                    declared_heads.push(head);
                    labels.push(qualified);
                } else {
                    return None;
                }
            } else {
                let parts = path.parts();
                let [name] = parts.as_slice() else { return None };
                if head != *name { return None }
                match (*name, arguments.as_slice()) {
                    // `IO` takes no region; the retired `IO r` spelling means the same.
                    ("IO", [] | [_]) => {
                        declared_heads.push(head);
                        labels.push((*name).to_string());
                    }
                    ("Fs" | "Net" | "Clock" | "Mut" | "Async" | "Cancel" | "Eval", [region])
                        if vars.contains(&region.text) && scheme.region_params.contains(&region.text) => {
                        declared_heads.push(head);
                        labels.push(format!("{name} {}", region.text));
                    }
                    ("Blocking" | "MVar" | "Channel" | "STM", []) => {
                        declared_heads.push(head);
                        labels.push((*name).to_string());
                    }
                    _ => return None,
                }
            }
        }
        if !has_user_effect && tail_str.is_none() {
            return None;
        }
        declared_heads.sort();
        declared_heads.dedup();
        let mut actual_heads: Vec<String> = checked.labels.iter().map(|l| l.head.to_string()).collect();
        actual_heads.sort();
        actual_heads.dedup();
        if declared_heads != actual_heads {
            return None;
        }
        labels.sort();
        labels.dedup();
        match tail_str {
            None => Some(format!("[{}]", labels.join(", "))),
            Some(tail) if labels.is_empty() => Some(format!("[..{tail}]")),
            Some(tail) => Some(format!("[{}, ..{tail}]", labels.join(", "))),
        }
    }

    // Keep the original syntax's defining identities, but read anonymous
    // predicates from the checked type. Conversion must never run again
    // during interface emission: it can mutate inference and kind state.
    #[crate::grows_stack]
    fn resolved_checked_source_type(
        &self, source: &ast::Type, checked: &Ty, scheme: &Scheme, vars: &[String],
        references: &mut std::collections::BTreeSet<(String, String)>,
        arguments: &[(Option<String>, Ty)], display: bool,
    ) -> Option<String> {
        #[crate::grows_stack]
        fn needs_checked_walk(ty: &Ty) -> bool {
            match ty {
                Ty::Prp(_) | Ty::Forall(_) | Ty::Qual(..) | Ty::Row(_) => true,
                Ty::Thunk { eff, inner } => !eff.is_pure() || needs_checked_walk(inner),
                Ty::Fun(domain, _, eff, result) | Ty::Pi { dom: domain, eff, cod: result, .. } =>
                    !eff.is_pure() || needs_checked_walk(domain) || needs_checked_walk(result),
                Ty::Adt(_, arguments) | Ty::App(_, arguments) | Ty::Tuple(arguments) =>
                    arguments.iter().any(needs_checked_walk),
                _ => false,
            }
        }
        // Keep existing canonical application parentheses for contracts
        // without predicates, higher-rank binders, or non-pure effect rows.
        if scheme.row_params.is_empty() && !needs_checked_walk(checked) && !Self::interface_type_mentions_cell_effect(checked) {
            if let Some(rendered) = self.resolved_source_type(source, scheme, vars, references, display) {
                return Some(rendered);
            }
        }
        // Print propositions from their checked structure. Operator source
        // syntax has already been resolved into application spines, whose
        // generic prefix display is not portable proposition syntax.
        if let Ty::Prp(original) = checked {
            let mut scope = InterfaceIndexScope::default();
            for name in &scheme.prop_params {
                if vars.contains(name) { scope.propositions.insert(name.clone()); }
            }
            for (name, carrier) in &scheme.val_params {
                if vars.contains(name) { self.bind_interface_index(&mut scope, name, carrier); }
            }
            let mut predicate = (**original).clone();
            for (position, (name, carrier)) in arguments.iter().enumerate() {
                if let Some(name) = name {
                    predicate = predicate.subst(&format!("$a{position}"), &ITerm::Var(name.clone().into()));
                    self.bind_interface_index(&mut scope, name, carrier);
                }
            }
            return Some(self.portable_predicate(&predicate, &scope, true)?.to_string());
        }
        let mut head = source;
        let mut source_args = Vec::new();
        while let ast::Type::App(f, x, _) = head { source_args.push(&**x); head = f; }
        source_args.reverse();
        if let Ty::Adt(name, args) = checked {
            if name == "refined" {
                return self.resolved_refinement_use(source, head, &source_args, args, scheme,
                    vars, references, arguments, display);
            }
        }
        match (source, checked) {
            (ast::Type::Fun { arg, res, mult, .. }, Ty::Fun(domain, usage, actual_row, codomain)) => {
                let domain_text = self.resolved_checked_source_type(arg, domain, scheme, vars, references, arguments, display)?;
                let (effects, res) = match res.as_ref() {
                    ast::Type::Comp(row, inner, _) => (
                        self.resolved_checked_effect_row(row, actual_row, scheme, vars, references, display)?,
                        inner.as_ref(),
                    ),
                    other if actual_row.is_pure() => (String::new(), other),
                    _ => return None,
                };
                let mut next = arguments.to_vec();
                next.push((None, (**domain).clone()));
                let result = self.resolved_checked_source_type(res, codomain, scheme, vars, references, &next, display)?;
                Some(format!("({domain_text} {} {result})", interface_arrow(mult.as_deref(), Some(*usage), &effects)?))
            }
            (ast::Type::DepFun(name, domain, mult, result, _),
                Ty::Fun(dom, usage, actual_row, cod) | Ty::Pi { dom, mult: usage, eff: actual_row, cod, .. }) => {
                if vars.contains(&name.text) { return None }
                let domain_text = self.resolved_checked_source_type(domain, dom, scheme, vars, references, arguments, display)?;
                let mut bound = vars.to_vec();
                bound.push(name.text.clone());
                let mut next = arguments.to_vec();
                next.push((Some(name.text.clone()), (**dom).clone()));
                let (effects, result) = match result.as_ref() {
                    ast::Type::Comp(row, inner, _) => (
                        self.resolved_checked_effect_row(row, actual_row, scheme, &bound, references, display)?,
                        inner.as_ref(),
                    ),
                    other if actual_row.is_pure() => (String::new(), other),
                    _ => return None,
                };
                let result = self.resolved_checked_source_type(result, cod, scheme, &bound, references, &next, display)?;
                Some(format!("(({}: {domain_text}) {} {result})", name.text, interface_arrow(mult.as_deref(), Some(*usage), &effects)?))
            }
            (ast::Type::Forall(binders, body, _), Ty::Forall(inner_scheme)) => {
                let mut inner_vars = vars.to_vec();
                let mut merged = scheme.clone();
                let mut prefix = Vec::new();
                fn base_of(s: &str) -> &str { s.split("#f").next().unwrap_or(s) }
                for binder in binders {
                    let name = &binder.name.text;
                    if inner_vars.contains(name) { return None }
                    let kind = if inner_scheme.region_params.iter().any(|p| base_of(p) == name) {
                        merged.region_params.push(name.clone());
                        "Region".to_string()
                    } else if inner_scheme.row_params.iter().any(|p| base_of(p) == name) {
                        merged.row_params.push(name.clone());
                        "Row".to_string()
                    } else if inner_scheme.params.iter().any(|p| base_of(p) == name) {
                        let arity = inner_scheme.con_params.iter()
                            .find(|(p, _)| base_of(p) == name)
                            .map(|(_, n)| *n)
                            .unwrap_or(0);
                        merged.params.push(name.clone());
                        if arity > 0 { merged.con_params.push((name.clone(), arity)); }
                        vec!["Type"; arity + 1].join(" -> ")
                    } else {
                        return None;
                    };
                    prefix.push(if binder.is_inferred() { format!("{{{name}: {kind}}}") } else { format!("({name}: {kind})") });
                    inner_vars.push(name.clone());
                }
                let inner_text = self.resolved_checked_source_type(body, &inner_scheme.ty, &merged, &inner_vars, references, arguments, display)?;
                Some(format!("(forall {}. {inner_text})", prefix.join(" ")))
            }
            (ast::Type::Constraint(bounds, body, _), Ty::Qual(_, inner)) => {
                let mut ctx = Vec::new();
                for bound in bounds {
                    let ast::Oblig::Class(c) = bound else { return None };
                    ctx.push(self.resolved_source_constraint(c, scheme, vars, references)?);
                }
                let inner_text = self.resolved_checked_source_type(body, inner, scheme, vars, references, arguments, display)?;
                if ctx.len() == 1 && !ctx[0].contains(": ") {
                    Some(format!("({} => {inner_text})", ctx[0]))
                } else {
                    Some(format!("(({}) => {inner_text})", ctx.join(", ")))
                }
            }
            (ast::Type::Tuple(items, _), Ty::Tuple(types)) if items.len() == types.len() => {
                let items = items.iter().zip(types).map(|(s, t)| self.resolved_checked_source_type(s, t, scheme, vars, references, arguments, display)).collect::<Option<Vec<_>>>()?;
                Some(format!("({})", items.join(", ")))
            }
            (ast::Type::Comp(row, inner, _), Ty::Thunk { eff, inner: inner_ty }) => {
                let effects = self.resolved_checked_effect_row(row, eff, scheme, vars, references, display)?;
                let inner_text = self.resolved_checked_source_type(inner, inner_ty, scheme, vars, references, arguments, display)?;
                Some(format!("({effects} {inner_text})"))
            }
            (_, Ty::Idx(idx)) if matches!(idx.as_ref(), ITerm::Num(_)) => {
                let ITerm::Num(n) = idx.as_ref() else { unreachable!() };
                Some(n.to_string())
            }
            (ast::Type::App(..), Ty::Adt(_, types) | Ty::App(_, types)) if source_args.len() == types.len() => {
                let mut out = self.resolved_source_type(head, scheme, vars, references, display)?;
                let args = source_args
                    .iter()
                    .zip(types)
                    .map(|(s, t)| self.resolved_checked_source_type(s, t, scheme, vars, references, arguments, display))
                    .collect::<Option<Vec<_>>>()?;
                if display {
                    Some(format!("({out} {})", args.join(" ")))
                } else {
                    for arg in args {
                        out = format!("({out} {arg})");
                    }
                    Some(out)
                }
            }
            _ if Self::interface_type_mentions_cell_effect(checked) => None,
            _ => self.resolved_source_type(source, scheme, vars, references, display),
        }
    }

    fn resolved_refinement_use(
        &self, source: &ast::Type, head: &ast::Type, source_args: &[&ast::Type], checked: &[Ty],
        scheme: &Scheme, vars: &[String], references: &mut std::collections::BTreeSet<(String, String)>,
        arguments: &[(Option<String>, Ty)], display: bool,
    ) -> Option<String> {
        // Keep the defining template in the contract even when a concrete
        // scalar use can also be printed in expanded form. In particular,
        // an IEEE range is an application of a checked alias, not a licence
        // to use floating-point arithmetic as mathematical index arithmetic.
        let alias = match head {
            ast::Type::Con(path, _) => self.lookup_type_alias_path(path),
            _ => None,
        };
        if let Some(alias) = alias {
            if let Some(template) = self.alias_refinement_contract(&alias) {
                if source_args.len() != template.parameters.len() { return None }
                references.insert((alias.module, alias.name));
                let mut application = template.identity;
                for arg in source_args {
                    let arg = self.resolved_source_type(arg, scheme, vars, references, display)?;
                    application = format!("({application} {arg})");
                }
                return Some(application);
            }
        }
        let [Ty::Prp(original), carrier] = checked else { return None };
        // An alias like InRange lo hi a has three source arguments. Its
        // checked pair is the substituted predicate and a, not lo and hi.
        let carrier_text = match source {
            ast::Type::Refine { base, .. } =>
                self.resolved_checked_source_type(base, carrier, scheme, vars, references, arguments, display)?,
            _ if source_args.len() == 2 && (
                matches!(head, ast::Type::Con(path, _) if path.parts().as_slice() == ["refined"])
                || matches!(head, ast::Type::Var(n, _) if n.text == "refined")
            ) => self.resolved_checked_source_type(source_args[1], carrier, scheme, vars, references, arguments, display)?,
            _ => match carrier {
                Ty::Nat | Ty::Int | Ty::Bytes | Ty::Prim(_) => carrier.to_string(),
                _ => return None,
            },
        };
        let binder = crate::types::pred_binder(original);
        let mut free = Vec::new();
        original.free_vars(&mut free);
        let mut result = "cinch-result".to_string();
        while vars.contains(&result) || free.contains(&result)
            || arguments.iter().any(|(name, _)| name.as_ref() == Some(&result)) {
            result.push_str("-r");
        }
        let mut predicate = original.subst(&binder, &ITerm::Var(result.clone().into()));
        let mut scope = InterfaceIndexScope::default();
        self.bind_interface_index(&mut scope, &result, carrier);
        for (position, (name, ty)) in arguments.iter().enumerate() {
            if let Some(name) = name {
                predicate = predicate.subst(&format!("$a{position}"), &ITerm::Var(name.clone().into()));
                self.bind_interface_index(&mut scope, name, ty);
            }
        }
        let predicate = self.portable_predicate(&predicate, &scope, true)?;
        Some(format!("{{ {result}: {carrier_text} | {predicate} }}"))
    }

    // Use the checked predicates, whose argument positions are normalized
    // to $aN by conv_scheme. Rebind only actual computational arguments.
    // Exporting a conditional signature must not guess from display text.
    fn resolved_numeric_preconditions(&self, mut source: &ast::Type, scheme: &Scheme) -> Option<(Vec<String>, std::collections::BTreeSet<String>)> {
        let mut checked = &scheme.ty;
        let mut names: Vec<Option<String>> = Vec::new();
        let mut scope = InterfaceIndexScope::default();
        scope.allow_measures = true;
        loop {
            let (name, result) = match source {
                ast::Type::DepFun(name, _, _, result, _) => (Some(name.text.clone()), &**result),
                ast::Type::Fun { res, .. } => (None, &**res),
                _ => break,
            };
            let (domain, codomain) = match checked {
                Ty::Pi { dom, cod, .. } => (&**dom, &**cod),
                Ty::Fun(dom, _, _, cod) => (&**dom, &**cod),
                _ => return None,
            };
            if let Some(name) = &name {
                if names.iter().any(|prior| prior.as_ref() == Some(name)) { return None }
                self.bind_interface_index(&mut scope, name, domain);
            }
            names.push(name);
            source = result;
            checked = codomain;
        }
        let mut out = Vec::new();
        for obligation in &scheme.obligs {
            let PropOblig::Pred(original) = obligation else { return None };
            let mut rebound = original.clone();
            for (position, name) in names.iter().enumerate() {
                if let Some(name) = name {
                    rebound = rebound.subst(&format!("$a{position}"), &ITerm::Var(name.clone().into()));
                }
            }
            out.push(self.portable_predicate(&rebound, &scope, false)?.to_string());
        }
        Some((out, scope.measure_calls.into_inner()))
    }

    fn resolved_kernel_effect_row(&self, row: &ast::EffectRow, scheme: &Scheme, vars: &[String]) -> Option<String> {
        if !row.tails.is_empty() { return None }
        let mut labels = Vec::new();
        for (path, arguments) in &row.labels {
            let parts = path.parts();
            let [name] = parts.as_slice() else { return None };
            // A declaration-owned label can share a kernel spelling. Only
            // the actual checked kernel identity has this portable encoding.
            if self.effect_head(path, false).ok()?.as_str() != *name { return None }
            match (*name, arguments.as_slice()) {
                ("Fs" | "Net" | "Clock" | "Mut" | "Async" | "Cancel" | "Eval", [region])
                    if vars.contains(&region.text) && scheme.region_params.contains(&region.text) => {
                    labels.push(format!("{name} {}", region.text));
                }
                // `IO` takes no region; the retired `IO r` spelling means the same.
                ("IO", [] | [_]) | ("Blocking", []) => labels.push((*name).to_string()),
                _ => return None,
            }
        }
        labels.sort();
        labels.dedup();
        Some(format!("[{}]", labels.join(", ")))
    }

    // A closed numeric template has only its actual declared parameters
    // and binder. Calls require a separate defining measure contract.
    /// Alias checking stores the expanded RHS, not a TypeKind. Rebind
    /// only the checked refinement variable, never an index parameter.
    fn alias_refinement_contract(&self, alias: &TypeAliasInfo) -> Option<crate::interface::NominalContract> {
        let ast::Type::Refine { binder, .. } = &alias.rhs_ast else { return None };
        if binder.text == "_" || alias.params.contains(&binder.text) { return None }
        let expanded = self.expanded_type_aliases.borrow();
        let (rhs, kinds) = expanded.get(&(alias.module.clone(), alias.name.clone()))?;
        let Ty::Adt(head, args) = rhs else { return None };
        let [Ty::Prp(predicate), carrier] = args.as_slice() else { return None };
        if head != "refined" || !predicate.mentions("$it") || kinds.len() != alias.params.len()
            || kinds.iter().any(|k| !matches!(k, ParamKind::Type | ParamKind::Val(Ty::Int | Ty::Nat))) {
            return None;
        }
        let r = RefineInfo {
            base: carrier.clone(), params: alias.params.clone(), binder: binder.text.clone(),
            pred: predicate.subst("$it", &ITerm::Var(binder.text.clone().into())),
        };
        let refinement = self.refinement_template(&r, kinds)?;
        Some(crate::interface::NominalContract {
            identity: alias.identity.clone(), kind: "refinement".into(),
            parameters: self.interface_parameters(&alias.module, &alias.name, &alias.params, kinds),
            constructors: None, usage: None, refinement: Some(refinement),
        })
    }

    fn resolved_refinement_template(&self, info: &TypeKind) -> Option<crate::interface::RefinementExport> {
        self.refinement_template(info.refine.as_ref()?, &info.param_kinds)
    }

    fn refinement_template(&self, r: &RefineInfo, kinds: &[ParamKind]) -> Option<crate::interface::RefinementExport> {
        if let Some(template) = self.list_refinement_template(r) { return Some(template) }
        if let PTerm::Pred(PredFn::Ascii, value) = &r.pred {
            if !matches!(&**value, ITerm::Var(name) if name == &r.binder) { return None }
            let carrier = match &r.base {
                Ty::Bytes => "Bytes",
                Ty::Adt(id, args) if id == crate::known::STRING && args.is_empty() => crate::known::STRING,
                _ => return None,
            };
            return Some(crate::interface::RefinementExport {
                binder: r.binder.clone(), carrier: carrier.into(), predicate: r.pred.to_string(),
            });
        }
        let carrier = match &r.base {
            Ty::Nat | Ty::Int | Ty::Bool | Ty::Unit | Ty::Bytes | Ty::Sym | Ty::Prim(_) => r.base.to_string(),
            Ty::Param(name) if r.params.iter().any(|p| p.as_str() == name.as_str()) => name.to_string(),
            _ => return None,
        };
        let mut scope = InterfaceIndexScope::default();
        for (name, kind) in r.params.iter().zip(kinds) {
            if let ParamKind::Val(ty) = kind {
                self.bind_interface_index(&mut scope, name, ty);
            }
        }
        // A generic numeric template retains its historical parameter
        // carrier. It may not use that abstract carrier as a byte buffer.
        self.bind_interface_index(&mut scope, &r.binder, &r.base);
        if matches!(&r.base, Ty::Param(n) if r.params.iter().any(|p| p.as_str() == n.as_str())) {
            scope.locals.insert(r.binder.clone(), InterfaceIndexSort::Mathematical);
        }
        Some(crate::interface::RefinementExport {
            binder: r.binder.clone(), carrier,
            predicate: self.portable_predicate(&r.pred, &scope, true)?.to_string(),
        })
    }

    fn resolved_list_refinement(&self, info: &TypeKind) -> Option<crate::interface::RefinementExport> {
        self.list_refinement_template(info.refine.as_ref()?)
    }

    fn list_refinement_template(&self, refinement: &RefineInfo) -> Option<crate::interface::RefinementExport> {
        let Ty::Adt(identity, arguments) = &refinement.base else { return None };
        let list = self.known_type(identity)?;
        if list.identity != crate::known::LIST || !self.list_shaped(identity) {
            return None;
        }
        let [element] = arguments.as_slice() else { return None };
        let element = match element {
            Ty::Param(name) if refinement.params.iter().any(|p| p.as_str() == name.as_str()) => name.to_string(),
            Ty::Nat | Ty::Int | Ty::Bool | Ty::Unit | Ty::Bytes | Ty::Sym | Ty::Prim(_) => element.to_string().into(),
            _ => return None,
        };
        let PTerm::Pred(PredFn::NotNull, value) = &refinement.pred else { return None };
        if !matches!(&**value, ITerm::Var(name) if name == &refinement.binder) { return None }
        Some(crate::interface::RefinementExport {
            binder: refinement.binder.clone(),
            carrier: format!("{} {element}", crate::known::LIST),
            predicate: refinement.pred.to_string(),
        })
    }

    fn is_unexported_type(&self, module: &str, name: &str) -> bool {
        match self.module_surface.get(module) {
            Some(sm) => !sm.values().any(|s| s.module == module && s.name == name),
            None => false,
        }
    }

    /// Print a first-order ownership field from checked types and actual nominal parameter roles.
    #[cfg(test)]
    fn interface_usage_field(&self, ty: &Ty, parameters: &[crate::interface::ParameterExport]) -> Option<String> {
        self.interface_usage_field_refs(ty, parameters, false, &mut std::collections::BTreeSet::new())
    }

    #[crate::grows_stack]
    fn interface_usage_field_refs(
        &self,
        ty: &Ty,
        parameters: &[crate::interface::ParameterExport],
        allow_nominals: bool,
        refs: &mut std::collections::BTreeSet<(String, String)>,
    ) -> Option<String> {
        let region = |name: &str| parameters.iter().any(|p| p.name == name && p.kind == "Region");
        match ty {
            Ty::Nat | Ty::Int | Ty::Bool | Ty::Unit | Ty::Bytes | Ty::Sym | Ty::Prim(_) => Some(ty.to_string()),
            Ty::Param(name) if parameters.iter().any(|p| p.name == name.as_str() && p.kind == "Type") => Some(name.to_string()),
            Ty::Tuple(fields) => Some(format!("({})", fields.iter().map(|field| self.interface_usage_field_refs(field, parameters, allow_nominals, refs))
                .collect::<Option<Vec<_>>>()?.join(", "))),
            // Adt carries the checked defining identity here. Registration reserves this
            // kernel head; a qualified source nominal never acquires its bare identity.
            Ty::Adt(name, arguments) if matches!(name.as_str(), "AtomicCell" | "SelectCell") && arguments.is_empty() => Some(name.to_string()),
            Ty::Adt(name, arguments) if matches!(name.as_str(), "TVar" | "MVarCell" | "RwLockCell" | "ChannelCell" | "Array" | "Tensor" | "Columnar" | "Managed" | "LocalManaged" | "Owned" | crate::known::LIST | crate::known::OPTION) =>
                match arguments.as_slice() {
                    [element] => {
                        if allow_nominals {
                            if let Some((m, n)) = name.rsplit_once('.') {
                                if self.types.get(n).is_some_and(|ts| ts.iter().any(|t| t.module == m)) {
                                    refs.insert((m.to_string(), n.to_string()));
                                }
                            }
                        }
                        Some(format!("({name} {})", self.interface_usage_field_refs(element, parameters, allow_nominals, refs)?))
                    }
                    _ => None,
                },
            Ty::Adt(name, arguments) if allow_nominals && name.contains('.') => {
                let info = self.known_type(name)?;
                if info.refine.is_some()
                    || info.param_kinds.len() != arguments.len()
                    || (self.qualified_sigs.contains_key(&(info.module.clone(), info.name.clone()))
                        && !self.is_user_capability(&self.signature_key(&info.module, &info.name)))
                {
                    return None;
                }
                let mut rendered = Vec::with_capacity(arguments.len());
                for (pk, arg) in info.param_kinds.iter().zip(arguments) {
                    match pk {
                        ParamKind::Type => rendered.push(self.interface_usage_field_refs(arg, parameters, allow_nominals, refs)?),
                        ParamKind::Region => match arg {
                            Ty::Region(r) if r.as_str() == "Global" || region(r.as_str()) => {
                                rendered.push(r.to_string())
                            }
                            _ => return None,
                        },
                        _ => return None,
                    }
                }
                refs.insert((info.module.clone(), info.name.clone()));
                if rendered.is_empty() {
                    Some(name.to_string())
                } else {
                    Some(format!("({name} {})", rendered.join(" ")))
                }
            }
            Ty::Adt(name, arguments) if name.as_str() == "In" && arguments.len() == 2 => {
                if let Ty::Region(r) = &arguments[0] {
                    if r.as_str() == "Global" || region(r.as_str()) {
                        return Some(format!(
                            "(In {r} {})",
                            self.interface_usage_field_refs(&arguments[1], parameters, allow_nominals, refs)?
                        ));
                    }
                }
                None
            }
            Ty::Ref(name, carrier) | Ty::Mut(name, carrier) if region(name.as_str()) =>
                Some(format!("({} {name} {})", if matches!(ty, Ty::Ref(..)) { "Ref" } else { "Mut" },
                    self.interface_usage_field_refs(carrier, parameters, allow_nominals, refs)?)),
            Ty::Ptr { role, pointee } => Some(format!(
                "({role} {})",
                self.interface_usage_field_refs(pointee, parameters, allow_nominals, refs)?
            )),
            _ => None,
        }
    }

    /// Retain actual complete private fields solely for structural task-property checking.
    fn interface_usage_nominal(
        &self, info: &TypeKind, parameters: &[crate::interface::ParameterExport],
    ) -> Option<crate::interface::NominalContract> {
        self.interface_usage_nominal_with_refs(info, parameters, false, &mut std::collections::BTreeSet::new())
    }

    fn interface_usage_nominal_with_refs(
        &self,
        info: &TypeKind,
        parameters: &[crate::interface::ParameterExport],
        allow_nominals: bool,
        refs: &mut std::collections::BTreeSet<(String, String)>,
    ) -> Option<crate::interface::NominalContract> {
        if !info.data_family || info.opaque || info.refine.is_some() || info.ctors.is_empty()
            || self.open_type_scopes.get(&info.identity) == Some(&ast::OpenScope::World)
            || self.codata_types.contains(&(info.module.clone(), info.name.clone()))
            || parameters.len() != info.param_kinds.len()
            || parameters.iter().any(|p| !matches!(p.kind.as_str(), "Type" | "Region")) {
            return None;
        }
        let arguments: Vec<_> = parameters.iter().map(|p| if p.kind == "Region" {
            Ty::Region(p.name.as_str().into())
        } else { Ty::Param(p.name.as_str().into()) }).collect();
        let owner = format!("{}.{}", info.module, info.name);
        let result = if parameters.is_empty() { owner.clone() } else {
            format!("({owner} {})", parameters.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(" "))
        };
        let mut usage = Vec::new();
        let mut local_refs = std::collections::BTreeSet::new();
        for (name, _) in &info.ctors {
            let constructor = self.ctor_of_type(info, name).ok()?;
            // A private ownership proof may describe only the declaring
            // module's own constructors. A sibling's extension is a real
            // variant, not a private declaration in this module.
            if constructor.module != info.module { return None; }
            let scheme = &constructor.scheme;
            if !scheme.ctx.is_empty() || !scheme.obligs.is_empty() || !scheme.evidence_params.is_empty()
                || !scheme.idx_params.is_empty() || !scheme.val_params.is_empty() || !scheme.prop_params.is_empty()
                || !scheme.row_params.is_empty() || !scheme.con_params.is_empty() {
                return None;
            }
            let parts = self.ctor_parts(&constructor, &arguments).ok()?;
            if !parts.local_idx.is_empty() || parts.res_args != arguments || parts.fields.iter().any(|(_, _, erased)| *erased) {
                return None;
            }
            let fields = parts.fields.iter().map(|(_, ty, _)| self.interface_usage_field_refs(ty, parameters, allow_nominals, &mut local_refs))
                .collect::<Option<Vec<_>>>()?;
            usage.push(crate::interface::ConstructorUsage {
                identity: format!("{}.{}", info.module, name), fields, result: result.clone(),
            });
        }
        refs.extend(local_refs);
        Some(crate::interface::NominalContract {
            identity: owner, kind: "data".into(), parameters: parameters.to_vec(),
            constructors: Some(info.ctors.iter().map(|(name, _)| format!("{}.{}", info.module, name)).collect()),
            refinement: None, usage: Some(usage),
        })
    }

    #[crate::grows_stack]
    fn resolved_interface_scheme(&self, module: &str, name: &str) -> Option<crate::interface::ResolvedScheme> {
        let scheme_owner = module;
        let source = self.interface_source_schemes.get(&(module.to_string(), name.to_string()))?;
        // Identities were captured by checked definition-site conversion.
        // Finalization reads those actual values, never re-resolves a source
        // spelling in the emitter's current module. No scheme recursion is
        // licensed by this first closed measure tier.
        let mut measures = Vec::new();
        for identity in &source.measure_calls {
            let value = self.lookup_qualified_by_fn_id(identity)?;
            let defining = self.interface_source_schemes.get(&(value.module.clone(), value.name.clone()))?;
            if !defining.measure_calls.is_empty() { return None }
            let total_body = self.interface_value_body(value)?;
            let resolved = self.resolved_interface_scheme(&value.module, &value.name)?;
            measures.push(crate::interface::MeasureContract { identity: identity.clone(), resolved: Box::new(resolved), total_body });
        }

        let mut references = source.references.clone();
        if source.references.iter().any(|(module, name)| {
            self.qualified_types.get(&(module.clone(), name.clone()))
                .is_some_and(|info| self.resolved_list_refinement(info).is_some())
        }) {
            let (module, name) = crate::known::split(crate::known::LIST);
            references.insert((module.to_string(), name.to_string()));
        }
        let mut visited: std::collections::BTreeSet<(String, String)> = references.clone();
        let mut queue: Vec<(String, String)> = references.into_iter().collect();
        let mut nominals = Vec::new();
        let mut idx = 0;
        while idx < queue.len() {
            let (module, name) = queue[idx].clone();
            idx += 1;
            let Some(info) = self.types.get(&name).and_then(|ts| ts.iter().find(|t| t.module == module)) else {
                if let Some(alias) = self.qualified_type_aliases.get(&(module.clone(), name.clone())) {
                    let contract = self.alias_refinement_contract(alias)?;
                    let carrier = match self.expanded_type_aliases.borrow().get(&(module, name)) {
                        Some((Ty::Adt(_, args), _)) => match args.get(1)? {
                            Ty::Adt(id, _) => Some(*id),
                            _ => None,
                        },
                        _ => return None,
                    };
                    if let Some(id) = carrier {
                        let info = self.known_type(&id)?;
                        let dep = (info.module.clone(), info.name.clone());
                        if visited.insert(dep.clone()) { queue.push(dep); }
                    }
                    nominals.push(contract);
                    continue;
                }
                let eff = self.effects.values().find(|e| e.module == module && e.name == name)?;
                let mut parameters = Vec::new();
                if let Some(p) = &eff.type_param {
                    parameters.push(crate::interface::ParameterExport {
                        name: p.clone(),
                        kind: "Type".to_string(),
                        implicit: false,
                    });
                } else if let Some(r) = &eff.region_param {
                    parameters.push(crate::interface::ParameterExport {
                        name: r.clone(),
                        kind: "Region".to_string(),
                        implicit: false,
                    });
                }
                nominals.push(crate::interface::NominalContract {
                    refinement: None,
                    usage: None,
                    identity: format!("{module}.{name}"),
                    kind: "effect".to_string(),
                    parameters,
                    constructors: None,
                });
                continue;
            };
            // The nominal entry proves the carrier's identity. Source
            // access to record fields or codata observations comes from
            // the defining public type row.
            let refined = info.refine.is_some();
            if info.param_kinds.iter().any(|k| match k {
                ParamKind::Type | ParamKind::Con(_) | ParamKind::Region | ParamKind::Row => false,
                ParamKind::Data(Ty::Adt(identity, _)) => self.known_type(identity).is_none(),
                ParamKind::Val(ty) if refined || info.opaque => !matches!(ty, Ty::Nat | Ty::Int | Ty::Bytes),
                _ => true,
            }) { return None }
            for kind in &info.param_kinds {
                if let ParamKind::Data(Ty::Adt(identity, _)) = kind {
                    let parent = self.known_type(identity)?;
                    let dep = (parent.module.clone(), parent.name.clone());
                    if visited.insert(dep.clone()) { queue.push(dep); }
                }
            }
            let refinement = if refined { Some(self.resolved_refinement_template(info)?) } else { None };
            let signature = self.qualified_sigs.contains_key(&(module.clone(), name.clone()))
                && !self.is_user_capability(&self.signature_key(&module, &name));
            let params = info.refine.as_ref().map(|r| r.params.as_slice()).unwrap_or(&[]);
            let parameters = self.interface_parameters(&module, &name, params, &info.param_kinds);
            let is_local_helper = module == scheme_owner && self.is_unexported_type(&module, &name);
            let mut usage_refs = std::collections::BTreeSet::new();
            let usage = self.interface_usage_nominal_with_refs(info, &parameters, is_local_helper, &mut usage_refs).and_then(|proof| proof.usage);
            if is_local_helper {
                for dep in usage_refs {
                    if visited.insert(dep.clone()) {
                        queue.push(dep);
                    }
                }
            }
            nominals.push(crate::interface::NominalContract {
                refinement, usage,
                identity: format!("{module}.{name}"),
                kind: if refined { "refinement" } else if signature { "signature" } else if info.opaque { "opaque" } else { "data" }.to_string(),
                parameters,
                // The inventory of an extensible nominal describes the
                // defining module, not the world of a particular consumer.
                // Extensions publish their own symbols in open_variants.
                constructors: if refined || signature || info.opaque {
                    None
                } else {
                    let world = self.open_type_scopes.get(&info.identity) == Some(&ast::OpenScope::World);
                    Some(info.ctors.iter().filter_map(|(ctor, _)| {
                        let owner = self.data_family_ctor_modules.get(&(info.identity.clone(), ctor.clone()))
                            .unwrap_or(&module);
                        (!world || owner == &module).then(|| format!("{owner}.{ctor}"))
                    }).collect())
                },
            });
        }
        nominals.sort_by(|a, b| a.identity.cmp(&b.identity));
        Some(crate::interface::ResolvedScheme {
            scheme: source.text.clone(),
            nominals,
            measures,
            quantifiers: source.quantifiers.clone(),
        })
    }
}

#[cfg(test)]
mod mvar_effect_contract_tests {
    use super::*;

    /// Construct source labels without pretending their spelling supplies checked semantic evidence.
    fn row(labels: &[(&str, &[&str])]) -> ast::EffectRow {
        let span = ast::Span::new(1, 1);
        ast::EffectRow {
            labels: labels.iter().map(|(head, args)| (
                ast::ConPath { segments: head.split('/').map(|part| ast::Name::new(part, span)).collect() },
                args.iter().map(|arg| ast::Name::new(*arg, span)).collect(),
            )).collect(),
            label_tys: Vec::new(),
            tails: vec![],
            span,
        }
    }

    #[test]
    fn quantified_method_row_requires_the_same_bound_tail_and_no_fixed_labels() {
        let checker = Checker::new();
        let mut source = row(&[]);
        source.tails.push(ast::Name::new("e", source.span));
        let mut scheme = Scheme::mono(Ty::Unit);
        scheme.row_params.push("e".into());
        let vars = vec![String::from("e")];
        let actual = EffRow { labels: vec![], tail: crate::types::RowTail::Rigid("e".into()) };
        assert_eq!(checker.resolved_checked_kernel_effect_row(&source, &actual, &scheme, &vars).as_deref(), Some("[..e]"));
        assert!(checker.resolved_checked_kernel_effect_row(&source, &actual, &scheme, &[]).is_none());
        for wrong in [
            EffRow::pure(),
            EffRow { tail: crate::types::RowTail::Rigid("other".into()), ..actual.clone() },
            EffRow { labels: vec![EffLabel::plain("MVar")], ..actual },
        ] {
            assert!(checker.resolved_checked_kernel_effect_row(&source, &wrong, &scheme, &vars).is_none());
        }
    }

    #[test]
    fn usage_contracts_preserve_cell_element_owners() {
        let checker = Checker::new();
        let cell = |owner: &str| Ty::Adt("TVar".into(), vec![Ty::Adt(owner.into(), vec![Ty::Bytes])]);
        for owner in [crate::known::LIST, crate::known::OPTION] {
            assert_eq!(checker.interface_usage_field(&cell(owner), &[]), Some(format!("(TVar ({owner} Bytes))")));
        }
        assert!(checker.interface_usage_field(&cell("Other.List"), &[]).is_none());
        assert!(checker.interface_usage_field(&Ty::Adt("TVar".into(), vec![]), &[]).is_none());
    }

    #[test]
    fn stm_contracts_preserve_the_checked_kernel_effect() {
        let checker = Checker::new();
        let scheme = Scheme::mono(Ty::Unit);
        let source = row(&[("STM", &[])]);
        let checked = EffRow::closed(vec![EffLabel::plain("STM")]);
        assert_eq!(
            checker.resolved_checked_kernel_effect_row(&source, &checked, &scheme, &[]).as_deref(),
            Some("[STM]")
        );
        for other in ["Other.STM", "MVar"] {
            let mismatch = EffRow::closed(vec![EffLabel::plain(other)]);
            assert!(checker.resolved_checked_kernel_effect_row(&source, &mismatch, &scheme, &[]).is_none());
        }
    }

    /// Keep the complete checked blocking/cancellation row and its Region identity.
    #[test]
    fn checked_mvar_rows_preserve_blocking_and_region_identity() {
        let checker = Checker::new();
        let source = row(&[("MVar", &[]), ("Blocking", &[]), ("Cancel", &["r"])]);
        let mut scheme = Scheme::mono(Ty::Unit);
        scheme.region_params = vec!["r".into(), "s".into()];
        let vars = vec!["r".to_string(), "s".to_string()];
        let actual = EffRow::closed(vec![EffLabel::plain("Blocking"),
            EffLabel::with_arg("Cancel", "r"), EffLabel::plain("MVar")]);
        assert_eq!(checker.resolved_checked_kernel_effect_row(&source, &actual, &scheme, &vars),
            Some("[Blocking, Cancel r, MVar]".to_string()));
        for changed in [
            EffRow::closed(vec![EffLabel::plain("MVar"), EffLabel::with_arg("Cancel", "r")]),
            EffRow::closed(vec![EffLabel::plain("MVar"), EffLabel::plain("Blocking"), EffLabel::with_arg("Cancel", "s")]),
            EffRow::closed(vec![EffLabel::plain("Owner.MVar"), EffLabel::plain("Blocking"), EffLabel::with_arg("Cancel", "r")]),
        ] {
            assert!(checker.resolved_checked_kernel_effect_row(&source, &changed, &scheme, &vars).is_none());
        }
    }

    /// Refuse open rows, invented MVar region arguments and non-Region cancellation parameters.
    #[test]
    fn checked_mvar_rows_do_not_widen_open_or_role_contracts() {
        let checker = Checker::new();
        let source = row(&[("MVar", &[])]);
        let scheme = Scheme::mono(Ty::Unit);
        let actual = EffRow::closed(vec![EffLabel::plain("MVar")]);
        let mut open = source.clone();
        open.tails.push(ast::Name::new("e", ast::Span::new(1, 1)));
        assert!(checker.resolved_checked_kernel_effect_row(&open, &actual, &scheme, &[]).is_none());
        let open_actual = EffRow { labels: actual.labels.clone(), tail: crate::types::RowTail::Rigid("e".into()) };
        assert!(checker.resolved_checked_kernel_effect_row(&source, &open_actual, &scheme, &[]).is_none());
        let wrong_arity = row(&[("MVar", &["r"])]);
        assert!(checker.resolved_checked_kernel_effect_row(&wrong_arity, &actual, &scheme, &[]).is_none());
        let wrong_role = row(&[("MVar", &[]), ("Cancel", &["r"])]);
        let actual = EffRow::closed(vec![EffLabel::plain("MVar"), EffLabel::with_arg("Cancel", "r")]);
        assert!(checker.resolved_checked_kernel_effect_row(&wrong_role, &actual, &scheme, &["r".to_string()]).is_none());
    }

    /// A checked result predicate never bypasses the enclosing complete effect-row comparison.
    #[test]
    fn refined_mvar_results_keep_full_checked_effect_parity() {
        let checker = Checker::new();
        let span = ast::Span::new(1, 1);
        let named = |text: &str| ast::Type::Con(ast::ConPath {
            segments: vec![ast::Name::new(text, span)],
        }, span);
        let predicate_source = ast::Type::Infix(vec![
            ast::Type::Var(ast::Name::new("r", span), span),
            ast::Type::Num("0".to_string(), span),
        ], vec![ast::Name::new(">=", span)], span);
        let refined_source = ast::Type::App(Box::new(ast::Type::App(
            Box::new(named("refined")), Box::new(predicate_source), span,
        )), Box::new(named("Nat")), span);
        let source = ast::Type::Fun {
            arg: Box::new(ast::Type::Unit(span)), mult: None,
            res: Box::new(ast::Type::Comp(
                row(&[("MVar", &[]), ("Blocking", &[])]),
                Box::new(refined_source.clone()),
                span,
            )),
            span,
        };
        let refined = Ty::Adt("refined".into(), vec![
            Ty::Prp(Box::new(PTerm::Cmp(crate::types::IdxCmp::Ge,
                Box::new(ITerm::Var("r".into())), Box::new(ITerm::Num("0".into()))))),
            Ty::Nat,
        ]);
        let render = |source: &ast::Type, actual: EffRow| {
            let checked = Ty::fun_eff(Ty::Unit, actual, refined.clone());
            checker.resolved_checked_source_type(source, &checked, &Scheme::mono(checked.clone()),
                &[], &mut std::collections::BTreeSet::new(), &[], false)
        };
        let actual = EffRow::closed(vec![EffLabel::plain("MVar"), EffLabel::plain("Blocking")]);
        let printed = render(&source, actual.clone()).expect("refined result with its actual closed row");
        assert!(printed.contains("{ cinch-result:") && printed.contains("|"));
        assert!(printed.contains("Blocking") && printed.contains("MVar"));
        for changed in [
            EffRow::closed(vec![EffLabel::plain("MVar")]),
            EffRow::closed(vec![EffLabel::plain("Owner.MVar"), EffLabel::plain("Blocking")]),
            EffRow::closed(vec![EffLabel::plain("MVar"), EffLabel::plain("Blocking"), EffLabel::plain("STM")]),
        ] {
            assert!(render(&source, changed).is_none());
        }
        let pure_source = ast::Type::Fun {
            arg: Box::new(ast::Type::Unit(span)), mult: None,
            res: Box::new(refined_source), span,
        };
        assert!(render(&pure_source, actual).is_none());
    }

    /// Neither a pure source row nor the legacy unpaired renderer can erase a checked MVar effect.
    #[test]
    fn latent_mvar_effects_require_paired_printing() {
        let checker = Checker::new();
        let scheme = Scheme::mono(Ty::Unit);
        let actual = EffRow::closed(vec![EffLabel::plain("MVar")]);
        assert!(checker.resolved_checked_kernel_effect_row(&row(&[]), &actual, &scheme, &[]).is_none());
        assert!(checker.resolved_kernel_effect_row(&row(&[("MVar", &[])]), &scheme, &[]).is_none());
        let callback = Ty::fun_eff(Ty::Unit, actual, Ty::Unit);
        assert!(Checker::interface_type_mentions_cell_effect(&Ty::Adt("Holder".into(), vec![callback])));
    }
}
