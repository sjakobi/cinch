//! Relational metaprogramming data model, lattices, and built-in table schemas.
//!
//! Mirrors the future self-hosted `Cinch.MetaTables.cinch` module 1-to-1:
//! - `MetaValue` / `MetaData`: structural equality, total order, deterministic
//!   128-bit content hashing, canonical binary & JSON round-trip.
//! - `CanonicalRows`: compact Structure-of-Arrays (`Arc<[u32]>` / `Arc<[u64]>`)
//!   snapshot of converged tables/lattices.
//!   HARD INVARIANT: `CanonicalRows` NEVER stores `DerivationId` or
//!   `DerivationTrace`, keeping Shake/Salsa early cutoff (`query.rs`) strictly
//!   dependent on semantic row content.
//! - `LatticeSpec` / `LatticeKind`: `widen` (`#[widen-after(n)]`, default 8),
//!   8 built-in certified combinators (`BoolOr`, `BoolAnd`, `MaxNat`/`MinNat`,
//!   `Set` small `u64` & sparse `(u32, u64)` bitset, `Map`, `Const` with default
//!   `#[check-conflicts]`, `Priority`, `ProductRecord`), plus `Interval` and
//!   3-tier certification (`#[unchecked-lattice]`).
//! - `TableRegistry`: built-in `meta/*` (Steps 1–4, incl. `meta/source-decls`)
//!   and all 15 writable `compiler/*` sinks + dynamic `attr/<name>` synthesis.

use crate::ast::{Attribute, FieldDecl, MetaDecl, Type as AstType};
use crate::lexer::Span;
use crate::pkg::MetaCapability;
use crate::types::Ty;
use serde_json::{json, Value as JsonValue};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

pub const DEFAULT_WIDEN_AFTER: u8 = 8;

/// Dense table identifier within a `TableRegistry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableId(pub u32);

/// Opaque handle into `meta_eval::ProvenanceArena`.
/// NEVER stored inside `CanonicalRows` or `FlatTable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DerivationId(pub u32);

/// Visibility / compilation boundary of a relational table read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MetaScope {
    Local,
    Package,
    World,
}

