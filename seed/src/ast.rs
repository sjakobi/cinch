//! Abstract syntax for the draft 0.2 surface, restricted to the bootstrap
//! subset (see `seed/README.md`). Unsupported forms parse and are
//! rejected by the checker or parser with an explicit message.

pub use crate::lexer::Span;
use crate::{Error, Result};
use std::sync::{Arc, OnceLock};

#[derive(crate::StackClone, Debug, Default)]
struct NameExtra {
    local: Option<LocalBinding>,
    scoped: Option<Arc<ScopedReference>>,
    declaration: Option<LocalBinding>,
    splice: Option<Box<Term>>,
    splice_hole: Option<usize>,
    /// Made by `quoteRef` from a symbol: unlike a name a template resolved
    /// at its definition site, it carries no authority of the rule's
    /// module, so where it lands it must be visible as an import would be.
    by_symbol: bool,
}

#[derive(crate::StackClone, Debug)]
pub struct Name {
    pub text: String,
    pub span: Span,
    // Checker transformations clone syntax before resolving patterns. All
    // copies of this lexical node must retain the same checked binding.
    resolved: Arc<OnceLock<Box<ResolvedName>>>,
    extra: Option<Box<NameExtra>>,
}

/// Opaque identity of one lexical name occurrence, preserved by syntax clones.
pub(crate) struct SyntaxNode(Arc<OnceLock<Box<ResolvedName>>>);

impl SyntaxNode {
    pub(crate) fn matches(&self, name: &Name) -> bool {
        Arc::ptr_eq(&self.0, &name.resolved)
    }
}

/// An opaque lexical binder, independent of its current printed spelling.
/// Cloning syntax preserves this handle; a new binder gets a distinct handle.
#[derive(Clone)]
pub struct LocalBinding(Arc<()>);

impl LocalBinding {
    pub(crate) fn fresh() -> Self { Self(Arc::new(())) }
}

impl PartialEq for LocalBinding {
    fn eq(&self, other: &Self) -> bool { Arc::ptr_eq(&self.0, &other.0) }
}
impl Eq for LocalBinding {}
impl std::hash::Hash for LocalBinding {
    #[crate::grows_stack]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(&Arc::as_ptr(&self.0), state);
    }
}
impl std::fmt::Debug for LocalBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Process addresses are not a reproducible syntax representation.
        f.write_str("LocalBinding")
    }
}

impl Name {
    #[crate::grows_stack]
    pub fn new(text: impl Into<String>, span: Span) -> Self {
        Name { text: text.into(), span, resolved: Arc::new(OnceLock::new()), extra: None }
    }

    pub fn with_splice(expr: Term, span: Span) -> Self {
        let placeholder = format!("__splice@{}:{}", span.line(), span.col());
        Name {
            text: placeholder,
            span,
            resolved: Arc::new(OnceLock::new()),
            extra: Some(Box::new(NameExtra {
                local: None,
                scoped: None,
                declaration: None,
                splice: Some(Box::new(expr)),
                splice_hole: None,
                by_symbol: false,
            })),
        }
    }

    pub fn splice_expr(&self) -> Option<&Term> {
        self.extra.as_deref().and_then(|e| e.splice.as_deref())
    }

    pub fn splice_expr_mut(&mut self) -> Option<&mut Term> {
        self.extra.as_deref_mut().and_then(|e| e.splice.as_deref_mut())
    }

    pub fn splice_hole(&self) -> Option<usize> {
        self.extra.as_deref().and_then(|e| e.splice_hole)
    }

    pub fn set_splice_hole(&mut self, idx: usize) {
        let extra = self.extra.get_or_insert_with(Default::default);
        extra.splice = None;
        extra.splice_hole = Some(idx);
    }

    pub fn clear_splice(&mut self, resolved_text: impl Into<String>) {
        self.text = resolved_text.into();
        if let Some(extra) = self.extra.as_deref_mut() {
            extra.splice = None;
            extra.splice_hole = None;
        }
    }

    /// Identity of a lexical syntax node, preserved through checker clones.
    pub(crate) fn same_syntax_node(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.resolved, &other.resolved)
    }

    pub(crate) fn syntax_node(&self) -> SyntaxNode {
        SyntaxNode(Arc::clone(&self.resolved))
    }

    /// A binding selected by the compiler's definition-site resolver.
    /// Source tokens and reified spellings cannot manufacture this metadata.
    pub fn resolved_binding(&self) -> Option<&ResolvedName> { self.resolved.get().map(|b| &**b) }

    pub fn local_binding(&self) -> Option<&LocalBinding> {
        self.extra.as_deref().and_then(|e| e.local.as_ref())
    }

    pub fn scoped_reference(&self) -> Option<&ScopedReference> {
        self.extra.as_deref().and_then(|e| e.scoped.as_deref())
    }
    /// A reference `quoteRef` made from a symbol (see `NameExtra::by_symbol`).
    pub(crate) fn is_symbol_reference(&self) -> bool {
        self.extra.as_deref().is_some_and(|e| e.by_symbol)
    }

    /// A member of a native declaration group. Its printed name is descriptive;
    /// only the quotation machinery can create the opaque identity.
    pub(crate) fn declaration_binding(&self) -> Option<&LocalBinding> {
        self.extra.as_deref().and_then(|e| e.declaration.as_ref())
    }

    pub(crate) fn with_declaration_binding(&self, binding: LocalBinding) -> Self {
        let mut name = Self::new(self.text.clone(), self.span);
        name.extra.get_or_insert_with(Default::default).declaration = Some(binding);
        name
    }

    /// A name carrying a captured source scope, as `Syntax.capture`
    /// leaves it; `crate::type_expr` restores one it carried through text.
    pub(crate) fn with_scoped_reference(text: impl Into<String>, span: Span, scope: ScopedReference) -> Self {
        let mut name = Self::new(text, span);
        name.extra.get_or_insert_with(Default::default).scoped = Some(Arc::new(scope));
        name
    }

    pub(crate) fn source_spelling(&self) -> &str {
        self.scoped_reference().map(ScopedReference::spelling).unwrap_or(&self.text)
    }

    fn in_global_scope(&self, scope: &GlobalScope, kind: RefKind, path: Vec<String>) -> Self {
        if self.local_binding().is_some()
            || self.resolved_binding().is_some()
            || self.scoped_reference().is_some()
            || self.declaration_binding().is_some()
        {
            return self.clone();
        }
        let mut name = self.clone();
        name.extra.get_or_insert_with(Default::default).scoped = Some(Arc::new(scope.reference(kind, path)));
        name
    }

    pub(crate) fn bound(text: impl Into<String>, span: Span, binding: LocalBinding) -> Self {
        let mut name = Self::new(text, span);
        name.extra.get_or_insert_with(Default::default).local = Some(binding);
        name
    }

    pub(crate) fn record_binding(&self, kind: RefKind, module: &str, name: &str) {
        let _ = self.resolved.set(Box::new(ResolvedName { kind, module: module.into(), name: name.into() }));
    }

    fn resolved(text: String, span: Span, kind: RefKind, module: String, name: String) -> Self {
        Self {
            text,
            span,
            resolved: Arc::new(OnceLock::from(Box::new(ResolvedName { kind, module, name }))),
            extra: None,
        }
    }
}

#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub struct ResolvedName {
    kind: RefKind,
    module: String,
    name: String,
}

/// A source reference's frozen visibility, including an empty candidate set.
/// Constructors retain alternatives until their expected type is available.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedReference {
    origin: String,
    spelling: String,
    kind: RefKind,
    values: Vec<ResolvedName>,
    types: Vec<ResolvedName>,
    effects: Vec<ResolvedName>,
    constructors: Vec<ResolvedName>,
    special: bool,
    dictionaries: Option<Vec<LocalBinding>>,
}

impl ScopedReference {
    pub(crate) fn dictionary_bindings(&self) -> Option<&[LocalBinding]> { self.dictionaries.as_deref() }
    pub fn origin(&self) -> &str { &self.origin }
    pub fn spelling(&self) -> &str { &self.spelling }
    pub fn kind(&self) -> RefKind { self.kind }
    pub fn candidates(&self, kind: RefKind) -> &[ResolvedName] {
        match kind { RefKind::Value => &self.values, RefKind::Type => &self.types, RefKind::Effect => &self.effects }
    }
    pub fn is_special_form(&self) -> bool { self.special }
    pub fn constructor_candidates(&self) -> Vec<&ResolvedName> {
        let mut candidates: Vec<_> = self.values.iter().collect();
        for candidate in &self.constructors {
            if !candidates.contains(&candidate) { candidates.push(candidate); }
        }
        candidates
    }
}

/// Compiler-created source visibility. A descriptive module string cannot
/// create this capability through the public syntax-object API.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GlobalScope {
    module: String,
    names: Arc<std::collections::BTreeMap<(u8, Vec<String>), Vec<ResolvedName>>>,
    constructors: Arc<std::collections::BTreeMap<Vec<String>, Vec<ResolvedName>>>,
    dictionaries: Option<Vec<LocalBinding>>,
}

impl GlobalScope {
    pub(crate) fn new(module: &str) -> Self { Self { module: module.into(), names: Default::default(), constructors: Default::default(), dictionaries: None } }
    pub(crate) fn with_dictionary_bindings(mut self, dictionaries: Vec<LocalBinding>) -> Self {
        self.dictionaries = Some(dictionaries); self
    }
    pub(crate) fn has_dictionary_bindings(&self) -> bool { self.dictionaries.is_some() }
    pub(crate) fn dictionary_bindings(&self) -> Option<&[LocalBinding]> { self.dictionaries.as_deref() }
    pub(crate) fn module(&self) -> &str { &self.module }
    pub(crate) fn insert_constructor(&mut self, module: &str, name: &str) {
        let candidate = ResolvedName { kind: RefKind::Value, module: module.into(), name: name.into() };
        let candidates = Arc::make_mut(&mut self.constructors).entry(vec![name.into()]).or_default();
        if !candidates.contains(&candidate) { candidates.push(candidate); }
    }
    pub(crate) fn insert(&mut self, kind: RefKind, path: Vec<String>, module: &str, name: &str) {
        let entry = ResolvedName { kind, module: module.into(), name: name.into() };
        let candidates = Arc::make_mut(&mut self.names).entry((kind as u8, path)).or_default();
        if !candidates.contains(&entry) { candidates.push(entry); }
    }
    fn reference(&self, kind: RefKind, path: Vec<String>) -> ScopedReference {
        // Ordinary source lookup selects one binding. Retain alternatives
        // only for the separate expected-family constructor rule.
        let values = self.names.get(&(RefKind::Value as u8, path.clone())).and_then(|names| names.first()).cloned().into_iter().collect::<Vec<_>>();
        let types = self.names.get(&(RefKind::Type as u8, path.clone())).and_then(|names| names.first()).cloned().into_iter().collect::<Vec<_>>();
        let effects = self.names.get(&(RefKind::Effect as u8, path.clone())).and_then(|names| names.first()).cloned().into_iter().collect::<Vec<_>>();
        let constructors = self.constructors.get(&path).cloned().unwrap_or_default();
        let spelling = path.last().cloned().unwrap_or_default();
        let special = kind == RefKind::Value && path.len() == 1 && values.is_empty()
            && (builtin_syntax_form(&spelling) || spelling == "pure");
        ScopedReference { origin: self.module.clone(), spelling, kind, values, types, effects, constructors, special, dictionaries: self.dictionaries.clone() }
    }
}

impl ResolvedName {
    pub fn kind(&self) -> RefKind { self.kind }
    pub fn module(&self) -> &str { &self.module }
    pub fn name(&self) -> &str { &self.name }
}

/// `seg { "/" seg }`: a slash-separated module path (`data/list`, `Crypto/Tls`).
#[derive(crate::StackClone, Debug)]
pub struct ModPath {
    pub segments: Vec<Name>,
}

impl ModPath {
    pub fn span(&self) -> Span {
        self.segments[0].span
    }

    /// `data/list` -> `["data", "list"]`.
    pub fn parts(&self) -> Vec<&str> {
        self.segments.iter().map(|s| s.text.as_str()).collect()
    }
}

/// `{ mod_seg "/" } con_id`.
#[derive(crate::StackClone, Debug)]
pub struct ConPath {
    pub segments: Vec<Name>,
}

impl ConPath {
    pub fn span(&self) -> Span {
        self.segments[0].span
    }

    /// `data/list/List` -> ["data", "list", "List"].
    pub fn parts(&self) -> Vec<&str> {
        self.segments.iter().map(|s| s.text.as_str()).collect()
    }
}

/// `{ mod_seg "/" } var_id`.
#[derive(crate::StackClone, Debug)]
pub struct VarPath {
    pub quals: Vec<Name>,
    pub name: Name,
}

impl VarPath {
    pub fn span(&self) -> Span {
        if let Some(q) = self.quals.first() {
            q.span
        } else {
            self.name.span
        }
    }
}

#[derive(crate::StackClone, Debug)]
pub struct EffectRow {
    /// Effect labels: a constructor path with at most one region or type argument.
    pub labels: Vec<(ConPath, Vec<Name>)>,
    /// Optional structured type argument per label (parallel to `labels`, or empty).
    pub label_tys: Vec<Option<Type>>,
    pub tails: Vec<Name>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Specificity {
    Specified,
    Inferred,
}

#[derive(crate::StackClone, Debug)]
pub struct TypeSlot {
    pub default: Option<Type>,
}

#[derive(crate::StackClone, Debug)]
pub struct NamedApplication {
    pub head: ConPath,
    pub fields: Vec<(Name, Type)>,
    /// None for a closed application, empty name for anonymous `..`.
    pub rest: Option<Name>,
}

#[derive(crate::StackClone, Debug)]
pub struct TypeBinder {
    pub slot: Option<Box<TypeSlot>>,
    pub name: Name,
    /// Optional kind or domain annotation, as in `(a: Type)` or `{k: Type}`.
    pub ann: Option<Type>,
    pub specificity: Specificity,
}

impl TypeBinder {
    pub fn is_inferred(&self) -> bool {
        self.specificity == Specificity::Inferred
    }
}

/// `Cls t` or `(r: Cls t)` in a `=>` constraint prefix.
#[derive(crate::StackClone, Debug)]
pub struct Constraint {
    pub name: Option<Name>,
    pub class: ConPath,
    pub args: Vec<Type>,
    pub span: Span,
}

/// One item of a `=>` constraint prefix: a class constraint (`Cls t` or
/// `r: Cls t`), a refinement obligation (`Ordered xs`, `length xs > 1`),
/// or a preservation obligation (`Preserves (<>) p`).
#[derive(crate::StackClone, Debug)]
pub enum Oblig {
    Class(Constraint),
    Pred(Type),
    Preserves { method: Name, pred: Type, span: Span },
    Splice(Box<Term>, Span),
}

impl Oblig {
    #[crate::grows_stack]
    pub fn span(&self) -> Span {
        match self {
            Oblig::Class(c) => c.span,
            Oblig::Pred(t) => t.span(),
            Oblig::Preserves { span, .. } | Oblig::Splice(_, span) => *span,
        }
    }
}

#[derive(crate::StackClone, Debug)]
pub enum Type {
    /// Surface syntax resolved once nominal heads are in scope.
    Named(Box<NamedApplication>, Span),
    /// A native macro's instantiated `Code` result expectation.
    Elaborated(Box<crate::types::Scheme>, Span),
    /// An already checked term operand used by the shared index converter.
    IndexOperand(Box<crate::types::ITerm>, Box<crate::types::Ty>, Span),
    /// A term annotation deferred until its surrounding index binders exist.
    IndexAnnotated(Box<Type>, Box<Type>, Span),
    /// `Int`, `Bool`, `T`, `data/list/List`.
    Con(ConPath, Span),
    /// Type variable `a`.
    Var(Name, Span),
    /// Type application `F a`.
    App(Box<Type>, Box<Type>, Span),
    /// `[E] T` or `[] T`: computation type carrying an effect row.
    Comp(EffectRow, Box<Type>, Span),
    /// `a -> b` with optional multiplicity.
    Fun {
        arg: Box<Type>,
        mult: Option<Box<Name>>,
        res: Box<Type>,
        span: Span,
    },
    /// `forall a {k}. t`.
    Forall(Vec<TypeBinder>, Box<Type>, Span),
    /// `C => t` / `(C1, C2) => t` / `(r: Read a) => t`.
    Constraint(Vec<Oblig>, Box<Type>, Span),
    /// `$(#constraints cs) => t`: spliced constraint prefix inside a quotation.
    SpliceConstraint(Box<Term>, Box<Type>, Span),
    /// `$(term)`: spliced type node inside a quotation.
    Splice(Box<Term>, Span),
    /// Dependent function `(x: A) -> B` with optional multiplicity.
    DepFun(Name, Box<Type>, Option<Box<Name>>, Box<Type>, Span),
    /// `{ x: T | P }`: inline refinement type.
    Refine {
        binder: Name,
        base: Box<Type>,
        pred: Box<Type>,
        span: Span,
    },
    /// Dependent pair `Sigma (n: A). B`.
    Sigma(Name, Box<Type>, Box<Type>, Span),
    /// Existential proposition `exists (n: A). P` in `Prop`.
    Exists(Name, Box<Type>, Box<Type>, Span),
    /// `\x -> t` in an index position.
    Lam(Name, Box<Type>, Span),
    /// Unit type `()`.
    Unit(Span),
    /// Tuple type `(T1, ..., Tn)`, n >= 2.
    Tuple(Vec<Type>, Span),
    /// Type-level list literal `[T1, ..., Tn]` or `[]`.
    List(Vec<Type>, Span),
    /// Infix chain awaiting fixity resolution.
    Infix(Vec<Type>, Vec<Name>, Span),
    /// A numeral in index or promoted-literal position.
    Num(String, Span),
    /// A type-level string literal.
    StrLit(String, Span),
    /// Explicit representation selection (`List Bool via Dense`).
    Via(Box<Type>, ConPath, Span),
    /// Field/observation projection in index or proposition position (`xs.head`, `(from n).head`).
    Proj(Box<Type>, Name, Span),
}

impl Type {
    pub fn span(&self) -> Span {
        match self {
            Type::Named(_, s) | Type::Elaborated(_, s)
            | Type::IndexOperand(_, _, s)
            | Type::IndexAnnotated(_, _, s)
            | Type::Con(_, s)
            | Type::Var(_, s)
            | Type::App(_, _, s)
            | Type::Comp(_, _, s)
            | Type::Fun { span: s, .. }
            | Type::Forall(_, _, s)
            | Type::Constraint(_, _, s)
            | Type::SpliceConstraint(_, _, s)
            | Type::Splice(_, s)
            | Type::DepFun(_, _, _, _, s)
            | Type::Refine { span: s, .. }
            | Type::Sigma(_, _, _, s)
            | Type::Exists(_, _, _, s)
            | Type::Lam(_, _, s)
            | Type::Unit(s)
            | Type::Tuple(_, s)
            | Type::List(_, s)
            | Type::Infix(_, _, s)
            | Type::Num(_, s)
            | Type::StrLit(_, s)
            | Type::Via(_, _, s)
            | Type::Proj(_, _, s) => *s,
        }
    }
}

#[derive(crate::StackClone, Debug)]
pub enum Pat {
    Var(Name, Span),
    Wild(Span),
    Unit(Span),
    /// Integer literal: the decimal digit string, with a leading `-` when
    /// prefix negation folded into it.
    Int(String, Span),
    /// String literal: UTF-8 string value, matched by byte equality.
    Str(String, Span),
    /// `'name` in pattern position: matches the interned `Symbol` constant
    /// of the spelling by identity (primitive types specification
    /// section 9).
    Sym(String, Span),
    /// `C p1 ... pn`, with `args` empty for a bare constructor.
    Con(ConPath, Vec<Pat>, Span),
    /// `x@p`.
    As(Name, Box<Pat>, Span),
    /// `(p1, ..., pn)`, n >= 2.
    Tuple(Vec<Pat>, Span),
    /// `[p1, ..., pn]`; empty is the `Nil` pattern.
    List(Vec<Pat>, Span),
    /// `p1 : p2`, right-associative list cons pattern.
    Cons(Box<Pat>, Box<Pat>, Span),
    /// `R { x, y = p, $(#fields fs), .. }`, a constructor pattern with named/punned fields, field splices, and optional `..` rest.
    Record {
        con: ConPath,
        fields: Vec<PatRecordField>,
        rest: bool,
        span: Span,
    },
    /// `$(#args ps)` among a constructor pattern's arguments in a
    /// quotation: a list of patterns, written as expression syntax, that
    /// become that many arguments where the quotation lands.
    Splice(Box<Term>, Span),
}

#[derive(crate::StackClone, Debug)]
pub enum PatRecordField {
    Field(Name, Option<Pat>),
    /// `$(#fields fs)` inside a record pattern quotation.
    Splice(Box<Term>, Span),
}

impl Pat {
    pub fn span(&self) -> Span {
        match self {
            Pat::Var(_, s)
            | Pat::Wild(s)
            | Pat::Unit(s)
            | Pat::Int(_, s) | Pat::Str(_, s) | Pat::Sym(_, s)
            | Pat::Con(_, _, s)
            | Pat::As(_, _, s)
            | Pat::Tuple(_, s)
            | Pat::List(_, s)
            | Pat::Cons(_, _, s)
            | Pat::Splice(_, s)
            | Pat::Record { span: s, .. } => *s,
        }
    }
}

/// Toggle the sign of an integer literal's digit string: prefix `-`
/// folding negates the literal it wraps (`-3` is `"-3"`, `- -3` is `"3"`,
/// `-0` is `"0"`).
pub fn negate_literal(digits: &str) -> String {
    if let Some(rest) = digits.strip_prefix('-') {
        rest.to_string()
    } else if digits.bytes().all(|b| b == b'0') {
        "0".to_string()
    } else {
        format!("-{digits}")
    }
}

/// Toggle the sign of a float literal's text, preserving IEEE `-0.0`.
pub fn negate_float_literal(raw: &str) -> String {
    if let Some(rest) = raw.strip_prefix('-') {
        rest.to_string()
    } else {
        format!("-{raw}")
    }
}

#[derive(crate::StackClone, Debug)]
pub struct AltArm {
    /// `#[...]` attributes before the pattern.
    pub attrs: Vec<Attribute>,
    pub pat: Pat,
    pub guard: Option<crate::ast::Term>,
    /// `#[...]` attributes after `|`, before the guard expression.
    pub guard_attrs: Vec<Attribute>,
    pub body: crate::ast::Term,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub enum Alt {
    Arm(AltArm),
    /// `$(#alts e)` inside a `case` quotation.
    Splice(Box<Term>, Span),
}

impl Alt {
    pub fn span(&self) -> Span {
        match self {
            Alt::Arm(a) => a.span,
            Alt::Splice(_, s) => *s,
        }
    }

    pub fn as_arm(&self) -> Option<&AltArm> {
        match self {
            Alt::Arm(a) => Some(a),
            Alt::Splice(..) => None,
        }
    }

    pub fn as_arm_mut(&mut self) -> Option<&mut AltArm> {
        match self {
            Alt::Arm(a) => Some(a),
            Alt::Splice(..) => None,
        }
    }
}

#[derive(crate::StackClone, Debug)]
pub enum LocalDecl {
    /// `name: ty`.
    Sig { name: Name, ty: Type, span: Span },
    /// `name pats = body`.
    Eq { name: Name, pats: Vec<Pat>, body: Term, span: Span },
    /// `pat = body`.
    Bind { pat: Pat, body: Term, span: Span },
    /// `~ pat = body`, a memo binding (laziness and reclamation specification).
    Lazy { pat: Pat, body: Term, span: Span },
}

/// A balanced token tree: the argument form of macro invocations
/// (`macro_call = var_path, "!", token_tree` in the grammar). The tokens
/// run from the opening delimiter through its matching close; the tree is
/// macro input and only becomes terms or declarations at expansion.
#[derive(crate::StackClone, Debug)]
pub struct TokenTree {
    pub tokens: Vec<crate::lexer::Token>,
    pub span: Span,
    /// Captured lexical value bindings. `None` is an unscoped parser tree;
    /// `Some([])` is an authoritative empty lexical scope.
    pub lexical: Option<Vec<Name>>,
    pub(crate) globals: Option<Arc<GlobalScope>>,
    /// Quoted declarations visible at this capture site. These are owned
    /// capabilities, not globals looked up by their eventual public spelling.
    pub(crate) declarations: Option<Vec<(RefKind, Name)>>,
}

impl TokenTree {
    /// Raw syntax has no captured binding authority until the compiler
    /// snapshots its actual source scope.
    pub fn new(tokens: Vec<crate::lexer::Token>, span: Span) -> Self {
        Self { tokens, span, lexical: None, globals: None, declarations: None }
    }

    /// The tree's top-level groups, split on commas outside nested
    /// delimiters (the macro parameter binding form: `m!(a, b)` binds two
    /// groups). The delimiters of the outermost tree are not part of the
    /// content.
    pub fn arg_groups(&self) -> Vec<TokenTree> {
        let inner = match self.tokens.split_first() {
            Some((first, rest))
                if matches!(
                    first.tok,
                    crate::lexer::Tok::LParen
                        | crate::lexer::Tok::LBracket
                        | crate::lexer::Tok::LBrace
                ) =>
            {
                &rest[..rest.len().saturating_sub(1)]
            }
            _ => &self.tokens[..],
        };
        let mut groups = Vec::new();
        let mut cur: Vec<crate::lexer::Token> = Vec::new();
        let mut depth = 0i32;
        for t in inner {
            match t.tok {
                crate::lexer::Tok::LParen
                | crate::lexer::Tok::LBracket
                | crate::lexer::Tok::LBrace
                | crate::lexer::Tok::LQuote => depth += 1,
                crate::lexer::Tok::RParen
                | crate::lexer::Tok::RBracket
                | crate::lexer::Tok::RBrace
                | crate::lexer::Tok::RQuote => depth -= 1,
                crate::lexer::Tok::Comma if depth == 0 => {
                    groups.push(TokenTree { tokens: std::mem::take(&mut cur), span: self.span, lexical: self.lexical.clone(), globals: self.globals.clone(), declarations: self.declarations.clone() });
                    continue;
                }
                _ => {}
            }
            cur.push(t.clone());
        }
        if !cur.is_empty() || groups.is_empty() {
            groups.push(TokenTree { tokens: cur, span: self.span, lexical: self.lexical.clone(), globals: self.globals.clone(), declarations: self.declarations.clone() });
        }
        groups
    }

    /// Checking and evaluation agree: empty delimiters mean zero arguments
    /// for a nullary macro, but one empty Syntax argument for a unary macro.
    pub(crate) fn macro_arg_groups(&self, arity: usize) -> Vec<TokenTree> {
        let mut groups = self.arg_groups();
        if arity == 0 && groups.len() == 1 && groups[0].tokens.is_empty() { groups.clear(); }
        groups
    }
}

/// Validated canonical `mem/heap` typed-attribute semantics, populated
/// exclusively by `rel_engine` after module-scoped resolution to
/// `mem/heap/{no-alloc,in-place,allow-alloc,global-heap,heap-promote}`.
/// Never set by the lexer or parser, so user-defined attributes with the
/// same bare name can never collide with or forge `mem/heap` semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolvedHeapAttr {
    NoAlloc,
    InPlace,
    AllowAlloc,
    GlobalHeap,
    HeapPromoteAllow,
    HeapPromoteWarn,
    HeapPromoteDeny,
    /// Resolved to `mem/heap/heap-promote`, but payload did not evaluate to a
    /// `mem/heap.LintLevel` constructor (the emitted `check-attr-payload`
    /// witness reports the real type error during typechecking).
    HeapPromoteInvalid,
}

/// One `#[name(args)]`, `#[name expr]`, or `#![...]` attribute.
#[derive(crate::StackClone, Debug)]
pub struct Attribute {
    /// The dotted/slashed attribute name (`repr`, `heap/no-alloc`, ...).
    pub path: Vec<Name>,
    pub args: Option<String>,
    pub span: Span,
    pub resolved_heap: Option<ResolvedHeapAttr>,
}

impl Attribute {
    /// The dotted name as written.
    pub fn name(&self) -> String {
        self.path
            .iter()
            .map(|n| n.text.as_str())
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// One statement of a `do` block: `pat <- term`, `pat <-? term`, `let`
/// bindings, `$(#stmts e)`, or a bare `term`.
#[derive(crate::StackClone, Debug)]
pub enum DoStmt {
    Bind { pat: Pat, term: Term, fallible: bool, span: Span },
    /// `using pat <- term [with close]`: binds a scoped resource whose
    /// cleanup runs on normal exit and unwinding.
    Using { pat: Pat, term: Term, close: Option<Term>, span: Span },
    /// `let` with a whole local block.
    Let { decls: Vec<LocalDecl>, span: Span },
    Expr { term: Term, span: Span },
    /// `$(#stmts e)` inside a `do` quotation.
    Splice { body: Term, span: Span },
}

/// The sequencing-provider method a `do` block desugars through
/// (`design/effects-capabilities-sequencing.md` section 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeqKind {
    Pure,
    Bind,
}

/// One `op pats ... [resume k] -> body` clause of a handler expression.
#[derive(crate::StackClone, Debug)]
pub struct OpClause {
    pub op: Name,
    pub pats: Vec<Pat>,
    /// The `resume k` binder, when the clause may continue the handled
    /// computation (one-shot).
    pub resume: Option<Name>,
    pub body: Term,
    pub span: Span,
}

/// One `catch` arm of `try ... catch`.
#[derive(crate::StackClone, Debug)]
pub struct CatchArm {
    /// An explicit error-type annotation on a binder arm (`e: FsError -> ...`).
    pub error_ty: Option<Type>,
    pub pat: Pat,
    pub guard: Option<Term>,
    /// `with tr -> ...` trace binder.
    pub trace: Option<Name>,
    pub body: Term,
    pub span: Span,
}

/// `handler Effect [r] { [return p -> e;] op ... -> e }` or inline
/// `handle body with Effect [r] ...`.
#[derive(crate::StackClone, Debug)]
pub struct HandlerExpr {
    pub effect: ConPath,
    /// The region argument of a label like `Async r`.
    pub region: Option<Name>,
    /// The type argument of a type-parameterized label like `Throw ParseErr`.
    pub type_arg: Option<Type>,
    pub ret_clause: Option<(Pat, Term)>,
    pub clauses: Vec<OpClause>,
    pub span: Span,
}

/// One segment of a native optic literal (`.field`, `.Ctor`, `.[]`, `.[k]`,
/// or incomplete `.` for IDE completion) or a deep record-update path.
#[derive(crate::StackClone, Debug)]
pub enum OpticSeg {
    Field(Name),
    Ctor(Name),
    Each(Span),
    Ix(Box<Term>, Span),
    Incomplete(Span),
}

impl OpticSeg {
    pub fn span(&self) -> Span {
        match self {
            OpticSeg::Field(n) | OpticSeg::Ctor(n) => n.span,
            OpticSeg::Each(s) | OpticSeg::Ix(_, s) | OpticSeg::Incomplete(s) => *s,
        }
    }
}

/// One entry in a record construction or deep record update (`x`, `x = e`, `a.b = e`, or `$(#fields fs)`).
#[derive(crate::StackClone, Debug)]
pub enum RecordFieldInit {
    Field {
        path: Vec<OpticSeg>,
        /// `None` denotes a field pun (`R { x }`), `Some(v)` an explicit assignment (`x = v` or `a.b = v`).
        value: Option<Term>,
        span: Span,
    },
    /// `$(#fields fs)` inside a record literal or update quotation.
    Splice(Box<Term>, Span),
}

impl RecordFieldInit {
    pub fn span(&self) -> Span {
        match self {
            RecordFieldInit::Field { span, .. } | RecordFieldInit::Splice(_, span) => *span,
        }
    }
}

/// An explicit type application argument (`@T`, `@_`).
#[derive(crate::StackClone, Debug)]
pub enum TypeArg {
    Ty(Type),
    Wild(Span),
}

impl TypeArg {
    #[crate::grows_stack]
    pub fn span(&self) -> Span {
        match self {
            TypeArg::Ty(t) => t.span(),
            TypeArg::Wild(s) => *s,
        }
    }
}

/// A named supply RHS in `@{ x = ... }`: may parse as a capability/value
/// term, a type/row/region expression, or both when syntactically ambiguous
/// (e.g. `Int`, `List Int`, `r`, `4`).
#[derive(crate::StackClone, Debug)]
pub enum CapSupplyVal {
    Term(Term),
    Type(Type),
    Both(Term, Type),
}

impl CapSupplyVal {
    pub fn as_term(&self) -> Option<&Term> {
        match self {
            CapSupplyVal::Term(t) | CapSupplyVal::Both(t, _) => Some(t),
            CapSupplyVal::Type(_) => None,
        }
    }

    pub fn as_term_mut(&mut self) -> Option<&mut Term> {
        match self {
            CapSupplyVal::Term(t) | CapSupplyVal::Both(t, _) => Some(t),
            CapSupplyVal::Type(_) => None,
        }
    }

