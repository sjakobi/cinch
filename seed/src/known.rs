//! The library declarations the compiler refers to by name.
//!
//! A source-declared type or class is identified by its declaring module
//! and its name (`Data.Core.List`, `Algebra.Arithmetic.Add`), and by
//! nothing else. Where the compiler itself must name one (the type of a
//! list literal, the result of a builtin, the class a literal resolves
//! through), it names it here, fully qualified, and every other module
//! uses the constant. A bare spelling such as `"List"` is never an
//! identity: it is surface syntax, and which declaration it reaches is
//! decided by the scope it is written in.
//!
//! The home module in each constant is the module whose source declares
//! the name. `tests::every_known_name_is_declared_by_the_embedded_family`
//! parses the embedded sources and fails, by constant, when a
//! declaration has moved or been renamed, so a stale entry is reported
//! here instead of as a type mismatch in an unrelated program.
//!
//! Types installed by `install_builtins` under the owner `<builtin>`
//! (`Vec`, `Io`, `Task`, the scalars and the rest) have no declaring
//! source and are not listed: their identities are their bare names.

macro_rules! known {
    ($(#[$group:meta])* $all:ident: $($(#[$doc:meta])* $name:ident = $identity:literal;)*) => {
        $($(#[$doc])* pub const $name: &str = $identity;)*
        $(#[$group])*
        pub const $all: &[&str] = &[$($name),*];
    };
}

known! {
    /// Every known type, for the declaration test.
    TYPES:
    /// The type of a list literal and of every builtin that takes or
    /// returns a list.
    LIST = "data/core.List";
    OPTION = "data/core.Option";
    RESULT = "data/core.Result";
    /// The type of a string literal.
    STRING = "data/string.String";
    ORDERING = "data/ordering.Ordering";
    /// The type of a `json` data import.
    JSON = "data/json.Json";
    /// The step form the `vecStreamStep` builtin produces.
    STEP = "data/producer.Step";
    /// The type a map literal defaults to.
    MAP = "data/map.Map";
    /// The ordered set a `Set` table column converts to.
    SET = "data/set.Set";
    /// The relational metaprogramming reflection handles (relational
    /// metaprogramming specification section 3.1). Each one's private
    /// constructor shares its type's name, so the constructor's
    /// identity is the same string.
    MODULE_PATH = "data/reflect.ModulePath";
    TYPE_ID = "data/reflect.TypeId";
    TYPE_EXPR = "data/reflect.TypeExpr";
    SCHEME = "data/reflect.Scheme";
    SPAN = "data/reflect.Span";
    EXP_ID = "data/reflect.ExpId";
    CORE_EXPR_ID = "data/reflect.CoreExprId";
    CORE_VAR_ID = "data/reflect.CoreVarId";
    CORE_BLOCK_ID = "data/reflect.CoreBlockId";
    EXPR_PATTERN = "data/reflect.ExprPattern";
    EXPR_TEMPLATE = "data/reflect.ExprTemplate";
    META_DYN = "data/reflect.MetaDyn";
    /// An attribute as relational data: `Attr` is its name and arguments,
    /// and each argument is an `AttrArg` (relational metaprogramming
    /// specification section 3, `attrs: List Attr`).
    ATTR = "data/reflect.Attr";
    ATTR_ARG = "data/reflect.AttrArg";
    /// The capability a rule's closure code runs under: the rule's module
    /// and the span of the code being evaluated.
    RULE_SITE = "data/reflect.RuleSite";
    /// One constraint of a derived instance's context, as
    /// `derived-constraints` returns it; a `$(#constraints ...)` splice
    /// takes a list of them.
    DERIVED_CONSTRAINT = "meta/derive.DerivedConstraint";
    QUERY = "prim/rel.Query";
}

known! {
    /// Every known class, for the declaration test.
    CLASSES:
    EQ = "relation/eq.Eq";
    ORD = "relation/ord.Ord";
    /// The class a list literal resolves through.
    FROM_LIST = "data/from-list.FromList";
    /// The class a map literal resolves through.
    FROM_MAP = "data/from-map.FromMap";
    /// The sequencing providers a `do` block selects between.
    DIRECT_SEQUENCING = "effect/sequencing.DirectSequencing";
    RESULT_SEQUENCING = "effect/sequencing.ResultSequencing";
    OPTION_SEQUENCING = "effect/sequencing.OptionSequencing";
    STM_SEQUENCING = "effect/stm.Sequencing";
    QUERY_SEQUENCING = "data/query.QuerySequencing";
    INTO_QUERY = "data/query.IntoQuery";
}

known! {
    /// Every known constructor, for the declaration test.
    CONSTRUCTORS:
    /// The representation constructor of a string constant.
    STRING_BUFFER = "data/string.StrBuf";
    STEP_DONE = "data/producer.Done";
    STEP_YIELD = "data/producer.Yield";
    ORDERING_LT = "data/ordering.LT";
    ORDERING_EQ = "data/ordering.EQ";
    ORDERING_GT = "data/ordering.GT";
    /// The constructors a relational value builds when it crosses into
    /// compile-time Cinch code, and reads back on the way out.
    LIST_NIL = "data/core.Nil";
    LIST_CONS = "data/core.Cons";
    OPTION_NONE = "data/core.None";
    OPTION_SOME = "data/core.Some";
    SET_TIP = "data/set.Tip";
    SET_BIN = "data/set.Bin";
    MAP_TIP = "data/map.Tip";
    MAP_BIN = "data/map.Bin";
    /// The constructors of an attribute argument (`data/reflect.AttrArg`).
    ATTR_FLAG = "data/reflect.AttrFlag";
    ATTR_KEYED = "data/reflect.AttrKeyed";
    ATTR_STRING = "data/reflect.AttrString";
    ATTR_INT = "data/reflect.AttrInt";
    ATTR_BOOL = "data/reflect.AttrBool";
    ATTR_CALL = "data/reflect.AttrCall";
    ATTR_TEXT = "data/reflect.AttrText";
}

known! {
    /// Every known value, for the declaration test.
    VALUES:
    /// The keyed three-way comparison whose checked body licenses a
    /// keyed ordering contract.
    COMPARING = "relation/ord.comparing";
}

/// The declaring module and the name of a qualified identity.
pub fn split(identity: &str) -> (&str, &str) {
    identity.rsplit_once('.').expect("a known identity is `Owner.Name`")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Decl;
    use std::collections::HashSet;

    #[derive(Default)]
    struct Declared {
        types: HashSet<String>,
        classes: HashSet<String>,
        constructors: HashSet<String>,
        values: HashSet<String>,
    }

    #[crate::grows_stack]
    fn collect(decl: &Decl, owner: &str, out: &mut Declared) {
        let qualify = |name: &str| format!("{owner}.{name}");
        match decl {
            Decl::Attributed { inner, .. } => collect(inner, owner, out),
            Decl::Data(data) => {
                out.types.insert(qualify(&data.name.text));
                for constructor in data.ctors() {
                    out.constructors.insert(qualify(&constructor.name.text));
                }
            }
            Decl::Codata(record) => {
                out.types.insert(qualify(&record.name.text));
            }
            Decl::TypeAlias(alias) => {
                out.types.insert(qualify(&alias.name.text));
            }
            Decl::OpaqueType(opaque) => {
                out.types.insert(qualify(&opaque.name.text));
            }
            Decl::TypeFamily(tf) => {
                out.types.insert(qualify(&tf.name.text));
            }
            Decl::Signature(signature) => {
                out.classes.insert(qualify(&signature.name.text));
            }
            Decl::ValueSig { name, .. } => {
                out.values.insert(qualify(&name.text));
            }
            Decl::Static(st) => {
                out.values.insert(qualify(&st.name.text));
            }
            _ => {}
        }
    }

    #[test]
    fn every_known_name_is_declared_by_the_embedded_family() {
        let family = crate::driver::parse_prelude(&[]).expect("the base prelude parses");
        let mut declared = Declared::default();
        let mut seen_modules: HashSet<String> = HashSet::new();
        for module in &family.modules {
            seen_modules.insert(module.name.text.clone());
            for decl in &module.decls {
                collect(decl, &module.name.text, &mut declared);
            }
        }
        let extra_owners: HashSet<&str> = TYPES
            .iter()
            .chain(CLASSES.iter())
            .chain(CONSTRUCTORS.iter())
            .chain(VALUES.iter())
            .map(|id| split(id).0)
            .filter(|owner| !seen_modules.contains(*owner))
            .collect();
        if !extra_owners.is_empty() {
            let facts = crate::driver::TargetFacts::of(&crate::core::TargetProfile::native());
            let stdlib_map =
                crate::driver::stdlib_module_map(&facts).expect("stdlib module map loads");
            for owner in extra_owners {
                if let Some(path) = stdlib_map.get(owner) {
                    let src = std::fs::read_to_string(path).unwrap_or_else(|e| {
                        panic!("failed to read stdlib module `{owner}` at {}: {e}", path.display())
                    });
                    let toks = crate::layout::layout(
                        crate::lexer::lex(&src).expect("stdlib module lexes"),
                    )
                    .expect("stdlib module lays out");
                    let parsed = crate::parser::parse_modules_with_root_opts(
                        &toks,
                        owner,
                        false,
                        &family.base,
                        &family.exported_fixities,
                    )
                    .unwrap_or_else(|e| panic!("stdlib module `{owner}` failed to parse: {e}"));
                    for module in &parsed.modules {
                        for decl in &module.decls {
                            collect(decl, &module.name.text, &mut declared);
                        }
                    }
                }
            }
        }
        let mut missing = Vec::new();
        for (kind, names, found) in [
            ("type", TYPES, &declared.types),
            ("class", CLASSES, &declared.classes),
            ("constructor", CONSTRUCTORS, &declared.constructors),
            ("value", VALUES, &declared.values),
        ] {
            for name in names {
                if !found.contains(*name) {
                    missing.push(format!("{kind} {name}"));
                }
            }
        }
        assert!(
            missing.is_empty(),
            "seed/src/known.rs names declarations the stdlib does not declare: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn a_known_identity_splits_at_its_declaring_module() {
        assert_eq!(split(LIST), ("data/core", "List"));
        assert_eq!(split(DIRECT_SEQUENCING), ("effect/sequencing", "DirectSequencing"));
    }
}

/// A library definition is named in the compiler's tables by its whole
/// identity, `home.member`. The home is a slash path, so the first dot ends it
/// even when the member is an operator.
pub fn split_identity(identity: &str) -> (&str, &str) {
    identity.split_once('.').expect("a library identity is `home.member`")
}

/// Whether the definition `name` of `module` is the one `identity` names.
pub fn is_definition(identity: &str, module: &str, name: &str) -> bool {
    split_identity(identity) == (module, name)
}