impl MetaScope {
    pub fn as_str(self) -> &'static str {
        match self {
            MetaScope::Local => "local",
            MetaScope::Package => "package",
            MetaScope::World => "world",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TableKind {
    SetTable,
    Lattice,
    AttrTable,
}

impl TableKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TableKind::SetTable => "Table",
            TableKind::Lattice => "Lattice",
            TableKind::AttrTable => "AttrTable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TableStep {
    Step1Parse,
    Step2ResolveDerive,
    Step3CoreLint,
    Step4World,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PopulationMode {
    Eager,
    DemandDriven,
    WritableSink(MetaCapability),
    UserDefined,
}

/// Deterministic 128-bit FNV-1a hash over canonical byte encodings.
/// Independent of process `RandomState`, pointers, or host endianness.
pub fn meta_hash_128(bytes: &[u8]) -> u128 {
    const FNV_OFFSET_BASIS: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const FNV_PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let mut h = FNV_OFFSET_BASIS;
    for &b in bytes {
        h ^= b as u128;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// Deterministic 64-bit hash derived from `meta_hash_128`.
#[inline]
pub fn meta_hash_64(bytes: &[u8]) -> u64 {
    let h = meta_hash_128(bytes);
    (h as u64) ^ ((h >> 64) as u64).rotate_left(29)
}

/// Deterministic synthetic symbol derivation (no global atomic counters).
pub fn deterministic_synthetic_symbol(
    defining_module: &str,
    target_symbol: &str,
    rule_symbol: &str,
    row_hash_128: u128,
) -> String {
    let hi = (row_hash_128 >> 64) as u64;
    format!("{defining_module}/{target_symbol}${rule_symbol}#{hi:016x}")
}

// Qualified symbol spelling.
//
// The compiler names a declaration by its global identity, the declaring
// module and the member joined by a dot (`Main.compute`,
// `data/reflect.module-path`). That spelling stays inside the compiler. A
// meta `Symbol` spells the same declaration the way a tick literal does,
// module path segments then the member, all slash separated
// (`'Main/compute`, `'data/reflect/module-path`), so a rule can compare a
// table column against a literal.
//
// The conversion happens at two points and nowhere else: `meta_symbol`
// where a compiler identity becomes a meta value (the fact producers), and
// `global_of_meta_symbol` where a meta symbol is resolved back to a
// compiler identity (the sink consumers). It cannot happen at table
// insertion keyed on the column type: a Symbol column also carries kind
// tags and rule-made symbols, and the forward map is not idempotent for a
// member that itself contains a dot (an instance method
// `Main.ShowInt.show` is `Main/ShowInt.show`, which a second pass would
// turn into `Main/ShowInt/show`).

/// The meta symbol of a compiler global identity. A module name never
/// contains a dot, so the first dot separates the module from the member.
/// An identity with no module (a builtin type, a local) is its own symbol.
pub fn meta_symbol(global: &str) -> String {
    match global.split_once('.') {
        Some((module, member)) if !module.is_empty() && !member.is_empty() => format!("{module}/{member}"),
        _ => global.to_string(),
    }
}

/// The meta symbol of `member` declared in `module`.
pub fn qualified_meta_symbol(module: &str, member: &str) -> String {
    format!("{module}/{member}")
}

/// Split a qualified meta symbol into its module path and member. The
/// member starts after the last slash that ends a module segment, which is
/// a slash preceded by a name character: an operator member made of
/// symbol characters may itself contain slashes (`'Main//` is the operator
/// `/` of `Main`). `None` for an unqualified symbol.
pub fn split_meta_symbol(sym: &str) -> Option<(&str, &str)> {
    let bytes = sym.as_bytes();
    let is_name_byte = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'\'') || b >= 0x80;
    let cut = (1..bytes.len().saturating_sub(1))
        .rev()
        .find(|&i| bytes[i] == b'/' && is_name_byte(bytes[i - 1]))?;
    Some((&sym[..cut], &sym[cut + 1..]))
}

/// The compiler global identity a meta symbol names: the inverse of
/// `meta_symbol`. An unqualified symbol is returned unchanged.
pub fn global_of_meta_symbol(sym: &str) -> String {
    match split_meta_symbol(sym) {
        Some((module, member)) => format!("{module}.{member}"),
        None => sym.to_string(),
    }
}

/// Runtime value universe for relational `meta table` and `meta lattice` cells.
#[derive(crate::StackClone, Debug)]
pub enum MetaValue {
    Unit,
    Bool(bool),
    Int(i128),
    Nat(u128),
    Char(char),
    String(String),
    Bytes(Vec<u8>),
    // Reflection handles
    Symbol(String),
    ModulePath(String),
    TypeId(String),
    TypeExpr(String),
    Scheme(String),
    Span(u32, u32),
    ExpId(u32),
    CoreExprId(u32),
    CoreVarId(u32),
    CoreBlockId(u32),
    DeclAst(String),
    ExprAst(String),
    /// A side of a kernel-checked lemma's equation, named by the lemma's
    /// symbol: its left side as a rewrite pattern, its right side as the
    /// template the pattern rewrites to.
    ExprPattern(String),
    ExprTemplate(String),
    // Finite containers & products
    Option(Option<Box<MetaValue>>),
    List(Vec<MetaValue>),
    Set(Vec<MetaValue>),
    Map(Vec<(MetaValue, MetaValue)>),
    Tuple(Vec<MetaValue>),
    Adt {
        ctor: String,
        tag: u32,
        fields: Vec<MetaValue>,
    },
    Record {
        fields: Vec<(String, MetaValue)>,
    },
    // Lattice special cells (Const / Priority)
    Bottom,
    Conflict(Box<MetaValue>, Box<MetaValue>),
}

impl MetaValue {
    /// The `Symbol` of a compiler global identity (`Main.compute` is
    /// `'Main/compute`), see `meta_symbol`.
    pub fn global_symbol(global: &str) -> Self {
        MetaValue::Symbol(meta_symbol(global))
    }

    /// Construct a canonically sorted and deduplicated `MetaValue::Set`.
    pub fn set(mut elems: Vec<MetaValue>) -> Self {
        elems.sort_by(MetaValue::meta_compare);
        elems.dedup_by(|a, b| a.meta_eq(b));
        MetaValue::Set(elems)
    }

    /// Construct a canonically key-sorted `MetaValue::Map` (last value wins on duplicate keys).
    #[crate::grows_stack]
    pub fn map(mut entries: Vec<(MetaValue, MetaValue)>) -> Self {
        entries.sort_by(|(ka, _), (kb, _)| ka.meta_compare(kb));
        let mut out: Vec<(MetaValue, MetaValue)> = Vec::with_capacity(entries.len());
        for (k, v) in entries {
            if let Some((last_k, last_v)) = out.last_mut() {
                if last_k.meta_eq(&k) {
                    *last_v = v;
                    continue;
                }
            }
            out.push((k, v));
        }
        MetaValue::Map(out)
    }

    /// Construct a canonicalized `MetaValue::Conflict` (`left <= right` by `meta_compare`).
    pub fn conflict(a: MetaValue, b: MetaValue) -> Self {
        if a.meta_compare(&b) != Ordering::Greater {
            MetaValue::Conflict(Box::new(a), Box::new(b))
        } else {
            MetaValue::Conflict(Box::new(b), Box::new(a))
        }
    }

    fn tag_id(&self) -> u8 {
        match self {
            MetaValue::Unit => 0,
            MetaValue::Bool(_) => 1,
            MetaValue::Int(_) => 2,
            MetaValue::Nat(_) => 3,
            MetaValue::Char(_) => 4,
            MetaValue::String(_) => 5,
            MetaValue::Bytes(_) => 6,
            MetaValue::Symbol(_) => 7,
            MetaValue::ModulePath(_) => 8,
            MetaValue::TypeId(_) => 9,
            MetaValue::TypeExpr(_) => 10,
            MetaValue::Scheme(_) => 11,
            MetaValue::Span(_, _) => 12,
            MetaValue::ExpId(_) => 13,
            MetaValue::CoreExprId(_) => 14,
            MetaValue::CoreVarId(_) => 15,
            MetaValue::CoreBlockId(_) => 16,
            MetaValue::DeclAst(_) => 18,
            MetaValue::ExprAst(_) => 19,
            MetaValue::Option(_) => 20,
            MetaValue::List(_) => 21,
            MetaValue::Set(_) => 22,
            MetaValue::Map(_) => 23,
            MetaValue::Tuple(_) => 24,
            MetaValue::Adt { .. } => 25,
            MetaValue::Record { .. } => 26,
            MetaValue::Bottom => 27,
            MetaValue::Conflict(_, _) => 28,
            MetaValue::ExprPattern(_) => 29,
            MetaValue::ExprTemplate(_) => 30,
        }
    }

    pub fn as_str_like(&self) -> Option<&str> {
        match self {
            MetaValue::String(s)
            | MetaValue::Symbol(s)
            | MetaValue::ModulePath(s)
            | MetaValue::TypeId(s)
            | MetaValue::TypeExpr(s)
            | MetaValue::ExprPattern(s)
            | MetaValue::ExprTemplate(s)
            | MetaValue::Scheme(s)
            | MetaValue::DeclAst(s)
            | MetaValue::ExprAst(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_u32(&self) -> Option<u32> {
        match self {
            MetaValue::Nat(n) => u32::try_from(*n).ok(),
            MetaValue::Int(i) => u32::try_from(*i).ok(),
            MetaValue::ExpId(id)
            | MetaValue::CoreExprId(id)
            | MetaValue::CoreVarId(id)
            | MetaValue::CoreBlockId(id) => Some(*id),
            _ => None,
        }
    }
}

impl PartialEq for MetaValue {
    fn eq(&self, other: &Self) -> bool {
        self.meta_eq(other)
    }
}

impl Eq for MetaValue {}

impl PartialOrd for MetaValue {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.meta_compare(other))
    }
}

impl Ord for MetaValue {
    #[crate::grows_stack]
    fn cmp(&self, other: &Self) -> Ordering {
        self.meta_compare(other)
    }
}

impl std::hash::Hash for MetaValue {
    #[crate::grows_stack]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.meta_hash().hash(state);
    }
}

/// Total structural equality, ordering, deterministic 128-bit hashing, and
/// canonical binary/JSON serialization for `MetaData`-eligible values.
pub trait MetaData: Sized {
    fn meta_eq(&self, other: &Self) -> bool;
    fn meta_compare(&self, other: &Self) -> Ordering;
    fn meta_hash(&self) -> u128;
    fn to_meta_value(&self) -> MetaValue;
    fn from_meta_value(v: &MetaValue) -> Result<Self, String>;
    fn encode_canonical_bytes(&self, out: &mut Vec<u8>);
    fn decode_canonical_bytes(input: &[u8], cursor: &mut usize) -> Result<Self, String>;
    fn to_canonical_json(&self) -> JsonValue;
    fn from_canonical_json(v: &JsonValue) -> Result<Self, String>;
}

fn enc_u32(v: u32, out: &mut Vec<u8>) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn enc_u128(v: u128, out: &mut Vec<u8>) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn enc_i128(v: i128, out: &mut Vec<u8>) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn enc_str(s: &str, out: &mut Vec<u8>) {
    enc_u32(s.len() as u32, out);
    out.extend_from_slice(s.as_bytes());
}

fn dec_u8(input: &[u8], cursor: &mut usize) -> Result<u8, String> {
    let b = *input
        .get(*cursor)
        .ok_or_else(|| "unexpected EOF decoding MetaValue byte".to_string())?;
    *cursor += 1;
    Ok(b)
}

fn dec_u32(input: &[u8], cursor: &mut usize) -> Result<u32, String> {
    if *cursor + 4 > input.len() {
        return Err("unexpected EOF decoding u32".to_string());
    }
    let mut arr = [0u8; 4];
    arr.copy_from_slice(&input[*cursor..*cursor + 4]);
    *cursor += 4;
    Ok(u32::from_le_bytes(arr))
}

fn dec_u128(input: &[u8], cursor: &mut usize) -> Result<u128, String> {
    if *cursor + 16 > input.len() {
        return Err("unexpected EOF decoding u128".to_string());
    }
    let mut arr = [0u8; 16];
    arr.copy_from_slice(&input[*cursor..*cursor + 16]);
    *cursor += 16;
    Ok(u128::from_le_bytes(arr))
}

fn dec_i128(input: &[u8], cursor: &mut usize) -> Result<i128, String> {
    if *cursor + 16 > input.len() {
        return Err("unexpected EOF decoding i128".to_string());
    }
    let mut arr = [0u8; 16];
    arr.copy_from_slice(&input[*cursor..*cursor + 16]);
    *cursor += 16;
    Ok(i128::from_le_bytes(arr))
}

fn dec_str(input: &[u8], cursor: &mut usize) -> Result<String, String> {
    let len = dec_u32(input, cursor)? as usize;
    if *cursor + len > input.len() {
        return Err("unexpected EOF decoding string".to_string());
    }
    let slice = &input[*cursor..*cursor + len];
    *cursor += len;
    String::from_utf8(slice.to_vec()).map_err(|e| format!("invalid UTF-8 in MetaValue: {e}"))
}

#[crate::grows_stack]
pub fn cmp_meta_slice(a: &[MetaValue], b: &[MetaValue]) -> Ordering {
    for (x, y) in a.iter().zip(b.iter()) {
        let ord = x.meta_compare(y);
        if ord != Ordering::Equal {
            return ord;
        }
    }
    a.len().cmp(&b.len())
}

#[inline]
#[crate::grows_stack]
fn cmp_slice(a: &[MetaValue], b: &[MetaValue]) -> Ordering {
    cmp_meta_slice(a, b)
}

impl MetaData for MetaValue {
    #[crate::grows_stack]
    fn meta_eq(&self, other: &Self) -> bool {
        self.meta_compare(other) == Ordering::Equal
    }

    #[crate::grows_stack]
    fn meta_compare(&self, other: &Self) -> Ordering {
        let ta = self.tag_id();
        let tb = other.tag_id();
        if ta != tb {
            return ta.cmp(&tb);
        }
        match (self, other) {
            (MetaValue::Unit, MetaValue::Unit) | (MetaValue::Bottom, MetaValue::Bottom) => {
                Ordering::Equal
            }
            (MetaValue::Bool(a), MetaValue::Bool(b)) => a.cmp(b),
            (MetaValue::Int(a), MetaValue::Int(b)) => a.cmp(b),
            (MetaValue::Nat(a), MetaValue::Nat(b)) => a.cmp(b),
            (MetaValue::Char(a), MetaValue::Char(b)) => a.cmp(b),
            (MetaValue::String(a), MetaValue::String(b))
            | (MetaValue::Symbol(a), MetaValue::Symbol(b))
            | (MetaValue::ModulePath(a), MetaValue::ModulePath(b))
            | (MetaValue::TypeId(a), MetaValue::TypeId(b))
            | (MetaValue::TypeExpr(a), MetaValue::TypeExpr(b))
            | (MetaValue::ExprPattern(a), MetaValue::ExprPattern(b))
            | (MetaValue::ExprTemplate(a), MetaValue::ExprTemplate(b))
            | (MetaValue::Scheme(a), MetaValue::Scheme(b))
            | (MetaValue::DeclAst(a), MetaValue::DeclAst(b))
            | (MetaValue::ExprAst(a), MetaValue::ExprAst(b)) => a.cmp(b),
            (MetaValue::Bytes(a), MetaValue::Bytes(b)) => a.cmp(b),
            (MetaValue::Span(l1, c1), MetaValue::Span(l2, c2)) => (l1, c1).cmp(&(l2, c2)),
            (MetaValue::ExpId(a), MetaValue::ExpId(b))
            | (MetaValue::CoreExprId(a), MetaValue::CoreExprId(b))
            | (MetaValue::CoreVarId(a), MetaValue::CoreVarId(b))
            | (MetaValue::CoreBlockId(a), MetaValue::CoreBlockId(b)) => a.cmp(b),
            (MetaValue::Option(a), MetaValue::Option(b)) => match (a, b) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Less,
                (Some(_), None) => Ordering::Greater,
                (Some(x), Some(y)) => x.meta_compare(y),
            },
            (MetaValue::List(a), MetaValue::List(b))
            | (MetaValue::Set(a), MetaValue::Set(b))
            | (MetaValue::Tuple(a), MetaValue::Tuple(b)) => cmp_slice(a, b),
            (MetaValue::Map(a), MetaValue::Map(b)) => {
                for ((ka, va), (kb, vb)) in a.iter().zip(b.iter()) {
                    let ok = ka.meta_compare(kb);
                    if ok != Ordering::Equal {
                        return ok;
                    }
                    let ov = va.meta_compare(vb);
                    if ov != Ordering::Equal {
                        return ov;
                    }
                }
                a.len().cmp(&b.len())
            }
            (
                MetaValue::Adt {
                    ctor: ca,
                    tag: ta,
                    fields: fa,
                },
                MetaValue::Adt {
                    ctor: cb,
                    tag: tb,
                    fields: fb,
                },
            ) => ta
                .cmp(tb)
                .then_with(|| ca.cmp(cb))
                .then_with(|| cmp_slice(fa, fb)),
            (MetaValue::Record { fields: fa }, MetaValue::Record { fields: fb }) => {
                for ((na, va), (nb, vb)) in fa.iter().zip(fb.iter()) {
                    let on = na.cmp(nb);
                    if on != Ordering::Equal {
                        return on;
                    }
                    let ov = va.meta_compare(vb);
                    if ov != Ordering::Equal {
                        return ov;
                    }
                }
                fa.len().cmp(&fb.len())
            }
            (MetaValue::Conflict(la, ra), MetaValue::Conflict(lb, rb)) => {
                la.meta_compare(lb).then_with(|| ra.meta_compare(rb))
            }
            _ => unreachable!("tags already matched"),
        }
    }

    fn meta_hash(&self) -> u128 {
        let mut buf = Vec::with_capacity(64);
        self.encode_canonical_bytes(&mut buf);
        meta_hash_128(&buf)
    }

    fn to_meta_value(&self) -> MetaValue {
        self.clone()
    }

    fn from_meta_value(v: &MetaValue) -> Result<Self, String> {
        Ok(v.clone())
    }

    #[crate::grows_stack]
    fn encode_canonical_bytes(&self, out: &mut Vec<u8>) {
        out.push(self.tag_id());
        match self {
            MetaValue::Unit | MetaValue::Bottom => {}
            MetaValue::Bool(b) => out.push(u8::from(*b)),
            MetaValue::Int(i) => enc_i128(*i, out),
            MetaValue::Nat(n) => enc_u128(*n, out),
            MetaValue::Char(c) => enc_u32(*c as u32, out),
            MetaValue::String(s)
            | MetaValue::Symbol(s)
            | MetaValue::ModulePath(s)
            | MetaValue::TypeId(s)
            | MetaValue::TypeExpr(s)
            | MetaValue::ExprPattern(s)
            | MetaValue::ExprTemplate(s)
            | MetaValue::Scheme(s)
            | MetaValue::DeclAst(s)
            | MetaValue::ExprAst(s) => enc_str(s, out),
            MetaValue::Bytes(bs) => {
                enc_u32(bs.len() as u32, out);
                out.extend_from_slice(bs);
            }
            MetaValue::Span(line, col) => {
                enc_u32(*line, out);
                enc_u32(*col, out);
            }
            MetaValue::ExpId(id)
            | MetaValue::CoreExprId(id)
            | MetaValue::CoreVarId(id)
            | MetaValue::CoreBlockId(id) => enc_u32(*id, out),
            MetaValue::Option(opt) => match opt {
                None => out.push(0),
                Some(inner) => {
                    out.push(1);
                    inner.encode_canonical_bytes(out);
                }
            },
            MetaValue::List(items) | MetaValue::Tuple(items) => {
                enc_u32(items.len() as u32, out);
                for it in items {
                    it.encode_canonical_bytes(out);
                }
            }
            MetaValue::Set(items) => {
                // Ensure canonical sorted order even if mutated externally.
                let mut sorted = items.clone();
                sorted.sort_by(MetaValue::meta_compare);
                sorted.dedup_by(|a, b| a.meta_eq(b));
                enc_u32(sorted.len() as u32, out);
                for it in sorted {
                    it.encode_canonical_bytes(out);
                }
            }
            MetaValue::Map(entries) => {
                let mut sorted = entries.clone();
                sorted.sort_by(|(ka, _), (kb, _)| ka.meta_compare(kb));
                enc_u32(sorted.len() as u32, out);
                for (k, v) in sorted {
                    k.encode_canonical_bytes(out);
                    v.encode_canonical_bytes(out);
                }
            }
            MetaValue::Adt { ctor, tag, fields } => {
                enc_str(ctor, out);
                enc_u32(*tag, out);
                enc_u32(fields.len() as u32, out);
                for f in fields {
                    f.encode_canonical_bytes(out);
                }
            }
            MetaValue::Record { fields } => {
                enc_u32(fields.len() as u32, out);
                for (name, val) in fields {
                    enc_str(name, out);
                    val.encode_canonical_bytes(out);
                }
            }
            MetaValue::Conflict(l, r) => {
                l.encode_canonical_bytes(out);
                r.encode_canonical_bytes(out);
            }
        }
    }

    #[crate::grows_stack]
    fn decode_canonical_bytes(input: &[u8], cursor: &mut usize) -> Result<Self, String> {
        let tag = dec_u8(input, cursor)?;
        Ok(match tag {
            0 => MetaValue::Unit,
            1 => MetaValue::Bool(dec_u8(input, cursor)? != 0),
            2 => MetaValue::Int(dec_i128(input, cursor)?),
            3 => MetaValue::Nat(dec_u128(input, cursor)?),
            4 => {
                let code = dec_u32(input, cursor)?;
                let ch = char::from_u32(code)
                    .ok_or_else(|| format!("invalid char scalar {code:#x}"))?;
                MetaValue::Char(ch)
            }
            5 => MetaValue::String(dec_str(input, cursor)?),
            6 => {
                let len = dec_u32(input, cursor)? as usize;
                if *cursor + len > input.len() {
                    return Err("unexpected EOF decoding Bytes".to_string());
                }
                let bs = input[*cursor..*cursor + len].to_vec();
                *cursor += len;
                MetaValue::Bytes(bs)
            }
            7 => MetaValue::Symbol(dec_str(input, cursor)?),
            8 => MetaValue::ModulePath(dec_str(input, cursor)?),
            9 => MetaValue::TypeId(dec_str(input, cursor)?),
            10 => MetaValue::TypeExpr(dec_str(input, cursor)?),
            11 => MetaValue::Scheme(dec_str(input, cursor)?),
            12 => {
                let line = dec_u32(input, cursor)?;
                let col = dec_u32(input, cursor)?;
                MetaValue::Span(line, col)
            }
            13 => MetaValue::ExpId(dec_u32(input, cursor)?),
            14 => MetaValue::CoreExprId(dec_u32(input, cursor)?),
            15 => MetaValue::CoreVarId(dec_u32(input, cursor)?),
            16 => MetaValue::CoreBlockId(dec_u32(input, cursor)?),
            18 => MetaValue::DeclAst(dec_str(input, cursor)?),
            19 => MetaValue::ExprAst(dec_str(input, cursor)?),
            29 => MetaValue::ExprPattern(dec_str(input, cursor)?),
            30 => MetaValue::ExprTemplate(dec_str(input, cursor)?),
            20 => {
                let present = dec_u8(input, cursor)?;
                if present == 0 {
                    MetaValue::Option(None)
                } else {
                    MetaValue::Option(Some(Box::new(MetaValue::decode_canonical_bytes(
                        input, cursor,
                    )?)))
                }
            }
            21 | 22 | 24 => {
                let len = dec_u32(input, cursor)? as usize;
                let mut items = Vec::with_capacity(len);
                for _ in 0..len {
                    items.push(MetaValue::decode_canonical_bytes(input, cursor)?);
                }
                match tag {
                    21 => MetaValue::List(items),
                    22 => MetaValue::set(items),
                    _ => MetaValue::Tuple(items),
                }
            }
            23 => {
                let len = dec_u32(input, cursor)? as usize;
                let mut entries = Vec::with_capacity(len);
                for _ in 0..len {
                    let k = MetaValue::decode_canonical_bytes(input, cursor)?;
                    let v = MetaValue::decode_canonical_bytes(input, cursor)?;
                    entries.push((k, v));
                }
                MetaValue::map(entries)
            }
            25 => {
                let ctor = dec_str(input, cursor)?;
                let ctag = dec_u32(input, cursor)?;
                let len = dec_u32(input, cursor)? as usize;
                let mut fields = Vec::with_capacity(len);
                for _ in 0..len {
                    fields.push(MetaValue::decode_canonical_bytes(input, cursor)?);
                }
                MetaValue::Adt {
                    ctor,
                    tag: ctag,
                    fields,
                }
            }
            26 => {
                let len = dec_u32(input, cursor)? as usize;
                let mut fields = Vec::with_capacity(len);
                for _ in 0..len {
                    let name = dec_str(input, cursor)?;
                    let val = MetaValue::decode_canonical_bytes(input, cursor)?;
                    fields.push((name, val));
                }
                MetaValue::Record { fields }
            }
            27 => MetaValue::Bottom,
            28 => {
                let l = MetaValue::decode_canonical_bytes(input, cursor)?;
                let r = MetaValue::decode_canonical_bytes(input, cursor)?;
                MetaValue::conflict(l, r)
            }
            other => return Err(format!("unknown MetaValue tag {other}")),
        })
    }

    #[crate::grows_stack]
    fn to_canonical_json(&self) -> JsonValue {
        match self {
            MetaValue::Unit => json!({"t": "Unit"}),
            MetaValue::Bool(b) => json!({"t": "Bool", "v": b}),
            MetaValue::Int(i) => json!({"t": "Int", "v": i.to_string()}),
            MetaValue::Nat(n) => json!({"t": "Nat", "v": n.to_string()}),
            MetaValue::Char(c) => json!({"t": "Char", "v": c.to_string()}),
            MetaValue::String(s) => json!({"t": "String", "v": s}),
            MetaValue::Bytes(bs) => json!({"t": "Bytes", "v": bs}),
            MetaValue::Symbol(s) => json!({"t": "Symbol", "v": s}),
            MetaValue::ModulePath(s) => json!({"t": "ModulePath", "v": s}),
            MetaValue::TypeId(s) => json!({"t": "TypeId", "v": s}),
            MetaValue::TypeExpr(s) => json!({"t": "TypeExpr", "v": s}),
            MetaValue::Scheme(s) => json!({"t": "Scheme", "v": s}),
            MetaValue::Span(l, c) => json!({"t": "Span", "l": l, "c": c}),
            MetaValue::ExpId(id) => json!({"t": "ExpId", "v": id}),
            MetaValue::CoreExprId(id) => json!({"t": "CoreExprId", "v": id}),
            MetaValue::CoreVarId(id) => json!({"t": "CoreVarId", "v": id}),
            MetaValue::CoreBlockId(id) => json!({"t": "CoreBlockId", "v": id}),
            MetaValue::DeclAst(s) => json!({"t": "DeclAst", "v": s}),
            MetaValue::ExprAst(s) => json!({"t": "ExprAst", "v": s}),
            MetaValue::ExprPattern(s) => json!({"t": "ExprPattern", "v": s}),
            MetaValue::ExprTemplate(s) => json!({"t": "ExprTemplate", "v": s}),
            MetaValue::Option(None) => json!({"t": "Option", "v": null}),
            MetaValue::Option(Some(v)) => json!({"t": "Option", "v": v.to_canonical_json()}),
            MetaValue::List(xs) => {
                json!({"t": "List", "v": xs.iter().map(MetaData::to_canonical_json).collect::<Vec<_>>()})
            }
            MetaValue::Set(xs) => {
                let mut sorted = xs.clone();
                sorted.sort_by(MetaValue::meta_compare);
                sorted.dedup_by(|a, b| a.meta_eq(b));
                json!({"t": "Set", "v": sorted.iter().map(MetaData::to_canonical_json).collect::<Vec<_>>()})
            }
            MetaValue::Map(entries) => {
                let mut sorted = entries.clone();
                sorted.sort_by(|(ka, _), (kb, _)| ka.meta_compare(kb));
                json!({
                    "t": "Map",
                    "v": sorted.iter().map(|(k, v)| [k.to_canonical_json(), v.to_canonical_json()]).collect::<Vec<_>>()
                })
            }
            MetaValue::Tuple(xs) => {
                json!({"t": "Tuple", "v": xs.iter().map(MetaData::to_canonical_json).collect::<Vec<_>>()})
            }
            MetaValue::Adt { ctor, tag, fields } => json!({
                "t": "Adt",
                "c": ctor,
                "tag": tag,
                "f": fields.iter().map(MetaData::to_canonical_json).collect::<Vec<_>>()
            }),
            MetaValue::Record { fields } => json!({
                "t": "Record",
                "f": fields.iter().map(|(k, v)| [JsonValue::String(k.clone()), v.to_canonical_json()]).collect::<Vec<_>>()
            }),
            MetaValue::Bottom => json!({"t": "Bottom"}),
            MetaValue::Conflict(l, r) => {
                json!({"t": "Conflict", "l": l.to_canonical_json(), "r": r.to_canonical_json()})
            }
        }
    }

    #[crate::grows_stack]
    fn from_canonical_json(v: &JsonValue) -> Result<Self, String> {
        let obj = v
            .as_object()
            .ok_or_else(|| "expected JSON object for MetaValue".to_string())?;
        let tag = obj
            .get("t")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| "missing `t` tag in MetaValue JSON".to_string())?;
        let get_str = |key: &str| -> Result<String, String> {
            obj.get(key)
                .and_then(JsonValue::as_str)
                .map(str::to_string)
                .ok_or_else(|| format!("missing string `{key}` for MetaValue::{tag}"))
        };
        let get_u32 = |key: &str| -> Result<u32, String> {
            obj.get(key)
                .and_then(JsonValue::as_u64)
                .map(|x| x as u32)
                .ok_or_else(|| format!("missing u32 `{key}` for MetaValue::{tag}"))
        };
        Ok(match tag {
            "Unit" => MetaValue::Unit,
            "Bool" => MetaValue::Bool(
                obj.get("v")
                    .and_then(JsonValue::as_bool)
                    .ok_or_else(|| "missing bool `v`".to_string())?,
            ),
            "Int" => MetaValue::Int(
                get_str("v")?
                    .parse::<i128>()
                    .map_err(|e| format!("bad i128: {e}"))?,
            ),
            "Nat" => MetaValue::Nat(
                get_str("v")?
                    .parse::<u128>()
                    .map_err(|e| format!("bad u128: {e}"))?,
            ),
            "Char" => {
                let s = get_str("v")?;
                let mut chs = s.chars();
                let c = chs
                    .next()
                    .ok_or_else(|| "empty char string".to_string())?;
                if chs.next().is_some() {
                    return Err("char string too long".to_string());
                }
                MetaValue::Char(c)
            }
            "String" => MetaValue::String(get_str("v")?),
            "Bytes" => {
                let arr = obj
                    .get("v")
                    .and_then(JsonValue::as_array)
                    .ok_or_else(|| "missing byte array `v`".to_string())?;
                let mut bs = Vec::with_capacity(arr.len());
                for item in arr {
                    let b = item
                        .as_u64()
                        .and_then(|n| u8::try_from(n).ok())
                        .ok_or_else(|| "invalid byte in Bytes".to_string())?;
                    bs.push(b);
                }
                MetaValue::Bytes(bs)
            }
            "Symbol" => MetaValue::Symbol(get_str("v")?),
            "ModulePath" => MetaValue::ModulePath(get_str("v")?),
            "TypeId" => MetaValue::TypeId(get_str("v")?),
            "TypeExpr" => MetaValue::TypeExpr(get_str("v")?),
            "Scheme" => MetaValue::Scheme(get_str("v")?),
            "Span" => MetaValue::Span(get_u32("l")?, get_u32("c")?),
            "ExpId" => MetaValue::ExpId(get_u32("v")?),
            "CoreExprId" => MetaValue::CoreExprId(get_u32("v")?),
            "CoreVarId" => MetaValue::CoreVarId(get_u32("v")?),
            "CoreBlockId" => MetaValue::CoreBlockId(get_u32("v")?),
            "DeclAst" => MetaValue::DeclAst(get_str("v")?),
            "ExprAst" => MetaValue::ExprAst(get_str("v")?),
            "ExprPattern" => MetaValue::ExprPattern(get_str("v")?),
            "ExprTemplate" => MetaValue::ExprTemplate(get_str("v")?),
            "Option" => match obj.get("v") {
                Some(JsonValue::Null) | None => MetaValue::Option(None),
                Some(inner) => MetaValue::Option(Some(Box::new(MetaValue::from_canonical_json(inner)?))),
            },
            "List" | "Set" | "Tuple" => {
                let arr = obj
                    .get("v")
                    .and_then(JsonValue::as_array)
                    .ok_or_else(|| format!("missing array `v` for {tag}"))?;
                let mut items = Vec::with_capacity(arr.len());
                for item in arr {
                    items.push(MetaValue::from_canonical_json(item)?);
                }
                match tag {
                    "List" => MetaValue::List(items),
                    "Set" => MetaValue::set(items),
                    _ => MetaValue::Tuple(items),
                }
            }
            "Map" => {
                let arr = obj
                    .get("v")
                    .and_then(JsonValue::as_array)
                    .ok_or_else(|| "missing Map array `v`".to_string())?;
                let mut entries = Vec::with_capacity(arr.len());
                for pair in arr {
                    let pair_arr = pair
                        .as_array()
                        .filter(|p| p.len() == 2)
                        .ok_or_else(|| "expected 2-element [k, v] in Map".to_string())?;
                    entries.push((
                        MetaValue::from_canonical_json(&pair_arr[0])?,
                        MetaValue::from_canonical_json(&pair_arr[1])?,
                    ));
                }
                MetaValue::map(entries)
            }
            "Adt" => {
                let ctor = get_str("c")?;
                let ctag = get_u32("tag")?;
                let arr = obj
                    .get("f")
                    .and_then(JsonValue::as_array)
                    .ok_or_else(|| "missing Adt fields `f`".to_string())?;
                let mut fields = Vec::with_capacity(arr.len());
                for item in arr {
                    fields.push(MetaValue::from_canonical_json(item)?);
                }
                MetaValue::Adt {
                    ctor,
                    tag: ctag,
                    fields,
                }
            }
            "Record" => {
                let arr = obj
                    .get("f")
                    .and_then(JsonValue::as_array)
                    .ok_or_else(|| "missing Record fields `f`".to_string())?;
                let mut fields = Vec::with_capacity(arr.len());
                for pair in arr {
                    let pair_arr = pair
                        .as_array()
                        .filter(|p| p.len() == 2)
                        .ok_or_else(|| "expected [name, val] in Record".to_string())?;
                    let name = pair_arr[0]
                        .as_str()
                        .ok_or_else(|| "Record field name must be string".to_string())?
                        .to_string();
                    let val = MetaValue::from_canonical_json(&pair_arr[1])?;
                    fields.push((name, val));
                }
                MetaValue::Record { fields }
            }
            "Bottom" => MetaValue::Bottom,
            "Conflict" => {
                let l = obj.get("l").ok_or_else(|| "missing Conflict `l`".to_string())?;
                let r = obj.get("r").ok_or_else(|| "missing Conflict `r`".to_string())?;
                MetaValue::conflict(
                    MetaValue::from_canonical_json(l)?,
                    MetaValue::from_canonical_json(r)?,
                )
            }
            other => return Err(format!("unknown MetaValue JSON tag `{other}`")),
        })
    }
}

/// Metadata-eligibility summary of a user ADT/record/codata type.
#[derive(Clone, Debug)]
pub struct AdtMetaCheck {
    pub identity: String,
    pub is_codata: bool,
    pub has_existential: bool,
    pub field_tys: Vec<(String, Ty, bool /* erased */)>,
}

/// Verify whether `ty` satisfies the `MetaData` constraint (§3.1).
/// Excludes closures (`Ty::Fun`), suspended effects/thunks (`Ty::Thunk`),
/// `Mut`, `Ref`, `Ptr`, `Handler`, `Later`, `Lazy`, and `codata` ADTs.
#[crate::grows_stack]
pub fn is_metadata_ty(
    ty: &Ty,
    lookup_adt: &dyn Fn(&str) -> Option<&AdtMetaCheck>,
    visiting: &mut HashSet<String>,
) -> Result<(), String> {
    match ty {
        Ty::Unit | Ty::Bool | Ty::Int | Ty::Nat | Ty::Bytes | Ty::Sym | Ty::Prim(_) => Ok(()),
        Ty::Param(_) | Ty::Idx(_) | Ty::Prp(_) => Ok(()),
        Ty::Tuple(items) => {
            for it in items {
                is_metadata_ty(it, lookup_adt, visiting)?;
            }
            Ok(())
        }
        Ty::Fun(..) | Ty::Pi { .. } => {
            Err("function closures cannot satisfy `MetaData`".to_string())
        }
        Ty::Thunk { .. } => {
            Err("suspended effect computations (`Thunk`) cannot satisfy `MetaData`".to_string())
        }
        Ty::Mut(..) => Err("mutable `Mut` references cannot satisfy `MetaData`".to_string()),
        Ty::Ref(..) => Err("borrowed `Ref` values cannot satisfy `MetaData`".to_string()),
        Ty::Ptr { .. } => Err("foreign/raw pointers (`Ptr`) cannot satisfy `MetaData`".to_string()),
        Ty::Handler { .. } => Err("effect handlers cannot satisfy `MetaData`".to_string()),
        Ty::Later { .. } | Ty::Lazy { .. } => {
            Err("lazy/guarded `Later`/`Lazy` values cannot satisfy `MetaData`".to_string())
        }
        Ty::Adt(name, args) => {
            let short = name.rsplit('.').next().unwrap_or(name.as_str());
            if matches!(
                short,
                "String"
                    | "Symbol"
                    | "ModulePath"
                    | "TypeId"
                    | "TypeExpr"
                    | "Scheme"
                    | "Span"
                    | "ExpId"
                    | "CoreExprId"
                    | "CoreVarId"
                    | "CoreBlockId"
                    | "AttrArg"
                    | "Attr"
                    | "DeclAst"
                    | "ExprAst"
                    | "ExprPattern"
                    | "ExprTemplate"
                    | "InstanceDeclAst"
                    | "ValueDeclAst"
                    | "TypeDeclAst"
                    | "ConstraintAst"
                    | "AltAst"
                    | "FieldAst"
                    | "StmtAst"
                    | "MetaDyn"
            ) {
                return Ok(());
            }
            if matches!(short, "ForeignPtr" | "RawPtr") {
                return Err(format!("`{name}` cannot satisfy `MetaData`"));
            }
            if matches!(short, "Option" | "List" | "Set" | "Map") {
                for a in args {
                    is_metadata_ty(a, lookup_adt, visiting)?;
                }
                return Ok(());
            }
            if visiting.contains(name.as_str()) {
                return Ok(());
            }
            if let Some(info) = lookup_adt(name.as_str()) {
                if info.is_codata {
                    return Err(format!("`codata` type `{}` cannot satisfy `MetaData`", info.identity));
                }
                if info.has_existential {
                    return Err(format!(
                        "existential constructor in `{}` cannot satisfy `MetaData`",
                        info.identity
                    ));
                }
                visiting.insert(name.to_string());
                for (fname, fty, erased) in &info.field_tys {
                    if !*erased {
                        is_metadata_ty(fty, lookup_adt, visiting).map_err(|e| {
                            format!("field `{fname}` of `{}`: {e}", info.identity)
                        })?;
                    }
                }
                visiting.remove(name.as_str());
            }
            for a in args {
                is_metadata_ty(a, lookup_adt, visiting)?;
            }
            Ok(())
        }
        Ty::App(head, args) => {
            is_metadata_ty(head, lookup_adt, visiting)?;
            for a in args {
                is_metadata_ty(a, lookup_adt, visiting)?;
            }
            Ok(())
        }
        Ty::Sigma { dom, cod, .. } => {
            is_metadata_ty(dom, lookup_adt, visiting)?;
            is_metadata_ty(cod, lookup_adt, visiting)
        }
        Ty::Forall(s) => is_metadata_ty(&s.ty, lookup_adt, visiting),
        Ty::Qual(_, body) => is_metadata_ty(body, lookup_adt, visiting),
        Ty::Via(inner, _) => is_metadata_ty(inner, lookup_adt, visiting),
        Ty::Region(..) | Ty::Row(..) | Ty::Meta(_) | Ty::Sort(_) | Ty::Former(..) => {
            Err("non-value type formers cannot satisfy `MetaData`".to_string())
        }
    }
}

/// Compact Structure-of-Arrays immutable snapshot of converged table rows or lattice cells.
///
/// HARD INVARIANT: MUST NEVER contain `DerivationId` or `DerivationTrace`,
/// ensuring Shake/Salsa early cutoff (`query.rs`) depends strictly on semantic row content.
#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub struct CanonicalRows {
    pub table: TableId,
    pub scope: MetaScope,
    pub is_lattice: bool,
    pub arity: u16,
    pub row_count: u32,
    /// Packed SoA `u32` columns: column `c`, row `r` is at `u32_cols[c * row_count + r]`.
    pub u32_cols: Arc<[u32]>,
    /// Optional 64-bit lattice payload words (e.g., BoolOr bitvec words, small Set `u64` masks,
    /// Max/Min `u64`, or `(offset << 32) | len` into `blob_bytes`).
    pub u64_cells: Arc<[u64]>,
    /// Interned string pool referenced by `u32` IDs in `u32_cols` (canonical table order).
    pub string_pool: Arc<[String]>,
    /// Canonical encoded payload bytes for compound lattice values.
    pub blob_bytes: Arc<[u8]>,
    /// Deterministic 128-bit content hash over schema + canonical sorted rows/cells.
    pub content_hash_128: u128,
}