    pub fn as_type(&self) -> Option<&Type> {
        match self {
            CapSupplyVal::Type(ty) | CapSupplyVal::Both(_, ty) => Some(ty),
            CapSupplyVal::Term(_) => None,
        }
    }

    pub fn as_type_mut(&mut self) -> Option<&mut Type> {
        match self {
            CapSupplyVal::Type(ty) | CapSupplyVal::Both(_, ty) => Some(ty),
            CapSupplyVal::Term(_) => None,
        }
    }
}

/// The kind of block quotation (`quote-decls`, `quote-type`, `quote-instance`, `quote-value`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteKind {
    Decls,
    Type,
    Instance,
    Value,
}

#[derive(crate::StackClone, Debug)]
pub enum QuoteBody {
    Decls(Vec<Decl>),
    Type(Box<Type>),
    Instance(Box<InstDecl>),
    Value(Box<Term>),
}

/// The slot kind of a structural splice `$(...)` or `$(#kind ...)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpliceKind {
    Term,
    Constraints,
    Alts,
    Fields,
    Stmts,
    Ctors,
    /// `$(#args xs)` among an application's or a constructor pattern's
    /// arguments: a list spliced as that many arguments.
    Args,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableScope {
    Local,
    Package,
    World,
}

#[derive(crate::StackClone, Debug)]
pub struct TableRef {
    pub scope: Option<TableScope>,
    pub path: ConPath,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub enum TableQueryKind {
    Keyed(Vec<RecordFieldInit>),
    LatticeIndex(Vec<Term>),
}

#[derive(crate::StackClone, Debug)]
pub enum Term {
    Var(VarPath),
    Con(ConPath),
    Int(String, Span),
    Float(String, Span),
    Str(String, Span),
    /// Immutable compiler-generated binary constant, already in runtime byte order.
    Bytes(Vec<u8>, Span),
    Char(String, Span),
    Sym(String, Span),
    Unit(Span),
    Hole(Span),
    /// Left-associated curried application of a nonempty argument spine.
    App(Box<Term>, Vec<Term>, Span),
    /// `\p1 .. pn -> body`.
    Lam(Vec<Pat>, Box<Term>, Span),
    /// `let block in body`: a sequential binding group.
    Let(Vec<LocalDecl>, Box<Term>, Span),
    /// `letrec block in body`: a recursive binding group.
    Letrec(Vec<LocalDecl>, Box<Term>, Span),
    /// `if [cond attrs] c then [then attrs] t else [else attrs] e`.
    If {
        cond: Box<Term>,
        then: Box<Term>,
        els: Box<Term>,
        cond_attrs: crate::core::CompactVec<Attribute>,
        then_attrs: crate::core::CompactVec<Attribute>,
        else_attrs: crate::core::CompactVec<Attribute>,
        span: Span,
    },
    /// `case scrut of { alts }`.
    Case(Box<Term>, Vec<Alt>, Span),
    /// `e: ty`.
    Ann(Box<Term>, Box<Type>, Span),
    /// Infix chain awaiting fixity resolution.
    Infix(Vec<Term>, Vec<Name>, Span),
    /// Prefix negation.
    Neg(Box<Term>, Span),
    /// `(e1, ..., en)`, n >= 2.
    Tuple(Vec<Term>, Span),
    /// `[e1, ..., en]`; empty is `Nil`.
    List(Vec<Term>, Span),
    /// `{k1 => v1, ...}`, the map literal.
    Map(Vec<(Term, Term)>, Span),
    /// `[e1..e3]` and `[e1, e2 .. e3]`.
    Range(Box<Term>, Option<Box<Term>>, Box<Term>, Span),
    /// `e.x`, field projection.
    Proj(Box<Term>, Name, Span),
    /// `e.$(expr)`, dynamic field projection splice inside quotations.
    ProjSplice {
        base: Box<Term>,
        field_expr: Box<Term>,
        span: Span,
    },
    /// `.field.Ctor.[].[k]`: first-class native optic literal.
    Optic(Vec<OpticSeg>, Span),
    /// `R { ..spread, x, a.b = e }` or `e { a.b = e }`: record construction / deep update.
    Record {
        con: Option<ConPath>,
        spread: Option<Box<Term>>,
        fields: Vec<RecordFieldInit>,
        span: Span,
    },
    /// `do [(Provider)] { stmts }`.
    Do {
        provider: Option<ConPath>,
        stmts: Vec<DoStmt>,
        span: Span,
    },
    /// `handle e with h` (or inline `handle e with Eff ...`).
    Handle(Box<Term>, Box<Term>, Span),
    /// `try body catch { arms }`.
    TryCatch {
        body: Box<Term>,
        arms: Vec<CatchArm>,
        span: Span,
    },
    /// `handler L { ... }`, a handler value.
    Handler(Box<HandlerExpr>),
    /// `with (x = e) in body`, a lexical capability supply.
    With { name: Name, value: Box<Term>, body: Box<Term>, span: Span },
    /// `with (T via Inst) in body`, a lexical representation selection.
    WithRepr { ty: Box<Type>, inst: ConPath, body: Box<Term>, span: Span },
    /// `f @T` or `f @_`: explicit type application.
    TypeApp(Box<Term>, TypeArg, Span),
    /// `f @{x = e, ...}`, explicit capability or named type/row/region supplies at a call.
    CapApply { head: Box<Term>, supplies: Vec<(Name, CapSupplyVal)>, span: Span },
    /// The selected sequencing provider's `pure`/`bind` method.
    SeqOp(SeqKind, Span),
    /// Elaborate the body in the enclosing continuation-passing context.
    CpsWrap(Box<Term>, Span),
    /// `[| e |]`: a typed quotation.
    Quote { body: Box<Term>, span: Span },
    /// `quote-decls`, `quote-type`, `quote-instance`, or `quote-value` block.
    QuoteBlock { kind: QuoteKind, body: QuoteBody, span: Span },
    /// `$( e )` or `$(#kind e)`: a typed structural splice inside a quotation.
    Splice { kind: SpliceKind, body: Box<Term>, span: Span },
    /// `m!(tokens)`: a macro invocation with a balanced token tree argument.
    MacroCall { path: Box<VarPath>, args: Box<TokenTree>, span: Span },
    /// A template hole standing for a spliced value.
    SpliceHole { kind: SpliceKind, idx: usize, span: Span },
    /// `Table { k = v }` or `Lattice[k]` relational query expression.
    TableQuery { table: TableRef, kind: TableQueryKind, span: Span },
    /// `forget p from e` / `forget [p1, p2] from e`.
    Forget {
        atoms: Vec<Type>,
        value: Box<Term>,
        span: Span,
    },
    /// `narrow e to T with w`.
    Narrow {
        value: Box<Term>,
        target: Box<Type>,
        witness: Box<Term>,
        span: Span,
    },
}

impl Term {
    #[crate::grows_stack]
    pub fn span(&self) -> Span {
        match self {
            Term::Var(p) => p.span(),
            Term::Con(p) => p.span(),
            Term::Int(_, s)
            | Term::Float(_, s)
            | Term::Str(_, s) | Term::Bytes(_, s)
            | Term::Char(_, s) | Term::Sym(_, s)
            | Term::Unit(s)
            | Term::Hole(s)
            | Term::App(_, _, s)
            | Term::Lam(_, _, s)
            | Term::Let(_, _, s)
            | Term::Letrec(_, _, s)
            | Term::If { span: s, .. }
            | Term::Case(_, _, s)
            | Term::Ann(_, _, s)
            | Term::Infix(_, _, s)
            | Term::Neg(_, s)
            | Term::Forget { span: s, .. }
            | Term::Narrow { span: s, .. }
            | Term::Tuple(_, s)
            | Term::List(_, s)
            | Term::Map(_, s)
            | Term::Range(_, _, _, s)
            | Term::Proj(_, _, s)
            | Term::ProjSplice { span: s, .. }
            | Term::Optic(_, s)
            | Term::Record { span: s, .. }
            | Term::Do { span: s, .. }
            | Term::Handle(_, _, s)
            | Term::TryCatch { span: s, .. }
            | Term::With { span: s, .. }
            | Term::WithRepr { span: s, .. }
            | Term::TypeApp(_, _, s)
            | Term::CapApply { span: s, .. }
            | Term::SeqOp(_, s)
            | Term::CpsWrap(_, s)
            | Term::Quote { span: s, .. }
            | Term::QuoteBlock { span: s, .. }
            | Term::Splice { span: s, .. }
            | Term::MacroCall { span: s, .. }
            | Term::SpliceHole { span: s, .. }
            | Term::TableQuery { span: s, .. } => *s,
            Term::Handler(h) => h.span,
        }
    }
}

// Structural annotation traversal deliberately leaves names and lexical
// scopes alone. In particular, copying checked metadata must not run the
// quotation hygiene walk again and allocate new source binding handles.
#[crate::grows_stack]
fn visit_effect_row_types(row: &mut EffectRow, visit: &mut impl FnMut(&mut Type)) {
    for ty in row.label_tys.iter_mut().flatten() {
        ty.visit_mut(visit);
    }
}

#[crate::grows_stack]
fn visit_optic_segs_types_mut(segs: &mut [OpticSeg], visit: &mut impl FnMut(&mut Type)) {
    for seg in segs {
        if let OpticSeg::Ix(idx, _) = seg {
            idx.visit_types_mut(visit);
        }
    }
}

#[crate::grows_stack]
fn visit_field_inits_types_mut(fields: &mut [RecordFieldInit], visit: &mut impl FnMut(&mut Type)) {
    for field in fields {
        match field {
            RecordFieldInit::Field { path, value, .. } => {
                visit_optic_segs_types_mut(path, visit);
                if let Some(value) = value {
                    value.visit_types_mut(visit);
                }
            }
            RecordFieldInit::Splice(tm, _) => tm.visit_types_mut(visit),
        }
    }
}

#[crate::grows_stack]
fn visit_pat_types_mut(pat: &mut Pat, visit: &mut impl FnMut(&mut Type)) {
    match pat {
        Pat::Con(_, ps, _) | Pat::Tuple(ps, _) | Pat::List(ps, _) => {
            for p in ps {
                visit_pat_types_mut(p, visit);
            }
        }
        Pat::As(_, inner, _) => visit_pat_types_mut(inner, visit),
        Pat::Cons(h, t, _) => {
            visit_pat_types_mut(h, visit);
            visit_pat_types_mut(t, visit);
        }
        Pat::Record { fields, .. } => {
            for f in fields {
                match f {
                    PatRecordField::Field(_, Some(p)) => visit_pat_types_mut(p, visit),
                    PatRecordField::Field(_, None) => {}
                    PatRecordField::Splice(tm, _) => tm.visit_types_mut(visit),
                }
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn visit_field_decls_types_mut(fields: &mut [FieldDecl], visit: &mut impl FnMut(&mut Type)) {
    for field in fields {
        match field {
            FieldDecl::Field(f) => f.ty.visit_mut(visit),
            FieldDecl::Splice(tm, _) => tm.visit_types_mut(visit),
        }
    }
}

#[crate::grows_stack]
fn visit_deriving_types_mut(deriving: &mut [DerivingItem], visit: &mut impl FnMut(&mut Type)) {
    for item in deriving {
        if let Some(strategy) = &mut item.strategy {
            strategy.visit_types_mut(visit);
        }
    }
}

impl Type {
    #[crate::grows_stack]
    pub fn visit_mut(&mut self, visit: &mut impl FnMut(&mut Type)) {
        match self {
            Type::Named(app, _) => for (_, ty) in &mut app.fields { ty.visit_mut(visit); },
            Type::App(a, b, _) | Type::IndexAnnotated(a, b, _) | Type::DepFun(_, a, _, b, _) | Type::Sigma(_, a, b, _) | Type::Exists(_, a, b, _) => {
                a.visit_mut(visit);
                b.visit_mut(visit);
            }
            Type::Fun { arg, res, .. } => {
                arg.visit_mut(visit);
                res.visit_mut(visit);
            }
            Type::Comp(row, body, _) => {
                visit_effect_row_types(row, visit);
                body.visit_mut(visit);
            }
            Type::Lam(_, body, _) | Type::Via(body, _, _) | Type::Proj(body, _, _) => body.visit_mut(visit),
            Type::Forall(binders, body, _) => {
                visit_binder_types(binders, visit);
                body.visit_mut(visit);
            }
            Type::Constraint(obligations, body, _) => {
                visit_obligation_types(obligations, visit);
                body.visit_mut(visit);
            }
            Type::SpliceConstraint(tm, body, _) => {
                tm.visit_types_mut(visit);
                body.visit_mut(visit);
            }
            Type::Splice(tm, _) => {
                tm.visit_types_mut(visit);
            }
            Type::Refine { base, pred, .. } => {
                base.visit_mut(visit);
                pred.visit_mut(visit);
            }
            Type::Tuple(types, _) | Type::List(types, _) | Type::Infix(types, _, _) => {
                for ty in types { ty.visit_mut(visit); }
            }
            Type::Elaborated(..) | Type::IndexOperand(..) | Type::Con(..)
            | Type::Var(..) | Type::Unit(..) | Type::Num(..) | Type::StrLit(..) => {}
        }
        visit(self);
    }
}

#[crate::grows_stack]
fn visit_binder_types(binders: &mut [TypeBinder], visit: &mut impl FnMut(&mut Type)) {
    for binder in binders {
        if let Some(annotation) = &mut binder.ann { annotation.visit_mut(visit); }
    }
}

#[crate::grows_stack]
fn visit_obligation_types(obligations: &mut [Oblig], visit: &mut impl FnMut(&mut Type)) {
    for obligation in obligations {
        match obligation {
            Oblig::Class(constraint) => for ty in &mut constraint.args { ty.visit_mut(visit); },
            Oblig::Pred(ty) | Oblig::Preserves { pred: ty, .. } => ty.visit_mut(visit),
            Oblig::Splice(tm, _) => tm.visit_types_mut(visit),
        }
    }
}

impl LocalDecl {
    #[crate::grows_stack]
    fn visit_types_mut(&mut self, visit: &mut impl FnMut(&mut Type)) {
        match self {
            LocalDecl::Sig { ty, .. } => ty.visit_mut(visit),
            LocalDecl::Eq { pats, body, .. } => {
                for p in pats {
                    visit_pat_types_mut(p, visit);
                }
                body.visit_types_mut(visit);
            }
            LocalDecl::Bind { pat, body, .. } | LocalDecl::Lazy { pat, body, .. } => {
                visit_pat_types_mut(pat, visit);
                body.visit_types_mut(visit);
            }
        }
    }
}

impl DoStmt {
    #[crate::grows_stack]
    fn visit_types_mut(&mut self, visit: &mut impl FnMut(&mut Type)) {
        match self {
            DoStmt::Bind { pat, term, .. } => {
                visit_pat_types_mut(pat, visit);
                term.visit_types_mut(visit);
            }
            DoStmt::Using { pat, term, close, .. } => {
                visit_pat_types_mut(pat, visit);
                term.visit_types_mut(visit);
                if let Some(close) = close { close.visit_types_mut(visit); }
            }
            DoStmt::Expr { term, .. } => term.visit_types_mut(visit),
            DoStmt::Let { decls, .. } => for declaration in decls { declaration.visit_types_mut(visit); },
            DoStmt::Splice { body, .. } => body.visit_types_mut(visit),
        }
    }
}

impl Term {
    #[crate::grows_stack]
    pub fn visit_types_mut(&mut self, visit: &mut impl FnMut(&mut Type)) {
        match self {
            Term::App(head, arguments, _) => {
                head.visit_types_mut(visit);
                for argument in arguments { argument.visit_types_mut(visit); }
            }
            Term::Lam(pats, body, _) => {
                for p in pats {
                    visit_pat_types_mut(p, visit);
                }
                body.visit_types_mut(visit);
            }
            Term::Neg(body, _) | Term::Proj(body, _, _)
            | Term::CpsWrap(body, _) | Term::Quote { body, .. }
            | Term::Splice { body, .. } => body.visit_types_mut(visit),
            Term::ProjSplice { base, field_expr, .. } => {
                base.visit_types_mut(visit);
                field_expr.visit_types_mut(visit);
            }
            Term::Optic(segs, _) => visit_optic_segs_types_mut(segs, visit),
            Term::Let(declarations, body, _) | Term::Letrec(declarations, body, _) => {
                for declaration in declarations { declaration.visit_types_mut(visit); }
                body.visit_types_mut(visit);
            }
            Term::If { cond, then, els, .. } => {
                cond.visit_types_mut(visit);
                then.visit_types_mut(visit);
                els.visit_types_mut(visit);
            }
            Term::Case(scrutinee, alternatives, _) => {
                scrutinee.visit_types_mut(visit);
                for alternative in alternatives {
                    match alternative {
                        Alt::Arm(arm) => {
                            visit_pat_types_mut(&mut arm.pat, visit);
                            if let Some(guard) = &mut arm.guard { guard.visit_types_mut(visit); }
                            arm.body.visit_types_mut(visit);
                        }
                        Alt::Splice(body, _) => body.visit_types_mut(visit),
                    }
                }
            }
            Term::Ann(body, annotation, _) => {
                body.visit_types_mut(visit);
                annotation.visit_mut(visit);
            }
            Term::Infix(terms, _, _) | Term::Tuple(terms, _) | Term::List(terms, _) => {
                for term in terms { term.visit_types_mut(visit); }
            }
            Term::Map(entries, _) => for (key, value) in entries {
                key.visit_types_mut(visit);
                value.visit_types_mut(visit);
            },
            Term::Range(first, second, last, _) => {
                first.visit_types_mut(visit);
                if let Some(second) = second { second.visit_types_mut(visit); }
                last.visit_types_mut(visit);
            }
            Term::Record { spread, fields, .. } => {
                if let Some(spread) = spread { spread.visit_types_mut(visit); }
                visit_field_inits_types_mut(fields, visit);
            }
            Term::Do { stmts, .. } => for statement in stmts { statement.visit_types_mut(visit); },
            Term::Handle(body, handler, _) | Term::With { value: body, body: handler, .. } => {
                body.visit_types_mut(visit);
                handler.visit_types_mut(visit);
            }
            Term::TryCatch { body, arms, .. } => {
                body.visit_types_mut(visit);
                for arm in arms {
                    if let Some(ty) = &mut arm.error_ty { ty.visit_mut(visit); }
                    visit_pat_types_mut(&mut arm.pat, visit);
                    if let Some(guard) = &mut arm.guard { guard.visit_types_mut(visit); }
                    arm.body.visit_types_mut(visit);
                }
            }
            Term::WithRepr { ty, body, .. } => {
                ty.visit_mut(visit);
                body.visit_types_mut(visit);
            }
            Term::Handler(handler) => {
                if let Some(ty) = &mut handler.type_arg { ty.visit_mut(visit); }
                if let Some((ret_pat, ret_body)) = &mut handler.ret_clause {
                    visit_pat_types_mut(ret_pat, visit);
                    ret_body.visit_types_mut(visit);
                }
                for clause in &mut handler.clauses {
                    for p in &mut clause.pats {
                        visit_pat_types_mut(p, visit);
                    }
                    clause.body.visit_types_mut(visit);
                }
            }
            Term::TypeApp(head, arg, _) => {
                head.visit_types_mut(visit);
                if let TypeArg::Ty(ty) = arg { ty.visit_mut(visit); }
            }
            Term::CapApply { head, supplies, .. } => {
                head.visit_types_mut(visit);
                for (_, value) in supplies {
                    if let Some(t) = value.as_term_mut() { t.visit_types_mut(visit); }
                    if let Some(ty) = value.as_type_mut() { ty.visit_mut(visit); }
                }
            }
            Term::QuoteBlock { body, .. } => match body {
                QuoteBody::Decls(decls) => for d in decls { d.visit_types_mut(visit); },
                QuoteBody::Type(ty) => ty.visit_mut(visit),
                QuoteBody::Instance(inst) => visit_inst_types_mut(inst, visit),
                QuoteBody::Value(tm) => tm.visit_types_mut(visit),
            },
            Term::TableQuery { kind, .. } => match kind {
                TableQueryKind::Keyed(fields) => visit_field_inits_types_mut(fields, visit),
                TableQueryKind::LatticeIndex(keys) => for k in keys { k.visit_types_mut(visit); },
            },
            Term::Forget { atoms, value, .. } => {
                for atom in atoms { atom.visit_mut(visit); }
                value.visit_types_mut(visit);
            }
            Term::Narrow { value, target, witness, .. } => {
                value.visit_types_mut(visit);
                target.visit_mut(visit);
                witness.visit_types_mut(visit);
            }
            Term::Var(..) | Term::Con(..) | Term::Int(..) | Term::Float(..) | Term::Str(..) | Term::Bytes(..) | Term::Char(..)
            | Term::Sym(..) | Term::Unit(..) | Term::Hole(..) | Term::SeqOp(..)
            | Term::MacroCall { .. } | Term::SpliceHole { .. } => {}
        }
    }
}

impl Equation {
    pub(crate) fn terms(&self) -> impl Iterator<Item = &Term> {
        self.guard.iter().chain(std::iter::once(&self.body))
    }

    pub(crate) fn terms_mut(&mut self) -> impl Iterator<Item = &mut Term> {
        self.guard.iter_mut().chain(std::iter::once(&mut self.body))
    }

    #[crate::grows_stack]
    fn visit_types_mut(&mut self, visit: &mut impl FnMut(&mut Type)) {
        for term in self.terms_mut() { term.visit_types_mut(visit); }
        for declaration in &mut self.locals { declaration.visit_types_mut(visit); }
    }
}

#[crate::grows_stack]
fn visit_inst_types_mut(instance: &mut InstDecl, visit: &mut impl FnMut(&mut Type)) {
    visit_binder_types(&mut instance.forall_binders, visit);
    visit_obligation_types(&mut instance.ctx, visit);
    instance.target.visit_mut(visit);
    for equation in &mut instance.methods { equation.visit_types_mut(visit); }
    for (_, ty) in &mut instance.method_sigs { ty.visit_mut(visit); }
    for b in &mut instance.repr_builders { b.body.visit_types_mut(visit); }
    for j in &mut instance.repr_justifies { j.proof.visit_types_mut(visit); }
    for s in &mut instance.repr_specializes {
        s.rhs.visit_types_mut(visit);
        if let Some(j) = &mut s.justify { j.visit_types_mut(visit); }
    }
}

impl Decl {
    #[crate::grows_stack]
    pub fn visit_types_mut(&mut self, visit: &mut impl FnMut(&mut Type)) {
        match self {
            Decl::Module(m) => {
                for p in &mut m.params { p.ty.visit_mut(visit); }
                for d in &mut m.decls { d.visit_types_mut(visit); }
            }
            Decl::Signature(signature) => {
                visit_binder_types(&mut signature.params, visit);
                for declaration in &mut signature.member_decls { declaration.visit_types_mut(visit); }
                for (_, ty) in signature.methods.iter_mut().chain(&mut signature.laws) { ty.visit_mut(visit); }
                for equation in &mut signature.defaults { equation.visit_types_mut(visit); }
            }
            Decl::Instance(instance) => visit_inst_types_mut(instance, visit),
            Decl::Resolve(resolve) => {
                visit_binder_types(&mut resolve.forall_binders, visit);
                resolve.target.visit_mut(visit);
                if let Some(parent) = &mut resolve.extending { parent.visit_mut(visit); }
                for clause in &mut resolve.clauses {
                    clause.guard.visit_mut(visit);
                    for equation in &mut clause.methods { equation.visit_types_mut(visit); }
                    for (_, ty) in &mut clause.method_sigs { ty.visit_mut(visit); }
                }
            }
            Decl::Data(data) => {
                visit_binder_types(&mut data.params, visit);
                if let Some(k) = &mut data.kind { k.visit_mut(visit); }
                match &mut data.body {
                    DataBody::Ctors(ctors) => {
                        for constructor in ctors { constructor.ty.visit_mut(visit); }
                    }
                    DataBody::Record { fields, .. } => visit_field_decls_types_mut(fields, visit),
                }
                visit_deriving_types_mut(&mut data.deriving, visit);
            }
            Decl::Codata(codata) => {
                visit_binder_types(&mut codata.params, visit);
                visit_field_decls_types_mut(&mut codata.fields, visit);
                visit_deriving_types_mut(&mut codata.deriving, visit);
            }
            Decl::TypeAlias(alias) => {
                visit_binder_types(&mut alias.params, visit);
                alias.rhs.visit_mut(visit);
            }
            Decl::OpenData(open) => {
                visit_binder_types(&mut open.params, visit);
                if let Some(k) = &mut open.kind { k.visit_mut(visit); }
                for constructor in &mut open.ctors { constructor.ty.visit_mut(visit); }
                visit_deriving_types_mut(&mut open.deriving, visit);
            }
            Decl::Extend(ext) => {
                for constructor in &mut ext.ctors { constructor.ty.visit_mut(visit); }
            }
            Decl::Meta(meta) => match meta {
                MetaDecl::Table { fields, .. } => visit_field_decls_types_mut(fields, visit),
                MetaDecl::Lattice { params, ty, .. } => {
                    visit_binder_types(params, visit);
                    ty.visit_mut(visit);
                }
                MetaDecl::Attr { params, payload, .. } => {
                    visit_binder_types(params, visit);
                    if let Some(ty) = payload { ty.visit_mut(visit); }
                }
                MetaDecl::Rule { ty, body, .. } => {
                    if let Some(ty) = ty { ty.visit_mut(visit); }
                    body.visit_types_mut(visit);
                }
                MetaDecl::Lint { body, .. } | MetaDecl::Test { body, .. } => body.visit_types_mut(visit),
                MetaDecl::FnSig { ty, .. } => ty.visit_mut(visit),
                MetaDecl::FnEq { eq } => std::sync::Arc::make_mut(eq).visit_types_mut(visit),
                MetaDecl::Fact { payload, .. } => match payload {
                    FactPayload::Row(fields) => visit_field_inits_types_mut(fields, visit),
                    FactPayload::LatticeCell { keys, value } => {
                        for k in keys { k.visit_types_mut(visit); }
                        value.visit_types_mut(visit);
                    }
                },
                MetaDecl::UseMeta { args, .. } => {
                    for arg in args { arg.visit_types_mut(visit); }
                }
                MetaDecl::Snapshot { options, source, .. } => {
                    for (_, val) in options { val.visit_types_mut(visit); }
                    if let Some(src) = source { src.visit_types_mut(visit); }
                }
                MetaDecl::Insert { table, rows, .. } => {
                    table.visit_types_mut(visit);
                    rows.visit_types_mut(visit);
                }
            },
            Decl::ValueSig { ty, .. } => ty.visit_mut(visit),
            Decl::Equation { eq, .. } => std::sync::Arc::make_mut(eq).visit_types_mut(visit),
            Decl::Foreign(foreign) => foreign.ty.visit_mut(visit),
            Decl::Static(st) => st.ty.visit_mut(visit),
            Decl::Prim(primitive) => {
                primitive.ty.visit_mut(visit);
                if let Some(spec) = &mut primitive.spec { spec.visit_types_mut(visit); }
                for body in &mut primitive.bodies {
                    for condition in &mut body.when { condition.visit_types_mut(visit); }
                    if let Some(evidence) = &mut body.justify { evidence.visit_types_mut(visit); }
                    for usage in &mut body.uses { usage.ty.visit_mut(visit); }
                }
            }
            Decl::Prop(prop) => {
                visit_binder_types(&mut prop.params, visit);
                prop.body.visit_mut(visit);
            }
            Decl::TypeFamily(tf) => {
                visit_binder_types(&mut tf.params, visit);
                if let Some(rk) = &mut tf.return_kind {
                    rk.visit_mut(visit);
                }
                for eq in &mut tf.eqs {
                    for arg in &mut eq.lhs_args {
                        arg.visit_mut(visit);
                    }
                    eq.rhs.visit_mut(visit);
                }
            }
            Decl::TypeInstance(ti) => {
                for arg in &mut ti.lhs_args {
                    arg.visit_mut(visit);
                }
                ti.rhs.visit_mut(visit);
            }
            Decl::OpaqueType(opaque) => {
                visit_binder_types(&mut opaque.params, visit);
                opaque.kind.visit_mut(visit);
            }
            Decl::Effect(effect) => for (_, ty) in &mut effect.ops { ty.visit_mut(visit); },
            Decl::Attributed { inner, .. } => inner.visit_types_mut(visit),
            Decl::Machine(machine) => {
                visit(&mut machine.state);
                machine.init.visit_types_mut(visit);
                if let Some(obs) = &mut machine.observe { obs.visit_types_mut(visit); }
            }
            Decl::Import(..) | Decl::Export(..) | Decl::Fixity(..) => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assoc {
    Left,
    Right,
    None,
}

#[derive(crate::StackClone, Debug)]
pub struct FixityDecl {
    pub assoc: Assoc,
    pub prec: u8,
    pub ops: Vec<Name>,
    pub span: Span,
}

/// One static module argument in `import M (args) as N` (module
/// parameters as module arguments, A5): a named dictionary or top-level
/// value, or a literal. Arguments are static, so an instantiation is a
/// distinct compilation unit with a computed identity rather than a
/// runtime functor application.
#[derive(crate::StackClone, Debug)]
pub enum ModuleArg {
    /// A bare or qualified name: an `instance` (a signature dictionary) or
    /// a top-level value. `quals` is empty for a bare name.
    Name { quals: Vec<Name>, name: Name },
    Int(String, Span),
    Char(String, Span),
    Unit(Span),
}

impl ModuleArg {
    pub fn span(&self) -> Span {
        match self {
            ModuleArg::Name { name, .. } => name.span,
            ModuleArg::Int(_, s) | ModuleArg::Char(_, s) | ModuleArg::Unit(s) => *s,
        }
    }
}

#[derive(crate::StackClone, Debug)]
pub struct Import {
    pub path: ModPath,
    pub alias: Option<Name>,
    pub args: Vec<ModuleArg>,
    pub members: Vec<ImportMember>,
    pub hidden: Vec<Name>,
    pub span: Span,
}

/// One selected member of `import x (a as b, c)`.
#[derive(crate::StackClone, Debug)]
pub struct ImportMember {
    pub name: Name,
    pub as_name: Option<Name>,
}

/// One `export` item.
#[derive(crate::StackClone, Debug)]
pub enum ExportItem {
    Name(Name),
    /// `mod/name`: qualified member export.
    Member(ConPath),
    /// `module data/list`.
    Module(ModPath),
    /// `T (..)` (or `mod/T (..)`): the type together with every
    /// constructor it declares.
    Full(ConPath),
}

#[derive(crate::StackClone, Debug)]
pub struct ExportDecl {
    pub items: Vec<ExportItem>,
    pub span: Span,
}

/// One typed module parameter (`module (x: T, ...)`).
#[derive(crate::StackClone, Debug)]
pub struct ParamDecl {
    pub name: Name,
    pub ty: Type,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub struct SigDecl {
    pub name: Name,
    pub params: Vec<TypeBinder>,
    pub type_members: Vec<Name>,
    pub member_decls: Vec<Decl>,
    pub methods: Vec<(Name, Type)>,
    pub defaults: Vec<Equation>,
    pub laws: Vec<(Name, Type)>,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub struct Equation {
    pub attrs: Vec<Attribute>,
    pub name: Name,
    pub pats: Vec<Pat>,
    pub guard: Option<Term>,
    pub body: Term,
    pub locals: Vec<LocalDecl>,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub struct ReprBuilder {
    pub ctor: Name,
    pub pats: Vec<Pat>,
    pub body: Term,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub enum ReprJustifyTarget {
    Ctor(Name),
    View,
}

#[derive(crate::StackClone, Debug)]
pub struct ReprJustify {
    pub target: ReprJustifyTarget,
    pub pats: Vec<Pat>,
    pub proof: Term,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub struct ReprSpecialize {
    pub target: VarPath,
    pub pats: Vec<Pat>,
    pub rhs: Term,
    pub justify: Option<Term>,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub struct InstDecl {
    pub named: bool,
    pub name: Option<Name>,
    pub params: Vec<Name>,
    pub forall_binders: Vec<TypeBinder>,
    pub ctx: Vec<Oblig>,
    pub target: Type,
    pub methods: Vec<Equation>,
    pub method_sigs: Vec<(Name, Type)>,
    /// Prefix attributes on method signatures or equations, grouped at checking.
    pub method_attrs: Vec<(Name, Vec<Attribute>)>,
    pub repr_builders: Vec<ReprBuilder>,
    pub repr_justifies: Vec<ReprJustify>,
    pub repr_specializes: Vec<ReprSpecialize>,
    pub resolve_ladder: Option<String>,
    pub resolve_rank: usize,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub enum ResolveOrderRel {
    Before(Name),
    After(Name),
}

#[derive(crate::StackClone, Debug)]
pub struct ResolveClause {
    pub name: Option<Name>,
    pub order: Vec<ResolveOrderRel>,
    /// The guard before `=>`: a constraint set (`C a`, tuple), or an
    /// equality pattern (`a ~ T`).
    pub guard: Type,
    pub methods: Vec<Equation>,
    pub method_sigs: Vec<(Name, Type)>,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub struct ResolveDecl {
    pub named: bool,
    pub name: Option<Name>,
    pub params: Vec<Name>,
    pub forall_binders: Vec<TypeBinder>,
    /// The class head fixed by the ladder, e.g. `PayloadCodec DefaultPolicy a`.
    pub target: Type,
    /// Optional `extending (Class Args)` parent head.
    pub extending: Option<Type>,
    pub clauses: Vec<ResolveClause>,
    pub span: Span,
}

impl ResolveDecl {
    /// A named ladder is selected by a lexical dictionary, not by bringing
    /// its module into scope. The marker has no operations or implicit provider.
    pub(crate) fn selection(&self) -> Option<Constraint> {
        if !self.named { return None; }
        let name = self.name.as_ref()?;
        let span = name.span;
        Some(Constraint {
            name: None,
            class: ConPath { segments: vec![Name::new(format!("ResolveChoice#{}", name.text), span)] },
            args: vec![Type::Con(ConPath { segments: vec![Name::new("Unit", span)] }, span)],
            span,
        })
    }
}

#[derive(crate::StackClone, Debug)]
pub struct CtorDecl {
    /// `#[...]` attributes on the constructor declaration (attribute
    /// annotations specification section 1.1).
    pub attrs: Vec<Attribute>,
    pub name: Name,
    pub ty: Type,
    pub span: Span,
    /// `| $(#ctors cs)` in a quotation: the branch stands for the
    /// constructors of the spliced declarations (`name` and `ty` are a
    /// placeholder until the quotation is constructed).
    pub splice: Option<Box<Term>>,
}

#[derive(crate::StackClone, Debug)]
pub struct DerivingItem {
    pub class: ConPath,
    pub strategy: Option<Term>,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub enum DataBody {
    /// Algebraic / GADT constructor list (`| Nil ...`), or empty (`data Void`).
    Ctors(Vec<CtorDecl>),
    /// Single-constructor record (`= [Ctor] { fields }` or `= {}`).
    Record {
        ctor: Option<Name>,
        fields: Vec<FieldDecl>,
    },
}

#[derive(crate::StackClone, Debug)]
pub struct DataDecl {
    pub name: Name,
    pub mult: Option<Name>,
    pub opaque: bool,
    pub params: Vec<TypeBinder>,
    /// Optional explicit kind (`data Foo a: Prop`).
    pub kind: Option<Type>,
    pub body: DataBody,
    pub deriving: Vec<DerivingItem>,
    pub span: Span,
}

impl DataDecl {
    pub fn is_prop(&self) -> bool {
        matches!(
            &self.kind,
            Some(Type::Con(p, _)) if p.segments.last().is_some_and(|s| s.text == "Prop")
        )
    }

    pub fn ctors(&self) -> &[CtorDecl] {
        match &self.body {
            DataBody::Ctors(cs) => cs,
            DataBody::Record { .. } => &[],
        }
    }

    pub fn ctors_mut(&mut self) -> &mut [CtorDecl] {
        match &mut self.body {
            DataBody::Ctors(cs) => cs,
            DataBody::Record { .. } => &mut [],
        }
    }

    pub fn fields(&self) -> &[FieldDecl] {
        match &self.body {
            DataBody::Record { fields, .. } => fields,
            DataBody::Ctors(_) => &[],
        }
    }

    pub fn fields_mut(&mut self) -> &mut [FieldDecl] {
        match &mut self.body {
            DataBody::Record { fields, .. } => fields,
            DataBody::Ctors(_) => &mut [],
        }
    }
}

/// `prop Name (x: T) ... = P`.
#[derive(crate::StackClone, Debug)]
pub struct PropDecl {
    pub name: Name,
    pub params: Vec<TypeBinder>,
    pub body: Type,
    pub span: Span,
}

/// One `field: T` entry of a record `data`, `codata`, or `meta table`.
#[derive(crate::StackClone, Debug)]
pub struct FieldItem {
    pub attrs: Vec<Attribute>,
    pub name: Name,
    pub ty: Type,
    pub erased: bool,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub enum FieldDecl {
    Field(FieldItem),
    /// `$(#fields fs)` inside a record quotation.
    Splice(Box<Term>, Span),
}

impl FieldDecl {
    pub fn span(&self) -> Span {
        match self {
            FieldDecl::Field(f) => f.span,
            FieldDecl::Splice(_, s) => *s,
        }
    }

    pub fn as_field(&self) -> Option<&FieldItem> {
        match self {
            FieldDecl::Field(f) => Some(f),
            FieldDecl::Splice(..) => None,
        }
    }

    pub fn as_field_mut(&mut self) -> Option<&mut FieldItem> {
        match self {
            FieldDecl::Field(f) => Some(f),
            FieldDecl::Splice(..) => None,
        }
    }
}

/// `codata C params = { obs: T, ... }`.
#[derive(crate::StackClone, Debug)]
pub struct CodataDecl {
    pub name: Name,
    pub params: Vec<TypeBinder>,
    pub fields: Vec<FieldDecl>,
    pub deriving: Vec<DerivingItem>,
    pub span: Span,
}

/// `type Alias params [: Kind] = Type`.
#[derive(crate::StackClone, Debug)]
pub struct TypeAliasDecl {
    pub name: Name,
    pub params: Vec<TypeBinder>,
    pub kind: Option<Type>,
    pub rhs: Type,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenScope {
    Local,
    Package,
    World,
}

/// `open data Con [(scope = package | world)] params [: Kind] [deriving ...] [| ctors ...]`.
#[derive(crate::StackClone, Debug)]
pub struct OpenDataDecl {
    pub name: Name,
    pub scope: Option<OpenScope>,
    pub params: Vec<TypeBinder>,
    pub kind: Option<Type>,
    pub ctors: Vec<CtorDecl>,
    pub deriving: Vec<DerivingItem>,
    pub span: Span,
}

/// `extend Target | ctors ...`.
#[derive(crate::StackClone, Debug)]
pub struct ExtendDecl {
    pub target: ConPath,
    pub ctors: Vec<CtorDecl>,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub enum FactPayload {
    Row(Vec<RecordFieldInit>),
    LatticeCell { keys: Vec<Term>, value: Term },
}

/// Relational metaprogramming declarations (`meta ...`, `fact ...`, `use meta ...`, `snapshot ...`).
#[derive(crate::StackClone, Debug)]
pub enum MetaDecl {
    Table {
        name: Name,
        fields: Vec<FieldDecl>,
        span: Span,
    },
    Lattice {
        name: Name,
        params: Vec<TypeBinder>,
        ty: Type,
        span: Span,
    },
    Attr {
        name: Name,
        params: Vec<TypeBinder>,
        payload: Option<Type>,
        targets: Vec<Name>,
        span: Span,
    },
    Rule {
        scoped: bool,
        name: Name,
        ty: Option<Type>,
        body: Term,
        span: Span,
    },
    Lint {
        scoped: bool,
        name: Name,
        body: Term,
        span: Span,
    },
    Test {
        name: String,
        body: Term,
        span: Span,
    },
    FnSig {
        name: Name,
        ty: Type,
        span: Span,
    },
    FnEq {
        eq: std::sync::Arc<Equation>,
    },
    Fact {
        scoped: bool,
        table: TableRef,
        payload: FactPayload,
        span: Span,
    },
    UseMeta {
        path: ModPath,
        args: Vec<Term>,
        alias: Option<Name>,
        span: Span,
    },
    Snapshot {
        name: Name,
        options: Vec<(Name, Term)>,
        table: Option<ConPath>,
        source: Option<Term>,
        span: Span,
    },
    Insert {
        table: Term,
        rows: Term,
        span: Span,
    },
}

impl MetaDecl {
    pub fn span(&self) -> Span {
        match self {
            MetaDecl::Table { span, .. }
            | MetaDecl::Lattice { span, .. }
            | MetaDecl::Attr { span, .. }
            | MetaDecl::Rule { span, .. }
            | MetaDecl::Lint { span, .. }
            | MetaDecl::Test { span, .. }
            | MetaDecl::FnSig { span, .. }
            | MetaDecl::Fact { span, .. }
            | MetaDecl::UseMeta { span, .. }
            | MetaDecl::Snapshot { span, .. }
            | MetaDecl::Insert { span, .. } => *span,
            MetaDecl::FnEq { eq } => eq.span,
        }
    }
}

#[derive(crate::StackClone, Debug)]
pub struct ForeignDecl {
    pub is_import: bool,
    /// `"ccall"` or `"component"`.
    pub abi: String,
    pub symbol: String,
    pub name: Name,
    pub ty: Type,
    pub span: Span,
}

/// One `uses` entry of a `prim` body (primitive operations and inline
/// target IR specification section 4): a full foreign binding contract
/// for a symbol the inline fragment may reference, recorded like a
/// foreign import.
#[derive(crate::StackClone, Debug)]
pub struct PrimUse {
    pub name: Name,
    pub ty: Type,
    pub span: Span,
}

/// One target-IR body of a `prim` declaration (primitive operations
/// and inline target IR specification section 2):
/// `family { fragment } [when atom]... [justify e] [uses ...] [immarg
/// ...]`. The fragment is the family's raw text payload, kept verbatim
/// for round-tripping and provenance; `immarg` lists the parameter
/// indices (from 0) the body requires as compile-time immediates
/// (`llvm-contract-attributes.md`: shift amounts, SIMD lane indices).
#[derive(crate::StackClone, Debug)]
pub struct PrimBody {
    /// The target-IR family: `llvm`, `wasm`, `asm`, `clr`, `jvm`, or a
    /// user family name (rejected when unregistered).
    pub family: Name,
    /// The family's inline fragment, verbatim.
    pub fragment: String,
    /// The fragment's own span (the open brace's).
    pub fragment_span: Span,
    /// `when atom` clauses: the conditions scoping the body, a
    /// conjunction of atoms over the compile target profile (primitive
    /// operations and inline target IR specification sections 2 and 13).
    /// The body applies where every atom holds; an empty list is the
    /// baseline body.
    pub when: Vec<Term>,
    /// `justify e`: evidence that the body implements the declared
    /// type's mathematical meaning (specification section 5).
    pub justify: Option<Term>,
    /// `uses ...`: the external symbols the fragment may reference.
    pub uses: Vec<PrimUse>,
    /// `immarg ...`: immediate parameter indices with their spans.
    pub immarg: Vec<(u64, Span)>,
    /// `unsafe`: containment cannot verify this body's effects (an asm
    /// template, a body calling through `uses` into opaque code), so its
    /// declared effect row is trusted, not verified, and the trust is
    /// recorded as an assumption (primitive operations and inline
    /// target IR specification section 4).
    pub unverified: bool,
    pub span: Span,
}

/// `prim name :: type where { target_body ... }` (primitive operations
/// and inline target IR specification section 2): a primitive
/// operation with inline target-IR bodies. A `prim` name is a
/// module-level value like any other.
#[derive(crate::StackClone, Debug)]
pub struct PrimDecl {
    pub name: Name,
    pub ty: Type,
    /// Optional mathematical specification (`spec <expr>` before `where`),
    /// stating the pure functional meaning every target-IR body must refine.
    pub spec: Option<Term>,
    pub bodies: Vec<PrimBody>,
    pub span: Span,
}

/// `opaque type T [params] :: Type`: an abstract foreign resource
/// (foreign function interface specification section 2). Values of the
/// type arise only from foreign calls; there are no constructors and no
/// layout projection.
#[derive(crate::StackClone, Debug)]
pub struct OpaqueTypeDecl {
    pub name: Name,
    pub mult: Option<Name>,
    pub params: Vec<TypeBinder>,
    pub kind: Type,
    pub span: Span,
}



/// One equation of a closed type family: `Family pat1 ... patN = rhs`.
#[derive(crate::StackClone, Debug)]
pub struct TypeFamilyEq {
    pub head: Name,
    pub lhs_args: Vec<Type>,
    pub rhs: Type,
    pub span: Span,
}

/// `type family Name params [:: Kind] [where { ... } | = rhs]`.
/// When `closed` is true, equations are tried in declaration order with
/// apartness checks; when false, the family is open and extended by
/// `type instance` declarations.
#[derive(crate::StackClone, Debug)]
pub struct TypeFamilyDecl {
    pub name: Name,
    pub params: Vec<TypeBinder>,
    pub return_kind: Option<Type>,
    pub closed: bool,
    pub eqs: Vec<TypeFamilyEq>,
    pub span: Span,
}

/// `type instance Family pat1 ... patN = rhs`: one equation for an open
/// type family.
#[derive(crate::StackClone, Debug)]
pub struct TypeInstanceDecl {
    pub family: ConPath,
    pub lhs_args: Vec<Type>,
    pub rhs: Type,
    pub span: Span,
}



/// `effect L params where { op :: ty, ... }`: a user-declared effect whose
/// operations are ordinary functions performing the label (design section
/// 2). `params` holds the effect's region parameter, if any.
#[derive(crate::StackClone, Debug)]
pub struct EffectDecl {
    pub name: Name,
    pub params: Vec<Name>,
    /// Optional explicit kind annotation per parameter (`"Region"` or `"Type"`).
    pub param_kinds: Vec<Option<String>>,
    pub ops: Vec<(Name, Type)>,
    /// Parallel to `ops`: `true` iff the operation carries `#[multishot]`.
    pub op_multishot: Vec<bool>,
    pub span: Span,
}

/// `machine Name { state = StateTy; init = initExpr; actions = [a1, ...]; ... }`.
#[derive(crate::StackClone, Debug)]
pub struct MachineDecl {
    pub name: Name,
    pub state: Type,
    pub init: Term,
    pub actions: Vec<Name>,
    pub fair: Vec<Name>,
    pub strong_fair: Vec<Name>,
    pub fair_each: Vec<Name>,
    pub strong_fair_each: Vec<Name>,
    pub symmetry: Vec<ConPath>,
    pub max_states: Option<usize>,
    pub observe: Option<Term>,
    /// Property definitions written inside the block, each an attributed
    /// ordinary value declaration whose temporal attribute has the machine
    /// argument filled in. The parser hoists them beside the machine, so
    /// they are exactly the standalone form (see `hoist_machine_props`).
    pub props: Vec<Decl>,
    pub span: Span,
}

/// `#[static_mut]` / `#[thread_local]` `static name: Type`.
#[derive(crate::StackClone, Debug)]
pub struct StaticDecl {
    pub name: Name,
    pub ty: Type,
    pub span: Span,
}

#[derive(crate::StackClone, Debug)]
pub enum Decl {
    Import(Import),
    Export(ExportDecl),
    /// Nested submodule: `module name [(params)] ...`.
    Module(Box<Module>),
    Signature(SigDecl),
    Instance(InstDecl),
    Resolve(ResolveDecl),
    Data(DataDecl),
    Codata(CodataDecl),
    TypeAlias(TypeAliasDecl),
    OpenData(OpenDataDecl),
    Extend(ExtendDecl),
    Meta(MetaDecl),
    /// `name: ty` (with optional modifier such as `unsafe`).
    ValueSig {
        name: Name,
        modifier: Option<Name>,
        ty: Type,
        span: Span,
    },
    Equation { modifier: Option<Name>, eq: std::sync::Arc<Equation> },
    Foreign(ForeignDecl),
    Static(StaticDecl),
    Prim(PrimDecl),
    Prop(PropDecl),
    TypeFamily(TypeFamilyDecl),
    TypeInstance(TypeInstanceDecl),
    OpaqueType(OpaqueTypeDecl),
    Fixity(FixityDecl),
    Effect(EffectDecl),
    Attributed { attrs: Vec<Attribute>, inner: Box<Decl> },
    Machine(MachineDecl),
}

#[derive(crate::StackClone, Debug)]
pub struct Module {
    /// `#![...]` file/module-level inner attributes.
    pub inner_attrs: Vec<Attribute>,
    /// `#[...]` outer attributes (on nested modules).
    pub attrs: Vec<Attribute>,
    pub name: Name,
    /// False for an unnamed root module (`module (params)` or implicit file root).
    pub explicit_name: bool,
    /// Set to `Some(parent_full_name)` when this module was flattened from a
    /// nested `Decl::Module` inside `parent`.
    pub parent_module: Option<String>,
    pub params: Vec<ParamDecl>,
    pub imports: Vec<Import>,
    pub decls: Vec<Decl>,
    pub span: Span,
}

// ------------------------------------------------- staging: template hygiene

/// The namespace a top-level name resolves in: values (including
/// constructors and operators), or types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefKind {
    Value,
    Type,
    Effect,
}

/// A top-level name reference found by [`collect_term_refs`] or
/// [`collect_decl_refs`]: `quals` is the written module qualification (or
/// empty for a bare name).
#[derive(Clone, Debug)]
pub struct RefSite {
    pub kind: RefKind,
    pub quals: Vec<String>,
    pub name: String,
    pub span: Span,
}

/// Definition-site resolution of a bare name to its owning `(module,
/// name)`; `None` when the name does not resolve there.
pub type NameResolver<'a> = &'a dyn Fn(&RefSite) -> Option<(String, String)>;

fn ref_of_path(kind: RefKind, segments: &[Name], span: Span) -> RefSite {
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

#[crate::grows_stack]
fn collect_pat_refs(p: &Pat, out: &mut Vec<RefSite>) {
    match p {
        Pat::Con(cp, ps, _) => {
            out.push(ref_of_path(RefKind::Value, &cp.segments, cp.span()));
            for sub in ps {
                collect_pat_refs(sub, out);
            }
        }
        Pat::As(_, inner, _) => collect_pat_refs(inner, out),
        Pat::Tuple(ps, _) | Pat::List(ps, _) => {
            for sub in ps {
                collect_pat_refs(sub, out);
            }
        }
        Pat::Cons(h, t, _) => {
            collect_pat_refs(h, out);
            collect_pat_refs(t, out);
        }
        Pat::Record { con, fields, .. } => {
            out.push(ref_of_path(RefKind::Value, &con.segments, con.span()));
            for f in fields {
                match f {
                    PatRecordField::Field(_, Some(sub)) => collect_pat_refs(sub, out),
                    PatRecordField::Field(_, None) => {}
                    PatRecordField::Splice(tm, _) => collect_term_refs(tm, out),
                }
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn collect_field_inits_refs(fields: &[RecordFieldInit], out: &mut Vec<RefSite>) {
    for f in fields {
        match f {
            RecordFieldInit::Field { path, value, .. } => {
                for seg in path {
                    if let OpticSeg::Ix(idx, _) = seg {
                        collect_term_refs(idx, out);
                    }
                }
                if let Some(v) = value {
                    collect_term_refs(v, out);
                }
            }
            RecordFieldInit::Splice(tm, _) => collect_term_refs(tm, out),
        }
    }
}

/// Every top-level name `t` references (module call graph and staging
/// dependency graph). Local binder occurrences are not references.
#[crate::grows_stack]
pub fn collect_term_refs(t: &Term, out: &mut Vec<RefSite>) {
    match t {
        Term::Var(p) => out.push(RefSite {
            kind: RefKind::Value,
            quals: p.quals.iter().map(|n| n.text.clone()).collect(),
            name: p.name.text.clone(),
            span: p.span(),
        }),
        Term::Con(p) => out.push(ref_of_path(RefKind::Value, &p.segments, p.span())),
        Term::Int(_, _)
        | Term::Float(_, _)
        | Term::Str(_, _) | Term::Bytes(_, _)
        | Term::Char(_, _) | Term::Sym(_, _)
        | Term::Unit(_)
        | Term::Hole(_)
        | Term::SeqOp(_, _)
        | Term::SpliceHole { .. } => {}
        Term::App(f, args, _) => {
            collect_term_refs(f, out);
            for a in args {
                collect_term_refs(a, out);
            }
        }
        Term::Lam(pats, body, _) => {
            for p in pats {
                collect_pat_refs(p, out);
            }
            collect_term_refs(body, out);
        }
        Term::Let(decls, body, _) | Term::Letrec(decls, body, _) => {
            for d in decls {
                collect_local_refs(d, out);
            }
            collect_term_refs(body, out);
        }
        Term::If { cond, then, els, .. } => {
            collect_term_refs(cond, out);
            collect_term_refs(then, out);
            collect_term_refs(els, out);
        }
        Term::Case(s, alts, _) => {
            collect_term_refs(s, out);
            for alt in alts {
                match alt {
                    Alt::Arm(arm) => {
                        collect_pat_refs(&arm.pat, out);
                        if let Some(g) = &arm.guard {
                            collect_term_refs(g, out);
                        }
                        collect_term_refs(&arm.body, out);
                    }
                    Alt::Splice(b, _) => collect_term_refs(b, out),
                }
            }
        }
        Term::Ann(e, _, _) => collect_term_refs(e, out),
        Term::Forget { value, .. } => collect_term_refs(value, out),
        Term::Narrow { value, witness, .. } => {
            collect_term_refs(value, out);
            collect_term_refs(witness, out);
        }
        Term::Infix(ts, _, _) => {
            for x in ts {
                collect_term_refs(x, out);
            }
        }
        Term::Neg(e, _) => collect_term_refs(e, out),
        Term::Tuple(ts, _) | Term::List(ts, _) => {
            for x in ts {
                collect_term_refs(x, out);
            }
        }
        Term::Map(kvs, _) => {
            for (k, v) in kvs {
                collect_term_refs(k, out);
                collect_term_refs(v, out);
            }
        }
        Term::Range(start, step, end, _) => {
            collect_term_refs(start, out);
            if let Some(s) = step {
                collect_term_refs(s, out);
            }
            collect_term_refs(end, out);
        }
        Term::Proj(e, _, _) => collect_term_refs(e, out),
        Term::ProjSplice { base, field_expr, .. } => {
            collect_term_refs(base, out);
            collect_term_refs(field_expr, out);
        }
        Term::Optic(segs, _) => {
            for seg in segs {
                if let OpticSeg::Ix(idx, _) = seg {
                    collect_term_refs(idx, out);
                }
            }
        }
        Term::Record { con, spread, fields, .. } => {
            if let Some(p) = con {
                out.push(ref_of_path(RefKind::Value, &p.segments, p.span()));
            }
            if let Some(s) = spread {
                collect_term_refs(s, out);
            }
            collect_field_inits_refs(fields, out);
        }
        Term::Do { provider, stmts, .. } => {
            if let Some(p) = provider {
                out.push(ref_of_path(RefKind::Type, &p.segments, p.span()));
            }
            for s in stmts {
                match s {
                    DoStmt::Bind { pat, term, .. } => {
                        collect_pat_refs(pat, out);
                        collect_term_refs(term, out);
                    }
                    DoStmt::Using { pat, term, close, .. } => {
                        collect_pat_refs(pat, out);
                        collect_term_refs(term, out);
                        if let Some(close) = close { collect_term_refs(close, out); }
                    }
                    DoStmt::Expr { term, .. } => collect_term_refs(term, out),
                    DoStmt::Let { decls, .. } => {
                        for decl in decls {
                            collect_local_refs(decl, out)
                        }
                    }
                    DoStmt::Splice { body, .. } => collect_term_refs(body, out),
                }
            }
        }
        Term::Handle(e, h, _) => {
            collect_term_refs(e, out);
            collect_term_refs(h, out);
        }
        Term::TryCatch { body, arms, .. } => {
            collect_term_refs(body, out);
            for arm in arms {
                if let Some(ty) = &arm.error_ty { collect_type_refs(ty, out); }
                collect_pat_refs(&arm.pat, out);
                if let Some(guard) = &arm.guard { collect_term_refs(guard, out); }
                collect_term_refs(&arm.body, out);
            }
        }
        Term::Handler(h) => {
            out.push(ref_of_path(RefKind::Effect, &h.effect.segments, h.effect.span()));
            if let Some(ty) = &h.type_arg { collect_type_refs(ty, out); }
            if let Some((ret_pat, ret_body)) = &h.ret_clause {
                collect_pat_refs(ret_pat, out);
                collect_term_refs(ret_body, out);
            }
            for c in &h.clauses {
                for p in &c.pats {
                    collect_pat_refs(p, out);
                }
                collect_term_refs(&c.body, out);
            }
        }
        Term::With { value, body, .. } => {
            collect_term_refs(value, out);
            collect_term_refs(body, out);
        }
        Term::WithRepr { ty, inst, body, .. } => {
            collect_type_refs(ty, out);
            out.push(ref_of_path(RefKind::Value, &inst.segments, inst.span()));
            collect_term_refs(body, out);
        }
        Term::TypeApp(head, arg, _) => {
            collect_term_refs(head, out);
            if let TypeArg::Ty(ty) = arg {
                collect_type_refs(ty, out);
            }
        }
        Term::CapApply { head, supplies, .. } => {
            collect_term_refs(head, out);
            for (_, v) in supplies {
                if let Some(e) = v.as_term() { collect_term_refs(e, out); }
                if let Some(ty) = v.as_type() { collect_type_refs(ty, out); }
            }
        }
        Term::CpsWrap(e, _) => collect_term_refs(e, out),
        Term::Quote { body, .. } => collect_term_refs(body, out),
        Term::QuoteBlock { body, .. } => match body {
            QuoteBody::Decls(decls) => {
                for d in decls {
                    collect_decl_refs(d, out);
                }
            }
            QuoteBody::Type(ty) => collect_type_refs(ty, out),
            QuoteBody::Instance(inst) => collect_inst_refs(inst, out),
            QuoteBody::Value(tm) => collect_term_refs(tm, out),
        },
        Term::TableQuery { table, kind, .. } => {
            out.push(ref_of_path(RefKind::Type, &table.path.segments, table.span));
            match kind {
                TableQueryKind::Keyed(fields) => collect_field_inits_refs(fields, out),
                TableQueryKind::LatticeIndex(keys) => {
                    for k in keys {
                        collect_term_refs(k, out);
                    }
                }
            }
        }
        Term::Splice { body, .. } => collect_term_refs(body, out),
        Term::MacroCall { path, .. } => out.push(RefSite {
            kind: RefKind::Value,
            quals: path.quals.iter().map(|n| n.text.clone()).collect(),
            name: path.name.text.clone(),
            span: path.span(),
        }),
    }
}

#[crate::grows_stack]
fn collect_local_refs(d: &LocalDecl, out: &mut Vec<RefSite>) {
    match d {
        LocalDecl::Sig { ty, .. } => collect_type_refs(ty, out),
        LocalDecl::Eq { pats, body, .. } => {
            for p in pats {
                collect_pat_refs(p, out);
            }
            collect_term_refs(body, out);
        }
        LocalDecl::Bind { pat, body, .. } | LocalDecl::Lazy { pat, body, .. } => {
            collect_pat_refs(pat, out);
            collect_term_refs(body, out);
        }
    }
}

/// Splice signature type members ahead of their signatures so the
/// method types resolve them.
pub fn splice_sig_members(decls: Vec<Decl>) -> Vec<Decl> {
    let mut out = Vec::new();
    for d in decls {
        match d {
            Decl::Signature(mut s) => {
                let mut members = std::mem::take(&mut s.member_decls);
                out.append(&mut members);
                out.push(Decl::Signature(s));
            }
            Decl::Attributed { attrs, inner } => {
                let mut inner = *inner;
                if let Decl::Signature(s) = &mut inner {
                    let mut members = std::mem::take(&mut s.member_decls);
                    out.append(&mut members);
                }
                out.push(Decl::Attributed { attrs, inner: Box::new(inner) });
            }
            other => out.push(other),
        }
    }
    out
}

#[crate::grows_stack]
fn collect_inst_refs(i: &InstDecl, out: &mut Vec<RefSite>) {
    for b in &i.forall_binders {
        if let Some(ann) = &b.ann {
            collect_type_refs(ann, out);
        }
    }
    collect_type_refs(&i.target, out);
    for c in &i.ctx {
        match c {
            Oblig::Class(c) => {
                for a in &c.args {
                    collect_type_refs(a, out);
                }
            }
            Oblig::Pred(t) => collect_type_refs(t, out),
            Oblig::Preserves { pred, .. } => collect_type_refs(pred, out),
            Oblig::Splice(tm, _) => collect_term_refs(tm, out),
        }
    }
    for (_, t) in &i.method_sigs {
        collect_type_refs(t, out);
    }
    for m in &i.methods {
        for term in m.terms() { collect_term_refs(term, out); }
        for l in &m.locals {
            collect_local_refs(l, out);
        }
    }
    for b in &i.repr_builders {
        collect_term_refs(&b.body, out);
    }
    for j in &i.repr_justifies {
        collect_term_refs(&j.proof, out);
    }
    for s in &i.repr_specializes {
        collect_term_refs(&s.rhs, out);
        if let Some(j) = &s.justify {
            collect_term_refs(j, out);
        }
    }
}

#[crate::grows_stack]
fn collect_resolve_refs(r: &ResolveDecl, out: &mut Vec<RefSite>) {
    for b in &r.forall_binders {
        if let Some(ann) = &b.ann { collect_type_refs(ann, out); }
    }
    collect_type_refs(&r.target, out);
    if let Some(parent) = &r.extending { collect_type_refs(parent, out); }
    for clause in &r.clauses {
        collect_type_refs(&clause.guard, out);
        for (_, t) in &clause.method_sigs { collect_type_refs(t, out); }
        for m in &clause.methods {
            for term in m.terms() { collect_term_refs(term, out); }
            for l in &m.locals { collect_local_refs(l, out); }
        }
    }
}

/// Every top-level name a declaration references.
#[crate::grows_stack]
pub fn collect_decl_refs(d: &Decl, out: &mut Vec<RefSite>) {
    match d {
        Decl::Import(_)
        | Decl::Export(_)
        | Decl::Fixity(_)
        | Decl::OpaqueType(_)
        | Decl::Foreign(_)
        | Decl::Static(_) => {}
        Decl::Module(m) => {
            for p in &m.params {
                collect_type_refs(&p.ty, out);
            }
            for sub in &m.decls {
                collect_decl_refs(sub, out);
            }
        }
        Decl::Machine(m) => {
            collect_type_refs(&m.state, out);
            collect_term_refs(&m.init, out);
            for a in &m.actions {
                out.push(RefSite {
                    kind: RefKind::Value,
                    quals: Vec::new(),
                    name: a.text.clone(),
                    span: a.span,
                });
            }
            for a in &m.fair {
                out.push(RefSite {
                    kind: RefKind::Value,
                    quals: Vec::new(),
                    name: a.text.clone(),
                    span: a.span,
                });
            }
            for a in &m.strong_fair {
                out.push(RefSite {
                    kind: RefKind::Value,
                    quals: Vec::new(),
                    name: a.text.clone(),
                    span: a.span,
                });
            }
            for a in &m.fair_each {
                out.push(RefSite {
                    kind: RefKind::Value,
                    quals: Vec::new(),
                    name: a.text.clone(),
                    span: a.span,
                });
            }
            for a in &m.strong_fair_each {
                out.push(RefSite {
                    kind: RefKind::Value,
                    quals: Vec::new(),
                    name: a.text.clone(),
                    span: a.span,
                });
            }
            for sym in &m.symmetry {
                out.push(ref_of_path(RefKind::Type, &sym.segments, sym.span()));
            }
            if let Some(obs) = &m.observe {
                collect_term_refs(obs, out);
            }
        }
        Decl::Attributed { inner, .. } => collect_decl_refs(inner, out),
        Decl::Signature(s) => {
            for (_, ty) in &s.methods {
                collect_type_refs(ty, out);
            }
            for eq in &s.defaults {
                for term in eq.terms() { collect_term_refs(term, out); }
                for l in &eq.locals {
                    collect_local_refs(l, out);
                }
            }
            for (_, ty) in &s.laws {
                collect_type_refs(ty, out);
            }
        }
        Decl::Prim(p) => {
            collect_type_refs(&p.ty, out);
            if let Some(s) = &p.spec {
                collect_term_refs(s, out);
            }
            for b in &p.bodies {
                for w in &b.when {
                    collect_term_refs(w, out);
                }
                if let Some(j) = &b.justify {
                    collect_term_refs(j, out);
                }
                for u in &b.uses {
                    collect_type_refs(&u.ty, out);
                }
            }
        }
        Decl::Instance(i) => collect_inst_refs(i, out),
        Decl::Resolve(r) => collect_resolve_refs(r, out),
        Decl::Data(data) => {
            for b in &data.params {
                if let Some(default) = b.slot.as_ref().and_then(|s| s.default.as_ref()) {
                    collect_type_refs(default, out);
                }
            }
            if let Some(k) = &data.kind {
                collect_type_refs(k, out);
            }
            match &data.body {
                DataBody::Ctors(ctors) => {
                    for c in ctors {
                        collect_type_refs(&c.ty, out);
                    }
                }
                DataBody::Record { fields, .. } => {
                    for f in fields {
                        match f {
                            FieldDecl::Field(fi) => collect_type_refs(&fi.ty, out),
                            FieldDecl::Splice(tm, _) => collect_term_refs(tm, out),
                        }
                    }
                }
            }
            for d_item in &data.deriving {
                out.push(ref_of_path(RefKind::Type, &d_item.class.segments, d_item.span));
                if let Some(s) = &d_item.strategy {
                    collect_term_refs(s, out);
                }
            }
        }
        Decl::Codata(r) => {
            for f in &r.fields {
                match f {
                    FieldDecl::Field(fi) => collect_type_refs(&fi.ty, out),
                    FieldDecl::Splice(tm, _) => collect_term_refs(tm, out),
                }
            }
            for d_item in &r.deriving {
                out.push(ref_of_path(RefKind::Type, &d_item.class.segments, d_item.span));
                if let Some(s) = &d_item.strategy {
                    collect_term_refs(s, out);
                }
            }
        }
        Decl::TypeAlias(a) => {
            for b in &a.params {
                if let Some(default) = b.slot.as_ref().and_then(|s| s.default.as_ref()) {
                    collect_type_refs(default, out);
                }
                if let Some(ann) = &b.ann {
                    collect_type_refs(ann, out);
                }
            }
            if let Some(k) = &a.kind {
                collect_type_refs(k, out);
            }
            collect_type_refs(&a.rhs, out);
        }
        Decl::OpenData(o) => {
            if let Some(k) = &o.kind {
                collect_type_refs(k, out);
            }
            for c in &o.ctors {
                collect_type_refs(&c.ty, out);
            }
            for d_item in &o.deriving {
                out.push(ref_of_path(RefKind::Type, &d_item.class.segments, d_item.span));
                if let Some(s) = &d_item.strategy {
                    collect_term_refs(s, out);
                }
            }
        }
        Decl::Extend(ext) => {
            out.push(ref_of_path(RefKind::Type, &ext.target.segments, ext.target.span()));
            for c in &ext.ctors {
                collect_type_refs(&c.ty, out);
            }
        }
        Decl::Meta(meta) => match meta {
            MetaDecl::Table { fields, .. } => {
                for f in fields {
                    match f {
                        FieldDecl::Field(fi) => collect_type_refs(&fi.ty, out),
                        FieldDecl::Splice(tm, _) => collect_term_refs(tm, out),
                    }
                }
            }
            MetaDecl::Lattice { params, ty, .. } => {
                for b in params {
                    if let Some(ann) = &b.ann { collect_type_refs(ann, out); }
                }
                collect_type_refs(ty, out);
            }
            MetaDecl::Attr { params, payload, .. } => {
                for b in params {
                    if let Some(ann) = &b.ann { collect_type_refs(ann, out); }
                }
                if let Some(ty) = payload { collect_type_refs(ty, out); }
            }
            MetaDecl::Rule { ty, body, .. } => {
                if let Some(ty) = ty { collect_type_refs(ty, out); }
                collect_term_refs(body, out);
            }
            MetaDecl::Lint { body, .. } | MetaDecl::Test { body, .. } => {
                collect_term_refs(body, out);
            }
            MetaDecl::FnSig { ty, .. } => collect_type_refs(ty, out),
            MetaDecl::FnEq { eq } => collect_equation_refs(eq, out),
            MetaDecl::Fact { table, payload, .. } => {
                out.push(ref_of_path(RefKind::Type, &table.path.segments, table.span));
                match payload {
                    FactPayload::Row(fields) => collect_field_inits_refs(fields, out),
                    FactPayload::LatticeCell { keys, value } => {
                        for k in keys { collect_term_refs(k, out); }
                        collect_term_refs(value, out);
                    }
                }
            }
            MetaDecl::UseMeta { args, .. } => {
                for a in args { collect_term_refs(a, out); }
            }
            MetaDecl::Snapshot { options, table, source, .. } => {
                for (_, val) in options { collect_term_refs(val, out); }
                if let Some(t) = table {
                    out.push(ref_of_path(RefKind::Type, &t.segments, t.span()));
                }
                if let Some(s) = source { collect_term_refs(s, out); }
            }
            MetaDecl::Insert { table, rows, .. } => {
                collect_term_refs(table, out);
                collect_term_refs(rows, out);
            }
        },
        Decl::Prop(p) => {
            for b in &p.params {
                if let Some(ann) = &b.ann {
                    collect_type_refs(ann, out);
                }
            }
            collect_type_refs(&p.body, out);
        }
        Decl::TypeFamily(tf) => {
            for b in &tf.params {
                if let Some(ann) = &b.ann {
                    collect_type_refs(ann, out);
                }
            }
            if let Some(rk) = &tf.return_kind {
                collect_type_refs(rk, out);
            }
            for eq in &tf.eqs {
                for arg in &eq.lhs_args {
                    collect_type_refs(arg, out);
                }
                collect_type_refs(&eq.rhs, out);
            }
        }
        Decl::TypeInstance(ti) => {
            out.push(ref_of_path(RefKind::Type, &ti.family.segments, ti.family.span()));
            for arg in &ti.lhs_args {
                collect_type_refs(arg, out);
            }
            collect_type_refs(&ti.rhs, out);
        }
        Decl::Effect(e) => {
            for (_, ty) in &e.ops {
                collect_type_refs(ty, out);
            }
        }
        Decl::ValueSig { ty, .. } => collect_type_refs(ty, out),
        Decl::Equation { eq, .. } => collect_equation_refs(eq, out),
    }
}

#[crate::grows_stack]
pub(crate) fn collect_equation_refs(eq: &Equation, out: &mut Vec<RefSite>) {
    for p in &eq.pats {
        collect_pat_refs(p, out);
    }
    for term in eq.terms() {
        collect_term_refs(term, out);
    }
    for local in &eq.locals {
        collect_local_refs(local, out);
    }
}

/// Every top-level name a type references.
#[crate::grows_stack]
pub fn collect_type_refs(t: &Type, out: &mut Vec<RefSite>) {
    if let Type::Comp(row, _, _) = t {
        for (label, _) in &row.labels {
            out.push(ref_of_path(RefKind::Effect, &label.segments, label.span()));
        }
        for ty in row.label_tys.iter().flatten() {
            collect_type_refs(ty, out);
        }
    }
    match t {
        Type::Con(p, span) => out.push(ref_of_path(RefKind::Type, &p.segments, *span)),
        Type::Named(app, span) => {
            out.push(ref_of_path(RefKind::Type, &app.head.segments, *span));
            for (_, arg) in &app.fields { collect_type_refs(arg, out); }
        }
        Type::Elaborated(_, _) | Type::IndexOperand(..) | Type::Var(_, _) | Type::Unit(_) | Type::Num(_, _) | Type::StrLit(_, _) => {}
        Type::App(a, b, _) | Type::IndexAnnotated(a, b, _) => {
            collect_type_refs(a, out);
            collect_type_refs(b, out);
        }
        Type::Comp(_, a, _) => collect_type_refs(a, out),
        Type::Via(a, inst, _) => {
            collect_type_refs(a, out);
            out.push(ref_of_path(RefKind::Value, &inst.segments, inst.span()));
        }
        Type::Proj(a, _, _) => collect_type_refs(a, out),
        Type::Fun { arg, res, .. } => {
            collect_type_refs(arg, out);
            collect_type_refs(res, out);
        }
        Type::Forall(_, b, _) => collect_type_refs(b, out),
        Type::Lam(_, b, _) => collect_type_refs(b, out),
        Type::Constraint(cs, b, _) => {
            for c in cs {
                match c {
                    Oblig::Class(c) => {
                        out.push(ref_of_path(RefKind::Type, &c.class.segments, c.span));
                        for a in &c.args {
                            collect_type_refs(a, out);
                        }
                    }
                    Oblig::Pred(t) => collect_type_refs(t, out),
                    Oblig::Preserves { pred, .. } => collect_type_refs(pred, out),
                    Oblig::Splice(tm, _) => collect_term_refs(tm, out),
                }
            }
            collect_type_refs(b, out);
        }
        Type::SpliceConstraint(tm, b, _) => {
            collect_term_refs(tm, out);
            collect_type_refs(b, out);
        }
        Type::Splice(tm, _) => collect_term_refs(tm, out),
        Type::DepFun(_, a, _, b, _) | Type::Sigma(_, a, b, _) | Type::Exists(_, a, b, _) => {
            collect_type_refs(a, out);
            collect_type_refs(b, out);
        }
        Type::Refine { base, pred, .. } => {
            collect_type_refs(base, out);
            collect_type_refs(pred, out);
        }
        Type::Tuple(ts, _) | Type::List(ts, _) => {
            for x in ts {
                collect_type_refs(x, out);
            }
        }
        Type::Infix(ts, _, _) => {
            for x in ts {
                collect_type_refs(x, out);
            }
        }
    }
}

// ------------------------------------------- staging: capture-avoiding templates

/// Hygiene context for rewriting one quotation or macro template (modules
/// specification section 8): generated binders are fresh by default, and
/// free top-level names resolve where the template was defined.
pub struct HygCx<'a> {
    /// Definition-site resolution of bare top-level names.
    pub resolve: NameResolver<'a>,
    /// Fresh name generation (one counter per expansion).
    pub fresh: &'a mut dyn FnMut(&str) -> String,
    /// Top-level names the template itself declares (`quoteDecls` items):
    /// references to them stay bare and bind the generated declarations.
    pub own_values: Vec<String>,
    pub own_types: Vec<String>,
    pub owned_declarations: Vec<(RefKind, Name)>,
}

#[derive(Clone, Default)]
pub struct HygScope {
    /// `(original, rewritten)` binders; references with handles match by
    /// identity, while unresolved source names use lexical shadowing.
    values: Vec<(Name, Name)>,
    types: Vec<(String, String)>,
    index_lambdas: Vec<LocalBinding>,
    capture: bool,
    source: bool,
    globals: Option<Arc<GlobalScope>>,
}

impl HygScope {
    pub fn new() -> HygScope {
        HygScope::default()
    }

    fn lookup_value(&self, n: &Name) -> Option<&Name> {
        if n.resolved_binding().is_some() || n.scoped_reference().is_some() || n.declaration_binding().is_some() { return None; }
        self.values.iter().rev().find(|(old, _)| match n.local_binding() {
            Some(key) => old.local_binding() == Some(key),
            None => old.text == n.text,
        }).map(|(_, new)| new)
    }

    fn bind_value(&mut self, old: &Name, new: &Name) {
        self.values.push((old.clone(), new.clone()));
    }

    pub(crate) fn capture(values: &[Name]) -> Self {
        Self { values: values.iter().map(|n| (n.clone(), n.clone())).collect(),
            types: Vec::new(), index_lambdas: Vec::new(), capture: true, source: false, globals: None }
    }
    fn lookup_type(&self, n: &str) -> Option<&str> {
        self.types.iter().rev().find(|(a, _)| a == n).map(|(_, b)| b.as_str())
    }

    fn scoped<T>(&mut self, apply: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let values = self.values.len();
        let types = self.types.len();
        let index_lambdas = self.index_lambdas.len();
        let result = apply(self);
        self.values.truncate(values);
        self.types.truncate(types);
        self.index_lambdas.truncate(index_lambdas);
        result
    }
}

fn fresh_name(cx: &mut HygCx, base: &str) -> String {
    (cx.fresh)(base)
}

fn fresh_value_name(cx: &mut HygCx, sc: &HygScope, old: &Name) -> Name {
    if sc.capture {
        if old.local_binding().is_some() { return old.clone(); }
        return Name::bound(old.text.clone(), old.span, LocalBinding::fresh());
    }
    Name::bound(fresh_name(cx, &old.text), old.span, LocalBinding::fresh())
}

fn owned_declaration_name(cx: &HygCx, kind: RefKind, source: &Name) -> Option<Name> {
    let (_, declaration) = cx.owned_declarations.iter().rev()
        .find(|(namespace, name)| *namespace == kind && name.text == source.text)?;
    let mut name = declaration.with_declaration_binding(declaration.declaration_binding().unwrap().clone());
    name.span = source.span;
    Some(name)
}

pub(crate) fn builtin_syntax_form(name: &str) -> bool {
    matches!(
        name,
        "delay" | "force" | "demand" | "copyOut" | "borrow" | "mutBorrow" | "refSet" | "decide" | "ignore" | "unrefine"
            | "laterPure" | "laterAp" | "laterFix" | "forceClock"
            | "withLocal" | "with-local"
            | "refAsPtr" | "ref-as-ptr" | "mutAsPtr" | "mut-as-ptr"
            | "fixedArrayRepeat" | "fixed-array-repeat"
            | "fixedArrayGet" | "fixed-array-get"
            | "fixedArraySet" | "fixed-array-set"
            | "fixedArrayRef" | "fixed-array-ref"
            | "fixedArrayMut" | "fixed-array-mut"
            | "fixedArrayLen" | "fixed-array-len"
            | "$syntax-island"
    )
}

fn qualify_value(cx: &HygCx, path: &VarPath, span: Span) -> Result<VarPath> {
    if path.name.local_binding().is_some() || path.name.scoped_reference().is_some() || path.name.declaration_binding().is_some() { return Ok(path.clone()); }
    if let Some(binding) = path.name.resolved_binding() {
        let mut name = path.name.clone();
        name.text = binding.name.clone();
        let quals = if binding.module == "<builtin>" {
            Vec::new()
        } else {
            binding.module.split('/').map(|s| Name::new(s, span)).collect()
        };
        return Ok(VarPath { quals, name });
    }
    if path.quals.is_empty() {
        if let Some(name) = owned_declaration_name(cx, RefKind::Value, &path.name) {
            return Ok(VarPath { quals: Vec::new(), name });
        }
    }
    if path.quals.is_empty() && cx.own_values.iter().any(|n| *n == path.name.text) {
        let mut owned = path.clone();
        if let Some(name) = owned_declaration_name(cx, RefKind::Value, &path.name) { owned.name = name; }
        return Ok(owned);
    }
    let site = RefSite { kind: RefKind::Value, quals: path.quals.iter().map(|n| n.text.clone()).collect(), name: path.name.text.clone(), span };
    match (cx.resolve)(&site) {
        Some((module, name)) => Ok(VarPath {
            quals: if module == "<builtin>" {
                Vec::new()
            } else {
                module.split('/').map(|s| Name::new(s, span)).collect()
            },
            name: Name::resolved(name.clone(), path.name.span, RefKind::Value, module, name),
        }),
        None if path.quals.is_empty() && builtin_syntax_form(&path.name.text) => {
            // An unshadowed form is selected where the quotation is made.
            // Carry that authority explicitly so insertion-site bindings
            // cannot capture it. An actual definition-site binding above
            // still shadows the form under the ordinary language rule.
            let globals = GlobalScope::new("<builtin>");
            Ok(VarPath { quals: Vec::new(), name: path.name.in_global_scope(
                &globals, RefKind::Value, vec![path.name.text.clone()],
            ) })
        }
        None => Err(Error::at(
            path.span(),
            format!(
                "`{}` does not resolve where this template was defined; a template may only reference its own binders, its own declarations, and names visible at its definition site",
                path.name.text
            ),
        )),
    }
}

/// The code `quoteRef` makes of a symbol: a reference to the declaration
/// `module`/`name`, bound by identity the way a name a template resolved
/// at its definition site is, so no import where the code lands can
/// rebind it. A constructor is referenced as a constructor path.
pub(crate) fn resolved_reference(module: &str, name: &str, constructor: bool, span: Span) -> Term {
    let mut segments: Vec<Name> = module.split('/').map(|s| Name::new(s, span)).collect();
    let mut member = Name::resolved(name.into(), span, RefKind::Value, module.into(), name.into());
    member.extra.get_or_insert_with(Default::default).by_symbol = true;
    if constructor {
        segments.push(member);
        Term::Con(ConPath { segments })
    } else {
        Term::Var(VarPath { quals: segments, name: member })
    }
}

fn qualify_con(cx: &HygCx, path: &ConPath, span: Span) -> Result<ConPath> {
    if path.segments.last().is_some_and(|n| n.scoped_reference().is_some() || n.declaration_binding().is_some()) { return Ok(path.clone()); }
    if let Some(binding) = path.segments.last().and_then(|n| n.resolved_binding()) {
        let mut name = path.segments.last().unwrap().clone();
        name.text = binding.name.clone();
        let mut segments = Vec::new();
        if binding.module != "<builtin>" {
            for seg in binding.module.split('/') {
                segments.push(Name::new(seg, span));
            }
        }
        segments.push(name);
        return Ok(ConPath { segments });
    }
    if path.segments.len() == 1 {
        if let Some(name) = owned_declaration_name(cx, RefKind::Value, &path.segments[0]) {
            return Ok(ConPath { segments: vec![name] });
        }
    }
    if path.segments.len() == 1 && cx.own_values.iter().any(|n| *n == path.segments[0].text) {
        let name = owned_declaration_name(cx, RefKind::Value, &path.segments[0]).unwrap_or_else(|| path.segments[0].clone());
        return Ok(ConPath { segments: vec![name] });
    }
    let site = ref_of_path(RefKind::Value, &path.segments, span);
    match (cx.resolve)(&site) {
        Some((module, name)) if module == "<builtin>" => Ok(ConPath {
            segments: vec![Name::resolved(name.clone(), path.segments.last().unwrap().span, RefKind::Value, module, name)],
        }),
        Some((module, name)) => {
            let mut segments: Vec<Name> = module.split('/').map(|s| Name::new(s, span)).collect();
            segments.push(Name::resolved(name.clone(), path.segments.last().unwrap().span, RefKind::Value, module, name));
            Ok(ConPath { segments })
        }
        None => Err(Error::at(
            span,
            format!(
                "`{}` does not resolve where this template was defined; a template may only reference its own binders, its own declarations, and names visible at its definition site",
                path.segments[0].text
            ),
        )),
    }
}

fn qualify_type_con(cx: &HygCx, path: &ConPath, span: Span) -> Result<ConPath> {
    if path.segments.last().is_some_and(|n| n.scoped_reference().is_some() || n.declaration_binding().is_some()) { return Ok(path.clone()); }
    if path.segments.last().is_some_and(|n| n.resolved_binding().is_some()) { return Ok(path.clone()); }
    if path.segments.len() == 1 {
        if let Some(name) = owned_declaration_name(cx, RefKind::Type, &path.segments[0]) {
            return Ok(ConPath { segments: vec![name] });
        }
    }
    if path.segments.len() == 1 && cx.own_types.iter().any(|n| *n == path.segments[0].text) {
        let name = owned_declaration_name(cx, RefKind::Type, &path.segments[0]).unwrap_or_else(|| path.segments[0].clone());
        return Ok(ConPath { segments: vec![name] });
    }
    let site = ref_of_path(RefKind::Type, &path.segments, span);
    match (cx.resolve)(&site) {
        Some((module, name)) => {
            let captured = path.clone();
            // Resolution is authority carried by the Name, not a printed
            // module prefix. Preserve lexical type-former recognition and
            // the original alias/spelling alongside that checked owner.
            captured.segments.last().unwrap().record_binding(RefKind::Type, &module, &name);
            Ok(captured)
        }
        // A data constructor in a type position is the promoted
        // constructor (`ColSpec NotNull RequiredWrite a`).
        None => match (cx.resolve)(&ref_of_path(RefKind::Value, &path.segments, span)) {
            Some((module, name)) => {
                let captured = path.clone();
                captured.segments.last().unwrap().record_binding(RefKind::Value, &module, &name);
                Ok(captured)
            }
            None => Err(Error::at(
                span,
                format!(
                    "type `{}` does not resolve where this template was defined; a template may only reference its own declarations and types visible at its definition site",
                    path.segments[0].text
                ),
            )),
        },
    }
}

#[crate::grows_stack]
fn hyg_pat(p: &Pat, cx: &mut HygCx, sc: &mut HygScope) -> Result<Pat> {
    hyg_pat_named(p, cx, sc, &[])
}

/// Preallocated names tie a local signature to its definition, and make
/// recursive and memo groups visible before their bodies are traversed.
#[crate::grows_stack]
fn hyg_pat_named(p: &Pat, cx: &mut HygCx, sc: &mut HygScope, names: &[(Name, Name)]) -> Result<Pat> {
    let allocate = |cx: &mut HygCx, sc: &HygScope, name: &Name| {
        names.iter().find(|(old, _)| match name.local_binding() {
            Some(key) => old.local_binding() == Some(key),
            None => old.text == name.text,
        }).map(|(_, new)| new.clone()).unwrap_or_else(|| fresh_value_name(cx, sc, name))
    };
    Ok(match p {
        Pat::Var(n, s) => {
            let f = allocate(cx, sc, n);
            sc.bind_value(n, &f);
            Pat::Var(f, *s)
        }
        Pat::Wild(s) => Pat::Wild(*s),
        Pat::Unit(s) => Pat::Unit(*s),
        Pat::Int(v, s) => Pat::Int(v.clone(), *s),
        Pat::Str(v, s) => Pat::Str(v.clone(), *s),
        Pat::Sym(v, s) => Pat::Sym(v.clone(), *s),
        Pat::Con(path, pats, s) => {
            // A spliced constructor name is filled when the quotation is
            // constructed and resolves where the code lands.
            let spliced = path.segments.iter().any(|n| n.splice_hole().is_some());
            let path = if spliced {
                path.clone()
            } else if sc.capture {
                capture_con(path, RefKind::Value, sc, cx)
            } else {
                qualify_con(cx, path, *s)?
            };
            let mut out = Vec::new();
            for x in pats {
                out.push(hyg_pat_named(x, cx, sc, names)?);
            }
            Pat::Con(path, out, *s)
        }
        Pat::As(n, inner, s) => {
            let inner = hyg_pat_named(inner, cx, sc, names)?;
            let f = allocate(cx, sc, n);
            sc.bind_value(n, &f);
            Pat::As(f, Box::new(inner), *s)
        }
        Pat::Tuple(pats, s) => {
            let mut out = Vec::new();
            for x in pats {
                out.push(hyg_pat_named(x, cx, sc, names)?);
            }
            Pat::Tuple(out, *s)
        }
        Pat::List(pats, s) => {
            let mut out = Vec::new();
            for x in pats {
                out.push(hyg_pat_named(x, cx, sc, names)?);
            }
            Pat::List(out, *s)
        }
        Pat::Cons(head, tail, s) => {
            let h = hyg_pat_named(head, cx, sc, names)?;
            let t = hyg_pat_named(tail, cx, sc, names)?;
            Pat::Cons(Box::new(h), Box::new(t), *s)
        }
        Pat::Record { con, fields, rest, span } => {
            let con = if sc.capture { capture_con(con, RefKind::Value, sc, cx) } else { qualify_con(cx, con, *span)? };
            let mut out = Vec::new();
            for field in fields {
                match field {
                    PatRecordField::Field(f, opt_p) => {
                        let new_p = match opt_p {
                            Some(x) => Some(hyg_pat_named(x, cx, sc, names)?),
                            None => {
                                let pat = Pat::Var(f.clone(), f.span);
                                Some(hyg_pat_named(&pat, cx, sc, names)?)
                            }
                        };
                        out.push(PatRecordField::Field(f.clone(), new_p));
                    }
                    PatRecordField::Splice(tm, sp) => {
                        out.push(PatRecordField::Splice(Box::new(hyg_term(tm, cx, sc)?), *sp));
                    }
                }
            }
            Pat::Record { con, fields: out, rest: *rest, span: *span }
        }
        Pat::Splice(tm, sp) => Pat::Splice(Box::new(hyg_term(tm, cx, sc)?), *sp),
    })
}

#[crate::grows_stack]
pub fn hyg_type(t: &Type, cx: &mut HygCx, sc: &mut HygScope) -> Result<Type> {
    if sc.source { return Ok(t.clone()); }
    sc.scoped(|sc| hyg_type_scoped(t, cx, sc))
}

/// A leading constraint context may name the argument telescope that follows
/// it. Reuse the body's actual alpha-renamed binders for those references.
#[crate::grows_stack]
fn using_telescope_scope(original: &Type, renamed: &Type, scope: &mut HygScope) {
    match (original, renamed) {
        (Type::DepFun(old, _, _, body, _), Type::DepFun(new, _, _, result, _)) => {
            scope.types.push((old.text.clone(), new.text.clone()));
            using_telescope_scope(body, result, scope);
        }
        (Type::Fun { res: body, .. }, Type::Fun { res: result, .. })
        | (Type::Constraint(_, body, _), Type::Constraint(_, result, _)) => {
            using_telescope_scope(body, result, scope);
        }
        (Type::Forall(old, body, _), Type::Forall(new, result, _)) => {
            scope.types.extend(old.iter().zip(new).map(|(old, new)|
                (old.name.text.clone(), new.name.text.clone())));
            using_telescope_scope(body, result, scope);
        }
        _ => {}
    }
}

fn hyg_effect_path(path: &ConPath, cx: &HygCx, sc: &HygScope) -> Result<ConPath> {
    let Some(name) = path.segments.last() else { return Ok(path.clone()) };
    if name.declaration_binding().is_some() || name.resolved_binding().is_some()
        || name.scoped_reference().is_some() || name.local_binding().is_some() { return Ok(path.clone()); }
    if path.segments.len() == 1 {
        if let Some(owned) = owned_declaration_name(cx, RefKind::Effect, name) {
            return Ok(ConPath { segments: vec![owned] });
        }
    }
    if sc.source { return Ok(path.clone()); }
    if sc.capture { return Ok(capture_con(path, RefKind::Effect, sc, cx)); }
    let reference = ref_of_path(RefKind::Effect, &path.segments, path.span());
    if let Some((module, member)) = (cx.resolve)(&reference) {
        let mut out = path.clone();
        *out.segments.last_mut().unwrap() = Name::resolved(name.text.clone(), name.span, RefKind::Effect, module, member);
        return Ok(out);
    }
    let symbolic = GlobalScope::new("<quoted-effect>");
    let mut out = path.clone();
    *out.segments.last_mut().unwrap() = name.in_global_scope(&symbolic, RefKind::Effect,
        path.segments.iter().map(|segment| segment.text.clone()).collect());
    Ok(out)
}

#[crate::grows_stack]
fn hyg_effect_row(row: &EffectRow, cx: &mut HygCx, sc: &mut HygScope) -> Result<EffectRow> {
    let mut label_tys = Vec::with_capacity(row.label_tys.len());
    for ty in &row.label_tys {
        label_tys.push(ty.as_ref().map(|t| hyg_type_scoped(t, cx, sc)).transpose()?);
    }
    let labels = row
        .labels
        .iter()
        .map(|(label, arguments)| {
            let hlabel = hyg_effect_path(label, cx, sc)?;
            let hargs = arguments
                .iter()
                .map(|name| {
                    if name.local_binding().is_none()
                        && name.scoped_reference().is_none()
                        && name.resolved_binding().is_none()
                    {
                        if let Some(fresh) = sc.lookup_type(&name.text) {
                            return Name::new(fresh, name.span);
                        }
                    }
                    name.clone()
                })
                .collect();
            Ok((hlabel, hargs))
        })
        .collect::<Result<_>>()?;
    let tails = row.tails.iter().map(|name| {
        if name.local_binding().is_none()
            && name.scoped_reference().is_none()
            && name.resolved_binding().is_none()
        {
            if let Some(fresh) = sc.lookup_type(&name.text) {
                return Name::new(fresh, name.span);
            }
        }
        name.clone()
    }).collect();
    Ok(EffectRow {
        labels,
        label_tys,
        tails,
        span: row.span,
    })
}

#[crate::grows_stack]
fn hyg_type_scoped(t: &Type, cx: &mut HygCx, sc: &mut HygScope) -> Result<Type> {
    Ok(match t {
        Type::Named(app, span) => {
            let mut app = app.clone();
            if let Type::Con(head, _) = hyg_type_scoped(&Type::Con(app.head.clone(), *span), cx, sc)? {
                app.head = head;
            }
            for (_, arg) in &mut app.fields { *arg = hyg_type_scoped(arg, cx, sc)?; }
            Type::Named(app, *span)
        }
        Type::Elaborated(_, _) | Type::IndexOperand(..) => t.clone(),
        Type::IndexAnnotated(value, annotation, span) => Type::IndexAnnotated(
            Box::new(hyg_type_scoped(value, cx, sc)?), Box::new(hyg_type_scoped(annotation, cx, sc)?), *span),
        Type::Con(path, s) => {
            if path.segments.len() == 1 && path.segments[0].local_binding().is_none()
                && path.segments[0].scoped_reference().is_none() && path.segments[0].resolved_binding().is_none() && path.segments[0].declaration_binding().is_none()
            {
                if let Some(fresh) = sc.lookup_type(&path.segments[0].text) {
                    return Ok(Type::Con(ConPath { segments: vec![Name::new(fresh, path.segments[0].span)] }, *s));
                }
            }
            let own = sc.capture && path.segments.len() == 1
                && cx.own_types.contains(&path.segments[0].text)
                && path.segments[0].local_binding().is_none()
                && path.segments[0].scoped_reference().is_none()
                && path.segments[0].resolved_binding().is_none();
            Type::Con(if own { path.clone() } else if sc.capture { capture_con(path, RefKind::Type, sc, cx) } else { qualify_type_con(cx, path, *s)? }, *s)
        },
        Type::Var(n, s) => {
            if n.local_binding().is_none() && n.scoped_reference().is_none() && n.resolved_binding().is_none() && n.declaration_binding().is_none() {
                if let Some(f) = sc.lookup_type(&n.text) {
                    return Ok(Type::Var(Name::new(f, n.span), *s));
                }
            }
            let mut name = sc.lookup_value(n).map(|new| {
                if !sc.capture && n.local_binding().is_none()
                    && !new.local_binding().is_some_and(|binding| sc.index_lambdas.contains(binding)) {
                    // Existing index elaboration consumes alpha-renamed names;
                    // explicit captured handles must keep their identity.
                    Name::new(new.text.clone(), n.span)
                } else { new.clone() }
            }).unwrap_or_else(|| n.clone());
            name.span = n.span;
            if sc.capture {
                name = capture_value(&VarPath { quals: Vec::new(), name }, sc, cx).name;
            } else if name.local_binding().is_none() && name.scoped_reference().is_none()
                && name.resolved_binding().is_none()
                && !cx.own_values.contains(&name.text)
                && !matches!(name.text.as_str(), "+" | "-" | "*" | "length" | "toNat")
            {
                // A free lowercase name in a type is an index value or
                // helper. Bind it at quotation construction, just as a free
                // ordinary value; do not defer lookup to the insertion site.
                name = qualify_value(cx, &VarPath { quals: Vec::new(), name }, *s)?.name;
            }
            Type::Var(name, *s)
        },
        Type::App(a, b, s) => {
            Type::App(Box::new(hyg_type(a, cx, sc)?), Box::new(hyg_type(b, cx, sc)?), *s)
        }
        Type::Comp(r, a, s) => Type::Comp(hyg_effect_row(r, cx, sc)?, Box::new(hyg_type(a, cx, sc)?), *s),
        Type::Via(a, inst, s) => Type::Via(Box::new(hyg_type(a, cx, sc)?), inst.clone(), *s),
        Type::Proj(a, field, s) => Type::Proj(Box::new(hyg_type(a, cx, sc)?), field.clone(), *s),
        Type::Lam(n, b, s) => {
            let binder = fresh_value_name(cx, sc, n);
            sc.bind_value(n, &binder);
            sc.index_lambdas.push(binder.local_binding().expect("fresh index binding").clone());
            let body = hyg_type(b, cx, sc)?;
            Type::Lam(binder, Box::new(body), *s)
        }
        Type::Fun { arg, mult, res, span } => Type::Fun {
            arg: Box::new(hyg_type(arg, cx, sc)?),
            mult: mult.clone(),
            res: Box::new(hyg_type(res, cx, sc)?),
            span: *span,
        },
        Type::Forall(binders, body, s) => {
            let mut binders = binders.clone();
            for b in &mut binders {
                if let Some(ann) = &b.ann {
                    b.ann = Some(hyg_type(ann, cx, sc)?);
                }
                let f = fresh_name(cx, &b.name.text);
                sc.types.push((b.name.text.clone(), f.clone()));
                b.name = Name::new(f, b.name.span);
            }
            let body = hyg_type(body, cx, sc)?;
            for _ in &binders {
                sc.types.pop();
            }
            Type::Forall(binders, Box::new(body), *s)
        }
        Type::Constraint(cs, body, s) => {
            let renamed_body = hyg_type(body, cx, sc)?;
            let mut predicates = sc.clone();
            using_telescope_scope(body, &renamed_body, &mut predicates);
            let mut out = Vec::new();
            for c in cs {
                out.push(match c.clone() {
                    Oblig::Class(mut c) => {
                        c.class = if sc.capture {
                            capture_con(&c.class, RefKind::Type, sc, cx)
                        } else {
                            qualify_type_con(cx, &c.class, c.span)?
                        };
                        for a in &mut c.args {
                            *a = hyg_type(a, cx, &mut predicates)?;
                        }
                        Oblig::Class(c)
                    }
                    Oblig::Pred(t) => Oblig::Pred(hyg_type(&t, cx, &mut predicates)?),
                    Oblig::Preserves { method, pred, span } => Oblig::Preserves {
                        method,
                        pred: hyg_type(&pred, cx, &mut predicates)?,
                        span,
                    },
                    Oblig::Splice(tm, span) => Oblig::Splice(Box::new(hyg_term(&tm, cx, sc)?), span),
                });
            }
            Type::Constraint(out, Box::new(renamed_body), *s)
        }
        Type::SpliceConstraint(tm, body, s) => Type::SpliceConstraint(
            Box::new(hyg_term(tm, cx, sc)?),
            Box::new(hyg_type(body, cx, sc)?),
            *s,
        ),
        Type::Splice(tm, s) => Type::Splice(Box::new(hyg_term(tm, cx, sc)?), *s),
        Type::DepFun(n, a, mult, b, s) => {
            let a = hyg_type(a, cx, sc)?;
            let f = fresh_name(cx, &n.text);
            sc.types.push((n.text.clone(), f.clone()));
            let b = hyg_type(b, cx, sc)?;
            sc.types.pop();
            Type::DepFun(Name::new(f, n.span), Box::new(a), mult.clone(), Box::new(b), *s)
        }
        Type::Refine { binder, base, pred, span } => {
            let base = hyg_type(base, cx, sc)?;
            let f = fresh_name(cx, &binder.text);
            sc.types.push((binder.text.clone(), f.clone()));
            let pred = hyg_type(pred, cx, sc)?;
            sc.types.pop();
            Type::Refine {
                binder: Name::new(f, binder.span),
                base: Box::new(base),
                pred: Box::new(pred),
                span: *span,
            }
        }
        Type::Sigma(n, a, b, s) => {
            let a = hyg_type(a, cx, sc)?;
            let f = fresh_name(cx, &n.text);
            sc.types.push((n.text.clone(), f.clone()));
            let b = hyg_type(b, cx, sc)?;
            sc.types.pop();
            Type::Sigma(Name::new(f, n.span), Box::new(a), Box::new(b), *s)
        }
        Type::Exists(n, a, b, s) => {
            let a = hyg_type(a, cx, sc)?;
            let f = fresh_name(cx, &n.text);
            sc.types.push((n.text.clone(), f.clone()));
            let b = hyg_type(b, cx, sc)?;
            sc.types.pop();
            Type::Exists(Name::new(f, n.span), Box::new(a), Box::new(b), *s)
        }
        Type::Unit(s) => Type::Unit(*s),
        Type::Tuple(ts, s) => {
            let mut out = Vec::new();
            for x in ts {
                out.push(hyg_type(x, cx, sc)?);
            }
            Type::Tuple(out, *s)
        }
        Type::List(ts, s) => {
            let mut out = Vec::new();
            for x in ts {
                out.push(hyg_type(x, cx, sc)?);
            }
            Type::List(out, *s)
        }
        Type::Infix(ts, ops, s) => {
            let mut out = Vec::new();
            for x in ts {
                out.push(hyg_type(x, cx, sc)?);
            }
            Type::Infix(out, ops.clone(), *s)
        }
        Type::Num(v, s) => Type::Num(v.clone(), *s),
        Type::StrLit(v, s) => Type::StrLit(v.clone(), *s),
    })
}

#[crate::grows_stack]
pub(crate) fn pat_names(p: &Pat, names: &mut Vec<Name>) {
    match p {
        Pat::Var(n, _) => names.push(n.clone()),
        Pat::As(n, inner, _) => { names.push(n.clone()); pat_names(inner, names); }
        Pat::Con(_, pats, _) | Pat::Tuple(pats, _) | Pat::List(pats, _) => {
            for p in pats { pat_names(p, names); }
        }
        Pat::Cons(head, tail, _) => {
            pat_names(head, names);
            pat_names(tail, names);
        }
        Pat::Record { fields, .. } => {
            for field in fields {
                match field {
                    PatRecordField::Field(n, opt_p) => match opt_p {
                        Some(p) => pat_names(p, names),
                        None => names.push(n.clone()),
                    },
                    PatRecordField::Splice(..) => {}
                }
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn hyg_locals(decls: &[LocalDecl], recursive: bool, cx: &mut HygCx, sc: &mut HygScope) -> Result<Vec<LocalDecl>> {
    let mut signatures = Vec::new();
    for d in decls {
        if let LocalDecl::Sig { name, ty, span } = d {
            if signatures.iter().any(|(old, _, _): &(Name, Type, Span)| old.text == name.text) {
                return Err(Error::at(*span, format!("duplicate local signature for {}", name.text)));
            }
            signatures.push((name.clone(), hyg_type(ty, cx, sc)?, *span));
        }
    }
    let mut bindings = Vec::new();
    let mut defined = Vec::new();
    for d in decls {
        let mut names = Vec::new();
        match d {
            LocalDecl::Eq { name, .. } => names.push(name.clone()),
            LocalDecl::Bind { pat, .. } | LocalDecl::Lazy { pat, .. } => pat_names(pat, &mut names),
            _ => {}
        }
        let mut fresh = Vec::new();
        for name in names {
            if recursive && defined.contains(&name.text) {
                return Err(Error::at(name.span, format!("duplicate binding `{}` in the `letrec` group", name.text)));
            }
            defined.push(name.text.clone());
            let new = fresh_value_name(cx, sc, &name);
            fresh.push((name, new));
        }
        if recursive || matches!(d, LocalDecl::Lazy { .. }) {
            sc.values.extend(fresh.iter().cloned());
        }
        bindings.push(fresh);
    }
    let mut output = vec![Vec::new(); decls.len()];
    for (index, d) in decls.iter().enumerate() {
        let names = &bindings[index];
        // An annotation belongs to the binding, never to a separate fresh
        // identifier. Repeated strict shadowing still gets distinct binders.
        for (old, new) in names {
            if let Some((_, ty, span)) = signatures.iter().find(|(n, _, _)| n.text == old.text) {
                output[index].push(LocalDecl::Sig { name: { let mut n = new.clone(); n.span = *span; n }, ty: ty.clone(), span: *span });
            }
        }
        let renamed = match d {
            LocalDecl::Sig { .. } | LocalDecl::Lazy { .. } => continue,
            LocalDecl::Eq { name, pats, body, span } => {
                let mut inner = sc.clone();
                let pats = pats.iter().map(|p| hyg_pat(p, cx, &mut inner)).collect::<Result<Vec<_>>>()?;
                let body = hyg_term(body, cx, &mut inner)?;
                let new = names[0].1.clone();
                if !recursive { sc.bind_value(name, &new); }
                LocalDecl::Eq { name: new, pats, body, span: *span }
            }
            LocalDecl::Bind { pat, body, span } => {
                let body = hyg_term(body, cx, sc)?;
                let pat = hyg_pat_named(pat, cx, sc, names)?;
                LocalDecl::Bind { pat, body, span: *span }
            }
        };
        output[index].push(renamed);
    }
    // Memo bodies see the complete strict group and all memo cells, matching
    // elaboration. Their binders were allocated before any strict body.
    for (index, d) in decls.iter().enumerate() {
        if let LocalDecl::Lazy { pat, body, span } = d {
            let body = hyg_term(body, cx, sc)?;
            let mut inner = sc.clone();
            let pat = hyg_pat_named(pat, cx, &mut inner, &bindings[index])?;
            output[index].push(LocalDecl::Lazy { pat, body, span: *span });
        }
    }
    // Even an unused annotation is checked by the ordinary local checker.
    for (name, ty, span) in signatures {
        if !defined.contains(&name.text) {
            output.push(vec![LocalDecl::Sig { name: Name::new(fresh_name(cx, &name.text), name.span), ty, span }]);
        }
    }
    Ok(output.into_iter().flatten().collect())
}

#[crate::grows_stack]
fn hyg_alt(a: &Alt, cx: &mut HygCx, sc: &mut HygScope) -> Result<Alt> {
    sc.scoped(|sc| hyg_alt_scoped(a, cx, sc))
}

#[crate::grows_stack]
fn hyg_alt_scoped(a: &Alt, cx: &mut HygCx, sc: &mut HygScope) -> Result<Alt> {
    match a {
        Alt::Arm(arm) => {
            let pat = hyg_pat(&arm.pat, cx, sc)?;
            let guard = match &arm.guard {
                Some(g) => Some(hyg_term(g, cx, sc)?),
                None => None,
            };
            let body = hyg_term(&arm.body, cx, sc)?;
            Ok(Alt::Arm(AltArm {
                attrs: arm.attrs.clone(),
                pat,
                guard,
                guard_attrs: arm.guard_attrs.clone(),
                body,
                span: arm.span,
            }))
        }
        Alt::Splice(tm, span) => Ok(Alt::Splice(Box::new(hyg_term(tm, cx, sc)?), *span)),
    }
}

#[crate::grows_stack]
fn hyg_do_stmt(s: &DoStmt, cx: &mut HygCx, sc: &mut HygScope) -> Result<DoStmt> {
    Ok(match s {
        DoStmt::Bind { pat, term, fallible, span } => {
            let term = hyg_term(term, cx, sc)?;
            let pat = hyg_pat(pat, cx, sc)?;
            DoStmt::Bind { pat, term, fallible: *fallible, span: *span }
        }
        DoStmt::Using { pat, term, close, span } => DoStmt::Using {
            pat: hyg_pat(pat, cx, sc)?,
            term: hyg_term(term, cx, sc)?,
            close: match close { Some(close) => Some(hyg_term(close, cx, sc)?), None => None },
            span: *span,
        },
        DoStmt::Let { decls, span } => DoStmt::Let {
            decls: hyg_locals(decls, false, cx, sc)?,
            span: *span,
        },
        DoStmt::Expr { term, span } => DoStmt::Expr { term: hyg_term(term, cx, sc)?, span: *span },
        DoStmt::Splice { body, span } => DoStmt::Splice { body: hyg_term(body, cx, sc)?, span: *span },
    })
}

/// Alpha-rename one template term and qualify its free top-level names at
/// the definition site. `SpliceHole`s pass through: substituted syntax is
/// caller code and keeps its own binding relationships.
#[crate::grows_stack]
pub fn hyg_term(t: &Term, cx: &mut HygCx, sc: &mut HygScope) -> Result<Term> {
    // A term's lexical bindings never escape into its sibling expressions.
    // Restore stack lengths even on errors, without cloning an increasingly
    // large lexical environment at every node of a nested quotation.
    sc.scoped(|sc| hyg_term_scoped(t, cx, sc))
}

/// Resolve lexical references in captured source using the quotation walk's
/// binding rules. Freeze source globals without crossing a quotation's phase.
pub(crate) fn capture_term_in_declarations(
    t: &Term, values: &[Name], globals: Option<Arc<GlobalScope>>, declarations: &[(RefKind, Name)],
) -> Result<Term> {
    let resolve = |_: &RefSite| None;
    let mut spelling = |name: &str| name.to_string();
    let mut cx = HygCx { resolve: &resolve, fresh: &mut spelling, own_values: vec![], own_types: vec![], owned_declarations: declarations.to_vec() };
    let mut scope = HygScope::capture(values);
    scope.globals = globals;
    hyg_term(t, &mut cx, &mut scope)
}

pub(crate) fn capture_type_in_declaration_scope(
    t: &Type, values: &[Name], globals: Option<Arc<GlobalScope>>,
    own_types: &[String], preceding_fields: &[String], declarations: &[(RefKind, Name)],
) -> Result<Type> {
    let resolve = |_: &RefSite| None;
    let mut spelling = |name: &str| name.to_string();
    let mut cx = HygCx { resolve: &resolve, fresh: &mut spelling, own_values: vec![], own_types: own_types.to_vec(), owned_declarations: declarations.to_vec() };
    let mut scope = HygScope::capture(values);
    scope.globals = globals;
    // Field binders use the declaration telescope, like native quotations;
    // captured/resolved references are never selected by their spelling.
    scope.types.extend(preceding_fields.iter().map(|name| (name.clone(), name.clone())));
    hyg_type(t, &mut cx, &mut scope)
}

/// Record source macro scopes without rewriting unrelated source references
/// or stepping into a quotation's separate phase.
pub(crate) fn scope_equation(eq: &Equation, values: &[Name], globals: Arc<GlobalScope>) -> Result<Equation> {
    let resolve = |_: &RefSite| None;
    let mut spelling = |name: &str| name.to_string();
    let mut cx = HygCx { resolve: &resolve, fresh: &mut spelling, own_values: vec![], own_types: vec![], owned_declarations: Vec::new() };
    let mut scope = HygScope::capture(values);
    scope.source = true;
    scope.globals = Some(globals);
    hyg_equation(eq, &mut cx, &mut scope)
}

fn capture_value(path: &VarPath, sc: &HygScope, cx: &HygCx) -> VarPath {
    if sc.source { return path.clone(); }
    if path.quals.is_empty() && path.name.local_binding().is_none()
        && path.name.resolved_binding().is_none() && path.name.scoped_reference().is_none()
        && path.name.declaration_binding().is_none()
    {
        if let Some(name) = owned_declaration_name(cx, RefKind::Value, &path.name) {
            return VarPath { quals: Vec::new(), name };
        }
    }
    let Some(scope) = &sc.globals else { return path.clone() };
    let mut out = path.clone();
    let mut parts: Vec<_> = path.quals.iter().map(|n| n.text.clone()).collect();
    parts.push(path.name.text.clone());
    out.name = path.name.in_global_scope(scope, RefKind::Value, parts);
    out
}

fn capture_con(path: &ConPath, kind: RefKind, sc: &HygScope, cx: &HygCx) -> ConPath {
    if sc.source { return path.clone(); }
    if let [source] = path.segments.as_slice() {
        if source.local_binding().is_none() && source.resolved_binding().is_none()
            && source.scoped_reference().is_none() && source.declaration_binding().is_none()
        {
            if let Some(name) = owned_declaration_name(cx, kind, source) {
                return ConPath { segments: vec![name] };
            }
        }
    }
    let Some(scope) = &sc.globals else { return path.clone() };
    let mut out = path.clone();
    if let Some(name) = out.segments.last_mut() {
        *name = name.in_global_scope(scope, kind, path.segments.iter().map(|n| n.text.clone()).collect());
    }
    out
}

fn scoped_tokens(args: &TokenTree, sc: &HygScope, cx: &HygCx) -> TokenTree {
    let mut out = args.clone();
    if out.globals.is_none() { out.globals = sc.globals.clone(); }
    if out.declarations.is_none() { out.declarations = Some(cx.owned_declarations.clone()); }
    out.lexical = Some(match &args.lexical {
        Some(names) => names.iter().map(|name| {
            let mut mapped = sc.lookup_value(name).cloned().unwrap_or_else(|| name.clone());
            mapped.text = name.text.clone();
            mapped.span = name.span;
            mapped
        }).collect(),
        None => {
            let mut names = Vec::new();
            for (old, new) in sc.values.iter().rev() {
                if names.iter().any(|n: &Name| n.text == old.text) { continue; }
                let mut name = new.clone();
                name.text = old.text.clone();
                names.push(name);
            }
            names
        }
    });
    out
}

#[crate::grows_stack]
fn hyg_optic_seg(seg: &OpticSeg, cx: &mut HygCx, sc: &mut HygScope) -> Result<OpticSeg> {
    Ok(match seg {
        OpticSeg::Ix(idx, s) => OpticSeg::Ix(Box::new(hyg_term(idx, cx, sc)?), *s),
        _ => seg.clone(),
    })
}

#[crate::grows_stack]
fn hyg_field_inits(fields: &[RecordFieldInit], cx: &mut HygCx, sc: &mut HygScope) -> Result<Vec<RecordFieldInit>> {
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        match f {
            RecordFieldInit::Field { path: fpath, value: fval, span } => {
                let mut path = Vec::with_capacity(fpath.len());
                for seg in fpath {
                    path.push(hyg_optic_seg(seg, cx, sc)?);
                }
                let value = match fval {
                    Some(v) => Some(hyg_term(v, cx, sc)?),
                    None => None,
                };
                out.push(RecordFieldInit::Field { path, value, span: *span });
            }
            RecordFieldInit::Splice(tm, span) => {
                out.push(RecordFieldInit::Splice(Box::new(hyg_term(tm, cx, sc)?), *span));
            }
        }
    }
    Ok(out)
}

#[crate::grows_stack]
fn hyg_inst_decl(i: &InstDecl, cx: &mut HygCx, sc: &mut HygScope) -> Result<InstDecl> {
    let mut i = i.clone();
    let pushed = i.forall_binders.len();
    for b in &mut i.forall_binders {
        if let Some(ann) = &b.ann {
            b.ann = Some(hyg_type(ann, cx, sc)?);
        }
        let f = fresh_name(cx, &b.name.text);
        sc.types.push((b.name.text.clone(), f.clone()));
        b.name = Name::new(f, b.name.span);
    }
    // The type variables an instance head names without a `forall` are the
    // instance's own parameters, bound for its context, head and method
    // signatures as written.
    let mut implicit = Vec::new();
    instance_head_vars(&i.target, &mut implicit);
    implicit.retain(|v| sc.lookup_type(v).is_none());
    let implicit_count = implicit.len();
    sc.types.extend(implicit.into_iter().map(|v| (v.clone(), v)));
    let mut out_ctx = Vec::with_capacity(i.ctx.len());
    for c in &i.ctx {
        out_ctx.push(match c.clone() {
            Oblig::Class(mut cl) => {
                cl.class = if sc.capture {
                    capture_con(&cl.class, RefKind::Type, sc, cx)
                } else {
                    qualify_type_con(cx, &cl.class, cl.span)?
                };
                for a in &mut cl.args {
                    *a = hyg_type(a, cx, sc)?;
                }
                Oblig::Class(cl)
            }
            Oblig::Pred(t) => Oblig::Pred(hyg_type(&t, cx, sc)?),
            Oblig::Preserves { method, pred, span } => Oblig::Preserves {
                method,
                pred: hyg_type(&pred, cx, sc)?,
                span,
            },
            Oblig::Splice(tm, span) => Oblig::Splice(Box::new(hyg_term(&tm, cx, sc)?), span),
        });
    }
    i.ctx = out_ctx;
    i.target = hyg_type(&i.target, cx, sc)?;
    let mut methods = Vec::new();
    for m in &i.methods {
        methods.push(hyg_equation(m, cx, sc)?);
    }
    i.methods = methods;
    for (_, t) in &mut i.method_sigs {
        *t = hyg_type(t, cx, sc)?;
    }
    sc.types.truncate(sc.types.len() - implicit_count);
    for _ in 0..pushed {
        sc.types.pop();
    }
    Ok(i)
}

/// The type variables written in an instance head, once each, in order.
#[crate::grows_stack]
fn instance_head_vars(t: &Type, out: &mut Vec<String>) {
    match t {
        Type::Var(n, _) => {
            if !out.contains(&n.text) {
                out.push(n.text.clone());
            }
        }
        Type::App(a, b, _) => {
            instance_head_vars(a, out);
            instance_head_vars(b, out);
        }
        Type::Fun { arg, res, .. } => {
            instance_head_vars(arg, out);
            instance_head_vars(res, out);
        }
        Type::Tuple(ts, _) | Type::List(ts, _) => {
            for t in ts {
                instance_head_vars(t, out);
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn hyg_term_scoped(t: &Term, cx: &mut HygCx, sc: &mut HygScope) -> Result<Term> {
    Ok(match t {
        Term::Var(p) => {
            if sc.source { return Ok(t.clone()); }
            if p.quals.is_empty() {
                if let Some(f) = sc.lookup_value(&p.name) {
                    let mut name = f.clone();
                    name.span = p.name.span;
                    return Ok(Term::Var(VarPath { quals: Vec::new(), name }));
                }
            }
            Term::Var(if sc.capture { capture_value(p, sc, cx) } else { qualify_value(cx, p, p.span())? })
        }
        Term::Con(p) => Term::Con(if sc.capture { capture_con(p, RefKind::Value, sc, cx) } else { qualify_con(cx, p, p.span())? }),
        Term::Int(v, s) => Term::Int(v.clone(), *s),
        Term::Float(v, s) => Term::Float(v.clone(), *s),
        Term::Str(v, s) => Term::Str(v.clone(), *s),
        Term::Bytes(v, s) => Term::Bytes(v.clone(), *s),
        Term::Char(v, s) => Term::Char(v.clone(), *s),
        Term::Sym(v, s) => Term::Sym(v.clone(), *s),
        Term::Unit(s) => Term::Unit(*s),
        Term::Hole(s) => Term::Hole(*s),
        Term::SpliceHole { kind, idx, span } => Term::SpliceHole { kind: *kind, idx: *idx, span: *span },
        Term::SeqOp(k, s) => Term::SeqOp(*k, *s),
        Term::App(f, args, s) => {
            let f = hyg_term(f, cx, sc)?;
            let mut out = Vec::new();
            for a in args {
                out.push(hyg_term(a, cx, sc)?);
            }
            Term::App(Box::new(f), out, *s)
        }
        Term::Lam(pats, body, s) => {
            let mut new_pats = Vec::new();
            for p in pats {
                new_pats.push(hyg_pat(p, cx, sc)?);
            }
            let body = hyg_term(body, cx, sc)?;
            Term::Lam(new_pats, Box::new(body), *s)
        }
        Term::Let(decls, body, s) | Term::Letrec(decls, body, s) => {
            let rec = matches!(t, Term::Letrec(..));
            let new_decls = hyg_locals(decls, rec, cx, sc)?;
            let body = hyg_term(body, cx, sc)?;
            if rec {
                Term::Letrec(new_decls, Box::new(body), *s)
            } else {
                Term::Let(new_decls, Box::new(body), *s)
            }
        }
        Term::If { cond, then, els, cond_attrs, then_attrs, else_attrs, span } => Term::If {
            cond: Box::new(hyg_term(cond, cx, sc)?),
            then: Box::new(hyg_term(then, cx, sc)?),
            els: Box::new(hyg_term(els, cx, sc)?),
            cond_attrs: cond_attrs.clone(),
            then_attrs: then_attrs.clone(),
            else_attrs: else_attrs.clone(),
            span: *span,
        },
        Term::Case(scrut, alts, s) => {
            let scrut = hyg_term(scrut, cx, sc)?;
            let mut out = Vec::new();
            for a in alts {
                out.push(hyg_alt(a, cx, sc)?);
            }
            Term::Case(Box::new(scrut), out, *s)
        }
        Term::Ann(e, ty, s) => Term::Ann(Box::new(hyg_term(e, cx, sc)?), Box::new(hyg_type(ty, cx, sc)?), *s),
        Term::Forget { atoms, value, span } => Term::Forget {
            atoms: atoms
                .iter()
                .map(|t| hyg_type(t, cx, sc))
                .collect::<Result<Vec<_>>>()?,
            value: Box::new(hyg_term(value, cx, sc)?),
            span: *span,
        },
        Term::Narrow { value, target, witness, span } => Term::Narrow {
            value: Box::new(hyg_term(value, cx, sc)?),
            target: Box::new(hyg_type(target, cx, sc)?),
            witness: Box::new(hyg_term(witness, cx, sc)?),
            span: *span,
        },
        Term::Infix(ts, ops, s) => {
            let mut out = Vec::new();
            for x in ts {
                out.push(hyg_term(x, cx, sc)?);
            }
            Term::Infix(out, ops.clone(), *s)
        }
        Term::Neg(e, s) => Term::Neg(Box::new(hyg_term(e, cx, sc)?), *s),
        Term::Tuple(ts, s) => {
            let mut out = Vec::new();
            for x in ts {
                out.push(hyg_term(x, cx, sc)?);
            }
            Term::Tuple(out, *s)
        }
        Term::List(ts, s) => {
            let mut out = Vec::new();
            for x in ts {
                out.push(hyg_term(x, cx, sc)?);
            }
            Term::List(out, *s)
        }
        Term::Map(kvs, s) => {
            let mut out = Vec::new();
            for (k, v) in kvs {
                out.push((hyg_term(k, cx, sc)?, hyg_term(v, cx, sc)?));
            }
            Term::Map(out, *s)
        }
        Term::Range(start, step, end, s) => Term::Range(
            Box::new(hyg_term(start, cx, sc)?),
            match step {
                Some(x) => Some(Box::new(hyg_term(x, cx, sc)?)),
                None => None,
            },
            Box::new(hyg_term(end, cx, sc)?),
            *s,
        ),
        Term::Proj(e, n, s) => Term::Proj(Box::new(hyg_term(e, cx, sc)?), n.clone(), *s),
        Term::ProjSplice { base, field_expr, span } => Term::ProjSplice {
            base: Box::new(hyg_term(base, cx, sc)?),
            field_expr: Box::new(hyg_term(field_expr, cx, sc)?),
            span: *span,
        },
        Term::Optic(segs, s) => {
            let mut out = Vec::with_capacity(segs.len());
            for seg in segs {
                out.push(hyg_optic_seg(seg, cx, sc)?);
            }
            Term::Optic(out, *s)
        }
        Term::Record { con, spread, fields, span } => {
            let con = con.as_ref().map(|p| {
                if sc.capture { Ok(capture_con(p, RefKind::Value, sc, cx)) } else { qualify_con(cx, p, *span) }
            }).transpose()?;
            let spread = spread.as_ref().map(|s| hyg_term(s, cx, sc).map(Box::new)).transpose()?;
            let fields = hyg_field_inits(fields, cx, sc)?;
            Term::Record { con, spread, fields, span: *span }
        }
        Term::Do { provider, stmts, span } => {
            let provider = provider.as_ref().map(|p| {
                if sc.capture { Ok(capture_con(p, RefKind::Type, sc, cx)) } else { qualify_type_con(cx, p, *span) }
            }).transpose()?;
            let mut out = Vec::new();
            for x in stmts {
                out.push(hyg_do_stmt(x, cx, sc)?);
            }
            Term::Do { provider, stmts: out, span: *span }
        }
        Term::Handle(e, h, s) => Term::Handle(
            Box::new(hyg_term(e, cx, sc)?),
            Box::new(hyg_term(h, cx, sc)?),
            *s,
        ),
        Term::TryCatch { body, arms, span } => {
            let body = hyg_term(body, cx, sc)?;
            let mut out = Vec::with_capacity(arms.len());
            for arm in arms {
                let mut arm_scope = sc.clone();
                let error_ty = match &arm.error_ty {
                    Some(ty) => Some(hyg_type(ty, cx, &mut arm_scope)?),
                    None => None,
                };
                let pat = hyg_pat(&arm.pat, cx, &mut arm_scope)?;
                let guard = match &arm.guard {
                    Some(g) => Some(hyg_term(g, cx, &mut arm_scope)?),
                    None => None,
                };
                let trace = match &arm.trace {
                    Some(n) => {
                        let f = fresh_value_name(cx, &mut arm_scope, n);
                        arm_scope.bind_value(n, &f);
                        Some(f)
                    }
                    None => None,
                };
                let body = hyg_term(&arm.body, cx, &mut arm_scope)?;
                out.push(CatchArm { error_ty, pat, guard, trace, body, span: arm.span });
            }
            Term::TryCatch { body: Box::new(body), arms: out, span: *span }
        }
        Term::Handler(h) => {
            let mut h = (**h).clone();
            h.effect = hyg_effect_path(&h.effect, cx, sc)?;
            h.type_arg = h.type_arg.as_ref().map(|t| hyg_type(t, cx, sc)).transpose()?;
            if let Some((pat, body)) = &h.ret_clause {
                let mut ret_scope = sc.clone();
                let new_pat = hyg_pat(pat, cx, &mut ret_scope)?;
                let new_body = hyg_term(body, cx, &mut ret_scope)?;
                h.ret_clause = Some((new_pat, new_body));
            }
            let mut clauses = Vec::new();
            for c in &h.clauses {
                let mut clause_scope = sc.clone();
                let sc = &mut clause_scope;
                let mut c = c.clone();
                if c.op.local_binding().is_none() && c.op.declaration_binding().is_none()
                    && c.op.resolved_binding().is_none() && c.op.scoped_reference().is_none() {
                    if let Some(owned) = owned_declaration_name(cx, RefKind::Value, &c.op) { c.op = owned; }
                }
                let mut pats = Vec::new();
                for p in &c.pats {
                    pats.push(hyg_pat(p, cx, sc)?);
                }
                c.pats = pats;
                if let Some(r) = &c.resume {
                    let f = fresh_value_name(cx, sc, r);
                    sc.bind_value(r, &f);
                    c.resume = Some(f);
                }
                c.body = hyg_term(&c.body, cx, sc)?;
                if c.resume.is_some() {
                    sc.values.pop();
                }
                clauses.push(c);
            }
            h.clauses = clauses;
            Term::Handler(Box::new(h))
        }
        Term::With { name, value, body, span } => {
            let value = hyg_term(value, cx, sc)?;
            let f = fresh_value_name(cx, sc, name);
            sc.bind_value(name, &f);
            let globals = sc.globals.clone();
            if let (Some(scope), Some(binding)) = (&globals, f.local_binding()) {
                let mut dictionaries = scope.dictionary_bindings().unwrap_or_default().to_vec();
                dictionaries.push(binding.clone());
                sc.globals = Some(Arc::new((**scope).clone().with_dictionary_bindings(dictionaries)));
            }
            let body = hyg_term(body, cx, sc)?;
            sc.globals = globals;
            sc.values.pop();
            Term::With {
                name: f,
                value: Box::new(value),
                body: Box::new(body),
                span: *span,
            }
        }
        Term::WithRepr { ty, inst, body, span } => Term::WithRepr {
            ty: Box::new(hyg_type(ty, cx, sc)?),
            inst: inst.clone(),
            body: Box::new(hyg_term(body, cx, sc)?),
            span: *span,
        },
        Term::TypeApp(head, arg, span) => Term::TypeApp(
            Box::new(hyg_term(head, cx, sc)?),
            match arg {
                TypeArg::Ty(ty) => TypeArg::Ty(hyg_type(ty, cx, sc)?),
                TypeArg::Wild(s) => TypeArg::Wild(*s),
            },
            *span,
        ),
        Term::CapApply { head, supplies, span } => {
            let head = hyg_term(head, cx, sc)?;
            let mut out = Vec::new();
            for (n, v) in supplies {
                let nv = match v {
                    CapSupplyVal::Term(e) => CapSupplyVal::Term(hyg_term(e, cx, sc)?),
                    CapSupplyVal::Type(ty) => CapSupplyVal::Type(hyg_type(ty, cx, sc)?),
                    CapSupplyVal::Both(e, ty) => CapSupplyVal::Both(hyg_term(e, cx, sc)?, hyg_type(ty, cx, sc)?),
                };
                out.push((n.clone(), nv));
            }
            Term::CapApply { head: Box::new(head), supplies: out, span: *span }
        }
        Term::CpsWrap(e, s) => Term::CpsWrap(Box::new(hyg_term(e, cx, sc)?), *s),
        Term::Quote { .. } | Term::QuoteBlock { .. } | Term::Splice { .. } if sc.capture => t.clone(),
        Term::Quote { body, span } => Term::Quote {
            body: Box::new(hyg_term(body, cx, sc)?),
            span: *span,
        },
        Term::QuoteBlock { kind, body, span } => {
            let body = match body {
                QuoteBody::Decls(decls) => {
                    let mut decls = decls.clone();
                    let owned = crate::syntax::declarations::bind_group(&mut decls);
                    let saved = (cx.own_values.len(), cx.own_types.len(), cx.owned_declarations.len());
                    for (k, name) in &owned {
                        match k {
                            RefKind::Value => cx.own_values.push(name.text.clone()),
                            RefKind::Type => cx.own_types.push(name.text.clone()),
                            RefKind::Effect => {},
                        }
                    }
                    cx.owned_declarations.extend(owned);
                    let result = decls.iter().map(|decl| hyg_decl(decl, cx, sc)).collect::<Result<Vec<_>>>();
                    cx.own_values.truncate(saved.0);
                    cx.own_types.truncate(saved.1);
                    cx.owned_declarations.truncate(saved.2);
                    QuoteBody::Decls(result?)
                }
                QuoteBody::Type(ty) => QuoteBody::Type(Box::new(hyg_type(ty, cx, sc)?)),
                QuoteBody::Instance(inst) => QuoteBody::Instance(Box::new(hyg_inst_decl(inst, cx, sc)?)),
                QuoteBody::Value(tm) => QuoteBody::Value(Box::new(hyg_term(tm, cx, sc)?)),
            };
            Term::QuoteBlock { kind: *kind, body, span: *span }
        }
        Term::TableQuery { table, kind, span } => {
            let mut table = table.clone();
            table.path = if sc.capture { capture_con(&table.path, RefKind::Type, sc, cx) } else { qualify_type_con(cx, &table.path, table.span)? };
            let kind = match kind {
                TableQueryKind::Keyed(fields) => TableQueryKind::Keyed(hyg_field_inits(fields, cx, sc)?),
                TableQueryKind::LatticeIndex(keys) => {
                    let mut out = Vec::with_capacity(keys.len());
                    for k in keys { out.push(hyg_term(k, cx, sc)?); }
                    TableQueryKind::LatticeIndex(out)
                }
            };
            Term::TableQuery { table, kind, span: *span }
        }
        Term::Splice { kind, body, span } => Term::Splice {
            kind: *kind,
            body: Box::new(hyg_term(body, cx, sc)?),
            span: *span,
        },
        Term::MacroCall { path, args, span } => {
            let path = if sc.capture { capture_value(path, sc, cx) } else { qualify_value(cx, path, *span)? };
            Term::MacroCall { path: Box::new(path), args: Box::new(scoped_tokens(args, sc, cx)), span: *span }
        }
    })
}

#[crate::grows_stack]
fn hyg_equation(eq: &Equation, cx: &mut HygCx, sc: &mut HygScope) -> Result<Equation> {
    sc.scoped(|sc| hyg_equation_scoped(eq, cx, sc))
}

#[crate::grows_stack]
fn hyg_equation_scoped(eq: &Equation, cx: &mut HygCx, sc: &mut HygScope) -> Result<Equation> {
    // The equation's own name is a generated declaration's chosen name:
    // it stays as written and binds at the insertion site.
    let mut pats = Vec::new();
    for p in &eq.pats {
        pats.push(hyg_pat(p, cx, sc)?);
    }
    let locals = hyg_locals(&eq.locals, false, cx, sc)?;
    let guard = eq.guard.as_ref().map(|term| hyg_term(term, cx, sc)).transpose()?;
    let body = hyg_term(&eq.body, cx, sc)?;
    Ok(Equation {
        attrs: eq.attrs.clone(),
        name: eq.name.clone(),
        pats,
        guard,
        body,
        locals,
        span: eq.span,
    })
}

/// Alpha-rename and definition-site qualify one template declaration.
#[crate::grows_stack]
pub fn hyg_decl(d: &Decl, cx: &mut HygCx, sc: &mut HygScope) -> Result<Decl> {
    sc.scoped(|sc| hyg_decl_scoped(d, cx, sc))
}

#[crate::grows_stack]
fn hyg_field_decls(fields: &[FieldDecl], cx: &mut HygCx, sc: &mut HygScope) -> Result<Vec<FieldDecl>> {
    let mut out = Vec::with_capacity(fields.len());
    for fd in fields {
        match fd {
            FieldDecl::Field(f) => {
                let mut f = f.clone();
                f.ty = hyg_type(&f.ty, cx, sc)?;
                sc.types.push((f.name.text.clone(), f.name.text.clone()));
                out.push(FieldDecl::Field(f));
            }
            FieldDecl::Splice(tm, s) => {
                out.push(FieldDecl::Splice(Box::new(hyg_term(tm, cx, sc)?), *s));
            }
        }
    }
    Ok(out)
}

#[crate::grows_stack]
fn hyg_deriving(deriving: &[DerivingItem], cx: &mut HygCx, sc: &mut HygScope) -> Result<Vec<DerivingItem>> {
    let mut out = Vec::with_capacity(deriving.len());
    for d in deriving {
        let mut d = d.clone();
        if let Some(strat) = &d.strategy {
            d.strategy = Some(hyg_term(strat, cx, sc)?);
        }
        out.push(d);
    }
    Ok(out)
}

#[crate::grows_stack]
fn hyg_decl_scoped(d: &Decl, cx: &mut HygCx, sc: &mut HygScope) -> Result<Decl> {
    Ok(match d {
        Decl::Import(i) => Decl::Import(i.clone()),
        Decl::Export(e) => {
            let mut export = e.clone();
            for item in &mut export.items {
                let (name, kinds) = match item {
                    ExportItem::Name(name) => (name, [RefKind::Type, RefKind::Value, RefKind::Effect]),
                    // A `(..)` item names a type, so its own declaration is
                    // the type's; a member item's last segment is a value.
                    ExportItem::Full(path) => match path.segments.last_mut() {
                        Some(name) => (name, [RefKind::Type, RefKind::Value, RefKind::Effect]),
                        None => continue,
                    },
                    _ => continue,
                };
                if name.declaration_binding().is_none() && name.resolved_binding().is_none()
                    && name.scoped_reference().is_none() && name.local_binding().is_none()
                {
                    let [first, second, third] = kinds;
                    if let Some(owned) = owned_declaration_name(cx, first, name)
                        .or_else(|| owned_declaration_name(cx, second, name))
                        .or_else(|| owned_declaration_name(cx, third, name)) { *name = owned; }
                }
            }
            Decl::Export(export)
        }
        Decl::Module(m) => {
            let mut m = (**m).clone();
            for p in &mut m.params {
                p.ty = hyg_type(&p.ty, cx, sc)?;
            }
            let mut decls = Vec::with_capacity(m.decls.len());
            for sub in &m.decls {
                decls.push(hyg_decl(sub, cx, sc)?);
            }
            m.decls = decls;
            Decl::Module(Box::new(m))
        }
        Decl::Fixity(f) => {
            let mut fixity = f.clone();
            for name in &mut fixity.ops {
                if name.declaration_binding().is_none() && name.resolved_binding().is_none()
                    && name.scoped_reference().is_none() && name.local_binding().is_none()
                {
                    if let Some(owned) = owned_declaration_name(cx, RefKind::Value, name) { *name = owned; }
                }
            }
            Decl::Fixity(fixity)
        }
        Decl::OpaqueType(o) => {
            let mut o = o.clone();
            for binder in &mut o.params {
                if let Some(annotation) = &binder.ann {
                    binder.ann = Some(hyg_type(annotation, cx, sc)?);
                }
                let fresh = fresh_name(cx, &binder.name.text);
                sc.types.push((binder.name.text.clone(), fresh.clone()));
                binder.name = Name::new(fresh, binder.name.span);
            }
            o.kind = hyg_type(&o.kind, cx, sc)?;
            Decl::OpaqueType(o)
        }
        Decl::Foreign(f) => {
            let mut f = f.clone();
            f.ty = hyg_type(&f.ty, cx, sc)?;
            Decl::Foreign(f)
        }
        Decl::Static(st) => {
            let mut st = st.clone();
            st.ty = hyg_type(&st.ty, cx, sc)?;
            Decl::Static(st)
        }
        Decl::Attributed { attrs, inner } => Decl::Attributed {
            attrs: attrs.clone(),
            inner: Box::new(hyg_decl(inner, cx, sc)?),
        },
        Decl::Machine(m) => {
            let mut m = m.clone();
            m.init = hyg_term(&m.init, cx, sc)?;
            if let Some(obs) = &m.observe {
                m.observe = Some(hyg_term(obs, cx, sc)?);
            }
            Decl::Machine(m)
        }
        Decl::Signature(s) => {
            let mut s = s.clone();
            let mut methods = Vec::new();
            for (n, ty) in &s.methods {
                let ty = hyg_type(ty, cx, sc)?;
                let f = Name::new(fresh_name(cx, &n.text), n.span);
                sc.bind_value(n, &f);
                methods.push((f, ty));
            }
            s.methods = methods;
            let mut defaults = Vec::new();
            for eq in &s.defaults {
                let mut eq = hyg_equation(eq, cx, sc)?;
                if let Some(f) = sc.lookup_value(&eq.name) {
                    let mut name = f.clone();
                    name.span = eq.name.span;
                    eq.name = name;
                }
                defaults.push(eq);
            }
            s.defaults = defaults;
            let mut laws = Vec::new();
            for (n, ty) in &s.laws {
                let ty = hyg_type(ty, cx, sc)?;
                let f = Name::new(fresh_name(cx, &n.text), n.span);
                sc.bind_value(n, &f);
                laws.push((f, ty));
            }
            s.laws = laws;
            Decl::Signature(s)
        }
        Decl::Prim(p) => {
            let mut p = p.clone();
            p.ty = hyg_type(&p.ty, cx, sc)?;
            if let Some(s) = &p.spec {
                p.spec = Some(hyg_term(s, cx, sc)?);
            }
            for b in &mut p.bodies {
                b.when = b
                    .when
                    .iter()
                    .map(|w| hyg_term(w, cx, sc))
                    .collect::<Result<Vec<_>>>()?;
                if let Some(j) = &b.justify {
                    b.justify = Some(hyg_term(j, cx, sc)?);
                }
                for u in &mut b.uses {
                    u.ty = hyg_type(&u.ty, cx, sc)?;
                }
            }
            Decl::Prim(p)
        }
        Decl::Instance(i) => Decl::Instance(hyg_inst_decl(i, cx, sc)?),
        Decl::Resolve(r) => Decl::Resolve(r.clone()),
        Decl::Data(data) => {
            let mut data = data.clone();
            let type_start = sc.types.len();
            let mut params = Vec::new();
            for b in &data.params {
                let mut b = b.clone();
                if let Some(ann) = &b.ann {
                    b.ann = Some(hyg_type(ann, cx, sc)?);
                }
                let f = fresh_name(cx, &b.name.text);
                sc.types.push((b.name.text.clone(), f.clone()));
                b.name = Name::new(f, b.name.span);
                params.push(b);
            }
            if let Some(k) = &data.kind {
                data.kind = Some(hyg_type(k, cx, sc)?);
            }
            data.body = match &data.body {
                DataBody::Ctors(cs) => {
                    let mut ctors = Vec::new();
                    for c in cs {
                        let mut c = c.clone();
                        c.ty = hyg_type(&c.ty, cx, sc)?;
                        ctors.push(c);
                    }
                    DataBody::Ctors(ctors)
                }
                DataBody::Record { ctor, fields } => DataBody::Record {
                    ctor: ctor.clone(),
                    fields: hyg_field_decls(fields, cx, sc)?,
                },
            };
            data.deriving = hyg_deriving(&data.deriving, cx, sc)?;
            sc.types.truncate(type_start);
            data.params = params;
            Decl::Data(data)
        }
        Decl::Codata(r) => {
            let mut r = r.clone();
            let type_start = sc.types.len();
            let mut params = Vec::new();
            for b in &r.params {
                let mut b = b.clone();
                if let Some(ann) = &b.ann {
                    b.ann = Some(hyg_type(ann, cx, sc)?);
                }
                let f = fresh_name(cx, &b.name.text);
                sc.types.push((b.name.text.clone(), f.clone()));
                b.name = Name::new(f, b.name.span);
                params.push(b);
            }
            r.fields = hyg_field_decls(&r.fields, cx, sc)?;
            r.deriving = hyg_deriving(&r.deriving, cx, sc)?;
            sc.types.truncate(type_start);
            r.params = params;
            Decl::Codata(r)
        }
        Decl::TypeAlias(a) => {
            let mut a = a.clone();
            let type_start = sc.types.len();
            let mut params = Vec::new();
            for b in &a.params {
                let mut b = b.clone();
                if let Some(ann) = &b.ann {
                    b.ann = Some(hyg_type(ann, cx, sc)?);
                }
                let f = fresh_name(cx, &b.name.text);
                sc.types.push((b.name.text.clone(), f.clone()));
                b.name = Name::new(f, b.name.span);
                params.push(b);
            }
            a.rhs = hyg_type(&a.rhs, cx, sc)?;
            sc.types.truncate(type_start);
            a.params = params;
            Decl::TypeAlias(a)
        }
        Decl::OpenData(o) => {
            let mut o = o.clone();
            let type_start = sc.types.len();
            let mut params = Vec::new();
            for b in &o.params {
                let mut b = b.clone();
                if let Some(ann) = &b.ann {
                    b.ann = Some(hyg_type(ann, cx, sc)?);
                }
                let f = fresh_name(cx, &b.name.text);
                sc.types.push((b.name.text.clone(), f.clone()));
                b.name = Name::new(f, b.name.span);
                params.push(b);
            }
            if let Some(k) = &o.kind {
                o.kind = Some(hyg_type(k, cx, sc)?);
            }
            let mut ctors = Vec::new();
            for c in &o.ctors {
                let mut c = c.clone();
                c.ty = hyg_type(&c.ty, cx, sc)?;
                ctors.push(c);
            }
            o.ctors = ctors;
            o.deriving = hyg_deriving(&o.deriving, cx, sc)?;
            sc.types.truncate(type_start);
            o.params = params;
            Decl::OpenData(o)
        }
        Decl::Extend(ext) => {
            let mut ext = ext.clone();
            let mut ctors = Vec::new();
            for c in &ext.ctors {
                let mut c = c.clone();
                c.ty = hyg_type(&c.ty, cx, sc)?;
                ctors.push(c);
            }
            ext.ctors = ctors;
            Decl::Extend(ext)
        }
        Decl::Meta(meta) => {
            let meta = match meta {
                MetaDecl::Table { name, fields, span } => MetaDecl::Table {
                    name: name.clone(),
                    fields: hyg_field_decls(fields, cx, sc)?,
                    span: *span,
                },
                MetaDecl::Lattice { name, params, ty, span } => {
                    let mut new_params = params.clone();
                    for b in &mut new_params {
                        if let Some(ann) = &b.ann { b.ann = Some(hyg_type(ann, cx, sc)?); }
                    }
                    MetaDecl::Lattice { name: name.clone(), params: new_params, ty: hyg_type(ty, cx, sc)?, span: *span }
                }
                MetaDecl::Attr { name, params, payload, targets, span } => {
                    let mut new_params = params.clone();
                    for b in &mut new_params {
                        if let Some(ann) = &b.ann { b.ann = Some(hyg_type(ann, cx, sc)?); }
                    }
                    let payload = payload.as_ref().map(|t| hyg_type(t, cx, sc)).transpose()?;
                    MetaDecl::Attr { name: name.clone(), params: new_params, payload, targets: targets.clone(), span: *span }
                }
                MetaDecl::Rule { scoped, name, ty, body, span } => MetaDecl::Rule {
                    scoped: *scoped,
                    name: name.clone(),
                    ty: ty.as_ref().map(|t| hyg_type(t, cx, sc)).transpose()?,
                    body: hyg_term(body, cx, sc)?,
                    span: *span,
                },
                MetaDecl::Lint { scoped, name, body, span } => MetaDecl::Lint {
                    scoped: *scoped,
                    name: name.clone(),
                    body: hyg_term(body, cx, sc)?,
                    span: *span,
                },
                MetaDecl::Test { name, body, span } => MetaDecl::Test {
                    name: name.clone(),
                    body: hyg_term(body, cx, sc)?,
                    span: *span,
                },
                MetaDecl::FnSig { name, ty, span } => MetaDecl::FnSig {
                    name: name.clone(),
                    ty: hyg_type(ty, cx, sc)?,
                    span: *span,
                },
                MetaDecl::FnEq { eq } => MetaDecl::FnEq {
                    eq: std::sync::Arc::new(hyg_equation(eq, cx, sc)?),
                },
                MetaDecl::Fact { scoped, table, payload, span } => {
                    let payload = match payload {
                        FactPayload::Row(fields) => FactPayload::Row(hyg_field_inits(fields, cx, sc)?),
                        FactPayload::LatticeCell { keys, value } => {
                            let mut new_keys = Vec::with_capacity(keys.len());
                            for k in keys { new_keys.push(hyg_term(k, cx, sc)?); }
                            FactPayload::LatticeCell { keys: new_keys, value: hyg_term(value, cx, sc)? }
                        }
                    };
                    MetaDecl::Fact { scoped: *scoped, table: table.clone(), payload, span: *span }
                }
                MetaDecl::UseMeta { path, args, alias, span } => {
                    let mut new_args = Vec::with_capacity(args.len());
                    for a in args { new_args.push(hyg_term(a, cx, sc)?); }
                    MetaDecl::UseMeta { path: path.clone(), args: new_args, alias: alias.clone(), span: *span }
                }
                MetaDecl::Snapshot { name, options, table, source, span } => {
                    let mut new_options = Vec::with_capacity(options.len());
                    for (k, v) in options {
                        new_options.push((k.clone(), hyg_term(v, cx, sc)?));
                    }
                    MetaDecl::Snapshot {
                        name: name.clone(),
                        options: new_options,
                        table: table.clone(),
                        source: source.as_ref().map(|s| hyg_term(s, cx, sc)).transpose()?,
                        span: *span,
                    }
                }
                MetaDecl::Insert { table, rows, span } => MetaDecl::Insert {
                    table: hyg_term(table, cx, sc)?,
                    rows: hyg_term(rows, cx, sc)?,
                    span: *span,
                },
            };
            Decl::Meta(meta)
        }
        Decl::Prop(p) => {
            let mut p = p.clone();
            let mut params = Vec::new();
            for b in &p.params {
                let mut b = b.clone();
                if let Some(ann) = &b.ann {
                    b.ann = Some(hyg_type(ann, cx, sc)?);
                }
                params.push(b);
            }
            p.params = params;
            p.body = hyg_type(&p.body, cx, sc)?;
            Decl::Prop(p)
        }
        Decl::TypeFamily(tf) => {
            let mut tf = tf.clone();
            let mut params = Vec::new();
            for b in &tf.params {
                let mut b = b.clone();
                if let Some(ann) = &b.ann {
                    b.ann = Some(hyg_type(ann, cx, sc)?);
                }
                let f = fresh_name(cx, &b.name.text);
                sc.types.push((b.name.text.clone(), f.clone()));
                b.name = Name::new(f, b.name.span);
                params.push(b);
            }
            if let Some(rk) = &tf.return_kind {
                tf.return_kind = Some(hyg_type(rk, cx, sc)?);
            }
            for _ in &params {
                sc.types.pop();
            }
            tf.params = params;
            Decl::TypeFamily(tf)
        }
        Decl::TypeInstance(ti) => {
            let mut ti = ti.clone();
            if let Type::Con(fam, _) = hyg_type(&Type::Con(ti.family.clone(), ti.span), cx, sc)? {
                ti.family = fam;
            }
            let mut args = Vec::with_capacity(ti.lhs_args.len());
            for a in &ti.lhs_args {
                args.push(hyg_type(a, cx, sc)?);
            }
            ti.lhs_args = args;
            ti.rhs = hyg_type(&ti.rhs, cx, sc)?;
            Decl::TypeInstance(ti)
        }
        Decl::Effect(e) => {
            let mut e = e.clone();
            let type_start = sc.types.len();
            for parameter in &mut e.params {
                let fresh = fresh_name(cx, &parameter.text);
                sc.types.push((parameter.text.clone(), fresh.clone()));
                *parameter = Name::new(fresh, parameter.span);
            }
            let mut ops = Vec::new();
            for (n, ty) in &e.ops {
                let ty = hyg_type(ty, cx, sc)?;
                let f = if n.declaration_binding().is_some() { n.clone() } else { fresh_value_name(cx, sc, n) };
                sc.bind_value(n, &f);
                ops.push((f, ty));
            }
            e.ops = ops;
            sc.types.truncate(type_start);
            Decl::Effect(e)
        }
        Decl::ValueSig { name, modifier, ty, span } => {
            let ty = hyg_type(ty, cx, sc)?;
            Decl::ValueSig {
                name: name.clone(),
                modifier: modifier.clone(),
                ty,
                span: *span,
            }
        }
        Decl::Equation { modifier, eq } => Decl::Equation {
            modifier: modifier.clone(),
            eq: std::sync::Arc::new(hyg_equation(eq, cx, sc)?),
        },
    })
}

#[crate::grows_stack]
fn subst_holes_optic_seg(seg: &OpticSeg, vals: &[Term]) -> OpticSeg {
    match seg {
        OpticSeg::Ix(idx, s) => OpticSeg::Ix(Box::new(subst_holes(idx, vals)), *s),
        _ => seg.clone(),
    }
}

#[crate::grows_stack]
fn subst_holes_pat(p: &Pat, vals: &[Term]) -> Pat {
    match p {
        Pat::Con(cp, ps, s) => {
            let args = subst_pat_args(ps, vals);
            match cp.segments.iter().find_map(Name::splice_hole).and_then(|i| vals.get(i)) {
                // `$( e )` stands for the pattern its code names: a
                // constructor (a `Symbol`, a `Name` or constructor code)
                // taking the written arguments, or with none written, any
                // pattern the code is written as (`Seg a0 a1`, a literal,
                // a variable).
                Some(value) => spliced_pat(peel_code_annotation(value), args, *s),
                None => Pat::Con(cp.clone(), args, *s),
            }
        }
        Pat::As(n, inner, s) => Pat::As(n.clone(), Box::new(subst_holes_pat(inner, vals)), *s),
        Pat::Tuple(ps, s) => Pat::Tuple(ps.iter().map(|x| subst_holes_pat(x, vals)).collect(), *s),
        Pat::List(ps, s) => Pat::List(ps.iter().map(|x| subst_holes_pat(x, vals)).collect(), *s),
        Pat::Cons(h, t, s) => Pat::Cons(
            Box::new(subst_holes_pat(h, vals)),
            Box::new(subst_holes_pat(t, vals)),
            *s,
        ),
        Pat::Record { con, fields, rest, span } => {
            let mut new_fields = Vec::with_capacity(fields.len());
            for f in fields {
                match f {
                    PatRecordField::Field(n, opt) => new_fields.push(PatRecordField::Field(
                        n.clone(),
                        opt.as_ref().map(|x| subst_holes_pat(x, vals)),
                    )),
                    PatRecordField::Splice(tm, sp) => {
                        let rep = subst_holes(tm, vals);
                        if let Term::List(items, _) = rep {
                            for it in items {
                                match it {
                                    Term::Record { fields: inner, .. } => {
                                        for rf in inner {
                                            if let RecordFieldInit::Field { path, value, .. } = rf {
                                                if let Some(OpticSeg::Field(n)) = path.last() {
                                                    new_fields.push(PatRecordField::Field(
                                                        n.clone(),
                                                        value.map(|v| term_to_pat(&v)),
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                    Term::Var(vp) => {
                                        new_fields.push(PatRecordField::Field(vp.name, None));
                                    }
                                    Term::Sym(s, s_sp) | Term::Str(s, s_sp) => {
                                        let name_str = s.strip_prefix('\'').unwrap_or(&s);
                                        new_fields.push(PatRecordField::Field(
                                            Name::new(name_str, s_sp),
                                            None,
                                        ));
                                    }
                                    _ => {}
                                }
                            }
                        } else {
                            new_fields.push(PatRecordField::Splice(Box::new(rep), *sp));
                        }
                    }
                }
            }
            Pat::Record {
                con: con.clone(),
                fields: new_fields,
                rest: *rest,
                span: *span,
            }
        }
        Pat::Splice(tm, s) => Pat::Splice(Box::new(subst_holes(tm, vals)), *s),
        _ => p.clone(),
    }
}

/// A constructor pattern's arguments, with each `$(#args ps)` slot
/// replaced by the patterns its list holds.
#[crate::grows_stack]
fn subst_pat_args(ps: &[Pat], vals: &[Term]) -> Vec<Pat> {
    let mut out = Vec::with_capacity(ps.len());
    for p in ps {
        match p {
            Pat::Splice(tm, s) => match subst_holes(tm, vals) {
                Term::List(items, _) => out.extend(items.iter().map(term_to_pat)),
                other => out.push(Pat::Splice(Box::new(other), *s)),
            },
            other => out.push(subst_holes_pat(other, vals)),
        }
    }
    out
}

/// The pattern a pattern splice's code stands for, given the arguments
/// written after it. A `Symbol` spelled `'mod/path/Ctor` or `'Ctor`, a
/// capitalized `Name` and constructor code name a constructor; with no
/// arguments written, any other code is read as the pattern it spells
/// (`term_to_pat`), and applied constructor code takes the written
/// arguments after its own.
fn spliced_pat(value: &Term, args: Vec<Pat>, span: Span) -> Pat {
    match value {
        Term::Sym(text, _) => Pat::Con(
            ConPath {
                segments: text.strip_prefix('\'').unwrap_or(text).split('/').map(|seg| Name::new(seg, span)).collect(),
            },
            args,
            span,
        ),
        other => match term_to_pat(other) {
            Pat::Con(path, mut own, s) => {
                own.extend(args);
                Pat::Con(path, own, s)
            }
            Pat::Var(name, s) if !args.is_empty() => Pat::Con(ConPath { segments: vec![name] }, args, s),
            pat => pat,
        },
    }
}

/// Code spliced into a template carries the annotation of the type it
/// was checked at (`Term::Ann (e, Elaborated ..)`); the term is `e`.
fn peel_code_annotation(t: &Term) -> &Term {
    match t {
        Term::Ann(inner, ty, _) if matches!(**ty, Type::Elaborated(..)) => peel_code_annotation(inner),
        other => other,
    }
}

/// Whether a name spells a constructor: its first letter is uppercase.
fn names_constructor(name: &Name) -> bool {
    name.text.chars().next().is_some_and(char::is_uppercase)
}

/// The pattern expression syntax spells: a variable, a literal, `_`, a
/// tuple or list, or a constructor applied to argument patterns, however
/// the application nests (`$(f) $(x)` builds `(Seg a0) a1`).
#[crate::grows_stack]
fn term_to_pat(t: &Term) -> Pat {
    match peel_code_annotation(t) {
        Term::Hole(sp) => Pat::Wild(*sp),
        Term::Var(vp) if vp.quals.is_empty() && vp.name.text == "_" => Pat::Wild(vp.name.span),
        Term::Var(vp) if vp.quals.is_empty() && !names_constructor(&vp.name) => {
            Pat::Var(vp.name.clone(), vp.name.span)
        }
        Term::Var(vp) if names_constructor(&vp.name) => {
            let mut segments = vp.quals.clone();
            segments.push(vp.name.clone());
            Pat::Con(ConPath { segments }, Vec::new(), vp.name.span)
        }
        Term::Unit(sp) => Pat::Unit(*sp),
        Term::Int(s, sp) => Pat::Int(s.clone(), *sp),
        Term::Str(s, sp) => Pat::Str(s.clone(), *sp),
        Term::Sym(s, sp) => Pat::Sym(s.clone(), *sp),
        Term::Con(cp) => Pat::Con(cp.clone(), Vec::new(), cp.span()),
        Term::Tuple(xs, sp) => Pat::Tuple(xs.iter().map(term_to_pat).collect(), *sp),
        Term::List(xs, sp) => Pat::List(xs.iter().map(term_to_pat).collect(), *sp),
        Term::App(h, args, sp) => match term_to_pat(h) {
            Pat::Con(cp, mut own, _) => {
                own.extend(args.iter().map(term_to_pat));
                Pat::Con(cp, own, *sp)
            }
            _ => Pat::Wild(*sp),
        },
        other => Pat::Wild(other.span()),
    }
}

#[crate::grows_stack]
fn subst_holes_field_inits(fields: &[RecordFieldInit], vals: &[Term]) -> Vec<RecordFieldInit> {
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        match f {
            RecordFieldInit::Field { path, value, span } => out.push(RecordFieldInit::Field {
                path: path.iter().map(|s| subst_holes_optic_seg(s, vals)).collect(),
                value: value.as_ref().map(|v| subst_holes(v, vals)),
                span: *span,
            }),
            RecordFieldInit::Splice(tm, span) => {
                let rep = subst_holes(tm, vals);
                if let Term::List(items, _) = rep {
                    for it in items {
                        if let Term::Record { fields: inner, .. } = it {
                            out.extend(inner);
                        }
                    }
                } else {
                    out.push(RecordFieldInit::Splice(Box::new(rep), *span));
                }
            }
        }
    }
    out
}

#[crate::grows_stack]
pub(crate) fn term_to_type_syntax(t: Term, span: Span) -> Type {
    match t {
        Term::QuoteBlock {
            kind: QuoteKind::Type,
            body: QuoteBody::Type(ty),
            ..
        } => *ty,
        Term::Con(cp) => Type::Con(cp, span),
        Term::Var(vp) if vp.quals.is_empty() => Type::Var(vp.name, span),
        Term::Var(vp) => {
            let mut segments = vp.quals;
            segments.push(vp.name);
            Type::Con(ConPath { segments }, span)
        }
        Term::Sym(s, _) => {
            let raw = s.strip_prefix('\'').unwrap_or(&s);
            let segments: Vec<Name> = raw.split('/').map(|seg| Name::new(seg, span)).collect();
            Type::Con(ConPath { segments }, span)
        }
        Term::Tuple(xs, _) => Type::Tuple(xs.into_iter().map(|x| term_to_type_syntax(x, span)).collect(), span),
        Term::List(xs, _) => Type::List(xs.into_iter().map(|x| term_to_type_syntax(x, span)).collect(), span),
        Term::App(h, args, _) => {
            let mut acc = term_to_type_syntax(*h, span);
            for a in args {
                acc = Type::App(Box::new(acc), Box::new(term_to_type_syntax(a, span)), span);
            }
            acc
        }
        Term::Unit(_) => Type::Unit(span),
        other => Type::Splice(Box::new(other), span),
    }
}

/// The constraints a `$(#constraints ...)` value spells: a list whose every
/// element is a quoted constraint. `None` when any element is not one, so
/// the splice stays unexpanded and is reported rather than half-applied.
#[crate::grows_stack]
fn term_to_obligs(t: Term, span: Span) -> Option<Vec<Oblig>> {
    match t {
        Term::List(items, _) => {
            let mut out = Vec::new();
            for it in items {
                out.extend(term_to_obligs(it, span)?);
            }
            Some(out)
        }
        Term::QuoteBlock {
            kind: QuoteKind::Type,
            body: QuoteBody::Type(ty),
            ..
        } => match *ty {
            Type::Constraint(cs, _, _) => Some(cs),
            Type::Con(cp, sp) => Some(vec![Oblig::Class(Constraint {
                name: None,
                class: cp,
                args: Vec::new(),
                span: sp,
            })]),
            Type::App(..) => {
                // Decompose `(Cls arg1 arg2 ...)`
                #[crate::grows_stack]
                fn decompose_app(t: Type, args: &mut Vec<Type>) -> Option<ConPath> {
                    match t {
                        Type::App(h, a, _) => {
                            let head = decompose_app(*h, args)?;
                            args.push(*a);
                            Some(head)
                        }
                        Type::Con(cp, _) => Some(cp),
                        _ => None,
                    }
                }
                let mut args = Vec::new();
                if let Some(class) = decompose_app(*ty.clone(), &mut args) {
                    Some(vec![Oblig::Class(Constraint {
                        name: None,
                        class,
                        args,
                        span,
                    })])
                } else {
                    Some(vec![Oblig::Pred(*ty)])
                }
            }
            other => Some(vec![Oblig::Pred(other)]),
        },
        _ => None,
    }
}

#[crate::grows_stack]
fn subst_holes_obligs(obligs: &[Oblig], vals: &[Term]) -> Vec<Oblig> {
    let mut out = Vec::with_capacity(obligs.len());
    for ob in obligs {
        match ob {
            Oblig::Class(c) => out.push(Oblig::Class(Constraint {
                name: c.name.clone(),
                class: c.class.clone(),
                args: c.args.iter().map(|a| subst_holes_type(a, vals)).collect(),
                span: c.span,
            })),
            Oblig::Pred(t) => out.push(Oblig::Pred(subst_holes_type(t, vals))),
            Oblig::Preserves { method, pred, span } => out.push(Oblig::Preserves {
                method: method.clone(),
                pred: subst_holes_type(pred, vals),
                span: *span,
            }),
            Oblig::Splice(tm, sp) => {
                let rep = subst_holes(tm, vals);
                if let Some(expanded) = term_to_obligs(rep.clone(), *sp) {
                    out.extend(expanded);
                } else {
                    out.push(Oblig::Splice(Box::new(rep), *sp));
                }
            }
        }
    }
    out
}

/// Substitute template holes inside a type syntax tree (`Type::Splice` & `Type::SpliceConstraint`).
#[crate::grows_stack]
pub fn subst_holes_type(ty: &Type, vals: &[Term]) -> Type {
    match ty {
        Type::Splice(tm, sp) => {
            let rep = subst_holes(tm, vals);
            term_to_type_syntax(rep, *sp)
        }
        Type::SpliceConstraint(tm, body, sp) => {
            let rep = subst_holes(tm, vals);
            let new_body = Box::new(subst_holes_type(body, vals));
            if let Some(cs) = term_to_obligs(rep.clone(), *sp) {
                if cs.is_empty() {
                    *new_body
                } else {
                    Type::Constraint(cs, new_body, *sp)
                }
            } else {
                Type::SpliceConstraint(Box::new(rep), new_body, *sp)
            }
        }
        Type::Constraint(cs, body, sp) => {
            let new_cs = subst_holes_obligs(cs, vals);
            let new_body = Box::new(subst_holes_type(body, vals));
            if new_cs.is_empty() {
                *new_body
            } else {
                Type::Constraint(new_cs, new_body, *sp)
            }
        }
        Type::Named(app, span) => {
            let mut app = app.clone();
            for (_, arg) in &mut app.fields { *arg = subst_holes_type(arg, vals); }
            Type::Named(app, *span)
        }
        Type::App(a, b, s) => Type::App(
            Box::new(subst_holes_type(a, vals)),
            Box::new(subst_holes_type(b, vals)),
            *s,
        ),
        Type::Fun { arg, mult, res, span } => Type::Fun {
            arg: Box::new(subst_holes_type(arg, vals)),
            mult: mult.clone(),
            res: Box::new(subst_holes_type(res, vals)),
            span: *span,
        },
        Type::DepFun(n, ann, mult, res, s) => Type::DepFun(
            n.clone(),
            Box::new(subst_holes_type(ann, vals)),
            mult.clone(),
            Box::new(subst_holes_type(res, vals)),
            *s,
        ),
        Type::Forall(bs, body, s) => Type::Forall(
            bs.iter()
                .map(|b| TypeBinder {
                    slot: b.slot.clone(),
                    name: b.name.clone(),
                    ann: b.ann.as_ref().map(|a| subst_holes_type(a, vals)),
                    specificity: b.specificity,
                })
                .collect(),
            Box::new(subst_holes_type(body, vals)),
            *s,
        ),
        Type::Sigma(n, ann, b, s) => Type::Sigma(
            n.clone(),
            Box::new(subst_holes_type(ann, vals)),
            Box::new(subst_holes_type(b, vals)),
            *s,
        ),
        Type::Exists(n, ann, b, s) => Type::Exists(
            n.clone(),
            Box::new(subst_holes_type(ann, vals)),
            Box::new(subst_holes_type(b, vals)),
            *s,
        ),
        Type::Tuple(ts, s) => {
            Type::Tuple(ts.iter().map(|t| subst_holes_type(t, vals)).collect(), *s)
        }
        Type::List(ts, s) => {
            Type::List(ts.iter().map(|t| subst_holes_type(t, vals)).collect(), *s)
        }
        Type::Comp(e, b, s) => Type::Comp(e.clone(), Box::new(subst_holes_type(b, vals)), *s),
        Type::Lam(p, b, s) => Type::Lam(p.clone(), Box::new(subst_holes_type(b, vals)), *s),
        Type::Via(b, c, s) => Type::Via(Box::new(subst_holes_type(b, vals)), c.clone(), *s),
        Type::Proj(b, f, s) => Type::Proj(Box::new(subst_holes_type(b, vals)), f.clone(), *s),
        Type::Refine { binder, base, pred, span } => Type::Refine {
            binder: binder.clone(),
            base: Box::new(subst_holes_type(base, vals)),
            pred: Box::new(subst_holes_type(pred, vals)),
            span: *span,
        },
        Type::IndexAnnotated(a, b, s) => Type::IndexAnnotated(
            Box::new(subst_holes_type(a, vals)),
            Box::new(subst_holes_type(b, vals)),
            *s,
        ),
        Type::Infix(ts, ops, s) => Type::Infix(
            ts.iter().map(|t| subst_holes_type(t, vals)).collect(),
            ops.clone(),
            *s,
        ),
        other => other.clone(),
    }
}

#[crate::grows_stack]
fn subst_holes_inst(i: &InstDecl, vals: &[Term]) -> InstDecl {
    let mut i = i.clone();
    i.ctx = subst_holes_obligs(&i.ctx, vals);
    i.target = subst_holes_type(&i.target, vals);
    i.method_sigs = i
        .method_sigs
        .iter()
        .map(|(n, ty)| (n.clone(), subst_holes_type(ty, vals)))
        .collect();
    i.methods = i
        .methods
        .iter()
        .map(|m| {
            let mut m = m.clone();
            m.pats = m.pats.iter().map(|p| subst_holes_pat(p, vals)).collect();
            for term in m.terms_mut() { *term = subst_holes(term, vals); }
            m.locals = m.locals.iter().map(|l| subst_holes_local(l, vals)).collect();
            m
        })
        .collect();
    for b in &mut i.repr_builders { b.body = subst_holes(&b.body, vals); }
    for j in &mut i.repr_justifies { j.proof = subst_holes(&j.proof, vals); }
    for s in &mut i.repr_specializes {
        s.rhs = subst_holes(&s.rhs, vals);
        s.justify = s.justify.as_ref().map(|t| subst_holes(t, vals));
    }
    i
}

/// Substitute template holes with their spliced syntax (already
/// hygienically prepared): the substituted subtrees keep their own names.
#[crate::grows_stack]
pub fn subst_holes(t: &Term, vals: &[Term]) -> Term {
    match t {
        Term::SpliceHole { idx, .. } => vals[*idx].clone(),
        Term::Var(_) | Term::Con(_) | Term::Int(_, _) | Term::Float(_, _) | Term::Str(_, _) | Term::Bytes(_, _) | Term::Char(_, _) | Term::Sym(_, _)
        | Term::Unit(_) | Term::Hole(_) | Term::SeqOp(_, _) => t.clone(),
        Term::App(f, args, s) => {
            // A spliced head that is itself an application takes the
            // written arguments after its own, and `$(#args xs)` stands
            // for as many arguments as `xs` holds: `$(f) $(#args xs)`
            // builds one flat application, and with no arguments at all,
            // the head alone.
            let (head, mut out) = match subst_holes(f, vals) {
                Term::App(g, own, _) if matches!(**f, Term::SpliceHole { .. }) => (*g, own),
                head => (head, Vec::with_capacity(args.len())),
            };
            for a in args {
                match a {
                    Term::SpliceHole { kind: SpliceKind::Args, idx, .. } => match &vals[*idx] {
                        Term::List(items, _) => out.extend(items.iter().cloned()),
                        other => out.push(other.clone()),
                    },
                    _ => out.push(subst_holes(a, vals)),
                }
            }
            if out.is_empty() { head } else { Term::App(Box::new(head), out, *s) }
        }
        Term::Lam(pats, body, s) => Term::Lam(
            pats.iter().map(|p| subst_holes_pat(p, vals)).collect(),
            Box::new(subst_holes(body, vals)),
            *s,
        ),
        Term::Let(decls, body, s) | Term::Letrec(decls, body, s) => {
            let rec = matches!(t, Term::Letrec(..));
            let new_decls: Vec<LocalDecl> =
                decls.iter().map(|d| subst_holes_local(d, vals)).collect();
            let body = Box::new(subst_holes(body, vals));
            if rec {
                Term::Letrec(new_decls, body, *s)
            } else {
                Term::Let(new_decls, body, *s)
            }
        }
        Term::If { cond, then, els, cond_attrs, then_attrs, else_attrs, span } => Term::If {
            cond: Box::new(subst_holes(cond, vals)),
            then: Box::new(subst_holes(then, vals)),
            els: Box::new(subst_holes(els, vals)),
            cond_attrs: cond_attrs.clone(),
            then_attrs: then_attrs.clone(),
            else_attrs: else_attrs.clone(),
            span: *span,
        },
        Term::Case(scrut, alts, s) => {
            let mut out_alts = Vec::with_capacity(alts.len());
            for a in alts {
                match a {
                    Alt::Arm(arm) => out_alts.push(Alt::Arm(AltArm {
                        attrs: arm.attrs.clone(),
                        pat: subst_holes_pat(&arm.pat, vals),
                        guard: arm.guard.as_ref().map(|g| subst_holes(g, vals)),
                        guard_attrs: arm.guard_attrs.clone(),
                        body: subst_holes(&arm.body, vals),
                        span: arm.span,
                    })),
                    Alt::Splice(tm, span) => {
                        let rep = subst_holes(tm, vals);
                        if let Term::List(items, _) = rep {
                            for it in items {
                                if let Term::Case(_, inner_alts, _) = it {
                                    out_alts.extend(inner_alts);
                                }
                            }
                        } else {
                            out_alts.push(Alt::Splice(Box::new(rep), *span));
                        }
                    }
                }
            }
            Term::Case(Box::new(subst_holes(scrut, vals)), out_alts, *s)
        }
        Term::Ann(e, ty, s) => Term::Ann(Box::new(subst_holes(e, vals)), ty.clone(), *s),
        Term::Forget { atoms, value, span } => Term::Forget {
            atoms: atoms.clone(),
            value: Box::new(subst_holes(value, vals)),
            span: *span,
        },
        Term::Narrow { value, target, witness, span } => Term::Narrow {
            value: Box::new(subst_holes(value, vals)),
            target: target.clone(),
            witness: Box::new(subst_holes(witness, vals)),
            span: *span,
        },
        Term::Infix(ts, ops, s) => {
            Term::Infix(ts.iter().map(|x| subst_holes(x, vals)).collect(), ops.clone(), *s)
        }
        Term::Neg(e, s) => Term::Neg(Box::new(subst_holes(e, vals)), *s),
        Term::Tuple(ts, s) => Term::Tuple(ts.iter().map(|x| subst_holes(x, vals)).collect(), *s),
        Term::List(ts, s) => Term::List(ts.iter().map(|x| subst_holes(x, vals)).collect(), *s),
        Term::Map(kvs, s) => Term::Map(
            kvs.iter()
                .map(|(k, v)| (subst_holes(k, vals), subst_holes(v, vals)))
                .collect(),
            *s,
        ),
        Term::Range(start, step, end, s) => Term::Range(
            Box::new(subst_holes(start, vals)),
            step.as_ref().map(|x| Box::new(subst_holes(x, vals))),
            Box::new(subst_holes(end, vals)),
            *s,
        ),
        Term::Proj(e, n, s) => Term::Proj(Box::new(subst_holes(e, vals)), n.clone(), *s),
        Term::ProjSplice { base, field_expr, span } => {
            let new_base = subst_holes(base, vals);
            let new_field = subst_holes(field_expr, vals);
            let field_name = match &new_field {
                Term::Var(vp) if vp.quals.is_empty() => Some(vp.name.text.clone()),
                Term::Sym(s, _) => Some(s.strip_prefix('\'').unwrap_or(s).to_string()),
                Term::Str(s, _) if !s.is_empty() => Some(s.clone()),
                _ => None,
            };
            if let Some(fname) = field_name {
                Term::Proj(Box::new(new_base), Name::new(fname, *span), *span)
            } else {
                Term::ProjSplice {
                    base: Box::new(new_base),
                    field_expr: Box::new(new_field),
                    span: *span,
                }
            }
        }
        Term::Optic(segs, s) => Term::Optic(
            segs.iter().map(|seg| subst_holes_optic_seg(seg, vals)).collect(),
            *s,
        ),
        Term::Record { con, spread, fields, span } => Term::Record {
            con: con.clone(),
            spread: spread.as_ref().map(|s| Box::new(subst_holes(s, vals))),
            fields: subst_holes_field_inits(fields, vals),
            span: *span,
        },
        Term::Do { provider, stmts, span } => {
            let mut out_stmts = Vec::with_capacity(stmts.len());
            for x in stmts {
                match x {
                    DoStmt::Bind { pat, term, fallible, span } => out_stmts.push(DoStmt::Bind {
                        pat: subst_holes_pat(pat, vals),
                        term: subst_holes(term, vals),
                        fallible: *fallible,
                        span: *span,
                    }),
                    DoStmt::Using { pat, term, close, span } => out_stmts.push(DoStmt::Using {
                        pat: subst_holes_pat(pat, vals),
                        term: subst_holes(term, vals),
                        close: close.as_ref().map(|close| subst_holes(close, vals)),
                        span: *span,
                    }),
                    DoStmt::Let { decls, span } => out_stmts.push(DoStmt::Let {
                        decls: decls.iter().map(|d| subst_holes_local(d, vals)).collect(),
                        span: *span,
                    }),
                    DoStmt::Expr { term, span } => out_stmts.push(DoStmt::Expr {
                        term: subst_holes(term, vals),
                        span: *span,
                    }),
                    DoStmt::Splice { body, span } => {
                        let rep = subst_holes(body, vals);
                        if let Term::List(items, _) = rep {
                            for it in items {
                                match it {
                                    Term::Do { stmts: inner_stmts, .. } => out_stmts.extend(inner_stmts),
                                    other => {
                                        let sp = other.span();
                                        out_stmts.push(DoStmt::Expr { term: other, span: sp });
                                    }
                                }
                            }
                        } else {
                            out_stmts.push(DoStmt::Splice { body: rep, span: *span });
                        }
                    }
                }
            }
            Term::Do {
                provider: provider.clone(),
                stmts: out_stmts,
                span: *span,
            }
        }
        Term::Handle(e, h, s) => Term::Handle(
            Box::new(subst_holes(e, vals)),
            Box::new(subst_holes(h, vals)),
            *s,
        ),
        Term::TryCatch { body, arms, span } => {
            let body = Box::new(subst_holes(body, vals));
            let arms = arms
                .iter()
                .map(|arm| CatchArm {
                    error_ty: arm.error_ty.clone(),
                    pat: subst_holes_pat(&arm.pat, vals),
                    guard: arm.guard.as_ref().map(|g| subst_holes(g, vals)),
                    trace: arm.trace.clone(),
                    body: subst_holes(&arm.body, vals),
                    span: arm.span,
                })
                .collect();
            Term::TryCatch { body, arms, span: *span }
        }
        Term::Handler(h) => {
            let mut h = (**h).clone();
            h.ret_clause = h
                .ret_clause
                .map(|(pat, body)| (subst_holes_pat(&pat, vals), subst_holes(&body, vals)));
            h.clauses = h
                .clauses
                .iter()
                .map(|c| {
                    let mut c = c.clone();
                    c.pats = c.pats.iter().map(|p| subst_holes_pat(p, vals)).collect();
                    c.body = subst_holes(&c.body, vals);
                    c
                })
                .collect();
            Term::Handler(Box::new(h))
        }
        Term::With { name, value, body, span } => Term::With {
            name: name.clone(),
            value: Box::new(subst_holes(value, vals)),
            body: Box::new(subst_holes(body, vals)),
            span: *span,
        },
        Term::WithRepr { ty, inst, body, span } => Term::WithRepr {
            ty: ty.clone(),
            inst: inst.clone(),
            body: Box::new(subst_holes(body, vals)),
            span: *span,
        },
        Term::TypeApp(head, arg, span) => Term::TypeApp(
            Box::new(subst_holes(head, vals)),
            arg.clone(),
            *span,
        ),
        Term::CapApply { head, supplies, span } => Term::CapApply {
            head: Box::new(subst_holes(head, vals)),
            supplies: supplies
                .iter()
                .map(|(n, v)| {
                    let nv = match v {
                        CapSupplyVal::Term(e) => CapSupplyVal::Term(subst_holes(e, vals)),
                        CapSupplyVal::Type(ty) => CapSupplyVal::Type(ty.clone()),
                        CapSupplyVal::Both(e, ty) => CapSupplyVal::Both(subst_holes(e, vals), ty.clone()),
                    };
                    (n.clone(), nv)
                })
                .collect(),
            span: *span,
        },
        Term::CpsWrap(e, s) => Term::CpsWrap(Box::new(subst_holes(e, vals)), *s),
        Term::Quote { body, span } => Term::Quote {
            body: Box::new(subst_holes(body, vals)),
            span: *span,
        },
        Term::QuoteBlock { kind, body, span } => Term::QuoteBlock {
            kind: *kind,
            body: match body {
                QuoteBody::Decls(decls) => QuoteBody::Decls(decls.iter().map(|d| subst_holes_decl(d, vals)).collect()),
                QuoteBody::Type(ty) => QuoteBody::Type(Box::new(subst_holes_type(ty, vals))),
                QuoteBody::Instance(inst) => QuoteBody::Instance(Box::new(subst_holes_inst(inst, vals))),
                QuoteBody::Value(tm) => QuoteBody::Value(Box::new(subst_holes(tm, vals))),
            },
            span: *span,
        },
        Term::TableQuery { table, kind, span } => Term::TableQuery {
            table: table.clone(),
            kind: match kind {
                TableQueryKind::Keyed(fields) => TableQueryKind::Keyed(subst_holes_field_inits(fields, vals)),
                TableQueryKind::LatticeIndex(keys) => {
                    TableQueryKind::LatticeIndex(keys.iter().map(|k| subst_holes(k, vals)).collect())
                }
            },
            span: *span,
        },
        Term::Splice { kind, body, span } => Term::Splice {
            kind: *kind,
            body: Box::new(subst_holes(body, vals)),
            span: *span,
        },
        Term::MacroCall { .. } => t.clone(),
    }
}

#[crate::grows_stack]
fn subst_holes_local(d: &LocalDecl, vals: &[Term]) -> LocalDecl {
    match d {
        LocalDecl::Sig { .. } => d.clone(),
        LocalDecl::Eq { name, pats, body, span } => LocalDecl::Eq {
            name: name.clone(),
            pats: pats.iter().map(|p| subst_holes_pat(p, vals)).collect(),
            body: subst_holes(body, vals),
            span: *span,
        },
        LocalDecl::Bind { pat, body, span } => LocalDecl::Bind {
            pat: subst_holes_pat(pat, vals),
            body: subst_holes(body, vals),
            span: *span,
        },
        LocalDecl::Lazy { pat, body, span } => LocalDecl::Lazy {
            pat: subst_holes_pat(pat, vals),
            body: subst_holes(body, vals),
            span: *span,
        },
    }
}

/// A declaration spliced into another (`$(#fields ...)`, `$(#ctors ...)`)
/// shares the receiving declaration's parameters: its own parameters,
/// positionally, become the receiver's in a type it contributes.
pub fn adopt_params(ty: &mut Type, from: &[TypeBinder], to: &[TypeBinder]) {
    if from.is_empty() {
        return;
    }
    ty.visit_mut(&mut |t| {
        if let Type::Var(name, _) = t {
            if let Some(i) = from.iter().position(|b| b.name.text == name.text) {
                if let Some(target) = to.get(i) {
                    *name = target.name.clone();
                }
            }
        }
    });
}

#[crate::grows_stack]
fn subst_holes_fields(fields: &[FieldDecl], vals: &[Term], params: &[TypeBinder]) -> Vec<FieldDecl> {
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        match f {
            FieldDecl::Field(fi) => {
                let mut fi = fi.clone();
                fi.ty = subst_holes_type(&fi.ty, vals);
                out.push(FieldDecl::Field(fi));
            }
            FieldDecl::Splice(tm, s) => {
                let rep = subst_holes(tm, vals);
                if let Term::List(items, _) = rep {
                    for it in items {
                        // A data declaration's fields, however the
                        // declaration value was built (`quote-type`,
                        // `quote-decls`).
                        if let Term::QuoteBlock { body: QuoteBody::Decls(ds), .. } = it {
                            for d in ds {
                                if let Decl::Data(data) = d {
                                    for f in data.fields() {
                                        let mut f = f.clone();
                                        if let FieldDecl::Field(item) = &mut f {
                                            adopt_params(&mut item.ty, &data.params, params);
                                        }
                                        out.push(f);
                                    }
                                }
                            }
                        } else if let Term::Record { fields: rinits, .. } = it {
                            for ri in rinits {
                                if let RecordFieldInit::Field { path, value, span } = ri {
                                    if let Some(OpticSeg::Field(fname)) = path.last() {
                                        let fty = value
                                            .map(|v| term_to_type_syntax(v, span))
                                            .unwrap_or_else(|| Type::Unit(span));
                                        out.push(FieldDecl::Field(FieldItem {
                                            attrs: Vec::new(),
                                            name: fname.clone(),
                                            ty: fty,
                                            erased: false,
                                            span,
                                        }));
                                    }
                                }
                            }
                        }
                    }
                } else {
                    out.push(FieldDecl::Splice(Box::new(rep), *s));
                }
            }
        }
    }
    out
}

/// Substitute template holes in a declaration template.
#[crate::grows_stack]
pub fn subst_holes_decl(d: &Decl, vals: &[Term]) -> Decl {
    match d {
        Decl::Module(m) => {
            let mut m = (**m).clone();
            m.decls = m.decls.iter().map(|d| subst_holes_decl(d, vals)).collect();
            Decl::Module(Box::new(m))
        }
        Decl::Signature(s) => {
            let mut s = s.clone();
            for (_, ty) in &mut s.methods {
                *ty = subst_holes_type(ty, vals);
            }
            for eq in &mut s.defaults {
                eq.pats = eq.pats.iter().map(|p| subst_holes_pat(p, vals)).collect();
                for term in eq.terms_mut() { *term = subst_holes(term, vals); }
                eq.locals = eq.locals.iter().map(|l| subst_holes_local(l, vals)).collect();
            }
            Decl::Signature(s)
        }
        Decl::ValueSig { name, modifier, ty, span } => Decl::ValueSig {
            name: name.clone(),
            modifier: modifier.clone(),
            ty: subst_holes_type(ty, vals),
            span: *span,
        },
        Decl::TypeAlias(ta) => {
            let mut ta = ta.clone();
            ta.rhs = subst_holes_type(&ta.rhs, vals);
            Decl::TypeAlias(ta)
        }
        Decl::OpenData(od) => {
            let mut od = od.clone();
            for c in &mut od.ctors {
                c.ty = subst_holes_type(&c.ty, vals);
            }
            Decl::OpenData(od)
        }
        Decl::Extend(ex) => {
            let mut ex = ex.clone();
            for c in &mut ex.ctors {
                c.ty = subst_holes_type(&c.ty, vals);
            }
            Decl::Extend(ex)
        }
        Decl::Import(_) | Decl::Export(_) | Decl::Fixity(_)
        | Decl::Foreign(_) | Decl::Static(_) | Decl::OpaqueType(_)
        | Decl::Prop(_) | Decl::TypeFamily(_)
        | Decl::Effect(_) => d.clone(),
        Decl::TypeInstance(ti) => {
            let mut ti = ti.clone();
            ti.lhs_args = ti.lhs_args.iter().map(|a| subst_holes_type(a, vals)).collect();
            ti.rhs = subst_holes_type(&ti.rhs, vals);
            Decl::TypeInstance(ti)
        }
        Decl::Data(data) => {
            let mut data = data.clone();
            data.body = match &data.body {
                DataBody::Record { ctor, fields } => DataBody::Record {
                    ctor: ctor.clone(),
                    fields: subst_holes_fields(fields, vals, &data.params),
                },
                DataBody::Ctors(cs) => DataBody::Ctors(
                    cs.iter()
                        .map(|c| {
                            let mut c = c.clone();
                            c.ty = subst_holes_type(&c.ty, vals);
                            c
                        })
                        .collect(),
                ),
            };
            Decl::Data(data)
        }
        Decl::Codata(c) => {
            let mut c = c.clone();
            c.fields = subst_holes_fields(&c.fields, vals, &c.params);
            Decl::Codata(c)
        }
        Decl::Meta(meta) => {
            let meta = match meta {
                MetaDecl::Table { name, fields, span } => MetaDecl::Table {
                    name: name.clone(),
                    fields: subst_holes_fields(fields, vals, &[]),
                    span: *span,
                },
                MetaDecl::Rule { scoped, name, ty, body, span } => MetaDecl::Rule {
                    scoped: *scoped,
                    name: name.clone(),
                    ty: ty.clone(),
                    body: subst_holes(body, vals),
                    span: *span,
                },
                MetaDecl::Lint { scoped, name, body, span } => MetaDecl::Lint {
                    scoped: *scoped,
                    name: name.clone(),
                    body: subst_holes(body, vals),
                    span: *span,
                },
                MetaDecl::Test { name, body, span } => MetaDecl::Test {
                    name: name.clone(),
                    body: subst_holes(body, vals),
                    span: *span,
                },
                MetaDecl::FnEq { eq } => {
                    let mut eq = (**eq).clone();
                    eq.pats = eq.pats.iter().map(|p| subst_holes_pat(p, vals)).collect();
                    for term in eq.terms_mut() { *term = subst_holes(term, vals); }
                    eq.locals = eq.locals.iter().map(|l| subst_holes_local(l, vals)).collect();
                    MetaDecl::FnEq { eq: std::sync::Arc::new(eq) }
                }
                MetaDecl::Fact { scoped, table, payload, span } => {
                    let payload = match payload {
                        FactPayload::Row(fields) => FactPayload::Row(subst_holes_field_inits(fields, vals)),
                        FactPayload::LatticeCell { keys, value } => FactPayload::LatticeCell {
                            keys: keys.iter().map(|k| subst_holes(k, vals)).collect(),
                            value: subst_holes(value, vals),
                        },
                    };
                    MetaDecl::Fact { scoped: *scoped, table: table.clone(), payload, span: *span }
                }
                MetaDecl::UseMeta { path, args, alias, span } => MetaDecl::UseMeta {
                    path: path.clone(),
                    args: args.iter().map(|a| subst_holes(a, vals)).collect(),
                    alias: alias.clone(),
                    span: *span,
                },
                MetaDecl::Snapshot { name, options, table, source, span } => MetaDecl::Snapshot {
                    name: name.clone(),
                    options: options.iter().map(|(k, v)| (k.clone(), subst_holes(v, vals))).collect(),
                    table: table.clone(),
                    source: source.as_ref().map(|s| subst_holes(s, vals)),
                    span: *span,
                },
                MetaDecl::Insert { table, rows, span } => MetaDecl::Insert {
                    table: subst_holes(table, vals),
                    rows: subst_holes(rows, vals),
                    span: *span,
                },
                MetaDecl::Lattice { .. } | MetaDecl::Attr { .. } | MetaDecl::FnSig { .. } => meta.clone(),
            };
            Decl::Meta(meta)
        }
        Decl::Attributed { attrs, inner } => Decl::Attributed {
            attrs: attrs.clone(),
            inner: Box::new(subst_holes_decl(inner, vals)),
        },
        Decl::Machine(m) => {
            let mut m = m.clone();
            m.init = subst_holes(&m.init, vals);
            m.observe = m.observe.as_ref().map(|t| subst_holes(t, vals));
            Decl::Machine(m)
        }
        Decl::Prim(p) => {
            let mut p = p.clone();
            p.spec = p.spec.as_ref().map(|t| subst_holes(t, vals));
            for b in &mut p.bodies {
                b.when = b.when.iter().map(|t| subst_holes(t, vals)).collect();
                b.justify = b.justify.as_ref().map(|t| subst_holes(t, vals));
            }
            Decl::Prim(p)
        }
        Decl::Instance(i) => Decl::Instance(subst_holes_inst(i, vals)),
        Decl::Resolve(r) => Decl::Resolve(r.clone()),
        Decl::Equation { modifier, eq } => {
            let mut eq = (**eq).clone();
            eq.pats = eq.pats.iter().map(|p| subst_holes_pat(p, vals)).collect();
            for term in eq.terms_mut() { *term = subst_holes(term, vals); }
            eq.locals = eq.locals.iter().map(|l| subst_holes_local(l, vals)).collect();
            Decl::Equation { modifier: modifier.clone(), eq: std::sync::Arc::new(eq) }
        }
    }
}

/// A template hole's source: a `$( e )` splice body or a macro invocation
/// `m!( ... )`. Both produce code or syntax that fills the hole when the
/// quotation is constructed. The `Name` form is a name-position splice's
/// body (a declaration's name slot; D46), whose `Name`/`Symbol`/name-quote
/// value names the generated declaration.
#[derive(Clone, Debug)]
pub enum HoleExpr {
    Term(Box<Term>),
    Slot { kind: SpliceKind, body: Box<Term> },
    Macro { path: VarPath, args: TokenTree, span: Span },
}

/// Replace every splice and macro invocation of `t` with `SpliceHole`
/// markers, collecting their code-producing expressions in order.
pub fn collect_template_holes(t: &mut Term, holes: &mut Vec<HoleExpr>) {
    collect_template_holes_with_macros(t, holes, true)
}

#[crate::grows_stack]
fn collect_optic_holes(segs: &mut [OpticSeg], holes: &mut Vec<HoleExpr>, macros: bool) {
    for seg in segs {
        if let OpticSeg::Ix(idx, _) = seg {
            collect_template_holes_with_macros(idx, holes, macros);
        }
    }
}

#[crate::grows_stack]
fn collect_field_init_holes(fields: &mut [RecordFieldInit], holes: &mut Vec<HoleExpr>, macros: bool) {
    for f in fields {
        match f {
            RecordFieldInit::Field { path, value, .. } => {
                collect_optic_holes(path, holes, macros);
                if let Some(v) = value {
                    collect_template_holes_with_macros(v, holes, macros);
                }
            }
            RecordFieldInit::Splice(tm, span) => {
                let idx = holes.len();
                holes.push(HoleExpr::Slot { kind: SpliceKind::Fields, body: tm.clone() });
                **tm = Term::SpliceHole { kind: SpliceKind::Fields, idx, span: *span };
            }
        }
    }
}

#[crate::grows_stack]
fn collect_pat_holes(pat: &mut Pat, holes: &mut Vec<HoleExpr>) {
    match pat {
        Pat::Con(path, ps, _) => {
            if let [head] = path.segments.as_mut_slice() {
                if let Some(expr) = head.splice_expr().cloned() {
                    head.set_splice_hole(holes.len());
                    holes.push(HoleExpr::Term(Box::new(expr)));
                }
            }
            for p in ps {
                collect_pat_holes(p, holes);
            }
        }
        Pat::Tuple(ps, _) | Pat::List(ps, _) => {
            for p in ps {
                collect_pat_holes(p, holes);
            }
        }
        Pat::As(_, inner, _) => collect_pat_holes(inner, holes),
        Pat::Cons(h, t, _) => {
            collect_pat_holes(h, holes);
            collect_pat_holes(t, holes);
        }
        Pat::Splice(tm, span) => {
            let idx = holes.len();
            holes.push(HoleExpr::Slot { kind: SpliceKind::Args, body: tm.clone() });
            **tm = Term::SpliceHole { kind: SpliceKind::Args, idx, span: *span };
        }
        Pat::Record { fields, .. } => {
            for f in fields {
                match f {
                    PatRecordField::Field(_, Some(p)) => collect_pat_holes(p, holes),
                    PatRecordField::Field(_, None) => {}
                    PatRecordField::Splice(tm, span) => {
                        let idx = holes.len();
                        holes.push(HoleExpr::Slot { kind: SpliceKind::Fields, body: tm.clone() });
                        **tm = Term::SpliceHole { kind: SpliceKind::Fields, idx, span: *span };
                    }
                }
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
pub fn collect_type_holes(ty: &mut Type, holes: &mut Vec<HoleExpr>) {
    match ty {
        Type::SpliceConstraint(tm, body, _) => {
            let idx = holes.len();
            let span = tm.span();
            holes.push(HoleExpr::Slot { kind: SpliceKind::Constraints, body: tm.clone() });
            **tm = Term::SpliceHole { kind: SpliceKind::Constraints, idx, span };
            collect_type_holes(body, holes);
        }
        Type::Splice(tm, span) => {
            let idx = holes.len();
            holes.push(HoleExpr::Term(tm.clone()));
            **tm = Term::SpliceHole { kind: SpliceKind::Term, idx, span: *span };
        }
        Type::App(a, b, _) | Type::IndexAnnotated(a, b, _) | Type::DepFun(_, a, _, b, _) | Type::Sigma(_, a, b, _) | Type::Exists(_, a, b, _) => {
            collect_type_holes(a, holes);
            collect_type_holes(b, holes);
        }
        Type::Fun { arg, res, .. } => {
            collect_type_holes(arg, holes);
            collect_type_holes(res, holes);
        }
        Type::Comp(_, body, _) | Type::Lam(_, body, _) | Type::Via(body, _, _) | Type::Proj(body, _, _) => {
            collect_type_holes(body, holes);
        }
        Type::Forall(binders, body, _) => {
            for b in binders {
                if let Some(a) = &mut b.ann {
                    collect_type_holes(a, holes);
                }
            }
            collect_type_holes(body, holes);
        }
        Type::Constraint(cs, body, _) => {
            for c in cs {
                match c {
                    Oblig::Class(cl) => for a in &mut cl.args { collect_type_holes(a, holes); },
                    Oblig::Pred(t) | Oblig::Preserves { pred: t, .. } => collect_type_holes(t, holes),
                    Oblig::Splice(tm, sp) => {
                        let idx = holes.len();
                        holes.push(HoleExpr::Slot { kind: SpliceKind::Constraints, body: tm.clone() });
                        **tm = Term::SpliceHole { kind: SpliceKind::Constraints, idx, span: *sp };
                    }
                }
            }
            collect_type_holes(body, holes);
        }
        Type::Refine { base, pred, .. } => {
            collect_type_holes(base, holes);
            collect_type_holes(pred, holes);
        }
        Type::Tuple(ts, _) | Type::List(ts, _) | Type::Infix(ts, _, _) => {
            for t in ts { collect_type_holes(t, holes); }
        }
        _ => {}
    }
}

#[crate::grows_stack]
pub fn collect_inst_holes(i: &mut InstDecl, holes: &mut Vec<HoleExpr>) {
    for c in &mut i.ctx {
        match c {
            Oblig::Class(cl) => for a in &mut cl.args { collect_type_holes(a, holes); },
            Oblig::Pred(t) | Oblig::Preserves { pred: t, .. } => collect_type_holes(t, holes),
            Oblig::Splice(tm, sp) => {
                let idx = holes.len();
                holes.push(HoleExpr::Slot { kind: SpliceKind::Constraints, body: tm.clone() });
                **tm = Term::SpliceHole { kind: SpliceKind::Constraints, idx, span: *sp };
            }
        }
    }
    collect_type_holes(&mut i.target, holes);
    for m in &mut i.methods {
        for p in &mut m.pats { collect_pat_holes(p, holes); }
        for term in m.terms_mut() { collect_template_holes_with_macros(term, holes, false); }
        for l in &mut m.locals {
            match l {
                LocalDecl::Eq { pats, body, .. } => {
                    for p in pats { collect_pat_holes(p, holes); }
                    collect_template_holes_with_macros(body, holes, false);
                }
                LocalDecl::Bind { pat, body, .. }
                | LocalDecl::Lazy { pat, body, .. } => {
                    collect_pat_holes(pat, holes);
                    collect_template_holes_with_macros(body, holes, false);
                }
                LocalDecl::Sig { .. } => {}
            }
        }
    }
    for b in &mut i.repr_builders { collect_template_holes_with_macros(&mut b.body, holes, false); }
    for j in &mut i.repr_justifies { collect_template_holes_with_macros(&mut j.proof, holes, false); }
    for s in &mut i.repr_specializes {
        collect_template_holes_with_macros(&mut s.rhs, holes, false);
        if let Some(j) = &mut s.justify { collect_template_holes_with_macros(j, holes, false); }
    }
}

#[crate::grows_stack]
fn collect_template_holes_with_macros(t: &mut Term, holes: &mut Vec<HoleExpr>, macros: bool) {
    match t {
        Term::Var(_)
        | Term::Con(_)
        | Term::Int(_, _)
        | Term::Float(_, _)
        | Term::Str(_, _) | Term::Bytes(_, _)
        | Term::Char(_, _) | Term::Sym(_, _)
        | Term::Unit(_)
        | Term::Hole(_)
        | Term::SeqOp(_, _)
        | Term::SpliceHole { .. } => {}
        Term::Splice { kind, body, span } => {
            let idx = holes.len();
            let kind = *kind;
            match kind {
                SpliceKind::Term => holes.push(HoleExpr::Term(body.clone())),
                other => holes.push(HoleExpr::Slot { kind: other, body: body.clone() }),
            }
            *t = Term::SpliceHole { kind, idx, span: *span };
        }
        Term::MacroCall { .. } if !macros => {},
        Term::MacroCall { path, args, span } => {
            let idx = holes.len();
            holes.push(HoleExpr::Macro {
                path: (**path).clone(),
                args: (**args).clone(),
                span: *span,
            });
            *t = Term::SpliceHole { kind: SpliceKind::Term, idx, span: *span };
        }
        Term::App(f, args, _) => {
            collect_template_holes_with_macros(f, holes, macros);
            for a in args {
                collect_template_holes_with_macros(a, holes, macros);
            }
        }
        Term::Lam(pats, body, _) => {
            for p in pats { collect_pat_holes(p, holes); }
            collect_template_holes_with_macros(body, holes, macros);
        }
        Term::Let(decls, body, _) | Term::Letrec(decls, body, _) => {
            for d in decls {
                match d {
                    LocalDecl::Eq { pats, body, .. } => {
                        for p in pats { collect_pat_holes(p, holes); }
                        collect_template_holes_with_macros(body, holes, macros);
                    }
                    LocalDecl::Bind { pat, body, .. }
                    | LocalDecl::Lazy { pat, body, .. } => {
                        collect_pat_holes(pat, holes);
                        collect_template_holes_with_macros(body, holes, macros);
                    }
                    LocalDecl::Sig { .. } => {}
                }
            }
            collect_template_holes_with_macros(body, holes, macros);
        }
        Term::If { cond, then, els, .. } => {
            collect_template_holes_with_macros(cond, holes, macros);
            collect_template_holes_with_macros(then, holes, macros);
            collect_template_holes_with_macros(els, holes, macros);
        }
        Term::Case(scrut, alts, _) => {
            collect_template_holes_with_macros(scrut, holes, macros);
            for alt in alts {
                match alt {
                    Alt::Arm(arm) => {
                        collect_pat_holes(&mut arm.pat, holes);
                        if let Some(g) = &mut arm.guard {
                            collect_template_holes_with_macros(g, holes, macros);
                        }
                        collect_template_holes_with_macros(&mut arm.body, holes, macros);
                    }
                    Alt::Splice(tm, s) => {
                        let idx = holes.len();
                        holes.push(HoleExpr::Slot { kind: SpliceKind::Alts, body: tm.clone() });
                        **tm = Term::SpliceHole { kind: SpliceKind::Alts, idx, span: *s };
                    }
                }
            }
        }
        Term::Ann(e, ty, _) => {
            collect_template_holes_with_macros(e, holes, macros);
            collect_type_holes(ty, holes);
        }
        Term::Forget { value, .. } => collect_template_holes_with_macros(value, holes, macros),
        Term::Narrow { value, witness, .. } => {
            collect_template_holes_with_macros(value, holes, macros);
            collect_template_holes_with_macros(witness, holes, macros);
        }
        Term::Infix(ts, _, _) => {
            for x in ts {
                collect_template_holes_with_macros(x, holes, macros);
            }
        }
        Term::Neg(e, _) => collect_template_holes_with_macros(e, holes, macros),
        Term::Tuple(ts, _) | Term::List(ts, _) => {
            for x in ts {
                collect_template_holes_with_macros(x, holes, macros);
            }
        }
        Term::Map(kvs, _) => {
            for (k, v) in kvs {
                collect_template_holes_with_macros(k, holes, macros);
                collect_template_holes_with_macros(v, holes, macros);
            }
        }
        Term::Range(start, step, end, _) => {
            collect_template_holes_with_macros(start, holes, macros);
            if let Some(x) = step {
                collect_template_holes_with_macros(x, holes, macros);
            }
            collect_template_holes_with_macros(end, holes, macros);
        }
        Term::Proj(e, _, _) => collect_template_holes_with_macros(e, holes, macros),
        Term::ProjSplice { base, field_expr, .. } => {
            collect_template_holes_with_macros(base, holes, macros);
            let idx = holes.len();
            let sp = field_expr.span();
            holes.push(HoleExpr::Term(field_expr.clone()));
            **field_expr = Term::SpliceHole { kind: SpliceKind::Term, idx, span: sp };
        }
        Term::Optic(segs, _) => collect_optic_holes(segs, holes, macros),
        Term::Record { spread, fields, .. } => {
            if let Some(sp) = spread {
                collect_template_holes_with_macros(sp, holes, macros);
            }
            collect_field_init_holes(fields, holes, macros);
        }
        Term::Do { stmts, .. } => {
            for s in stmts {
                match s {
                    DoStmt::Bind { pat, term, .. } => {
                        collect_pat_holes(pat, holes);
                        collect_template_holes_with_macros(term, holes, macros);
                    }
                    DoStmt::Using { pat, term, close, .. } => {
                        collect_pat_holes(pat, holes);
                        collect_template_holes_with_macros(term, holes, macros);
                        if let Some(close) = close { collect_template_holes_with_macros(close, holes, macros); }
                    }
                    DoStmt::Expr { term, .. } => {
                        collect_template_holes_with_macros(term, holes, macros)
                    }
                    DoStmt::Let { decls, .. } => {
                        for decl in decls {
                            match decl {
                                LocalDecl::Eq { pats, body, .. } => {
                                    for p in pats { collect_pat_holes(p, holes); }
                                    collect_template_holes_with_macros(body, holes, macros)
                                }
                                LocalDecl::Bind { pat, body, .. }
                                | LocalDecl::Lazy { pat, body, .. } => {
                                    collect_pat_holes(pat, holes);
                                    collect_template_holes_with_macros(body, holes, macros)
                                }
                                LocalDecl::Sig { .. } => {}
                            }
                        }
                    }
                    DoStmt::Splice { body, span } => {
                        let idx = holes.len();
                        holes.push(HoleExpr::Slot { kind: SpliceKind::Stmts, body: Box::new(body.clone()) });
                        *body = Term::SpliceHole { kind: SpliceKind::Stmts, idx, span: *span };
                    }
                }
            }
        }
        Term::Handle(e, h, _) => {
            collect_template_holes_with_macros(e, holes, macros);
            collect_template_holes_with_macros(h, holes, macros);
        }
        Term::TryCatch { body, arms, .. } => {
            collect_template_holes_with_macros(body, holes, macros);
            for arm in arms {
                collect_pat_holes(&mut arm.pat, holes);
                if let Some(guard) = &mut arm.guard {
                    collect_template_holes_with_macros(guard, holes, macros);
                }
                collect_template_holes_with_macros(&mut arm.body, holes, macros);
            }
        }
        Term::Handler(h) => {
            if let Some((ret_pat, ret_body)) = &mut h.ret_clause {
                collect_pat_holes(ret_pat, holes);
                collect_template_holes_with_macros(ret_body, holes, macros);
            }
            for c in &mut h.clauses {
                for p in &mut c.pats {
                    collect_pat_holes(p, holes);
                }
                collect_template_holes_with_macros(&mut c.body, holes, macros);
            }
        }
        Term::With { value, body, .. } => {
            collect_template_holes_with_macros(value, holes, macros);
            collect_template_holes_with_macros(body, holes, macros);
        }
        Term::WithRepr { body, .. } => {
            collect_template_holes_with_macros(body, holes, macros);
        }
        Term::TypeApp(head, _, _) => {
            collect_template_holes_with_macros(head, holes, macros);
        }
        Term::CapApply { head, supplies, .. } => {
            collect_template_holes_with_macros(head, holes, macros);
            for (_, v) in supplies {
                match v {
                    CapSupplyVal::Term(e) => collect_template_holes_with_macros(e, holes, macros),
                    CapSupplyVal::Type(ty) => collect_type_holes(ty, holes),
                    CapSupplyVal::Both(e, ty) => {
                        collect_template_holes_with_macros(e, holes, macros);
                        collect_type_holes(ty, holes);
                    }
                }
            }
        }
        Term::CpsWrap(e, _) => collect_template_holes_with_macros(e, holes, macros),
        Term::Quote { body, .. } => collect_template_holes_with_macros(body, holes, macros),
        Term::QuoteBlock { body, .. } => match body {
            QuoteBody::Decls(decls) => collect_decl_template_holes(decls, holes),
            QuoteBody::Type(ty) => collect_type_holes(ty, holes),
            QuoteBody::Instance(inst) => collect_inst_holes(inst, holes),
            QuoteBody::Value(tm) => collect_template_holes_with_macros(tm, holes, macros),
        },
        Term::TableQuery { kind, .. } => match kind {
            TableQueryKind::Keyed(fields) => collect_field_init_holes(fields, holes, macros),
            TableQueryKind::LatticeIndex(keys) => {
                for k in keys {
                    collect_template_holes_with_macros(k, holes, macros);
                }
            }
        },
    }
}

/// The declaration-template form of [`collect_template_holes`].
#[crate::grows_stack]
pub fn collect_decl_template_holes(decls: &mut Vec<Decl>, holes: &mut Vec<HoleExpr>) {
    let mut dummy_names = Vec::new();
    collect_decl_template_holes_with_names(decls, holes, &mut dummy_names);
}

#[crate::grows_stack]
pub fn collect_decl_template_holes_with_names(
    decls: &mut Vec<Decl>,
    holes: &mut Vec<HoleExpr>,
    name_holes: &mut Vec<usize>,
) {
    for d in decls.iter_mut() {
        collect_decl_holes_inner(d, holes, name_holes);
    }
}

fn lift_name_splice(name: &mut Name, holes: &mut Vec<HoleExpr>, name_holes: &mut Vec<usize>) {
    if let Some(expr) = name.splice_expr().cloned() {
        let idx = holes.len();
        holes.push(HoleExpr::Term(Box::new(expr)));
        name_holes.push(idx);
        name.set_splice_hole(idx);
    }
}

fn collect_field_decl_holes(fields: &mut [FieldDecl], holes: &mut Vec<HoleExpr>, name_holes: &mut Vec<usize>) {
    for f in fields {
        match f {
            FieldDecl::Field(fi) => {
                lift_name_splice(&mut fi.name, holes, name_holes);
                collect_type_holes(&mut fi.ty, holes);
            }
            FieldDecl::Splice(tm, span) => {
                let idx = holes.len();
                holes.push(HoleExpr::Slot { kind: SpliceKind::Fields, body: tm.clone() });
                **tm = Term::SpliceHole { kind: SpliceKind::Fields, idx, span: *span };
            }
        }
    }
}

/// A constructor list's holes: each branch's name and type, and a
/// `| $(#ctors cs)` branch as one slot.
fn collect_ctor_holes(ctors: &mut [CtorDecl], holes: &mut Vec<HoleExpr>, name_holes: &mut Vec<usize>) {
    for c in ctors {
        if let Some(tm) = &mut c.splice {
            let idx = holes.len();
            let span = tm.span();
            holes.push(HoleExpr::Slot { kind: SpliceKind::Ctors, body: tm.clone() });
            **tm = Term::SpliceHole { kind: SpliceKind::Ctors, idx, span };
            continue;
        }
        lift_name_splice(&mut c.name, holes, name_holes);
        collect_type_holes(&mut c.ty, holes);
    }
}

#[crate::grows_stack]
fn collect_decl_holes_inner(d: &mut Decl, holes: &mut Vec<HoleExpr>, name_holes: &mut Vec<usize>) {
    match d {
        Decl::Import(_)
        | Decl::Export(_)
        | Decl::Fixity(_)
        | Decl::Foreign(_)
        | Decl::Static(_)
        | Decl::OpaqueType(_)
        | Decl::Prop(_)
        | Decl::TypeFamily(_)
        | Decl::Effect(_) => {}
        Decl::TypeInstance(ti) => {
            for a in &mut ti.lhs_args {
                collect_type_holes(a, holes);
            }
            collect_type_holes(&mut ti.rhs, holes);
        }
        Decl::ValueSig { name, ty, .. } => {
            lift_name_splice(name, holes, name_holes);
            collect_type_holes(ty, holes);
        }
        Decl::TypeAlias(ta) => {
            lift_name_splice(&mut ta.name, holes, name_holes);
            collect_type_holes(&mut ta.rhs, holes);
        }
        Decl::OpenData(od) => {
            lift_name_splice(&mut od.name, holes, name_holes);
            collect_ctor_holes(&mut od.ctors, holes, name_holes);
        }
        Decl::Extend(ex) => {
            for c in &mut ex.ctors {
                lift_name_splice(&mut c.name, holes, name_holes);
                collect_type_holes(&mut c.ty, holes);
            }
        }
        Decl::Module(m) => collect_decl_template_holes_with_names(&mut m.decls, holes, name_holes),
        Decl::Attributed { inner, .. } => collect_decl_holes_inner(inner, holes, name_holes),
        Decl::Machine(m) => {
            collect_template_holes_with_macros(&mut m.init, holes, false);
            if let Some(obs) = &mut m.observe {
                collect_template_holes_with_macros(obs, holes, false);
            }
        }
        Decl::Signature(s) => {
            lift_name_splice(&mut s.name, holes, name_holes);
            for (_, ty) in &mut s.methods {
                collect_type_holes(ty, holes);
            }
            for eq in &mut s.defaults {
                lift_name_splice(&mut eq.name, holes, name_holes);
                for p in &mut eq.pats { collect_pat_holes(p, holes); }
                for term in eq.terms_mut() { collect_template_holes_with_macros(term, holes, false); }
                for l in &mut eq.locals {
                    match l {
                        LocalDecl::Eq { name, pats, body, .. } => {
                            lift_name_splice(name, holes, name_holes);
                            for p in pats { collect_pat_holes(p, holes); }
                            collect_template_holes_with_macros(body, holes, false);
                        }
                        LocalDecl::Bind { pat, body, .. }
                        | LocalDecl::Lazy { pat, body, .. } => {
                            collect_pat_holes(pat, holes);
                            collect_template_holes_with_macros(body, holes, false);
                        }
                        LocalDecl::Sig { name, ty, .. } => {
                            lift_name_splice(name, holes, name_holes);
                            collect_type_holes(ty, holes);
                        }
                    }
                }
            }
        }
        Decl::Resolve(r) => {
            for clause in &mut r.clauses.clone() {
                for p in &mut clause.methods.iter_mut().flat_map(|e| e.pats.iter_mut()) { collect_pat_holes(p, holes); }
                for eq in &mut clause.methods {
                    for term in eq.terms_mut() { collect_template_holes_with_macros(term, holes, false); }
                }
            }
        }
        Decl::Instance(i) => {
            if let Some(name) = &mut i.name {
                lift_name_splice(name, holes, name_holes);
            }
            collect_inst_holes(i, holes)
        }
        Decl::Data(data) => {
            lift_name_splice(&mut data.name, holes, name_holes);
            match &mut data.body {
                DataBody::Record { ctor, fields } => {
                    if let Some(c) = ctor {
                        lift_name_splice(c, holes, name_holes);
                    }
                    collect_field_decl_holes(fields, holes, name_holes);
                }
                DataBody::Ctors(cs) => collect_ctor_holes(cs, holes, name_holes),
            }
        }
        Decl::Codata(c) => {
            lift_name_splice(&mut c.name, holes, name_holes);
            collect_field_decl_holes(&mut c.fields, holes, name_holes);
        }
        Decl::Meta(meta) => match meta {
            MetaDecl::Table { name, fields, .. } => {
                lift_name_splice(name, holes, name_holes);
                collect_field_decl_holes(fields, holes, name_holes);
            }
            MetaDecl::Rule { name, ty, body, .. } => {
                lift_name_splice(name, holes, name_holes);
                if let Some(t) = ty {
                    collect_type_holes(t, holes);
                }
                collect_template_holes_with_macros(body, holes, false);
            }
            MetaDecl::Lint { name, body, .. } => {
                lift_name_splice(name, holes, name_holes);
                collect_template_holes_with_macros(body, holes, false);
            }
            MetaDecl::Test { body, .. } => {
                collect_template_holes_with_macros(body, holes, false);
            }
            MetaDecl::FnSig { name, ty, .. } => {
                lift_name_splice(name, holes, name_holes);
                collect_type_holes(ty, holes);
            }
            MetaDecl::FnEq { eq } => {
                let eq = std::sync::Arc::make_mut(eq);
                lift_name_splice(&mut eq.name, holes, name_holes);
                for p in &mut eq.pats { collect_pat_holes(p, holes); }
                for term in eq.terms_mut() { collect_template_holes_with_macros(term, holes, false); }
                for l in &mut eq.locals {
                    match l {
                        LocalDecl::Eq { name, pats, body, .. } => {
                            lift_name_splice(name, holes, name_holes);
                            for p in pats { collect_pat_holes(p, holes); }
                            collect_template_holes_with_macros(body, holes, false);
                        }
                        LocalDecl::Bind { pat, body, .. }
                        | LocalDecl::Lazy { pat, body, .. } => {
                            collect_pat_holes(pat, holes);
                            collect_template_holes_with_macros(body, holes, false);
                        }
                        LocalDecl::Sig { name, ty, .. } => {
                            lift_name_splice(name, holes, name_holes);
                            collect_type_holes(ty, holes);
                        }
                    }
                }
            }
            MetaDecl::Fact { payload, .. } => match payload {
                FactPayload::Row(fields) => collect_field_init_holes(fields, holes, false),
                FactPayload::LatticeCell { keys, value } => {
                    for k in keys { collect_template_holes_with_macros(k, holes, false); }
                    collect_template_holes_with_macros(value, holes, false);
                }
            },
            MetaDecl::UseMeta { args, .. } => {
                for a in args { collect_template_holes_with_macros(a, holes, false); }
            }
            MetaDecl::Snapshot { options, source, .. } => {
                for (_, val) in options { collect_template_holes_with_macros(val, holes, false); }
                if let Some(s) = source { collect_template_holes_with_macros(s, holes, false); }
            }
            MetaDecl::Insert { table, rows, .. } => {
                collect_template_holes_with_macros(table, holes, false);
                collect_template_holes_with_macros(rows, holes, false);
            }
            MetaDecl::Lattice { .. } | MetaDecl::Attr { .. } => {}
        },
        Decl::Prim(p) => {
            if let Some(s) = &mut p.spec {
                collect_template_holes_with_macros(s, holes, false);
            }
            for b in &mut p.bodies {
                for w in &mut b.when {
                    collect_template_holes_with_macros(w, holes, false);
                }
                if let Some(j) = &mut b.justify {
                    collect_template_holes_with_macros(j, holes, false);
                }
            }
        }
        Decl::Equation { eq, .. } => {
            let eq = std::sync::Arc::make_mut(eq);
            lift_name_splice(&mut eq.name, holes, name_holes);
            for p in &mut eq.pats { collect_pat_holes(p, holes); }
            for term in eq.terms_mut() { collect_template_holes_with_macros(term, holes, false); }
            for l in &mut eq.locals {
                match l {
                    LocalDecl::Eq { name, pats, body, .. } => {
                        lift_name_splice(name, holes, name_holes);
                        for p in pats { collect_pat_holes(p, holes); }
                        collect_template_holes_with_macros(body, holes, false);
                    }
                    LocalDecl::Bind { pat, body, .. }
                    | LocalDecl::Lazy { pat, body, .. } => {
                        collect_pat_holes(pat, holes);
                        collect_template_holes_with_macros(body, holes, false);
                    }
                    LocalDecl::Sig { name, ty, .. } => {
                        lift_name_splice(name, holes, name_holes);
                        collect_type_holes(ty, holes);
                    }
                }
            }
        }
    }
}

// --------------------------------------------------- WIT: component interfaces

/// A parsed WIT package (WebAssembly and WASI specification section 3):
/// `package ns:name@version;` with the `interface` and `world` items it
/// declares. WIT describes shapes and resource interfaces only; the
/// functional laws of a binding stay in the language's own contracts.
#[derive(Clone, Debug)]
pub struct WitPackage {
    /// `ns:name`, e.g. `example:codec`.
    pub name: String,
    /// The `@version` suffix when written.
    pub version: Option<String>,
    pub interfaces: Vec<WitInterface>,
    pub worlds: Vec<WitWorld>,
    pub span: Span,
}

impl WitPackage {
    /// The package identity recorded in artifacts: `ns:name@version`
    /// with the version spelled `@0` when absent.
    pub fn identity(&self) -> String {
        match &self.version {
            Some(v) => format!("{}@{}", self.name, v),
            None => format!("{}@0", self.name),
        }
    }

    /// The interface named `name`, if the package declares it.
    pub fn interface(&self, name: &str) -> Option<&WitInterface> {
        self.interfaces.iter().find(|i| i.name == name)
    }
}

#[derive(Clone, Debug)]
pub struct WitInterface {
    pub name: String,
    pub items: Vec<WitItem>,
    pub span: Span,
}

impl WitInterface {
    /// The type definitions of the interface, in declaration order.
    pub fn typedefs(&self) -> impl Iterator<Item = &WitTypeDef> {
        self.items.iter().filter_map(|i| match i {
            WitItem::Type(t) => Some(t),
            _ => None,
        })
    }

    /// The functions of the interface, in declaration order.
    pub fn funcs(&self) -> impl Iterator<Item = &WitFunc> {
        self.items.iter().filter_map(|i| match i {
            WitItem::Func(f) => Some(f),
            _ => None,
        })
    }

    /// The resources of the interface, in declaration order.
    pub fn resources(&self) -> impl Iterator<Item = &WitResource> {
        self.items.iter().filter_map(|i| match i {
            WitItem::Resource(r) => Some(r),
            _ => None,
        })
    }
}

#[derive(Clone, Debug)]
pub enum WitItem {
    Type(WitTypeDef),
    Func(WitFunc),
    Resource(WitResource),
}

#[derive(Clone, Debug)]
pub struct WitTypeDef {
    pub name: String,
    pub kind: WitTypeDefKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum WitTypeDefKind {
    /// `enum e { a, b }`: payloads are forbidden.
    Enum(Vec<WitCase>),
    /// `record r { x: t, ... }`.
    Record(Vec<WitField>),
    /// `variant v { a(t), b }`: cases carry optional payloads.
    Variant(Vec<WitCase>),
    /// `flags f { a, b }`.
    Flags(Vec<String>),
    /// `union u { t1, t2 }`: a variant with positional cases.
    Union(Vec<WitType>),
    /// `type n = t`.
    Alias(WitType),
}

#[derive(Clone, Debug)]
pub struct WitCase {
    pub name: String,
    pub payload: Option<WitType>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WitField {
    pub name: String,
    pub ty: WitType,
    pub span: Span,
}

/// A `resource r { ... }`: an opaque host-owned object whose values cross
/// the boundary as `own<r>`/`borrow<r>` handles, never as host pointers
/// (WebAssembly and WASI specification section 4).
#[derive(Clone, Debug)]
pub struct WitResource {
    pub name: String,
    pub items: Vec<WitResourceItem>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum WitResourceItem {
    /// `constructor(x: t, ...);`.
    Constructor { params: Vec<WitParam>, span: Span },
    /// `m: func(x: t, ...) -> u;`.
    Method {
        name: String,
        params: Vec<WitParam>,
        result: Option<WitType>,
        span: Span,
    },
}

#[derive(Clone, Debug)]
pub struct WitFunc {
    pub name: String,
    pub params: Vec<WitParam>,
    pub result: Option<WitType>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WitParam {
    pub name: String,
    pub ty: WitType,
    pub span: Span,
}

/// A WIT value type (the interface type grammar).
#[derive(crate::StackClone, Debug)]
pub enum WitType {
    Bool(Span),
    U8(Span),
    U16(Span),
    U32(Span),
    U64(Span),
    S8(Span),
    S16(Span),
    S32(Span),
    S64(Span),
    F32(Span),
    F64(Span),
    Char(Span),
    Str(Span),
    List(Box<WitType>, Span),
    Option(Box<WitType>, Span),
    /// `result`, `result<t>`, `result<_, e>`, `result<t, e>`: the ok and
    /// err payloads, each optional.
    Result(Option<Box<WitType>>, Option<Box<WitType>>, Span),
    Tuple(Vec<WitType>, Span),
    /// A reference to a named type of the package.
    Named(String, Span),
    /// `own<r>`: an owned resource handle (ownership transfers).
    Own(String, Span),
    /// `borrow<r>`: a borrowed resource handle (scoped, never owned).
    Borrow(String, Span),
    /// `stream<t>` (WASI 0.3): an asynchronous source or sink, never a
    /// productive `Stream a` (WebAssembly and WASI specification
    /// section 6).
    Stream(Box<WitType>, Span),
    /// `future<t>` (WASI 0.3): a fallible asynchronous completion.
    Future(Box<WitType>, Span),
}

impl WitType {
    pub fn span(&self) -> Span {
        match self {
            WitType::Bool(s)
            | WitType::U8(s)
            | WitType::U16(s)
            | WitType::U32(s)
            | WitType::U64(s)
            | WitType::S8(s)
            | WitType::S16(s)
            | WitType::S32(s)
            | WitType::S64(s)
            | WitType::F32(s)
            | WitType::F64(s)
            | WitType::Char(s)
            | WitType::Str(s)
            | WitType::List(_, s)
            | WitType::Option(_, s)
            | WitType::Result(_, _, s)
            | WitType::Tuple(_, s)
            | WitType::Named(_, s)
            | WitType::Own(_, s)
            | WitType::Borrow(_, s)
            | WitType::Stream(_, s)
            | WitType::Future(_, s) => *s,
        }
    }
}

/// A `world`: the imports and exports of a component, naming package
/// interfaces (WebAssembly and WASI specification sections 2 and 5: a
/// world lists its imports; linking supplies the concrete capabilities).
#[derive(Clone, Debug)]
pub struct WitWorld {
    pub name: String,
    pub imports: Vec<WitWorldItem>,
    pub exports: Vec<WitWorldItem>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct WitWorldItem {
    /// The referenced interface name (`export decoder;`).
    pub iface: String,
    pub span: Span,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Span;

    #[test]
    fn collects_and_substitutes_multislot_template_holes() {
        let s = Span::new(0, 0);
        let x = Name::new("x", s);
        let hole_term = Term::Splice {
            kind: SpliceKind::Term,
            body: Box::new(Term::Var(VarPath { quals: vec![], name: x.clone() })),
            span: s,
        };
        let mut term = Term::QuoteBlock {
            kind: QuoteKind::Value,
            body: QuoteBody::Value(Box::new(Term::Do {
                provider: None,
                stmts: vec![
                    DoStmt::Splice {
                        body: Term::Var(VarPath { quals: vec![], name: Name::new("ss", s) }),
                        span: s,
                    },
                    DoStmt::Expr {
                        term: Term::Case(
                            Box::new(hole_term),
                            vec![Alt::Splice(
                                Box::new(Term::Var(VarPath { quals: vec![], name: Name::new("alts", s) })),
                                s,
                            )],
                            s,
                        ),
                        span: s,
                    },
                ],
                span: s,
            })),
            span: s,
        };
        let mut holes = Vec::new();
        collect_template_holes(&mut term, &mut holes);
        assert_eq!(holes.len(), 3);
        assert!(matches!(&holes[0], HoleExpr::Slot { kind: SpliceKind::Stmts, .. }));
        assert!(matches!(&holes[1], HoleExpr::Term(_)));
        assert!(matches!(&holes[2], HoleExpr::Slot { kind: SpliceKind::Alts, .. }));

        let vals = vec![Term::Int("1".into(), s), Term::Int("2".into(), s), Term::Int("3".into(), s)];
        let subst = subst_holes(&term, &vals);
        match subst {
            Term::QuoteBlock { body: QuoteBody::Value(inner), .. } => match *inner {
                Term::Do { stmts, .. } => {
                    assert!(matches!(&stmts[0], DoStmt::Splice { body: Term::Int(n, _), .. } if n == "1"));
                    match &stmts[1] {
                        DoStmt::Expr { term: Term::Case(scrut, alts, _), .. } => {
                            assert!(matches!(&**scrut, Term::Int(n, _) if n == "2"));
                            assert!(matches!(&alts[0], Alt::Splice(b, _) if matches!(&**b, Term::Int(n, _) if n == "3")));
                        }
                        other => panic!("unexpected inner expr: {other:?}"),
                    }
                }
                other => panic!("unexpected quote body: {other:?}"),
            },
            other => panic!("unexpected term: {other:?}"),
        }
    }

    #[test]
    fn hyg_term_handles_optic_and_type_app() {
        let s = Span::new(0, 0);
        let mut counter = 0usize;
        let mut fresh = |base: &str| {
            counter += 1;
            format!("{base}_{counter}")
        };
        let resolve = |site: &RefSite| Some(("core".to_string(), site.name.clone()));
        let mut cx = HygCx {
            resolve: &resolve,
            fresh: &mut fresh,
            own_values: vec![],
            own_types: vec![],
            owned_declarations: vec![],
        };
        let mut scope = HygScope::new();
        let tm = Term::TypeApp(
            Box::new(Term::Optic(
                vec![
                    OpticSeg::Field(Name::new("items", s)),
                    OpticSeg::Ix(Box::new(Term::Int("0".into(), s)), s),
                ],
                s,
            )),
            TypeArg::Ty(Type::Con(ConPath { segments: vec![Name::new("Int", s)] }, s)),
            s,
        );
        let rewritten = hyg_term(&tm, &mut cx, &mut scope).expect("hyg_term should succeed");
        assert!(matches!(rewritten, Term::TypeApp(_, TypeArg::Ty(Type::Con(..)), _)));
    }

    #[test]
    fn proj_splice_name_splice_and_type_subst_gaps_work() {
        let s = Span::new(0, 0);
        // Gap (d): ProjSplice hole lifting + collapse to Term::Proj
        let mut tm = Term::ProjSplice {
            base: Box::new(Term::Var(VarPath { quals: vec![], name: Name::new("a", s) })),
            field_expr: Box::new(Term::Proj(
                Box::new(Term::Var(VarPath { quals: vec![], name: Name::new("f", s) })),
                Name::new("name", s),
                s,
            )),
            span: s,
        };
        let mut holes = Vec::new();
        collect_template_holes(&mut tm, &mut holes);
        assert_eq!(holes.len(), 1);
        assert!(matches!(holes[0], HoleExpr::Term(_)));
        let collapsed = subst_holes(&tm, &[Term::Str("email".into(), s)]);
        assert!(matches!(collapsed, Term::Proj(_, ref n, _) if n.text == "email"));

        // Gap (b): Name splice lifting in decls
        let mut decls = vec![Decl::ValueSig {
            name: Name::with_splice(Term::Var(VarPath { quals: vec![], name: Name::new("sym", s) }), s),
            modifier: None,
            ty: Type::Splice(Box::new(Term::Var(VarPath { quals: vec![], name: Name::new("ty", s) })), s),
            span: s,
        }];
        let mut dh = Vec::new();
        let mut nh = Vec::new();
        collect_decl_template_holes_with_names(&mut decls, &mut dh, &mut nh);
        assert_eq!(dh.len(), 2);
        assert_eq!(nh, vec![0]);

        // Type & constraint substitution + Term::List flattening in DoStmt::Splice
        let type_val = Term::QuoteBlock {
            kind: QuoteKind::Type,
            body: QuoteBody::Type(Box::new(Type::Con(
                ConPath { segments: vec![Name::new("Int", s)] },
                s,
            ))),
            span: s,
        };
        let sub_decl = subst_holes_decl(
            &decls[0],
            &[Term::Sym("foo".into(), s), type_val],
        );
        match sub_decl {
            Decl::ValueSig { ty, .. } => {
                assert!(matches!(ty, Type::Con(ref cp, _) if cp.parts() == ["Int"]));
            }
            other => panic!("expected ValueSig, got {other:?}"),
        }

        let do_tmpl = Term::Do {
            provider: None,
            stmts: vec![DoStmt::Splice {
                body: Term::SpliceHole { kind: SpliceKind::Stmts, idx: 0, span: s },
                span: s,
            }],
            span: s,
        };
        let flattened = subst_holes(
            &do_tmpl,
            &[Term::List(vec![Term::Int("10".into(), s), Term::Int("20".into(), s)], s)],
        );
        match flattened {
            Term::Do { stmts, .. } => assert_eq!(stmts.len(), 2),
            other => panic!("expected Do, got {other:?}"),
        }
    }
}