impl CanonicalRows {
    pub fn empty(table: TableId, scope: MetaScope, is_lattice: bool, arity: u16) -> Self {
        let mut buf = Vec::with_capacity(16);
        enc_u32(table.0, &mut buf);
        buf.push(scope as u8);
        buf.push(u8::from(is_lattice));
        enc_u32(arity as u32, &mut buf);
        enc_u32(0, &mut buf);
        CanonicalRows {
            table,
            scope,
            is_lattice,
            arity,
            row_count: 0,
            u32_cols: Arc::from([]),
            u64_cells: Arc::from([]),
            string_pool: Arc::from([]),
            blob_bytes: Arc::from([]),
            content_hash_128: meta_hash_128(&buf),
        }
    }

    /// Build `CanonicalRows` from an arbitrary sequence of rows of `MetaValue`,
    /// sorting canonically and deduplicating so input order never affects the snapshot.
    pub fn from_meta_rows(
        table: TableId,
        scope: MetaScope,
        is_lattice: bool,
        arity: u16,
        mut rows: Vec<Vec<MetaValue>>,
    ) -> Self {
        rows.sort_by(|a, b| cmp_slice(a, b));
        rows.dedup_by(|a, b| a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.meta_eq(y)));
        if rows.is_empty() {
            return Self::empty(table, scope, is_lattice, arity);
        }
        let row_count = rows.len();
        let cols = arity as usize;
        let mut pool: Vec<String> = Vec::new();
        let mut pool_map: HashMap<String, u32> = HashMap::new();
        let mut blobs: Vec<u8> = Vec::new();
        let mut u32_cols = vec![0u32; cols * row_count];
        let mut u64_cells = if is_lattice {
            vec![0u64; row_count]
        } else {
            Vec::new()
        };

        let mut intern_str = |s: String| -> u32 {
            if let Some(&id) = pool_map.get(&s) {
                return id;
            }
            let id = pool.len() as u32;
            pool_map.insert(s.clone(), id);
            pool.push(s);
            id
        };

        let mut hash_buf = Vec::with_capacity(128);
        enc_u32(table.0, &mut hash_buf);
        hash_buf.push(scope as u8);
        hash_buf.push(u8::from(is_lattice));
        enc_u32(arity as u32, &mut hash_buf);
        enc_u32(row_count as u32, &mut hash_buf);

        for (r, row) in rows.iter().enumerate() {
            for c in 0..cols {
                let val = row.get(c).unwrap_or(&MetaValue::Unit);
                val.encode_canonical_bytes(&mut hash_buf);
                let col_word = match val {
                    MetaValue::Unit | MetaValue::Bottom => 0,
                    MetaValue::Bool(b) => u32::from(*b),
                    MetaValue::Char(ch) => *ch as u32,
                    MetaValue::ExpId(id)
                    | MetaValue::CoreExprId(id)
                    | MetaValue::CoreVarId(id)
                    | MetaValue::CoreBlockId(id) => *id,
                    MetaValue::Nat(n) if *n <= u32::MAX as u128 => *n as u32,
                    MetaValue::Int(i) if *i >= 0 && *i <= u32::MAX as i128 => *i as u32,
                    _ => {
                        let mut enc = Vec::new();
                        val.encode_canonical_bytes(&mut enc);
                        if let Some(s) = val.as_str_like() {
                            intern_str(s.to_string())
                        } else {
                            let off = blobs.len() as u32;
                            let len = enc.len() as u32;
                            blobs.extend_from_slice(&enc);
                            if is_lattice && c + 1 == cols {
                                u64_cells[r] = ((off as u64) << 32) | (len as u64);
                            }
                            off
                        }
                    }
                };
                u32_cols[c * row_count + r] = col_word;
            }
        }

        let content_hash_128 = meta_hash_128(&hash_buf);
        CanonicalRows {
            table,
            scope,
            is_lattice,
            arity,
            row_count: row_count as u32,
            u32_cols: Arc::from(u32_cols),
            u64_cells: Arc::from(u64_cells),
            string_pool: Arc::from(pool),
            blob_bytes: Arc::from(blobs),
            content_hash_128,
        }
    }

    pub fn fingerprint_hex(&self) -> String {
        format!("{:032x}", self.content_hash_128)
    }

    pub fn heap_bytes(&self) -> usize {
        self.u32_cols.len() * std::mem::size_of::<u32>()
            + self.u64_cells.len() * std::mem::size_of::<u64>()
            + self.string_pool.iter().map(|s| s.capacity()).sum::<usize>()
            + self.blob_bytes.len()
    }

    /// Project a bucket matching `col_index` against `key_val` without keeping any provenance.
    pub fn filter_col_eq(&self, col_index: u16, key_val: &str) -> Self {
        let cols = self.arity as usize;
        let rc = self.row_count as usize;
        let ci = col_index as usize;
        if rc == 0 || ci >= cols {
            return Self::empty(self.table, self.scope, self.is_lattice, self.arity);
        }
        let target_id = self.string_pool.iter().position(|s| s == key_val).map(|i| i as u32);
        let mut matched_rows: Vec<Vec<MetaValue>> = Vec::new();
        for r in 0..rc {
            let w = self.u32_cols[ci * rc + r];
            let eq = match target_id {
                Some(id) => w == id,
                None => self.string_pool.get(w as usize).is_some_and(|s| s == key_val)
                    || key_val.parse::<u32>().ok() == Some(w),
            };
            if eq {
                let mut row = Vec::with_capacity(cols);
                for c in 0..cols {
                    let cw = self.u32_cols[c * rc + r];
                    if let Some(s) = self.string_pool.get(cw as usize) {
                        row.push(MetaValue::Symbol(s.clone()));
                    } else {
                        row.push(MetaValue::Nat(cw as u128));
                    }
                }
                matched_rows.push(row);
            }
        }
        Self::from_meta_rows(self.table, self.scope, self.is_lattice, self.arity, matched_rows)
    }

    pub fn col_str_at(&self, row: usize, col_index: u16) -> Option<String> {
        let rc = self.row_count as usize;
        let ci = col_index as usize;
        if row >= rc || ci >= self.arity as usize {
            return None;
        }
        let w = self.u32_cols.get(ci * rc + row).copied()?;
        self.string_pool
            .get(w as usize)
            .cloned()
            .or_else(|| Some(w.to_string()))
    }
}

/// Chunked sparse bitset `Vec<(u32, u64)>` for open/large `Set` lattices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SparseBitset {
    pub chunks: Vec<(u32, u64)>,
}

impl SparseBitset {
    pub fn singleton(bit: u32) -> Self {
        let word_idx = bit >> 6;
        let mask = 1u64 << (bit & 63);
        SparseBitset {
            chunks: vec![(word_idx, mask)],
        }
    }

    #[crate::grows_stack]
    pub fn insert(&mut self, bit: u32) {
        let word_idx = bit >> 6;
        let mask = 1u64 << (bit & 63);
        match self.chunks.binary_search_by_key(&word_idx, |&(w, _)| w) {
            Ok(pos) => self.chunks[pos].1 |= mask,
            Err(pos) => self.chunks.insert(pos, (word_idx, mask)),
        }
    }

    pub fn contains(&self, bit: u32) -> bool {
        let word_idx = bit >> 6;
        let mask = 1u64 << (bit & 63);
        match self.chunks.binary_search_by_key(&word_idx, |&(w, _)| w) {
            Ok(pos) => (self.chunks[pos].1 & mask) != 0,
            Err(_) => false,
        }
    }

    pub fn union(&self, other: &Self) -> Self {
        let mut out = Vec::with_capacity(self.chunks.len() + other.chunks.len());
        let (mut i, mut j) = (0, 0);
        while i < self.chunks.len() && j < other.chunks.len() {
            let (wa, ma) = self.chunks[i];
            let (wb, mb) = other.chunks[j];
            match wa.cmp(&wb) {
                Ordering::Less => {
                    if ma != 0 {
                        out.push((wa, ma));
                    }
                    i += 1;
                }
                Ordering::Greater => {
                    if mb != 0 {
                        out.push((wb, mb));
                    }
                    j += 1;
                }
                Ordering::Equal => {
                    let m = ma | mb;
                    if m != 0 {
                        out.push((wa, m));
                    }
                    i += 1;
                    j += 1;
                }
            }
        }
        while i < self.chunks.len() {
            if self.chunks[i].1 != 0 {
                out.push(self.chunks[i]);
            }
            i += 1;
        }
        while j < other.chunks.len() {
            if other.chunks[j].1 != 0 {
                out.push(other.chunks[j]);
            }
            j += 1;
        }
        SparseBitset { chunks: out }
    }

    #[crate::grows_stack]
    pub fn len(&self) -> usize {
        self.chunks.iter().map(|(_, m)| m.count_ones() as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.iter().all(|(_, m)| *m == 0)
    }
}

/// Certification tier of a lattice (§3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LatticeCertTier {
    CertifiedByConstruction,
    ProofVerified { proof_symbol: String },
    /// Custom lattice opted in via `#[unchecked-lattice]`: debug/test builds
    /// assert idempotence and commutativity on observed joins.
    UncheckedOptIn,
}

/// Column type descriptors for schemas and lattices.
#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub enum MetaColType {
    Unit,
    Bool,
    Int,
    Nat,
    Char,
    String,
    Bytes,
    Symbol,
    ModulePath,
    TypeId,
    TypeExpr,
    Scheme,
    Span,
    ExpId,
    CoreExprId,
    CoreVarId,
    CoreBlockId,
    AttrArg,
    /// An attribute: its name and its arguments (`data/reflect.Attr`).
    Attr,
    /// Any declaration a quotation builds, and the three kinds the
    /// declaration sinks take.
    DeclAst,
    TypeDeclAst,
    InstanceDeclAst,
    ValueDeclAst,
    ExprAst,
    ExprPattern,
    ExprTemplate,
    Option(Box<MetaColType>),
    List(Box<MetaColType>),
    Set(Box<MetaColType>),
    Tuple(Vec<MetaColType>),
    Enum(&'static str),
    Named(String),
    MetaDyn,
}

impl MetaColType {
    /// Whether a value of this column type contains a `TypeExpr`.
    #[crate::grows_stack]
    pub fn holds_type_expr(&self) -> bool {
        match self {
            MetaColType::TypeExpr => true,
            MetaColType::Option(t) | MetaColType::List(t) | MetaColType::Set(t) => t.holds_type_expr(),
            MetaColType::Tuple(ts) => ts.iter().any(MetaColType::holds_type_expr),
            _ => false,
        }
    }

    #[crate::grows_stack]
    pub fn display_name(&self) -> String {
        match self {
            MetaColType::Unit => "Unit".into(),
            MetaColType::Bool => "Bool".into(),
            MetaColType::Int => "Int".into(),
            MetaColType::Nat => "Nat".into(),
            MetaColType::Char => "Char".into(),
            MetaColType::String => "String".into(),
            MetaColType::Bytes => "Bytes".into(),
            MetaColType::Symbol => "Symbol".into(),
            MetaColType::ModulePath => "ModulePath".into(),
            MetaColType::TypeId => "TypeId".into(),
            MetaColType::TypeExpr => "TypeExpr".into(),
            MetaColType::Scheme => "Scheme".into(),
            MetaColType::Span => "Span".into(),
            MetaColType::ExpId => "ExpId".into(),
            MetaColType::CoreExprId => "CoreExprId".into(),
            MetaColType::CoreVarId => "CoreVarId".into(),
            MetaColType::CoreBlockId => "CoreBlockId".into(),
            MetaColType::AttrArg => "AttrArg".into(),
            MetaColType::Attr => "Attr".into(),
            MetaColType::DeclAst => "DeclAst".into(),
            MetaColType::TypeDeclAst => "TypeDeclAst".into(),
            MetaColType::InstanceDeclAst => "InstanceDeclAst".into(),
            MetaColType::ValueDeclAst => "ValueDeclAst".into(),
            MetaColType::ExprAst => "ExprAst".into(),
            MetaColType::ExprPattern => "ExprPattern".into(),
            MetaColType::ExprTemplate => "ExprTemplate".into(),
            MetaColType::Option(inner) => format!("Option ({})", inner.display_name()),
            MetaColType::List(inner) => format!("List ({})", inner.display_name()),
            MetaColType::Set(inner) => format!("Set ({})", inner.display_name()),
            MetaColType::Tuple(xs) => {
                let parts: Vec<_> = xs.iter().map(MetaColType::display_name).collect();
                format!("({})", parts.join(", "))
            }
            MetaColType::Enum(name) => (*name).to_string(),
            MetaColType::Named(name) => name.clone(),
            MetaColType::MetaDyn => "MetaDyn".into(),
        }
    }
}

#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub enum LatticeKind {
    BoolOr,
    BoolAnd,
    MaxNat,
    MinNat,
    /// Finite domain `<= 64` uses inline `u64`; larger/open domains use sparse `(u32, u64)` chunks.
    Set {
        elem_type: MetaColType,
        small_domain_cardinality: Option<u8>,
    },
    Map {
        key_type: MetaColType,
        val_lattice: Box<LatticeKind>,
    },
    Const {
        val_type: MetaColType,
        check_conflicts: bool,
    },
    Priority {
        prio_type: MetaColType,
        val_type: MetaColType,
    },
    ProductRecord {
        fields: Vec<(String, LatticeKind)>,
    },
    /// Built-in integer interval `[lo, hi]` lattice with standard Cousot & Cousot widening.
    Interval,
    Custom {
        type_name: String,
        bottom_fn: String,
        join_fn: String,
        widen_fn: Option<String>,
        cert: LatticeCertTier,
    },
}

impl LatticeKind {
    #[crate::grows_stack]
    pub fn contains_const(&self) -> bool {
        match self {
            LatticeKind::Const { .. } => true,
            LatticeKind::Map { val_lattice, .. } => val_lattice.contains_const(),
            LatticeKind::ProductRecord { fields } => {
                fields.iter().any(|(_, k)| k.contains_const())
            }
            _ => false,
        }
    }

    pub fn cert_tier(&self) -> LatticeCertTier {
        match self {
            LatticeKind::Custom { cert, .. } => cert.clone(),
            _ => LatticeCertTier::CertifiedByConstruction,
        }
    }

    #[crate::grows_stack]
    pub fn bottom_value(&self) -> MetaValue {
        match self {
            LatticeKind::BoolOr => MetaValue::Bool(false),
            LatticeKind::BoolAnd => MetaValue::Bool(true),
            LatticeKind::MaxNat => MetaValue::Nat(0),
            LatticeKind::MinNat => MetaValue::Nat(u128::MAX),
            LatticeKind::Set { .. } => MetaValue::Set(Vec::new()),
            LatticeKind::Map { .. } => MetaValue::Map(Vec::new()),
            LatticeKind::Const { .. } | LatticeKind::Priority { .. } => MetaValue::Bottom,
            LatticeKind::ProductRecord { fields } => MetaValue::Record {
                fields: fields
                    .iter()
                    .map(|(n, k)| (n.clone(), k.bottom_value()))
                    .collect(),
            },
            LatticeKind::Interval => MetaValue::Bottom,
            LatticeKind::Custom { .. } => MetaValue::Bottom,
        }
    }

    #[crate::grows_stack]
    pub fn join_values(&self, a: &MetaValue, b: &MetaValue) -> MetaValue {
        match self {
            LatticeKind::BoolOr => {
                let va = matches!(a, MetaValue::Bool(true));
                let vb = matches!(b, MetaValue::Bool(true));
                MetaValue::Bool(va || vb)
            }
            LatticeKind::BoolAnd => {
                let va = !matches!(a, MetaValue::Bool(false));
                let vb = !matches!(b, MetaValue::Bool(false));
                MetaValue::Bool(va && vb)
            }
            LatticeKind::MaxNat => {
                let na = match a {
                    MetaValue::Nat(n) => *n,
                    MetaValue::Int(i) if *i >= 0 => *i as u128,
                    MetaValue::Bottom => 0,
                    _ => 0,
                };
                let nb = match b {
                    MetaValue::Nat(n) => *n,
                    MetaValue::Int(i) if *i >= 0 => *i as u128,
                    MetaValue::Bottom => 0,
                    _ => 0,
                };
                MetaValue::Nat(na.max(nb))
            }
            LatticeKind::MinNat => {
                let na = match a {
                    MetaValue::Nat(n) => *n,
                    MetaValue::Int(i) if *i >= 0 => *i as u128,
                    MetaValue::Bottom => u128::MAX,
                    _ => u128::MAX,
                };
                let nb = match b {
                    MetaValue::Nat(n) => *n,
                    MetaValue::Int(i) if *i >= 0 => *i as u128,
                    MetaValue::Bottom => u128::MAX,
                    _ => u128::MAX,
                };
                MetaValue::Nat(na.min(nb))
            }
            LatticeKind::Set { .. } => {
                let mut combined = match a {
                    MetaValue::Set(xs) => xs.clone(),
                    MetaValue::Bottom => Vec::new(),
                    _ => Vec::new(),
                };
                if let MetaValue::Set(ys) = b {
                    combined.extend(ys.iter().cloned());
                }
                MetaValue::set(combined)
            }
            LatticeKind::Map { val_lattice, .. } => {
                let ma = match a {
                    MetaValue::Map(es) => es.as_slice(),
                    _ => &[],
                };
                let mb = match b {
                    MetaValue::Map(es) => es.as_slice(),
                    _ => &[],
                };
                let mut merged: Vec<(MetaValue, MetaValue)> = Vec::with_capacity(ma.len() + mb.len());
                let (mut i, mut j) = (0, 0);
                while i < ma.len() && j < mb.len() {
                    match ma[i].0.meta_compare(&mb[j].0) {
                        Ordering::Less => {
                            merged.push(ma[i].clone());
                            i += 1;
                        }
                        Ordering::Greater => {
                            merged.push(mb[j].clone());
                            j += 1;
                        }
                        Ordering::Equal => {
                            let jv = val_lattice.join_values(&ma[i].1, &mb[j].1);
                            merged.push((ma[i].0.clone(), jv));
                            i += 1;
                            j += 1;
                        }
                    }
                }
                merged.extend_from_slice(&ma[i..]);
                merged.extend_from_slice(&mb[j..]);
                MetaValue::Map(merged)
            }
            LatticeKind::Const { .. } => match (a, b) {
                (MetaValue::Bottom, other) | (other, MetaValue::Bottom) => other.clone(),
                (c @ MetaValue::Conflict(_, _), _) | (_, c @ MetaValue::Conflict(_, _)) => {
                    c.clone()
                }
                (x, y) => {
                    if x.meta_eq(y) {
                        x.clone()
                    } else {
                        MetaValue::conflict(x.clone(), y.clone())
                    }
                }
            },
            LatticeKind::Priority { .. } => match (a, b) {
                (MetaValue::Bottom, other) | (other, MetaValue::Bottom) => other.clone(),
                (c @ MetaValue::Conflict(_, _), _) | (_, c @ MetaValue::Conflict(_, _)) => {
                    c.clone()
                }
                (MetaValue::Tuple(pa), MetaValue::Tuple(pb)) if pa.len() == 2 && pb.len() == 2 => {
                    match pa[0].meta_compare(&pb[0]) {
                        Ordering::Greater => MetaValue::Tuple(pa.clone()),
                        Ordering::Less => MetaValue::Tuple(pb.clone()),
                        Ordering::Equal => {
                            if pa[1].meta_eq(&pb[1]) {
                                MetaValue::Tuple(pa.clone())
                            } else {
                                MetaValue::conflict(
                                    MetaValue::Tuple(pa.clone()),
                                    MetaValue::Tuple(pb.clone()),
                                )
                            }
                        }
                    }
                }
                (x, y) => {
                    if x.meta_eq(y) {
                        x.clone()
                    } else {
                        MetaValue::conflict(x.clone(), y.clone())
                    }
                }
            },
            LatticeKind::ProductRecord { fields } => {
                let fa = match a {
                    MetaValue::Record { fields } => fields.as_slice(),
                    _ => &[],
                };
                let fb = match b {
                    MetaValue::Record { fields } => fields.as_slice(),
                    _ => &[],
                };
                let mut out = Vec::with_capacity(fields.len());
                for (idx, (fname, fkind)) in fields.iter().enumerate() {
                    let va = fa
                        .get(idx)
                        .filter(|(n, _)| n == fname)
                        .map(|(_, v)| v)
                        .unwrap_or(&MetaValue::Bottom);
                    let vb = fb
                        .get(idx)
                        .filter(|(n, _)| n == fname)
                        .map(|(_, v)| v)
                        .unwrap_or(&MetaValue::Bottom);
                    out.push((fname.clone(), fkind.join_values(va, vb)));
                }
                MetaValue::Record { fields: out }
            }
            LatticeKind::Interval => match (a, b) {
                (MetaValue::Bottom, other) | (other, MetaValue::Bottom) => other.clone(),
                (MetaValue::Tuple(ta), MetaValue::Tuple(tb)) if ta.len() == 2 && tb.len() == 2 => {
                    let lo = match (&ta[0], &tb[0]) {
                        (MetaValue::Option(None), _) | (_, MetaValue::Option(None)) => {
                            MetaValue::Option(None)
                        }
                        (MetaValue::Option(Some(x)), MetaValue::Option(Some(y))) => {
                            if x.meta_compare(y) != Ordering::Greater {
                                MetaValue::Option(Some(x.clone()))
                            } else {
                                MetaValue::Option(Some(y.clone()))
                            }
                        }
                        (MetaValue::Int(x), MetaValue::Int(y)) => MetaValue::Int((*x).min(*y)),
                        (x, y) => {
                            if x.meta_compare(y) != Ordering::Greater {
                                x.clone()
                            } else {
                                y.clone()
                            }
                        }
                    };
                    let hi = match (&ta[1], &tb[1]) {
                        (MetaValue::Option(None), _) | (_, MetaValue::Option(None)) => {
                            MetaValue::Option(None)
                        }
                        (MetaValue::Option(Some(x)), MetaValue::Option(Some(y))) => {
                            if x.meta_compare(y) != Ordering::Less {
                                MetaValue::Option(Some(x.clone()))
                            } else {
                                MetaValue::Option(Some(y.clone()))
                            }
                        }
                        (MetaValue::Int(x), MetaValue::Int(y)) => MetaValue::Int((*x).max(*y)),
                        (x, y) => {
                            if x.meta_compare(y) != Ordering::Less {
                                x.clone()
                            } else {
                                y.clone()
                            }
                        }
                    };
                    MetaValue::Tuple(vec![lo, hi])
                }
                (x, y) => {
                    if x.meta_compare(y) != Ordering::Less {
                        x.clone()
                    } else {
                        y.clone()
                    }
                }
            },
            LatticeKind::Custom { .. } => {
                // Default structural fallback when no external evaluator hook is attached.
                match (a, b) {
                    (MetaValue::Bottom, other) | (other, MetaValue::Bottom) => other.clone(),
                    (x, y) => {
                        if x.meta_eq(y) {
                            x.clone()
                        } else if x.meta_compare(y) != Ordering::Less {
                            x.clone()
                        } else {
                            y.clone()
                        }
                    }
                }
            }
        }
    }

    #[crate::grows_stack]
    pub fn widen_values(&self, old: &MetaValue, next: &MetaValue) -> MetaValue {
        match self {
            LatticeKind::Interval => match (old, next) {
                (MetaValue::Bottom, other) => other.clone(),
                (MetaValue::Tuple(oa), MetaValue::Tuple(na)) if oa.len() == 2 && na.len() == 2 => {
                    let lo = if na[0].meta_compare(&oa[0]) == Ordering::Less {
                        MetaValue::Option(None) // -infinity
                    } else {
                        oa[0].clone()
                    };
                    let hi = if na[1].meta_compare(&oa[1]) == Ordering::Greater {
                        MetaValue::Option(None) // +infinity
                    } else {
                        oa[1].clone()
                    };
                    MetaValue::Tuple(vec![lo, hi])
                }
                _ => next.clone(),
            },
            LatticeKind::ProductRecord { fields } => {
                let fa = match old {
                    MetaValue::Record { fields } => fields.as_slice(),
                    _ => &[],
                };
                let fb = match next {
                    MetaValue::Record { fields } => fields.as_slice(),
                    _ => &[],
                };
                let mut out = Vec::with_capacity(fields.len());
                for (idx, (fname, fkind)) in fields.iter().enumerate() {
                    let va = fa
                        .get(idx)
                        .filter(|(n, _)| n == fname)
                        .map(|(_, v)| v)
                        .unwrap_or(&MetaValue::Bottom);
                    let vb = fb
                        .get(idx)
                        .filter(|(n, _)| n == fname)
                        .map(|(_, v)| v)
                        .unwrap_or(&MetaValue::Bottom);
                    out.push((fname.clone(), fkind.widen_values(va, vb)));
                }
                MetaValue::Record { fields: out }
            }
            _ => next.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LatticeSpec {
    pub widen_after: u8,
    pub check_conflicts: bool,
    pub kind: LatticeKind,
}

impl LatticeSpec {
    pub fn new(kind: LatticeKind) -> Self {
        let check_conflicts = kind.contains_const();
        LatticeSpec {
            widen_after: DEFAULT_WIDEN_AFTER,
            check_conflicts,
            kind,
        }
    }

    pub fn join(&self, a: &MetaValue, b: &MetaValue) -> MetaValue {
        self.kind.join_values(a, b)
    }

    /// Apply `join` (or `widen` once `update_count >= widen_after`).
    pub fn apply_join_or_widen(
        &self,
        old: &MetaValue,
        incoming: &MetaValue,
        update_count: u8,
    ) -> MetaValue {
        let joined = self.kind.join_values(old, incoming);
        if update_count >= self.widen_after {
            self.kind.widen_values(old, &joined)
        } else {
            joined
        }
    }

    /// Runtime debug/test law check for `#[unchecked-lattice]` custom joins.
    pub fn assert_unchecked_laws_with(
        &self,
        a: &MetaValue,
        b: &MetaValue,
        join_fn: &dyn Fn(&MetaValue, &MetaValue) -> MetaValue,
    ) -> Result<(), String> {
        let aa = join_fn(a, a);
        if !aa.meta_eq(a) {
            return Err(format!(
                "#[unchecked-lattice] idempotence violation: join(x, x) != x for {:?}",
                a
            ));
        }
        let ab = join_fn(a, b);
        let ba = join_fn(b, a);
        if !ab.meta_eq(&ba) {
            return Err(format!(
                "#[unchecked-lattice] commutativity violation: join(a, b) != join(b, a) for {:?}, {:?}",
                a, b
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnSchema {
    pub name: String,
    pub col_type: MetaColType,
    pub index: u16,
    pub indexed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForeignKeyConstraint {
    pub local_cols: Vec<String>,
    pub target_table: String,
    pub target_cols: Vec<String>,
    pub span: Option<Span>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckConstraint {
    pub expr_text: String,
    pub message: String,
    pub span: Option<Span>,
}

#[derive(Clone, Debug)]
pub struct TableSchema {
    pub id: TableId,
    pub canonical_name: String,
    pub kind: TableKind,
    pub step: TableStep,
    pub pop_mode: PopulationMode,
    pub columns: Vec<ColumnSchema>,
    pub key_columns: Vec<String>,
    pub check_constraints: Vec<CheckConstraint>,
    pub foreign_keys: Vec<ForeignKeyConstraint>,
    pub lattice: Option<LatticeSpec>,
    pub is_private: bool,
    pub lsp_badge: Option<String>,
    pub exported_to_world: bool,
    pub span: Option<Span>,
}

impl TableSchema {
    pub fn col_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.name == name)
    }
}

/// The Cinch row type name of a registry table: the PascalCase of its whole
/// path (`meta/calls` is `MetaCalls`, `compiler/ValueDecl` is
/// `CompilerValueDecl`, `meta/source-decls` is `MetaSourceDecls`). Each
/// `/`, `-` or `_` separated segment keeps its own spelling with the
/// first letter capitalized, so an already PascalCase segment survives.
pub fn row_type_name(canonical: &str) -> String {
    let mut out = String::with_capacity(canonical.len());
    for segment in canonical.split(['/', '-', '_']) {
        let mut chars = segment.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrTargetSite {
    Function,
    Type,
    Data,
    Record,
    Field,
    Ctor,
    Module,
    Effect,
    Signature,
    Instance,
    Branch,
    Any,
}

impl AttrTargetSite {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Function" | "fn" | "Fn" => Some(AttrTargetSite::Function),
            "Type" | "type" => Some(AttrTargetSite::Type),
            "Data" | "data" => Some(AttrTargetSite::Data),
            "Record" | "record" => Some(AttrTargetSite::Record),
            "Field" | "field" => Some(AttrTargetSite::Field),
            "Ctor" | "ctor" => Some(AttrTargetSite::Ctor),
            "Module" | "module" => Some(AttrTargetSite::Module),
            "Effect" | "effect" => Some(AttrTargetSite::Effect),
            "Signature" | "signature" => Some(AttrTargetSite::Signature),
            "Instance" | "instance" => Some(AttrTargetSite::Instance),
            "Branch" | "branch" | "OnBranch" | "alt" | "guard" | "if" | "clause" => {
                Some(AttrTargetSite::Branch)
            }
            "Decl" | "decl" | "Any" | "any" => Some(AttrTargetSite::Any),
            _ => None,
        }
    }

    /// The site in words, as a placement diagnostic names it.
    pub fn describe(self) -> &'static str {
        match self {
            AttrTargetSite::Function => "a function",
            AttrTargetSite::Type => "a `data` or `record` declaration",
            AttrTargetSite::Data => "a `data` declaration",
            AttrTargetSite::Record => "a `record` declaration",
            AttrTargetSite::Field => "a record field",
            AttrTargetSite::Ctor => "a constructor",
            AttrTargetSite::Module => "a module",
            AttrTargetSite::Effect => "an `effect` declaration",
            AttrTargetSite::Signature => "a `signature` declaration",
            AttrTargetSite::Instance => "an instance",
            AttrTargetSite::Branch => "a branch",
            AttrTargetSite::Any => "any declaration",
        }
    }
}

#[derive(Clone, Debug)]
pub struct AttrDeclMeta {
    pub name: String,
    pub module: String,
    pub targets: Vec<AttrTargetSite>,
    pub params: Vec<(String, MetaColType)>,
    pub payload: Option<MetaColType>,
    pub schema_id: TableId,
    pub span: Span,
}

/// Extracted `meta` table / lattice / rule attributes.
#[derive(Clone, Debug, Default)]
pub struct MetaTableAttrSpec {
    pub key_columns: Vec<String>,
    pub checks: Vec<CheckConstraint>,
    pub foreign_keys: Vec<ForeignKeyConstraint>,
    pub is_private: bool,
    pub lsp_badge: Option<String>,
    pub widen_after: Option<u8>,
    pub check_conflicts: Option<bool>,
    pub unchecked_lattice: bool,
}

pub fn parse_meta_table_attrs(attrs: &[Attribute]) -> Result<MetaTableAttrSpec, (Span, String)> {
    let mut out = MetaTableAttrSpec::default();
    for a in attrs {
        let name = a.name();
        let raw = a.args.as_deref().unwrap_or("").trim();
        let inner = raw
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(raw)
            .trim();
        match name.as_str() {
            "key" => {
                if inner.is_empty() {
                    return Err((a.span, "`#[key(...)]` requires at least one column name".into()));
                }
                for col in inner.split(',') {
                    let c = col.trim();
                    if !c.is_empty() {
                        out.key_columns.push(c.to_string());
                    }
                }
            }
            "check" => {
                if let Some((expr_part, msg_part)) = inner.rsplit_once(',') {
                    let msg = msg_part
                        .trim()
                        .trim_matches('"')
                        .to_string();
                    out.checks.push(CheckConstraint {
                        expr_text: expr_part.trim().to_string(),
                        message: msg,
                        span: Some(a.span),
                    });
                } else if !inner.is_empty() {
                    out.checks.push(CheckConstraint {
                        expr_text: inner.to_string(),
                        message: format!("check constraint `{inner}` failed"),
                        span: Some(a.span),
                    });
                } else {
                    return Err((a.span, "`#[check(pred, \"msg\")]` requires a predicate".into()));
                }
            }
            "foreign-key" => {
                if let Some((lhs, rhs)) = inner.split_once("->") {
                    let local_cols: Vec<String> = lhs
                        .split(',')
                        .map(|s| s.trim().trim_matches(|c| c == '(' || c == ')').to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let rhs_trim = rhs.trim();
                    let (target_table, target_cols) =
                        if let Some((tbl, col)) = rhs_trim.rsplit_once('.') {
                            (tbl.trim().to_string(), vec![col.trim().to_string()])
                        } else {
                            (rhs_trim.to_string(), Vec::new())
                        };
                    out.foreign_keys.push(ForeignKeyConstraint {
                        local_cols,
                        target_table,
                        target_cols,
                        span: Some(a.span),
                    });
                } else {
                    return Err((
                        a.span,
                        "`#[foreign-key(col -> table.col)]` requires `->`".into(),
                    ));
                }
            }
            "private" => out.is_private = true,
            "lsp-badge" => {
                out.lsp_badge = Some(inner.trim_matches('"').to_string());
            }
            "widen-after" => {
                let n: u8 = inner
                    .parse::<u16>()
                    .ok()
                    .and_then(|v| if v >= 1 && v <= u8::MAX as u16 { Some(v as u8) } else { None })
                    .ok_or_else(|| {
                        (
                            a.span,
                            "`#[widen-after(n)]` requires an integer n >= 1".to_string(),
                        )
                    })?;
                out.widen_after = Some(n);
            }
            "check-conflicts" => out.check_conflicts = Some(true),
            "unchecked-lattice" => out.unchecked_lattice = true,
            _ => {}
        }
    }
    Ok(out)
}

/// Central registry of all built-in (`meta/*`, `compiler/*`) and user/attr tables.
#[derive(Clone, Debug)]
pub struct TableRegistry {
    pub schemas: Vec<TableSchema>,
    pub by_name: BTreeMap<String, TableId>,
    pub attrs: BTreeMap<String, AttrDeclMeta>,
}

impl Default for TableRegistry {
    fn default() -> Self {
        Self::with_builtins()
    }
}

fn col(name: &str, col_type: MetaColType, index: u16, indexed: bool) -> ColumnSchema {
    ColumnSchema {
        name: name.to_string(),
        col_type,
        index,
        indexed,
    }
}

#[crate::grows_stack]
pub fn ast_type_to_meta_col_type(ty: &AstType) -> MetaColType {
    match ty {
        AstType::Unit(_) => MetaColType::Unit,
        AstType::Con(p, _) => match p.parts().last().copied().unwrap_or("") {
            "Bool" => MetaColType::Bool,
            "Int" | "I8" | "I16" | "I32" | "I64" | "I128" | "Isize" => MetaColType::Int,
            "Nat" | "U8" | "U16" | "U32" | "U64" | "U128" | "Usize" => MetaColType::Nat,
            "Char" => MetaColType::Char,
            "String" => MetaColType::String,
            "Bytes" => MetaColType::Bytes,
            "Symbol" => MetaColType::Symbol,
            "ModulePath" => MetaColType::ModulePath,
            "TypeId" => MetaColType::TypeId,
            "TypeExpr" => MetaColType::TypeExpr,
            "Scheme" => MetaColType::Scheme,
            "Span" => MetaColType::Span,
            "ExpId" => MetaColType::ExpId,
            "CoreExprId" => MetaColType::CoreExprId,
            "CoreVarId" => MetaColType::CoreVarId,
            "CoreBlockId" => MetaColType::CoreBlockId,
            "AttrArg" => MetaColType::AttrArg,
            "Attr" => MetaColType::Attr,
            "DeclAst" => MetaColType::DeclAst,
            "TypeDeclAst" => MetaColType::TypeDeclAst,
            "InstanceDeclAst" => MetaColType::InstanceDeclAst,
            "ValueDeclAst" => MetaColType::ValueDeclAst,
            "ExprAst" => MetaColType::ExprAst,
            "ExprPattern" => MetaColType::ExprPattern,
            "ExprTemplate" => MetaColType::ExprTemplate,
            other => MetaColType::Named(other.to_string()),
        },
        AstType::App(head, arg, _) => {
            if let AstType::Con(p, _) = head.as_ref() {
                match p.parts().last().copied().unwrap_or("") {
                    "Option" => return MetaColType::Option(Box::new(ast_type_to_meta_col_type(arg))),
                    "List" => return MetaColType::List(Box::new(ast_type_to_meta_col_type(arg))),
                    "Set" => return MetaColType::Set(Box::new(ast_type_to_meta_col_type(arg))),
                    _ => {}
                }
            }
            MetaColType::MetaDyn
        }
        AstType::Tuple(xs, _) => {
            MetaColType::Tuple(xs.iter().map(ast_type_to_meta_col_type).collect())
        }
        _ => MetaColType::MetaDyn,
    }
}

#[crate::grows_stack]
pub fn ast_type_to_lattice_kind(ty: &AstType, spec_attrs: &MetaTableAttrSpec) -> LatticeKind {
    match ty {
        AstType::Con(p, _) => match p.parts().last().copied().unwrap_or("") {
            "BoolOr" => LatticeKind::BoolOr,
            "BoolAnd" => LatticeKind::BoolAnd,
            "Interval" => LatticeKind::Interval,
            other => LatticeKind::Custom {
                type_name: other.to_string(),
                bottom_fn: "bottom".into(),
                join_fn: "join".into(),
                widen_fn: Some("widen".into()),
                cert: if spec_attrs.unchecked_lattice {
                    LatticeCertTier::UncheckedOptIn
                } else {
                    LatticeCertTier::CertifiedByConstruction
                },
            },
        },
        AstType::App(head, arg, _) => {
            if let AstType::Con(p, _) = head.as_ref() {
                match p.parts().last().copied().unwrap_or("") {
                    "Max" => return LatticeKind::MaxNat,
                    "Min" => return LatticeKind::MinNat,
                    "Set" => {
                        return LatticeKind::Set {
                            elem_type: ast_type_to_meta_col_type(arg),
                            small_domain_cardinality: None,
                        }
                    }
                    "Const" => {
                        return LatticeKind::Const {
                            val_type: ast_type_to_meta_col_type(arg),
                            check_conflicts: spec_attrs.check_conflicts.unwrap_or(true),
                        }
                    }
                    _ => {}
                }
            }
            if let AstType::App(h2, arg1, _) = head.as_ref() {
                if let AstType::Con(p, _) = h2.as_ref() {
                    match p.parts().last().copied().unwrap_or("") {
                        "Map" => {
                            return LatticeKind::Map {
                                key_type: ast_type_to_meta_col_type(arg1),
                                val_lattice: Box::new(ast_type_to_lattice_kind(arg, spec_attrs)),
                            }
                        }
                        "Priority" => {
                            return LatticeKind::Priority {
                                prio_type: ast_type_to_meta_col_type(arg1),
                                val_type: ast_type_to_meta_col_type(arg),
                            }
                        }
                        _ => {}
                    }
                }
            }
            LatticeKind::Custom {
                type_name: "Custom".into(),
                bottom_fn: "bottom".into(),
                join_fn: "join".into(),
                widen_fn: Some("widen".into()),
                cert: if spec_attrs.unchecked_lattice {
                    LatticeCertTier::UncheckedOptIn
                } else {
                    LatticeCertTier::CertifiedByConstruction
                },
            }
        }
        _ => LatticeKind::Custom {
            type_name: "Custom".into(),
            bottom_fn: "bottom".into(),
            join_fn: "join".into(),
            widen_fn: Some("widen".into()),
            cert: if spec_attrs.unchecked_lattice {
                LatticeCertTier::UncheckedOptIn
            } else {
                LatticeCertTier::CertifiedByConstruction
            },
        },
    }
}

/// Tag-insensitive relational equality across `String`/`Symbol`/`ModulePath` and `Int`/`Nat`.
pub fn rel_meta_eq(l: &MetaValue, r: &MetaValue) -> bool {
    if l.meta_eq(r) {
        return true;
    }
    match (l, r) {
        (MetaValue::ModulePath(a), MetaValue::String(b))
        | (MetaValue::String(a), MetaValue::ModulePath(b))
        | (MetaValue::Symbol(a), MetaValue::String(b))
        | (MetaValue::String(a), MetaValue::Symbol(b))
        | (MetaValue::Symbol(a), MetaValue::ModulePath(b))
        | (MetaValue::ModulePath(a), MetaValue::Symbol(b)) => a == b,
        (MetaValue::Int(i), MetaValue::Nat(n)) | (MetaValue::Nat(n), MetaValue::Int(i)) => {
            *i >= 0 && (*i as u128) == *n
        }
        _ => false,
    }
}

/// Canonicalize a `MetaValue` to match a declared `MetaColType` (e.g. `Int(42)` -> `Nat(42)`
/// for `Nat`-typed columns so `fact` rows, `insert` rows, and `BytecodeProgram::CmpU32` agree).
#[crate::grows_stack]
pub fn coerce_meta_value_for_col(val: MetaValue, col_ty: &MetaColType) -> MetaValue {
    match (val, col_ty) {
        (MetaValue::Int(i), MetaColType::Nat) if i >= 0 => MetaValue::Nat(i as u128),
        (MetaValue::Nat(n), MetaColType::Int) if n <= i128::MAX as u128 => {
            MetaValue::Int(n as i128)
        }
        (MetaValue::String(s), MetaColType::ModulePath)
        | (MetaValue::Symbol(s), MetaColType::ModulePath) => MetaValue::ModulePath(s),
        // A compiler fact producer renders a checked type as its canonical
        // text; the column holds it as the `TypeExpr` a quotation builds,
        // so the two compare equal. A `fact` row cannot reach here with
        // text (`text_in_type_expr_column`).
        (MetaValue::String(s), MetaColType::TypeExpr) => MetaValue::TypeExpr(s),
        (MetaValue::List(xs), MetaColType::List(inner)) if inner.holds_type_expr() => {
            MetaValue::List(xs.into_iter().map(|x| coerce_meta_value_for_col(x, inner)).collect())
        }
        (MetaValue::Tuple(xs), MetaColType::Tuple(items)) if xs.len() == items.len() && col_ty.holds_type_expr() => {
            MetaValue::Tuple(xs.into_iter().zip(items).map(|(x, t)| coerce_meta_value_for_col(x, t)).collect())
        }
        (MetaValue::Option(Some(inner)), MetaColType::Option(inner_ty)) => {
            MetaValue::Option(Some(Box::new(coerce_meta_value_for_col(*inner, inner_ty))))
        }
        (MetaValue::Tuple(xs), MetaColType::Span) if xs.len() == 2 => {
            let as_u32 = |v: &MetaValue| -> Option<u32> {
                match v {
                    MetaValue::Int(i) if *i >= 0 && *i <= u32::MAX as i128 => Some(*i as u32),
                    MetaValue::Nat(n) if *n <= u32::MAX as u128 => Some(*n as u32),
                    _ => None,
                }
            };
            match (as_u32(&xs[0]), as_u32(&xs[1])) {
                (Some(l), Some(c)) => MetaValue::Span(l, c),
                _ => MetaValue::Tuple(xs),
            }
        }
        (other, _) => other,
    }
}

/// Whether a `fact` row spells a `TypeExpr` column's value as text. A type
/// becomes a `TypeExpr` through a quotation or the compiler's reflection,
/// never by naming it in a string.
#[crate::grows_stack]
pub fn text_in_type_expr_column(val: &MetaValue, col_ty: &MetaColType) -> bool {
    match (val, col_ty) {
        (MetaValue::String(_), MetaColType::TypeExpr) => true,
        (MetaValue::Option(Some(inner)), MetaColType::Option(t)) => text_in_type_expr_column(inner, t),
        (MetaValue::List(xs), MetaColType::List(t)) | (MetaValue::Set(xs), MetaColType::Set(t)) => {
            xs.iter().any(|x| text_in_type_expr_column(x, t))
        }
        (MetaValue::Tuple(xs), MetaColType::Tuple(ts)) => {
            xs.iter().zip(ts).any(|(x, t)| text_in_type_expr_column(x, t))
        }
        _ => false,
    }
}

/// Canonicalize a full row against a `TableSchema`.
pub fn canonicalize_row_for_schema(schema: &TableSchema, row: &[MetaValue]) -> Vec<MetaValue> {
    row.iter()
        .enumerate()
        .map(|(i, v)| match schema.columns.get(i) {
            Some(c) => coerce_meta_value_for_col(v.clone(), &c.col_type),
            None => v.clone(),
        })
        .collect()
}

impl TableRegistry {
    pub fn empty() -> Self {
        TableRegistry {
            schemas: Vec::new(),
            by_name: BTreeMap::new(),
            attrs: BTreeMap::new(),
        }
    }

    pub fn lookup(&self, name: &str) -> Option<&TableSchema> {
        let stripped = name
            .strip_prefix("local/")
            .or_else(|| name.strip_prefix("package/"))
            .or_else(|| name.strip_prefix("world/"))
            .unwrap_or(name);
        self.by_name
            .get(name)
            .or_else(|| self.by_name.get(stripped))
            .or_else(|| {
                let candidates = [
                    format!("local/{stripped}"),
                    format!("user/{stripped}"),
                    format!("package/{stripped}"),
                    format!("world/{stripped}"),
                ];
                candidates
                    .iter()
                    .find_map(|c| self.by_name.get(c.as_str()))
            })
            .and_then(|id| self.schemas.get(id.0 as usize))
    }

    #[crate::grows_stack]
    pub fn get(&self, id: TableId) -> Option<&TableSchema> {
        self.schemas.get(id.0 as usize)
    }

    pub fn get_by_id(&self, id: TableId) -> Option<&TableSchema> {
        self.get(id)
    }

    pub fn get_by_name(&self, name: &str) -> Option<&TableSchema> {
        self.lookup(name)
    }

    pub fn all_schemas(&self) -> &[TableSchema] {
        &self.schemas
    }

    pub fn id_of(&self, name: &str) -> Option<TableId> {
        self.lookup(name).map(|s| s.id)
    }

    pub fn register_schema(&mut self, mut schema: TableSchema) -> TableId {
        if let Some(&existing) = self.by_name.get(&schema.canonical_name) {
            schema.id = existing;
            self.schemas[existing.0 as usize] = schema;
            return existing;
        }
        let id = TableId(self.schemas.len() as u32);
        schema.id = id;
        self.by_name.insert(schema.canonical_name.clone(), id);
        self.schemas.push(schema);
        id
    }

    /// Register a `meta table` declaration.
    pub fn register_user_table(
        &mut self,
        canonical_name: String,
        fields: &[FieldDecl],
        attrs: &MetaTableAttrSpec,
        step: TableStep,
        span: Span,
    ) -> TableId {
        let mut columns = Vec::new();
        for f in fields {
            if let FieldDecl::Field(fd) = f {
                let idx = columns.len() as u16;
                let indexed = attrs.key_columns.contains(&fd.name.text);
                columns.push(col(
                    &fd.name.text,
                    ast_type_to_meta_col_type(&fd.ty),
                    idx,
                    indexed,
                ));
            }
        }
        self.register_schema(TableSchema {
            id: TableId(0),
            canonical_name,
            kind: TableKind::SetTable,
            step,
            pop_mode: PopulationMode::UserDefined,
            columns,
            key_columns: attrs.key_columns.clone(),
            check_constraints: attrs.checks.clone(),
            foreign_keys: attrs.foreign_keys.clone(),
            lattice: None,
            is_private: attrs.is_private,
            lsp_badge: attrs.lsp_badge.clone(),
            exported_to_world: !attrs.is_private,
            span: Some(span),
        })
    }

    /// Register a `meta lattice` declaration.
    pub fn register_user_lattice(
        &mut self,
        canonical_name: String,
        params: &[(String, MetaColType)],
        kind: LatticeKind,
        attrs: &MetaTableAttrSpec,
        step: TableStep,
        span: Span,
    ) -> TableId {
        let mut columns = Vec::with_capacity(params.len() + 1);
        let mut key_cols = Vec::with_capacity(params.len());
        for (i, (pname, pty)) in params.iter().enumerate() {
            columns.push(col(pname, pty.clone(), i as u16, true));
            key_cols.push(pname.clone());
        }
        columns.push(col("value", MetaColType::MetaDyn, columns.len() as u16, false));
        let mut lspec = LatticeSpec::new(kind);
        if let Some(w) = attrs.widen_after {
            lspec.widen_after = w;
        }
        if let Some(cc) = attrs.check_conflicts {
            lspec.check_conflicts = cc;
        }
        self.register_schema(TableSchema {
            id: TableId(0),
            canonical_name,
            kind: TableKind::Lattice,
            step,
            pop_mode: PopulationMode::UserDefined,
            columns,
            key_columns: if attrs.key_columns.is_empty() {
                key_cols
            } else {
                attrs.key_columns.clone()
            },
            check_constraints: attrs.checks.clone(),
            foreign_keys: attrs.foreign_keys.clone(),
            lattice: Some(lspec),
            is_private: attrs.is_private,
            lsp_badge: attrs.lsp_badge.clone(),
            exported_to_world: !attrs.is_private,
            span: Some(span),
        })
    }

    /// Synthesize `attr/<name>` table + `AttrDeclMeta` from pre-resolved parameter/payload columns.
    pub fn register_attr_columns(
        &mut self,
        module: &str,
        name: &str,
        params: &[(String, MetaColType)],
        payload: Option<MetaColType>,
        parsed_targets: Vec<AttrTargetSite>,
        span: Span,
    ) -> TableId {
        // `field` names the record field an attribute sits on; the target
        // is then the field's owning type. It is `None` on a declaration.
        let mut columns = vec![
            col("target", MetaColType::Symbol, 0, true),
            col("module", MetaColType::ModulePath, 1, false),
            col("span", MetaColType::Span, 2, false),
            col("field", MetaColType::Option(Box::new(MetaColType::String)), 3, false),
        ];
        if !params.is_empty() {
            for (pname, pty) in params {
                columns.push(col(pname, pty.clone(), columns.len() as u16, false));
            }
        } else if let Some(pty) = &payload {
            columns.push(col("value", pty.clone(), columns.len() as u16, false));
        }
        let table_name = format!("attr/{name}");
        let schema_id = self.register_schema(TableSchema {
            id: TableId(0),
            canonical_name: table_name,
            kind: TableKind::AttrTable,
            step: TableStep::Step1Parse,
            pop_mode: PopulationMode::Eager,
            columns,
            key_columns: vec!["target".into(), "field".into(), "span".into()],
            check_constraints: Vec::new(),
            foreign_keys: Vec::new(),
            lattice: None,
            is_private: false,
            lsp_badge: None,
            exported_to_world: true,
            span: Some(span),
        });
        self.attrs.insert(
            name.to_string(),
            AttrDeclMeta {
                name: name.to_string(),
                module: module.to_string(),
                targets: parsed_targets,
                params: params.to_vec(),
                payload,
                schema_id,
                span,
            },
        );
        schema_id
    }

    /// Synthesize `attr/<name>` table + `AttrDeclMeta` from a `MetaDecl::Attr`.
    pub fn register_attr_decl(&mut self, module: &str, decl: &MetaDecl) -> Option<TableId> {
        let MetaDecl::Attr {
            name,
            params,
            payload,
            targets,
            span,
        } = decl
        else {
            return None;
        };
        let param_meta: Vec<(String, MetaColType)> = params
            .iter()
            .map(|p| {
                let pty = p
                    .ann
                    .as_ref()
                    .map(ast_type_to_meta_col_type)
                    .unwrap_or(MetaColType::MetaDyn);
                (p.name.text.clone(), pty)
            })
            .collect();
        let parsed_targets = if targets.is_empty() {
            vec![AttrTargetSite::Any]
        } else {
            targets
                .iter()
                .filter_map(|t| AttrTargetSite::parse(&t.text))
                .collect()
        };
        let payload_meta = payload.as_ref().map(ast_type_to_meta_col_type);
        Some(self.register_attr_columns(
            module,
            &name.text,
            &param_meta,
            payload_meta,
            parsed_targets,
            *span,
        ))
    }

    /// Construct a registry pre-populated with all Step 1–4 `meta/*` and all 15 `compiler/*` schemas.
    pub fn with_builtins() -> Self {
        let mut r = Self::empty();
        let add_set = |r: &mut TableRegistry,
                       name: &str,
                       step: TableStep,
                       pop: PopulationMode,
                       cols: Vec<ColumnSchema>,
                       keys: &[&str],
                       exported: bool| {
            r.register_schema(TableSchema {
                id: TableId(0),
                canonical_name: name.to_string(),
                kind: TableKind::SetTable,
                step,
                pop_mode: pop,
                columns: cols,
                key_columns: keys.iter().map(|s| (*s).to_string()).collect(),
                check_constraints: Vec::new(),
                foreign_keys: Vec::new(),
                lattice: None,
                is_private: false,
                lsp_badge: None,
                exported_to_world: exported,
                span: None,
            });
        };

        // --- Step 1 `meta/*` (Eager) ---
        add_set(
            &mut r,
            "meta/tables",
            TableStep::Step1Parse,
            PopulationMode::Eager,
            vec![
                col("name", MetaColType::Symbol, 0, true),
                col("kind", MetaColType::Enum("TableKind"), 1, false),
                col("scope", MetaColType::Enum("Scope"), 2, false),
                col("primary_key", MetaColType::List(Box::new(MetaColType::String)), 3, false),
                col("is_private", MetaColType::Bool, 4, false),
                col("span", MetaColType::Span, 5, false),
            ],
            &["name"],
            true,
        );
        add_set(
            &mut r,
            "meta/columns",
            TableStep::Step1Parse,
            PopulationMode::Eager,
            vec![
                col("table", MetaColType::Symbol, 0, true),
                col("name", MetaColType::String, 1, false),
                col("col_type", MetaColType::TypeExpr, 2, false),
                col("index", MetaColType::Nat, 3, true),
                col("indexed", MetaColType::Bool, 4, false),
            ],
            &["table", "index"],
            true,
        );
        add_set(
            &mut r,
            "meta/modules",
            TableStep::Step1Parse,
            PopulationMode::Eager,
            vec![
                col("path", MetaColType::ModulePath, 0, true),
                col("package", MetaColType::String, 1, false),
                col("is_parameterized", MetaColType::Bool, 2, false),
                col("exports", MetaColType::List(Box::new(MetaColType::Symbol)), 3, false),
                col("attrs", MetaColType::List(Box::new(MetaColType::Attr)), 4, false),
                col("span", MetaColType::Span, 5, false),
            ],
            &["path"],
            true,
        );
        add_set(
            &mut r,
            "meta/imports",
            TableStep::Step1Parse,
            PopulationMode::Eager,
            vec![
                col("from_module", MetaColType::ModulePath, 0, true),
                col("to_module", MetaColType::ModulePath, 1, true),
                col("alias", MetaColType::Option(Box::new(MetaColType::String)), 2, false),
                col("is_meta", MetaColType::Bool, 3, false),
                col("span", MetaColType::Span, 4, true),
            ],
            &["from_module", "to_module", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/attrs",
            TableStep::Step1Parse,
            PopulationMode::Eager,
            vec![
                col("target", MetaColType::Symbol, 0, true),
                col("name", MetaColType::String, 1, true),
                col("args", MetaColType::List(Box::new(MetaColType::AttrArg)), 2, false),
                col("module", MetaColType::ModulePath, 3, false),
                col("span", MetaColType::Span, 4, true),
            ],
            &["target", "name", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/target",
            TableStep::Step1Parse,
            PopulationMode::Eager,
            vec![
                col("arch", MetaColType::Enum("Arch"), 0, false),
                col("os", MetaColType::Enum("Os"), 1, false),
                col("abi", MetaColType::Enum("Abi"), 2, false),
                col("word_size", MetaColType::Nat, 3, false),
                col("features", MetaColType::Set(Box::new(MetaColType::String)), 4, false),
            ],
            &[],
            true,
        );
        add_set(
            &mut r,
            "meta/source-decls",
            TableStep::Step1Parse,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("module", MetaColType::ModulePath, 1, true),
                col("name", MetaColType::String, 2, false),
                col("decl_kind", MetaColType::Enum("SourceDeclKind"), 3, false),
                col("is_exported", MetaColType::Bool, 4, false),
                col("attrs", MetaColType::List(Box::new(MetaColType::Attr)), 5, false),
                col("span", MetaColType::Span, 6, false),
            ],
            &["symbol"],
            true,
        );
        add_set(
            &mut r,
            "meta/syntax-islands",
            TableStep::Step1Parse,
            PopulationMode::Eager,
            vec![
                col("site_id", MetaColType::Nat, 0, true),
                col("fn_name", MetaColType::String, 1, true),
                col("module", MetaColType::ModulePath, 2, true),
                col("tag", MetaColType::String, 3, true),
                col("tag_name", MetaColType::String, 4, true),
                col("parts", MetaColType::List(Box::new(MetaColType::String)), 5, false),
                col("part_spans", MetaColType::List(Box::new(MetaColType::Span)), 6, false),
                col("hole_count", MetaColType::Nat, 7, false),
                col("hole_spans", MetaColType::List(Box::new(MetaColType::Span)), 8, false),
                col("span", MetaColType::Span, 9, false),
            ],
            &["site_id"],
            false,
        );
        add_set(
            &mut r,
            "meta/files",
            TableStep::Step1Parse,
            PopulationMode::DemandDriven,
            vec![
                col("path", MetaColType::String, 0, true),
                col("module", MetaColType::ModulePath, 1, true),
                col("line_count", MetaColType::Nat, 2, false),
                col("byte_count", MetaColType::Nat, 3, false),
                col("dir_path", MetaColType::String, 4, true),
                col("dir_sibling_count", MetaColType::Nat, 5, false),
            ],
            &["path"],
            false,
        );
        add_set(
            &mut r,
            "meta/cst-nodes",
            TableStep::Step1Parse,
            PopulationMode::DemandDriven,
            vec![
                col("module", MetaColType::ModulePath, 0, true),
                col("node_id", MetaColType::Nat, 1, true),
                col("parent_id", MetaColType::Nat, 2, true),
                col("kind", MetaColType::String, 3, true),
                col("name", MetaColType::String, 4, false),
                col("line_count", MetaColType::Nat, 5, false),
                col("span", MetaColType::Span, 6, false),
                col("text", MetaColType::String, 7, false),
            ],
            &["module", "node_id"],
            false,
        );

        // --- Step 2 `meta/*` (Eager) ---
        let type_cols = || {
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("module", MetaColType::ModulePath, 1, true),
                col("name", MetaColType::String, 2, false),
                col("params", MetaColType::List(Box::new(MetaColType::String)), 3, false),
                col("kind", MetaColType::String, 4, false),
                col("shape", MetaColType::Enum("TypeShape"), 5, false),
                col("is_open", MetaColType::Bool, 6, false),
                col("is_exported", MetaColType::Bool, 7, false),
                col("attrs", MetaColType::List(Box::new(MetaColType::Attr)), 8, false),
                col("span", MetaColType::Span, 9, false),
                // The type applied to its own parameters (`Main.Box a`), the
                // head a deriver's instance is written over.
                col("applied_type", MetaColType::TypeExpr, 10, false),
            ]
        };
        add_set(&mut r, "meta/source-types", TableStep::Step2ResolveDerive, PopulationMode::Eager, type_cols(), &["symbol"], true);
        add_set(&mut r, "meta/types", TableStep::Step2ResolveDerive, PopulationMode::Eager, type_cols(), &["symbol"], true);
        add_set(
            &mut r,
            "meta/fields",
            TableStep::Step2ResolveDerive,
            PopulationMode::Eager,
            vec![
                col("owner", MetaColType::Symbol, 0, true),
                col("ctor", MetaColType::Option(Box::new(MetaColType::Symbol)), 1, true),
                col("name", MetaColType::String, 2, false),
                col("field_type", MetaColType::TypeExpr, 3, false),
                col("index", MetaColType::Nat, 4, true),
                col("multiplicity", MetaColType::Enum("Mult"), 5, false),
                col("erased", MetaColType::Bool, 6, false),
                col("dependent_refs", MetaColType::List(Box::new(MetaColType::String)), 7, false),
                col("attrs", MetaColType::List(Box::new(MetaColType::Attr)), 8, false),
                col("span", MetaColType::Span, 9, false),
            ],
            &["owner", "ctor", "index"],
            true,
        );
        add_set(
            &mut r,
            "meta/ctors",
            TableStep::Step2ResolveDerive,
            PopulationMode::Eager,
            vec![
                col("owner", MetaColType::Symbol, 0, true),
                col("name", MetaColType::String, 1, true),
                col("arg_types", MetaColType::List(Box::new(MetaColType::TypeExpr)), 2, false),
                col("return_type", MetaColType::TypeExpr, 3, false),
                col("index", MetaColType::Nat, 4, false),
                col("is_record_ctor", MetaColType::Bool, 5, false),
                col("attrs", MetaColType::List(Box::new(MetaColType::Attr)), 6, false),
                col("span", MetaColType::Span, 7, false),
            ],
            &["owner", "name"],
            true,
        );
        add_set(
            &mut r,
            "meta/type-aliases",
            TableStep::Step2ResolveDerive,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("module", MetaColType::ModulePath, 1, false),
                col("params", MetaColType::List(Box::new(MetaColType::String)), 2, false),
                col("rhs", MetaColType::TypeExpr, 3, false),
                col("is_exported", MetaColType::Bool, 4, false),
                col("span", MetaColType::Span, 5, false),
            ],
            &["symbol"],
            true,
        );
        let fn_cols = || {
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("module", MetaColType::ModulePath, 1, true),
                col("name", MetaColType::String, 2, false),
                col("scheme", MetaColType::Scheme, 3, false),
                col("effects", MetaColType::List(Box::new(MetaColType::Symbol)), 4, false),
                col("constraints", MetaColType::List(Box::new(MetaColType::String)), 5, false),
                col("diverges", MetaColType::Bool, 6, false),
                col("is_exported", MetaColType::Bool, 7, false),
                col("attrs", MetaColType::List(Box::new(MetaColType::Attr)), 8, false),
                col("span", MetaColType::Span, 9, false),
                // A `prim` declaration (an inline target body) and a
                // `foreign import` binding: code the checker does not see
                // into.
                col("is_prim", MetaColType::Bool, 10, false),
                col("is_foreign", MetaColType::Bool, 11, false),
            ]
        };
        add_set(&mut r, "meta/source-functions", TableStep::Step2ResolveDerive, PopulationMode::Eager, fn_cols(), &["symbol"], true);
        add_set(&mut r, "meta/functions", TableStep::Step2ResolveDerive, PopulationMode::Eager, fn_cols(), &["symbol"], true);
        add_set(
            &mut r,
            "meta/signatures",
            TableStep::Step2ResolveDerive,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("module", MetaColType::ModulePath, 1, false),
                col("params", MetaColType::List(Box::new(MetaColType::String)), 2, false),
                col("super_sigs", MetaColType::List(Box::new(MetaColType::String)), 3, false),
                col("methods", MetaColType::List(Box::new(MetaColType::String)), 4, false),
                col("laws", MetaColType::List(Box::new(MetaColType::String)), 5, false),
                col("is_exported", MetaColType::Bool, 6, false),
                col("span", MetaColType::Span, 7, false),
            ],
            &["symbol"],
            true,
        );
        let src_inst_cols = vec![
            col("symbol", MetaColType::Symbol, 0, true),
            col("module", MetaColType::ModulePath, 1, false),
            col("signature", MetaColType::Symbol, 2, true),
            col("head_type", MetaColType::TypeExpr, 3, false),
            col("head_ctor", MetaColType::Symbol, 4, true),
            col("constraints", MetaColType::List(Box::new(MetaColType::String)), 5, false),
            col("is_implicit", MetaColType::Bool, 6, false),
            col("span", MetaColType::Span, 7, false),
        ];
        add_set(&mut r, "meta/source-instances", TableStep::Step2ResolveDerive, PopulationMode::Eager, src_inst_cols.clone(), &["symbol"], true);
        let mut inst_cols = src_inst_cols;
        inst_cols.push(col("origin", MetaColType::Enum("InstanceOrigin"), 8, false));
        add_set(&mut r, "meta/instances", TableStep::Step2ResolveDerive, PopulationMode::Eager, inst_cols, &["symbol"], true);
        add_set(
            &mut r,
            "meta/effects",
            TableStep::Step2ResolveDerive,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("module", MetaColType::ModulePath, 1, false),
                col("ops", MetaColType::List(Box::new(MetaColType::String)), 2, false),
                col("is_direct", MetaColType::Bool, 3, false),
                col("is_concurrent", MetaColType::Bool, 4, false),
                col("is_par_safe", MetaColType::Bool, 5, false),
                col("is_exported", MetaColType::Bool, 6, false),
                col("span", MetaColType::Span, 7, false),
            ],
            &["symbol"],
            true,
        );
        add_set(
            &mut r,
            "meta/open-types",
            TableStep::Step2ResolveDerive,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("scope", MetaColType::Enum("OpenScope"), 1, false),
                col("module", MetaColType::ModulePath, 2, false),
                col("params", MetaColType::List(Box::new(MetaColType::String)), 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["symbol"],
            true,
        );

        // --- Step 3 `meta/*` (Eager call/dispatch/verification) ---
        add_set(
            &mut r,
            "meta/resolved-instances",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("caller", MetaColType::Symbol, 0, true),
                col("signature", MetaColType::Symbol, 1, true),
                col("clause", MetaColType::String, 2, true),
                col("rank", MetaColType::Nat, 3, false),
            ],
            &["caller", "signature", "clause", "rank"],
            true,
        );
        add_set(
            &mut r,
            "meta/calls",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("caller", MetaColType::Symbol, 0, true),
                col("callee", MetaColType::Symbol, 1, true),
                col("in_loop", MetaColType::Bool, 2, false),
                col("is_tail", MetaColType::Bool, 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["caller", "callee", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/method-calls",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("caller", MetaColType::Symbol, 0, true),
                col("signature", MetaColType::Symbol, 1, true),
                col("method", MetaColType::String, 2, false),
                col("head_type", MetaColType::Option(Box::new(MetaColType::Symbol)), 3, false),
                col("in_loop", MetaColType::Bool, 4, false),
                col("span", MetaColType::Span, 5, false),
            ],
            &["caller", "signature", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/effect-ops",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("caller", MetaColType::Symbol, 0, true),
                col("effect", MetaColType::Symbol, 1, true),
                col("op", MetaColType::String, 2, false),
                col("in_loop", MetaColType::Bool, 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["caller", "effect", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/handler-bindings",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("handler_fn", MetaColType::Symbol, 0, true),
                col("effect", MetaColType::Symbol, 1, true),
                col("op", MetaColType::String, 2, false),
                col("impl_fn", MetaColType::Symbol, 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["handler_fn", "effect", "op", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/param-calls",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("param_index", MetaColType::Nat, 1, true),
                col("in_loop", MetaColType::Bool, 2, false),
                col("call_count", MetaColType::Enum("CallMult"), 3, false),
            ],
            &["fn", "param_index"],
            true,
        );
        add_set(
            &mut r,
            "meta/arg-fns",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("caller", MetaColType::Symbol, 0, true),
                col("callee", MetaColType::Symbol, 1, true),
                col("arg_index", MetaColType::Nat, 2, false),
                col("passed_fn", MetaColType::Symbol, 3, true),
                col("span", MetaColType::Span, 4, false),
            ],
            &["caller", "callee", "arg_index", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/fn-effects",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("effect", MetaColType::Symbol, 1, true),
                col("direct", MetaColType::Bool, 2, false),
            ],
            &["fn", "effect"],
            true,
        );
        add_set(
            &mut r,
            "meta/fn-allocs",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("allocates_heap", MetaColType::Bool, 1, false),
                col("alloc_sites", MetaColType::Nat, 2, false),
            ],
            &["fn"],
            true,
        );
        add_set(
            &mut r,
            "meta/alloc-sites",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("ctor", MetaColType::Symbol, 1, true),
                col("placement", MetaColType::String, 2, true),
                col("detail", MetaColType::String, 3, false),
                col("span", MetaColType::Span, 4, true),
            ],
            &["fn", "ctor", "placement", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/lemmas",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("conclusion_head", MetaColType::Symbol, 1, true),
                col("lhs_head", MetaColType::Option(Box::new(MetaColType::Symbol)), 2, false),
                col("rhs_head", MetaColType::Option(Box::new(MetaColType::Symbol)), 3, false),
                col("is_eq", MetaColType::Bool, 4, false),
                col("attrs", MetaColType::List(Box::new(MetaColType::Attr)), 5, false),
                col("span", MetaColType::Span, 6, false),
                // A kernel-checked equation's two sides, the pattern and
                // template a `compiler/RewriteRule` row draws.
                col("lhs", MetaColType::Option(Box::new(MetaColType::ExprPattern)), 7, false),
                col("rhs", MetaColType::Option(Box::new(MetaColType::ExprTemplate)), 8, false),
            ],
            &["symbol"],
            true,
        );
        add_set(
            &mut r,
            "meta/proofs",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("goal_prop", MetaColType::TypeExpr, 1, false),
                col("status", MetaColType::Enum("ProofStatus"), 2, false),
                col("tactics_used", MetaColType::List(Box::new(MetaColType::String)), 3, false),
                col("elapsed_ms", MetaColType::Nat, 4, false),
                col("span", MetaColType::Span, 5, false),
            ],
            &["symbol"],
            true,
        );
        add_set(
            &mut r,
            "meta/assumptions",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("kind", MetaColType::Enum("AssumptionKind"), 1, false),
                col("detail", MetaColType::String, 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            &["symbol", "kind", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/machines",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("state_type", MetaColType::Symbol, 1, false),
                col("init_fn", MetaColType::Symbol, 2, false),
                col("state_count", MetaColType::Nat, 3, false),
                col("edge_count", MetaColType::Nat, 4, false),
                col("was_capped", MetaColType::Bool, 5, false),
                col("symmetry_reduced", MetaColType::Bool, 6, false),
                col("span", MetaColType::Span, 7, false),
            ],
            &["symbol"],
            true,
        );
        add_set(
            &mut r,
            "meta/machine-actions",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("machine", MetaColType::Symbol, 0, true),
                col("action_name", MetaColType::String, 1, true),
                col("kernel_fn", MetaColType::Symbol, 2, true),
                col("read_fields", MetaColType::List(Box::new(MetaColType::String)), 3, false),
                col("write_fields", MetaColType::List(Box::new(MetaColType::String)), 4, false),
                col("fairness", MetaColType::Enum("FairnessKind"), 5, false),
            ],
            &["machine", "action_name"],
            true,
        );
        add_set(
            &mut r,
            "meta/machine-contracts",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("machine", MetaColType::Symbol, 0, true),
                col("name", MetaColType::String, 1, true),
                col("kind", MetaColType::Enum("ContractKind"), 2, false),
                col("verified", MetaColType::Bool, 3, false),
                col("counterexample_len", MetaColType::Option(Box::new(MetaColType::Nat)), 4, false),
                col("span", MetaColType::Span, 5, false),
            ],
            &["machine", "name"],
            true,
        );
        add_set(
            &mut r,
            "meta/refinements",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("concrete_machine", MetaColType::Symbol, 0, true),
                col("abstract_machine", MetaColType::Symbol, 1, true),
                col("view_fn", MetaColType::Symbol, 2, false),
                col("verified", MetaColType::Bool, 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["concrete_machine", "abstract_machine"],
            true,
        );
        add_set(
            &mut r,
            "meta/deps",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("from_sym", MetaColType::Symbol, 0, true),
                col("to_sym", MetaColType::Symbol, 1, true),
                col("kind", MetaColType::Enum("DepKind"), 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            &["from_sym", "to_sym", "kind", "span"],
            true,
        );
        add_set(
            &mut r,
            "meta/compile-stats",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("core_nodes", MetaColType::Nat, 1, false),
                col("ir_bytes", MetaColType::Nat, 2, false),
                col("proof_ms", MetaColType::Nat, 3, false),
                col("opt_passes", MetaColType::Nat, 4, false),
            ],
            &["symbol"],
            true,
        );
        add_set(
            &mut r,
            "meta/rule-stats",
            TableStep::Step3CoreLint,
            PopulationMode::Eager,
            vec![
                col("rule", MetaColType::Symbol, 0, true),
                col("stratum", MetaColType::Nat, 1, false),
                col("iters", MetaColType::Nat, 2, false),
                col("rows_emitted", MetaColType::Nat, 3, false),
                col("elapsed_us", MetaColType::Nat, 4, false),
            ],
            &["rule", "stratum"],
            false,
        );

        // --- Demand-driven Step 3 Core IR / Machine / Info tables ---
        let dd = PopulationMode::DemandDriven;
        add_set(
            &mut r,
            "meta/core-exprs",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("expr", MetaColType::CoreExprId, 1, true),
                col("parent", MetaColType::Option(Box::new(MetaColType::CoreExprId)), 2, false),
                col("block", MetaColType::CoreBlockId, 3, false),
                col("kind", MetaColType::Enum("CoreExprKind"), 4, false),
                col("type_id", MetaColType::TypeId, 5, false),
                col("lit_val", MetaColType::Option(Box::new(MetaColType::MetaDyn)), 6, false),
                col("span", MetaColType::Span, 7, false),
            ],
            &["fn", "expr"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-call-args",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("call_expr", MetaColType::CoreExprId, 1, true),
                col("callee_kind", MetaColType::Enum("CalleeKind"), 2, false),
                col("callee", MetaColType::Option(Box::new(MetaColType::Symbol)), 3, true),
                col("arg_index", MetaColType::Nat, 4, true),
                col("arg_expr", MetaColType::CoreExprId, 5, false),
                col("in_loop", MetaColType::Bool, 6, false),
                col("span", MetaColType::Span, 7, false),
            ],
            &["fn", "call_expr", "arg_index"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-params",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("param_index", MetaColType::Nat, 1, true),
                col("ssa_var", MetaColType::CoreVarId, 2, false),
                col("param_type", MetaColType::TypeExpr, 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["fn", "param_index"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-returns",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("expr", MetaColType::CoreExprId, 1, true),
                col("block", MetaColType::CoreBlockId, 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            &["fn", "expr"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-ssa",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("ssa_var", MetaColType::CoreVarId, 1, true),
                col("source_var", MetaColType::String, 2, false),
                col("def_expr", MetaColType::CoreExprId, 3, false),
                col("def_block", MetaColType::CoreBlockId, 4, false),
                col("def_kind", MetaColType::Enum("SsaDefKind"), 5, false),
                col("span", MetaColType::Span, 6, false),
            ],
            &["fn", "ssa_var"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-ssa-phi",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("phi_var", MetaColType::CoreVarId, 1, true),
                col("pred_block", MetaColType::CoreBlockId, 2, false),
                col("incoming_var", MetaColType::CoreVarId, 3, false),
            ],
            &["fn", "phi_var", "pred_block"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-ssa-use",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("ssa_var", MetaColType::CoreVarId, 1, true),
                col("use_expr", MetaColType::CoreExprId, 2, true),
                col("use_block", MetaColType::CoreBlockId, 3, false),
            ],
            &["fn", "ssa_var", "use_expr"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-stores",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("src_expr", MetaColType::CoreExprId, 1, false),
                col("dst_var", MetaColType::CoreVarId, 2, true),
                col("content", MetaColType::Enum("FlowContent"), 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["fn", "dst_var", "span"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-reads",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("src_var", MetaColType::CoreVarId, 1, true),
                col("dst_var", MetaColType::CoreVarId, 2, true),
                col("content", MetaColType::Enum("FlowContent"), 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["fn", "src_var", "dst_var", "span"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-cfg",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("block", MetaColType::CoreBlockId, 1, true),
                col("succ", MetaColType::CoreBlockId, 2, true),
                col("kind", MetaColType::Enum("EdgeKind"), 3, false),
                col("in_loop", MetaColType::Bool, 4, false),
            ],
            &["fn", "block", "succ"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-dominates",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("dom_block", MetaColType::CoreBlockId, 1, true),
                col("block", MetaColType::CoreBlockId, 2, true),
            ],
            &["fn", "dom_block", "block"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-post-dominates",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("dom_block", MetaColType::CoreBlockId, 1, true),
                col("block", MetaColType::CoreBlockId, 2, true),
            ],
            &["fn", "dom_block", "block"],
            false,
        );
        add_set(
            &mut r,
            "meta/core-guards",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("cond_expr", MetaColType::CoreExprId, 1, false),
                col("cond_block", MetaColType::CoreBlockId, 2, true),
                col("guarded_block", MetaColType::CoreBlockId, 3, true),
                col("sense", MetaColType::Enum("BranchSense"), 4, false),
                col("tested_var", MetaColType::Option(Box::new(MetaColType::CoreVarId)), 5, false),
                col("span", MetaColType::Span, 6, false),
            ],
            &["fn", "cond_block", "guarded_block"],
            false,
        );
        add_set(
            &mut r,
            "meta/machine-states",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("machine", MetaColType::Symbol, 0, true),
                col("state_id", MetaColType::Nat, 1, true),
                col("is_init", MetaColType::Bool, 2, false),
                col("is_deadlock", MetaColType::Bool, 3, false),
            ],
            &["machine", "state_id"],
            false,
        );
        add_set(
            &mut r,
            "meta/machine-transitions",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("machine", MetaColType::Symbol, 0, true),
                col("from_state", MetaColType::Nat, 1, true),
                col("to_state", MetaColType::Nat, 2, true),
                col("action_name", MetaColType::String, 3, false),
            ],
            &["machine", "from_state", "to_state", "action_name"],
            false,
        );
        add_set(
            &mut r,
            "meta/elab-info",
            TableStep::Step3CoreLint,
            dd,
            vec![
                col("span", MetaColType::Span, 0, true),
                col("module", MetaColType::ModulePath, 1, true),
                col("expected_ty", MetaColType::Option(Box::new(MetaColType::TypeExpr)), 2, false),
                col("inferred_ty", MetaColType::TypeExpr, 3, false),
                col("goal_before", MetaColType::Option(Box::new(MetaColType::String)), 4, false),
                col("goal_after", MetaColType::Option(Box::new(MetaColType::String)), 5, false),
                col("local_ctx", MetaColType::List(Box::new(MetaColType::Tuple(vec![MetaColType::String, MetaColType::TypeExpr]))), 6, false),
            ],
            &["module", "span"],
            false,
        );

        // --- All 15 Writable `compiler/*` Sink Tables ---
        add_set(
            &mut r,
            "compiler/TypeDecl",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::Types),
            vec![
                col("module", MetaColType::ModulePath, 0, true),
                col("decl", MetaColType::TypeDeclAst, 1, false),
                col("origin", MetaColType::Span, 2, false),
            ],
            &["module", "decl"],
            false,
        );
        add_set(
            &mut r,
            "compiler/InstanceDecl",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::Instances),
            vec![
                col("module", MetaColType::ModulePath, 0, true),
                col("decl", MetaColType::InstanceDeclAst, 1, false),
                col("origin", MetaColType::Span, 2, false),
            ],
            &["module", "decl"],
            false,
        );
        add_set(
            &mut r,
            "compiler/ValueDecl",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::Values),
            vec![
                col("module", MetaColType::ModulePath, 0, true),
                col("decl", MetaColType::ValueDeclAst, 1, false),
                col("origin", MetaColType::Span, 2, false),
            ],
            &["module", "decl"],
            false,
        );
        add_set(
            &mut r,
            "compiler/HideSymbol",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::Scope),
            vec![
                col("in_module", MetaColType::ModulePath, 0, true),
                col("symbol", MetaColType::Symbol, 1, true),
                col("reason", MetaColType::String, 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            &["in_module", "symbol"],
            false,
        );
        add_set(
            &mut r,
            "compiler/DeriveRequest",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::Derive),
            vec![
                col("target", MetaColType::Symbol, 0, true),
                col("signature", MetaColType::Symbol, 1, true),
                col("options", MetaColType::Option(Box::new(MetaColType::MetaDyn)), 2, false),
                col("target_module", MetaColType::ModulePath, 3, true),
                col("span", MetaColType::Span, 4, false),
            ],
            &["target", "signature", "target_module"],
            false,
        );
        add_set(
            &mut r,
            "compiler/Diagnostic",
            TableStep::Step3CoreLint,
            PopulationMode::WritableSink(MetaCapability::Diagnostics),
            vec![
                col("severity", MetaColType::Enum("Severity"), 0, false),
                col("code", MetaColType::String, 1, true),
                col("span", MetaColType::Span, 2, false),
                col("message", MetaColType::String, 3, false),
                col("notes", MetaColType::List(Box::new(MetaColType::Tuple(vec![MetaColType::Span, MetaColType::String]))), 4, false),
                col("code_flow", MetaColType::List(Box::new(MetaColType::Tuple(vec![MetaColType::Span, MetaColType::String]))), 5, false),
                // A text edit: the span it replaces, the replacement text and
                // a description, as `diag/fix` writes it.
                col(
                    "suggest_edit",
                    MetaColType::Option(Box::new(MetaColType::Tuple(vec![
                        MetaColType::Span,
                        MetaColType::String,
                        MetaColType::String,
                    ]))),
                    6,
                    false,
                ),
                col("target", MetaColType::Option(Box::new(MetaColType::Symbol)), 7, true),
            ],
            &["code", "span", "message"],
            false,
        );
        add_set(
            &mut r,
            "compiler/AllowLint",
            TableStep::Step1Parse,
            PopulationMode::WritableSink(MetaCapability::Diagnostics),
            vec![
                col("target", MetaColType::MetaDyn, 0, true),
                col("code", MetaColType::String, 1, true),
                col("reason", MetaColType::Option(Box::new(MetaColType::String)), 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            &["target", "code"],
            false,
        );
        add_set(
            &mut r,
            "compiler/DenyLint",
            TableStep::Step1Parse,
            PopulationMode::WritableSink(MetaCapability::Diagnostics),
            vec![
                col("target", MetaColType::MetaDyn, 0, true),
                col("code", MetaColType::String, 1, true),
                col("span", MetaColType::Span, 2, false),
            ],
            &["target", "code"],
            false,
        );
        add_set(
            &mut r,
            "compiler/OpenVariant",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::OpenVariants),
            vec![
                col("open_type", MetaColType::Symbol, 0, true),
                col("ctor_name", MetaColType::String, 1, true),
                col("arg_types", MetaColType::List(Box::new(MetaColType::TypeExpr)), 2, false),
                col("owner_module", MetaColType::ModulePath, 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["open_type", "ctor_name"],
            true,
        );
        add_set(
            &mut r,
            "compiler/Test",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::Tests),
            vec![
                col("name", MetaColType::String, 0, true),
                col("fn_symbol", MetaColType::Symbol, 1, true),
                col("kind", MetaColType::Enum("TestKind"), 2, false),
                col("tags", MetaColType::List(Box::new(MetaColType::String)), 3, false),
                col("timeout_ms", MetaColType::Option(Box::new(MetaColType::Nat)), 4, false),
                col("span", MetaColType::Span, 5, false),
            ],
            &["name", "fn_symbol"],
            false,
        );
        // `compiler/Artifact` is keyed by `rel_path` as `Const Bytes` (detects conflicting writes).
        r.register_schema(TableSchema {
            id: TableId(0),
            canonical_name: "compiler/Artifact".to_string(),
            kind: TableKind::Lattice,
            step: TableStep::Step3CoreLint,
            pop_mode: PopulationMode::WritableSink(MetaCapability::Artifacts),
            columns: vec![
                col("rel_path", MetaColType::String, 0, true),
                col("content", MetaColType::Bytes, 1, false),
                col("format", MetaColType::String, 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            key_columns: vec!["rel_path".into()],
            check_constraints: Vec::new(),
            foreign_keys: Vec::new(),
            lattice: Some(LatticeSpec::new(LatticeKind::Const {
                val_type: MetaColType::Bytes,
                check_conflicts: true,
            })),
            is_private: false,
            lsp_badge: None,
            exported_to_world: false,
            span: None,
        });
        add_set(
            &mut r,
            "compiler/OptHint",
            TableStep::Step3CoreLint,
            PopulationMode::WritableSink(MetaCapability::OptHints),
            vec![
                col("target", MetaColType::Symbol, 0, true),
                col("hint", MetaColType::Enum("OptHintKind"), 1, false),
                col("span", MetaColType::Span, 2, false),
            ],
            &["target", "hint"],
            false,
        );
        // `meta/ParamNeeds` (`BoolOr` lattice): 2-stratum deriving demand from Stratum A -> B.
        r.register_schema(TableSchema {
            id: TableId(0),
            canonical_name: "meta/ParamNeeds".to_string(),
            kind: TableKind::Lattice,
            step: TableStep::Step2ResolveDerive,
            pop_mode: PopulationMode::Eager,
            columns: vec![
                col("signature", MetaColType::Symbol, 0, true),
                col("type_name", MetaColType::Symbol, 1, true),
                col("param_index", MetaColType::Nat, 2, true),
                col("needed", MetaColType::Bool, 3, false),
            ],
            key_columns: vec!["signature".into(), "type_name".into(), "param_index".into()],
            check_constraints: Vec::new(),
            foreign_keys: Vec::new(),
            lattice: Some(LatticeSpec::new(LatticeKind::BoolOr)),
            is_private: false,
            lsp_badge: None,
            exported_to_world: false,
            span: None,
        });
        // `meta/ContextNeeds`: a derived instance's context constraints on
        // field types the type's parameters occur in that no instance
        // reduces to the parameters themselves (`Eq (Col ctx Required I32)`
        // for a type family application), beside `meta/ParamNeeds`.
        add_set(
            &mut r,
            "meta/ContextNeeds",
            TableStep::Step2ResolveDerive,
            PopulationMode::Eager,
            vec![
                col("signature", MetaColType::Symbol, 0, true),
                col("type_name", MetaColType::Symbol, 1, true),
                col("subject", MetaColType::TypeExpr, 2, true),
            ],
            &["signature", "type_name", "subject"],
            false,
        );
        // `compiler/InstanceIndex` (`Const Symbol` lattice): coherent instance registry across
        // source + derived implicit instances (`E-META-CONFLICT` on duplicate `(signature, head_ty)`).
        r.register_schema(TableSchema {
            id: TableId(0),
            canonical_name: "compiler/InstanceIndex".to_string(),
            kind: TableKind::Lattice,
            step: TableStep::Step2ResolveDerive,
            pop_mode: PopulationMode::WritableSink(MetaCapability::Decls),
            columns: vec![
                col("signature", MetaColType::Symbol, 0, true),
                col("head_ty", MetaColType::Symbol, 1, true),
                col("inst_id", MetaColType::Symbol, 2, false),
            ],
            key_columns: vec!["signature".into(), "head_ty".into()],
            check_constraints: Vec::new(),
            foreign_keys: Vec::new(),
            lattice: Some(LatticeSpec::new(LatticeKind::Const {
                val_type: MetaColType::Symbol,
                check_conflicts: true,
            })),
            is_private: false,
            lsp_badge: None,
            exported_to_world: false,
            span: None,
        });
        add_set(
            &mut r,
            "compiler/RewriteRule",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::Rewrites),
            vec![
                col("name", MetaColType::Symbol, 0, true),
                col("lemma", MetaColType::Symbol, 1, true),
                col("lhs", MetaColType::ExprPattern, 2, false),
                col("rhs", MetaColType::ExprTemplate, 3, false),
                col("side_conditions", MetaColType::List(Box::new(MetaColType::MetaDyn)), 4, false),
                col("direction", MetaColType::Enum("RewriteDir"), 5, false),
                col("cost_delta", MetaColType::Int, 6, false),
                col("target", MetaColType::Option(Box::new(MetaColType::MetaDyn)), 7, false),
                col("consumers", MetaColType::Enum("RewriteConsumers"), 8, false),
                col("span", MetaColType::Span, 9, false),
            ],
            &["name"],
            true,
        );
        add_set(
            &mut r,
            "compiler/WrapFn",
            TableStep::Step3CoreLint,
            PopulationMode::WritableSink(MetaCapability::Wrap),
            vec![
                col("target", MetaColType::Symbol, 0, true),
                col("wrapper", MetaColType::Symbol, 1, true),
                col("mode", MetaColType::Enum("WrapMode"), 2, false),
                col("outer_of", MetaColType::List(Box::new(MetaColType::Symbol)), 3, false),
                col("inner_of", MetaColType::List(Box::new(MetaColType::Symbol)), 4, false),
                col("exclusive", MetaColType::Bool, 5, false),
                col("scope", MetaColType::Enum("WrapScope"), 6, false),
                col("static_meta", MetaColType::MetaDyn, 7, false),
                col("span", MetaColType::Span, 8, false),
            ],
            &["target", "wrapper"],
            false,
        );
        add_set(
            &mut r,
            "compiler/WrapOrder",
            TableStep::Step3CoreLint,
            PopulationMode::WritableSink(MetaCapability::Wrap),
            vec![
                col("outer", MetaColType::Symbol, 0, true),
                col("inner", MetaColType::Symbol, 1, true),
                col("target", MetaColType::Option(Box::new(MetaColType::Symbol)), 2, true),
                col("span", MetaColType::Span, 3, false),
            ],
            &["outer", "inner", "target"],
            false,
        );
        add_set(
            &mut r,
            "compiler/ProofObligation",
            TableStep::Step2ResolveDerive,
            PopulationMode::WritableSink(MetaCapability::Proofs),
            vec![
                col("target", MetaColType::Symbol, 0, true),
                col("name", MetaColType::String, 1, true),
                col("prop", MetaColType::TypeExpr, 2, false),
                col("tactic", MetaColType::String, 3, false),
                col("span", MetaColType::Span, 4, false),
            ],
            &["target", "name"],
            false,
        );

        // --- Built-in Typed Models-as-Data (`dataflow/*`) ---
        add_set(
            &mut r,
            "dataflow/Source",
            TableStep::Step2ResolveDerive,
            PopulationMode::UserDefined,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("pos", MetaColType::Enum("FlowPos"), 1, true),
                col("kind", MetaColType::String, 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            &["symbol", "pos", "kind"],
            true,
        );
        add_set(
            &mut r,
            "dataflow/Sink",
            TableStep::Step2ResolveDerive,
            PopulationMode::UserDefined,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("pos", MetaColType::Enum("FlowPos"), 1, true),
                col("kind", MetaColType::String, 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            &["symbol", "pos", "kind"],
            true,
        );
        add_set(
            &mut r,
            "dataflow/Sanitizer",
            TableStep::Step2ResolveDerive,
            PopulationMode::UserDefined,
            vec![
                col("symbol", MetaColType::Symbol, 0, true),
                col("pos", MetaColType::Enum("FlowPos"), 1, true),
                col("kind", MetaColType::String, 2, false),
                col("span", MetaColType::Span, 3, false),
            ],
            &["symbol", "pos", "kind"],
            true,
        );
        add_set(
            &mut r,
            "dataflow/Summary",
            TableStep::Step3CoreLint,
            PopulationMode::UserDefined,
            vec![
                col("fn", MetaColType::Symbol, 0, true),
                col("in_pos", MetaColType::Enum("FlowPos"), 1, true),
                col("out_pos", MetaColType::Enum("FlowPos"), 2, true),
                col("kind", MetaColType::String, 3, false),
            ],
            &["fn", "in_pos", "out_pos", "kind"],
            true,
        );

        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Name, TypeBinder};

    #[test]
    fn metadata_eq_compare_hash_and_codec_roundtrip() {
        let v1 = MetaValue::Record {
            fields: vec![
                ("sym".into(), MetaValue::Symbol("app/main".into())),
                (
                    "tags".into(),
                    MetaValue::set(vec![
                        MetaValue::String("z".into()),
                        MetaValue::String("a".into()),
                        MetaValue::String("a".into()),
                    ]),
                ),
                (
                    "meta".into(),
                    MetaValue::map(vec![
                        (MetaValue::Nat(2), MetaValue::Option(Some(Box::new(MetaValue::Int(-42))))),
                        (MetaValue::Nat(1), MetaValue::Option(None)),
                    ]),
                ),
                (
                    "adt".into(),
                    MetaValue::Adt {
                        ctor: "Some".into(),
                        tag: 1,
                        fields: vec![MetaValue::Tuple(vec![
                            MetaValue::Bool(true),
                            MetaValue::Char('λ'),
                            MetaValue::Bytes(vec![1, 2, 3]),
                        ])],
                    },
                ),
            ],
        };
        let v2 = MetaValue::Record {
            fields: vec![
                ("sym".into(), MetaValue::Symbol("app/main".into())),
                (
                    "tags".into(),
                    MetaValue::set(vec![
                        MetaValue::String("a".into()),
                        MetaValue::String("z".into()),
                    ]),
                ),
                (
                    "meta".into(),
                    MetaValue::map(vec![
                        (MetaValue::Nat(1), MetaValue::Option(None)),
                        (MetaValue::Nat(2), MetaValue::Option(Some(Box::new(MetaValue::Int(-42))))),
                    ]),
                ),
                (
                    "adt".into(),
                    MetaValue::Adt {
                        ctor: "Some".into(),
                        tag: 1,
                        fields: vec![MetaValue::Tuple(vec![
                            MetaValue::Bool(true),
                            MetaValue::Char('λ'),
                            MetaValue::Bytes(vec![1, 2, 3]),
                        ])],
                    },
                ),
            ],
        };
        assert!(v1.meta_eq(&v2));
        assert_eq!(v1.meta_compare(&v2), Ordering::Equal);
        assert_eq!(v1.meta_hash(), v2.meta_hash());

        let mut bytes = Vec::new();
        v1.encode_canonical_bytes(&mut bytes);
        let mut cursor = 0;
        let decoded = MetaValue::decode_canonical_bytes(&bytes, &mut cursor).expect("binary decode");
        assert_eq!(cursor, bytes.len());
        assert!(v1.meta_eq(&decoded));

        let j = v1.to_canonical_json();
        let from_j = MetaValue::from_canonical_json(&j).expect("json decode");
        assert!(v1.meta_eq(&from_j));
        assert_eq!(v1.meta_hash(), from_j.meta_hash());

        // Metadata type eligibility checks
        let mut visiting = HashSet::new();
        let none_adt: fn(&str) -> Option<&AdtMetaCheck> = |_| None;
        assert!(is_metadata_ty(&Ty::Int, &none_adt, &mut visiting).is_ok());
        assert!(is_metadata_ty(&Ty::fun(Ty::Int, Ty::Bool), &none_adt, &mut visiting).is_err());
        assert!(is_metadata_ty(
            &Ty::Mut("r".into(), Box::new(Ty::Int)),
            &none_adt,
            &mut visiting
        )
        .is_err());
    }

    #[test]
    fn canonical_rows_contains_no_provenance_and_fingerprints_identically() {
        let rows_a = vec![
            vec![MetaValue::Symbol("b".into()), MetaValue::Nat(2)],
            vec![MetaValue::Symbol("a".into()), MetaValue::Nat(1)],
            vec![MetaValue::Symbol("b".into()), MetaValue::Nat(2)],
        ];
        let rows_b = vec![
            vec![MetaValue::Symbol("a".into()), MetaValue::Nat(1)],
            vec![MetaValue::Symbol("b".into()), MetaValue::Nat(2)],
        ];
        let ca = CanonicalRows::from_meta_rows(TableId(4), MetaScope::Package, false, 2, rows_a);
        let cb = CanonicalRows::from_meta_rows(TableId(4), MetaScope::Package, false, 2, rows_b);
        assert_eq!(ca.row_count, 2);
        assert_eq!(ca.content_hash_128, cb.content_hash_128);
        assert_eq!(ca.fingerprint_hex(), cb.fingerprint_hex());
        assert_eq!(ca.u32_cols, cb.u32_cols);
        assert_eq!(ca.string_pool, cb.string_pool);
        assert_eq!(ca, cb);
    }

    #[test]
    fn lattice_combinators_laws_and_widen() {
        let bool_or = LatticeSpec::new(LatticeKind::BoolOr);
        assert_eq!(bool_or.kind.bottom_value(), MetaValue::Bool(false));
        assert_eq!(
            bool_or.join(&MetaValue::Bool(false), &MetaValue::Bool(true)),
            MetaValue::Bool(true)
        );

        let bool_and = LatticeSpec::new(LatticeKind::BoolAnd);
        assert_eq!(bool_and.kind.bottom_value(), MetaValue::Bool(true));
        assert_eq!(
            bool_and.join(&MetaValue::Bool(true), &MetaValue::Bool(false)),
            MetaValue::Bool(false)
        );

        let max_nat = LatticeSpec::new(LatticeKind::MaxNat);
        assert_eq!(
            max_nat.join(&MetaValue::Nat(3), &MetaValue::Nat(9)),
            MetaValue::Nat(9)
        );
        let min_nat = LatticeSpec::new(LatticeKind::MinNat);
        assert_eq!(
            min_nat.join(&MetaValue::Nat(3), &MetaValue::Nat(9)),
            MetaValue::Nat(3)
        );

        // Sparse bitset (> 64)
        let mut s1 = SparseBitset::singleton(3);
        s1.insert(130);
        let mut s2 = SparseBitset::singleton(130);
        s2.insert(500);
        let su = s1.union(&s2);
        assert!(su.contains(3) && su.contains(130) && su.contains(500));
        assert_eq!(su.len(), 3);

        // Const canonical conflict
        let c = LatticeSpec::new(LatticeKind::Const {
            val_type: MetaColType::String,
            check_conflicts: true,
        });
        assert!(c.check_conflicts);
        let c1 = c.join(&MetaValue::String("z".into()), &MetaValue::String("a".into()));
        let c2 = c.join(&MetaValue::String("a".into()), &MetaValue::String("z".into()));
        assert_eq!(c1, c2);
        assert!(matches!(c1, MetaValue::Conflict(_, _)));

        // Priority
        let p = LatticeSpec::new(LatticeKind::Priority {
            prio_type: MetaColType::Nat,
            val_type: MetaColType::String,
        });
        let p_low = MetaValue::Tuple(vec![MetaValue::Nat(1), MetaValue::String("def".into())]);
        let p_hi = MetaValue::Tuple(vec![MetaValue::Nat(10), MetaValue::String("ovr".into())]);
        assert_eq!(p.join(&p_low, &p_hi), p_hi);

        // ProductRecord
        let prod = LatticeSpec::new(LatticeKind::ProductRecord {
            fields: vec![
                ("flag".into(), LatticeKind::BoolOr),
                ("depth".into(), LatticeKind::MaxNat),
            ],
        });
        let r1 = MetaValue::Record {
            fields: vec![
                ("flag".into(), MetaValue::Bool(false)),
                ("depth".into(), MetaValue::Nat(2)),
            ],
        };
        let r2 = MetaValue::Record {
            fields: vec![
                ("flag".into(), MetaValue::Bool(true)),
                ("depth".into(), MetaValue::Nat(5)),
            ],
        };
        assert_eq!(
            prod.join(&r1, &r2),
            MetaValue::Record {
                fields: vec![
                    ("flag".into(), MetaValue::Bool(true)),
                    ("depth".into(), MetaValue::Nat(5)),
                ],
            }
        );

        // Widening at default 8 and custom 3
        let mut iv = LatticeSpec::new(LatticeKind::Interval);
        assert_eq!(iv.widen_after, 8);
        let old = MetaValue::Tuple(vec![
            MetaValue::Option(Some(Box::new(MetaValue::Int(0)))),
            MetaValue::Option(Some(Box::new(MetaValue::Int(1)))),
        ]);
        let inc = MetaValue::Tuple(vec![
            MetaValue::Option(Some(Box::new(MetaValue::Int(0)))),
            MetaValue::Option(Some(Box::new(MetaValue::Int(2)))),
        ]);
        let before = iv.apply_join_or_widen(&old, &inc, 7);
        assert_eq!(before, inc);
        let after = iv.apply_join_or_widen(&old, &inc, 8);
        assert_eq!(
            after,
            MetaValue::Tuple(vec![
                MetaValue::Option(Some(Box::new(MetaValue::Int(0)))),
                MetaValue::Option(None),
            ])
        );
        iv.widen_after = 3;
        assert_eq!(iv.apply_join_or_widen(&old, &inc, 3), after);
    }

    #[test]
    fn unchecked_lattice_debug_law_check() {
        let spec = LatticeSpec::new(LatticeKind::Custom {
            type_name: "Bad".into(),
            bottom_fn: "b".into(),
            join_fn: "j".into(),
            widen_fn: None,
            cert: LatticeCertTier::UncheckedOptIn,
        });
        assert_eq!(spec.kind.cert_tier(), LatticeCertTier::UncheckedOptIn);
        // Non-commutative join: picks left unconditionally.
        let res = spec.assert_unchecked_laws_with(
            &MetaValue::Int(1),
            &MetaValue::Int(2),
            &|a, _b| a.clone(),
        );
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("commutativity"));
    }

    #[test]
    fn builtin_registry_and_attr_synthesis() {
        let mut reg = TableRegistry::with_builtins();
        for required in [
            "meta/tables",
            "meta/columns",
            "meta/modules",
            "meta/imports",
            "meta/attrs",
            "meta/target",
            "meta/source-decls",
            "meta/syntax-islands",
            "meta/files",
            "meta/cst-nodes",
            "meta/source-types",
            "meta/types",
            "meta/fields",
            "meta/ctors",
            "meta/type-aliases",
            "meta/source-functions",
            "meta/functions",
            "meta/signatures",
            "meta/source-instances",
            "meta/instances",
            "meta/effects",
            "meta/open-types",
            "meta/calls",
            "meta/core-exprs",
            "meta/core-dominates",
            "meta/machines",
            "compiler/TypeDecl",
            "compiler/InstanceDecl",
            "compiler/ValueDecl",
            "compiler/HideSymbol",
            "compiler/DeriveRequest",
            "compiler/Diagnostic",
            "compiler/AllowLint",
            "compiler/DenyLint",
            "compiler/OpenVariant",
            "compiler/Test",
            "compiler/Artifact",
            "compiler/OptHint",
            "compiler/RewriteRule",
            "compiler/WrapFn",
            "compiler/WrapOrder",
            "compiler/ProofObligation",
        ] {
            assert!(reg.lookup(required).is_some(), "missing built-in table `{required}`");
        }
        assert_eq!(
            reg.lookup("compiler/HideSymbol").unwrap().pop_mode,
            PopulationMode::WritableSink(MetaCapability::Scope)
        );
        assert!(reg.lookup("compiler/Artifact").unwrap().lattice.as_ref().unwrap().check_conflicts);

        let sp = Span::new(1, 1);
        let attr_decl = MetaDecl::Attr {
            name: Name::new("route", sp),
            params: vec![
                TypeBinder {
                    slot: None,
                    name: Name::new("method", sp),
                    ann: Some(AstType::Con(
                        crate::ast::ConPath {
                            segments: vec![Name::new("String", sp)],
                        },
                        sp,
                    )),
                    specificity: crate::ast::Specificity::Specified,
                },
                TypeBinder {
                    slot: None,
                    name: Name::new("path", sp),
                    ann: Some(AstType::Con(
                        crate::ast::ConPath {
                            segments: vec![Name::new("String", sp)],
                        },
                        sp,
                    )),
                    specificity: crate::ast::Specificity::Specified,
                },
            ],
            payload: None,
            targets: vec![Name::new("Function", sp)],
            span: sp,
        };
        let tid = reg.register_attr_decl("web", &attr_decl).expect("attr/route");
        let schema = reg.get(tid).unwrap();
        assert_eq!(schema.canonical_name, "attr/route");
        assert_eq!(schema.columns.len(), 6);
        assert_eq!(schema.columns[3].name, "field");
        assert_eq!(schema.columns[4].name, "method");
        assert_eq!(schema.columns[5].name, "path");
        assert_eq!(reg.attrs["route"].targets, vec![AttrTargetSite::Function]);
    }
}

pub fn parse_meta_col_type_str(s: &str) -> MetaColType {
    match s.trim() {
        "Unit" => MetaColType::Unit,
        "Bool" => MetaColType::Bool,
        "Int" => MetaColType::Int,
        "Nat" => MetaColType::Nat,
        "Char" => MetaColType::Char,
        "String" => MetaColType::String,
        "Bytes" => MetaColType::Bytes,
        "Symbol" => MetaColType::Symbol,
        "ModulePath" => MetaColType::ModulePath,
        "TypeId" => MetaColType::TypeId,
        "TypeExpr" => MetaColType::TypeExpr,
        "Scheme" => MetaColType::Scheme,
        "Span" => MetaColType::Span,
        "ExpId" => MetaColType::ExpId,
        "CoreExprId" => MetaColType::CoreExprId,
        "CoreVarId" => MetaColType::CoreVarId,
        "CoreBlockId" => MetaColType::CoreBlockId,
        "AttrArg" => MetaColType::AttrArg,
        "Attr" => MetaColType::Attr,
        "DeclAst" => MetaColType::DeclAst,
        "TypeDeclAst" => MetaColType::TypeDeclAst,
        "InstanceDeclAst" => MetaColType::InstanceDeclAst,
        "ValueDeclAst" => MetaColType::ValueDeclAst,
        "ExprAst" => MetaColType::ExprAst,
        "ExprPattern" => MetaColType::ExprPattern,
        "ExprTemplate" => MetaColType::ExprTemplate,
        _ => MetaColType::MetaDyn,
    }
}
