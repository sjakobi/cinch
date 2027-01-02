//! Type representations, unification and generalization used by the checker.
//!
//! This is our equivalent of Hindley-Milner with row typing:
//!
//! - Types unify with an occurs check; metavariables stand for unknowns.
//! - Effect rows are sets of labels plus a tail, where the tail is closed,
//!   a rigid row variable from a `forall`, or a row metavariable.
//! - Row unification supports extension (one row absorbs the other's extra
//!   labels through its tail) and row *lacks* constraints: a tail may be
//!   required to lack a label, which is how the memo black-hole rule is
//!   enforced (`Eval r` must not appear in a cell body's row).
//! - Schemes quantify type and row variables; instantiation replaces them
//!   with fresh metavariables, generalization quantifies the metavariables
//!   that are not free in the environment.

mod reduction;
#[path = "type_mismatch.rs"]
mod type_mismatch;
use reduction::FamilyTable;
use crate::intern::Interned;
use crate::lexer::Span;
use crate::spelling::{Spell, Spelling};
use std::collections::HashMap;
use std::fmt;

/// The machine scalar primitives (primitive types specification, section 2).
///
/// Every scalar is one `i64` word at runtime (`core.rs`): signed integers
/// are kept sign-extended to 64 bits, unsigned integers zero-extended,
/// `F32` holds the IEEE binary32 bits zero-extended in the low 32, `F64`
/// the binary64 bits, and `Char` a Unicode scalar value.
///
/// `Usize` and `Isize` take their width from the target profile. This
/// bootstrap compiler targets 64-bit platforms only (the runtime word is
/// `i64` everywhere), so they are 64 bits here; a wasm32 profile would make
/// them 32 bits and is out of scope for this slice.
///
/// `I128` and `U128` are the exception to the one-word rule: they are the
/// wide scalars (`design/wide-scalars.md`), held as LLVM `i128` in the
/// `Wide` representation class, never in a word. Their names are kernel
/// types like every scalar's; their operations live in `Data.Wide`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Scalar {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    F32,
    F64,
    Char,
    Usize,
    Isize,
    I128,
    U128,
}

impl Scalar {
    /// Every scalar, in declaration order.
    pub const ALL: [Scalar; 15] = [
        Scalar::I8,
        Scalar::I16,
        Scalar::I32,
        Scalar::I64,
        Scalar::U8,
        Scalar::U16,
        Scalar::U32,
        Scalar::U64,
        Scalar::F32,
        Scalar::F64,
        Scalar::Char,
        Scalar::Usize,
        Scalar::Isize,
        Scalar::I128,
        Scalar::U128,
    ];

    /// The scalars integer arithmetic, bit operations and integer
    /// conversions range over: everything but `F32`, `F64` and `Char`
    /// (primitive types specification, section 4).
    pub const INT_LIKE: [Scalar; 12] = [
        Scalar::I8,
        Scalar::I16,
        Scalar::I32,
        Scalar::I64,
        Scalar::U8,
        Scalar::U16,
        Scalar::U32,
        Scalar::U64,
        Scalar::Usize,
        Scalar::Isize,
        Scalar::I128,
        Scalar::U128,
    ];

    pub const FLOATS: [Scalar; 2] = [Scalar::F32, Scalar::F64];

    /// The type's name as written in source, e.g. `U32` or `Usize`.
    pub fn name(self) -> &'static str {
        use Scalar::*;
        match self {
            I8 => "I8",
            I16 => "I16",
            I32 => "I32",
            I64 => "I64",
            U8 => "U8",
            U16 => "U16",
            U32 => "U32",
            U64 => "U64",
            F32 => "F32",
            F64 => "F64",
            Char => "Char",
            Usize => "Usize",
            Isize => "Isize",
            I128 => "I128",
            U128 => "U128",
        }
    }

    /// The lowercase spelling used in total conversion names (`u8ToI32`).
    pub fn lower_name(self) -> &'static str {
        use Scalar::*;
        match self {
            I8 => "i8",
            I16 => "i16",
            I32 => "i32",
            I64 => "i64",
            U8 => "u8",
            U16 => "u16",
            U32 => "u32",
            U64 => "u64",
            F32 => "f32",
            F64 => "f64",
            Char => "char",
            Usize => "usize",
            Isize => "isize",
            I128 => "i128",
            U128 => "u128",
        }
    }

    pub fn parse(name: &str) -> Option<Scalar> {
        use Scalar::*;
        Some(match name {
            "I8" => I8,
            "I16" => I16,
            "I32" => I32,
            "I64" => I64,
            "U8" => U8,
            "U16" => U16,
            "U32" => U32,
            "U64" => U64,
            "F32" => F32,
            "F64" => F64,
            "Char" => Char,
            "Usize" => Usize,
            "Isize" => Isize,
            "I128" => I128,
            "U128" => U128,
            _ => return None,
        })
    }

    /// Width in bits (`Char` is 32 like `U32`).
    /// For target-dependent `Usize`/`Isize`, prefer [`Self::width_for`].
    pub fn width(self) -> u32 {
        self.width_for(64)
    }

    /// Width in bits on a target whose pointer/word width is `usize_bits` (32 or 64).
    pub fn width_for(self, usize_bits: u32) -> u32 {
        use Scalar::*;
        match self {
            I8 | U8 => 8,
            I16 | U16 => 16,
            I32 | U32 | F32 => 32,
            I64 | U64 | F64 => 64,
            Usize | Isize => usize_bits,
            Char => 32,
            I128 | U128 => 128,
        }
    }

    /// Resolve `Usize`/`Isize` to the concrete fixed-width scalar for `usize_bits`.
    pub fn resolve_width(self, usize_bits: u32) -> Scalar {
        match self {
            Scalar::Usize => if usize_bits == 32 { Scalar::U32 } else { Scalar::U64 },
            Scalar::Isize => if usize_bits == 32 { Scalar::I32 } else { Scalar::I64 },
            other => other,
        }
    }

    /// A wide scalar: held as `i128` in the `Wide` class, never in a
    /// word (`design/wide-scalars.md`).
    pub fn is_wide(self) -> bool {
        matches!(self, Scalar::I128 | Scalar::U128)
    }

    /// Size in bytes on a 64-bit target; for target-dependent `Usize`/`Isize`,
    /// prefer [`Self::size_for`].
    pub fn size(self) -> u64 {
        self.width() as u64 / 8
    }

    /// Size in bytes on a target whose pointer/word width is `usize_bits` (32 or 64).
    pub fn size_for(self, usize_bits: u32) -> u64 {
        self.width_for(usize_bits) as u64 / 8
    }

    /// Alignment in bytes (equals the size for every primitive type).
    pub fn align(self) -> u64 {
        self.size()
    }

    /// Alignment in bytes on a target whose pointer/word width is `usize_bits`.
    pub fn align_for(self, usize_bits: u32) -> u64 {
        self.size_for(usize_bits)
    }

    pub fn is_float(self) -> bool {
        matches!(self, Scalar::F32 | Scalar::F64)
    }

    pub fn is_int_like(self) -> bool {
        !self.is_float() && self != Scalar::Char
    }

    /// Two's complement signed order for `I*`/`Isize`; unsigned (or code
    /// point) order otherwise.
    pub fn is_signed(self) -> bool {
        use Scalar::*;
        match self {
            I8 | I16 | I32 | I64 | Isize | I128 => true,
            U8 | U16 | U32 | U64 | Usize | Char | F32 | F64 | U128 => false,
        }
    }

    /// The smallest value as its canonical `i64` word.
    pub fn min_bound_word(self) -> i64 {
        use Scalar::*;
        match self {
            I8 => -128,
            I16 => -32768,
            I32 => -2147483648,
            I64 | Isize => i64::MIN,
            U8 | U16 | U32 | U64 | Usize | Char => 0,
            F32 | F64 => panic!("floats have no bounds"),
            I128 | U128 => panic!("a wide scalar has no word bound; use `min_bound_bits`"),
        }
    }

    /// The largest value as its canonical `i64` word (`maxBoundU64` is the
    /// all-ones bit pattern, which reads back as `-1` as an `i64`).
    pub fn max_bound_word(self) -> i64 {
        use Scalar::*;
        match self {
            I8 => 127,
            I16 => 32767,
            I32 => 2147483647,
            I64 | Isize => i64::MAX,
            U8 => 255,
            U16 => 65535,
            U32 => 4294967295,
            U64 | Usize => -1,
            Char => 0x10FFFF,
            F32 | F64 => panic!("floats have no bounds"),
            I128 | U128 => panic!("a wide scalar has no word bound; use `max_bound_bits`"),
        }
    }

    /// The smallest value of an integer scalar as its two's complement
    /// bit pattern at the scalar's own width (`I128`'s is `1 << 127`).
    pub fn min_bound_bits(self) -> u128 {
        debug_assert!(self.is_int_like());
        if self.is_signed() {
            1u128 << (self.width() - 1)
        } else {
            0
        }
    }

    /// The largest value of an integer scalar as its bit pattern at the
    /// scalar's own width (`U128`'s is all ones).
    pub fn max_bound_bits(self) -> u128 {
        debug_assert!(self.is_int_like());
        let ones = u128::MAX >> (128 - self.width());
        if self.is_signed() {
            ones >> 1
        } else {
            ones
        }
    }

    /// Does every value of `self` fit `to` (integer types only)?
    pub fn fits(self, to: Scalar) -> bool {
        debug_assert!(self.is_int_like() && to.is_int_like());
        if self == to {
            return true;
        }
        let sw = self.width();
        let tw = to.width();
        match (self.is_signed(), to.is_signed()) {
            // Same signedness: equal widths are fine too (I64 and Isize
            // are both 64 bits on this target profile).
            (false, false) | (true, true) => sw <= tw,
            (false, true) => sw < tw,
            (true, false) => false,
        }
    }
}

impl fmt::Display for Scalar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MetaId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RowMetaId(pub usize);

/// A usage multiplicity on an arrow's parameter (ownership and usage
/// design, section 2): erased, linear, affine or unrestricted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Mult {
    /// `%0`: never used at runtime.
    Zero,
    /// `%1`: used exactly once on every evaluation path.
    One,
    /// `%aff`: used at most once (dropping runs the destructor).
    Aff,
    /// `%many`: used any number of times.
    Many,
    /// Internal: an inference-created arrow whose parameter multiplicity
    /// is not yet fixed. Unifies with anything; binders facing it take the
    /// type-directed default ([`default_mult`]).
    Flex,
}

impl Mult {
    /// The surface spelling, or `None` for the internal `Flex`.
    pub fn spelling(self) -> Option<&'static str> {
        match self {
            Mult::Zero => Some("%0"),
            Mult::One => Some("%1"),
            Mult::Aff => Some("%aff"),
            Mult::Many => Some("%many"),
            Mult::Flex => None,
        }
    }

    /// Parse a surface multiplicity spelling (`%0`, `%1`, `%aff`, `%many`).
    pub fn parse(name: &str) -> Option<Mult> {
        match name {
            "%0" => Some(Mult::Zero),
            "%1" => Some(Mult::One),
            "%aff" => Some(Mult::Aff),
            "%many" => Some(Mult::Many),
            _ => None,
        }
    }

    /// Strictness join over runtime value multiplicities (`%many < %aff < %1`).
    pub fn join_runtime(self, other: Mult) -> Mult {
        if self == Mult::One || other == Mult::One {
            Mult::One
        } else if self == Mult::Aff || other == Mult::Aff {
            Mult::Aff
        } else {
            Mult::Many
        }
    }

    /// True when explicit runtime multiplicity `self` is at least as strict as
    /// intrinsic type multiplicity `required` (`%many < %aff < %1`).
    pub fn at_least_as_strict_as(self, required: Mult) -> bool {
        match required {
            Mult::One => self == Mult::One,
            Mult::Aff => matches!(self, Mult::One | Mult::Aff),
            _ => true,
        }
    }
}

impl fmt::Display for Mult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.spelling() {
            Some(s) => write!(f, "{s}"),
            None => write!(f, "%many"),
        }
    }
}

/// One effect label, e.g. `IO`, `Eval r` (region arg), or `Throw ParseErr` (type arg).
#[derive(crate::StackClone, Debug, PartialEq)]
pub struct EffLabel {
    pub head: Interned,
    pub arg: Option<Interned>,
    pub ty_arg: Option<Box<Ty>>,
}

impl EffLabel {
    pub fn plain(head: impl Into<Interned>) -> EffLabel {
        EffLabel { head: head.into(), arg: None, ty_arg: None }
    }

    pub fn with_arg(head: impl Into<Interned>, arg: impl Into<Interned>) -> EffLabel {
        EffLabel { head: head.into(), arg: Some(arg.into()), ty_arg: None }
    }

    /// A label as written in a row or read back from an interface, with the
    /// region it names if it names one. `IO` takes no region: one written on
    /// it (the retired `IO r` spelling) is dropped, so `IO r` and `IO` are one
    /// effect.
    pub fn written(head: impl Into<Interned>, region: Option<Interned>) -> EffLabel {
        let head = head.into();
        let arg = if head.as_str() == "IO" { None } else { region };
        EffLabel { head, arg, ty_arg: None }
    }

    pub fn with_ty(head: impl Into<Interned>, ty: Ty) -> EffLabel {
        EffLabel { head: head.into(), arg: None, ty_arg: Some(Box::new(ty)) }
    }

    #[crate::grows_stack]
    pub fn free_metas(&self, out: &mut Vec<EitherMeta>) {
        if let Some(t) = &self.ty_arg {
            t.free_metas(out);
        }
    }
}

/// Deterministic FNV-1a 64-bit runtime tag for an effect label (non-zero).
/// Region arguments are erased at runtime and intentionally omitted; type
/// arguments are monomorphized and canonicalized so e.g. `Throw ParseErr` and
/// `Throw IoErr` receive distinct dynamic handler tags.
pub fn effect_label_hash(head: &str, ty_arg: Option<&Ty>) -> i64 {
    fn fnv1a_bytes(mut h: u64, bytes: &[u8]) -> u64 {
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }
    #[crate::grows_stack]
    fn canon_eff_row(eff: &EffRow, out: &mut String) {
        out.push('[');
        for (i, l) in eff.labels.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(l.head.as_str());
            if let Some(a) = &l.arg {
                out.push(' ');
                out.push_str(a.as_str());
            } else if let Some(t) = &l.ty_arg {
                out.push(' ');
                canon_ty(t, out);
            }
        }
        for (i, part) in eff.tail.parts().iter().enumerate() {
            if i > 0 || !eff.labels.is_empty() { out.push_str(", "); }
            out.push_str("..");
            match part {
                RowTail::Meta(m) => {
                    use std::fmt::Write;
                    let _ = write!(out, "?r{}", m.0);
                }
                RowTail::Rigid(r) => out.push_str(r.as_str()),
                _ => unreachable!(),
            }
        }
        out.push(']');
    }
    #[crate::grows_stack]
    fn canon_mult(m: Mult, out: &mut String) {
        if let Some(sp) = m.spelling() {
            if !matches!(m, Mult::Many) {
                out.push(' ');
                out.push_str(sp);
            }
        }
    }
    #[crate::grows_stack]
    fn canon_ty(ty: &Ty, out: &mut String) {
        match ty {
            Ty::Int => out.push_str("Int"),
            Ty::Nat => out.push_str("Nat"),
            Ty::Bool => out.push_str("Bool"),
            Ty::Unit => out.push_str("Unit"),
            Ty::Bytes => out.push_str("Bytes"),
            Ty::Sym => out.push_str("Symbol"),
            Ty::Prim(s) => out.push_str(s.name()),
            Ty::Param(p) => { out.push('\''); out.push_str(p.as_str()); }
            Ty::Adt(name, args) => {
                out.push_str(name.as_str());
                for a in args {
                    out.push('(');
                    canon_ty(a, out);
                    out.push(')');
                }
            }
            Ty::Tuple(items) => {
                out.push_str("Tuple(");
                for (i, it) in items.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    canon_ty(it, out);
                }
                out.push(')');
            }
            Ty::App(h, args) => {
                out.push_str("App(");
                canon_ty(h, out);
                for a in args {
                    out.push(' ');
                    canon_ty(a, out);
                }
                out.push(')');
            }
            Ty::Fun(a, m, e, b) => {
                out.push_str("Fun(");
                canon_ty(a, out);
                canon_mult(*m, out);
                if !e.is_pure() {
                    out.push(' ');
                    canon_eff_row(e, out);
                }
                out.push_str("->");
                canon_ty(b, out);
                out.push(')');
            }
            Ty::Pi { var, dom, mult, eff, cod } => {
                out.push_str("Pi(");
                out.push_str(var.as_str());
                out.push(':');
                canon_ty(dom, out);
                canon_mult(*mult, out);
                if !eff.is_pure() {
                    out.push(' ');
                    canon_eff_row(eff, out);
                }
                out.push_str("->");
                canon_ty(cod, out);
                out.push(')');
            }
            Ty::Sigma { var, dom, cod } => {
                out.push_str("Sigma(");
                out.push_str(var.as_str());
                out.push(':');
                canon_ty(dom, out);
                out.push(',');
                canon_ty(cod, out);
                out.push(')');
            }
            Ty::Thunk { eff, inner } => {
                out.push_str("Thunk(");
                canon_eff_row(eff, out);
                out.push(' ');
                canon_ty(inner, out);
                out.push(')');
            }
            Ty::Lazy { eff, region, inner } => {
                out.push_str("Lazy(");
                canon_eff_row(eff, out);
                out.push(' ');
                out.push_str(region.as_str());
                out.push(' ');
                canon_ty(inner, out);
                out.push(')');
            }
            Ty::Row(eff) => canon_eff_row(eff, out),
            Ty::Later { clock, inner } => {
                out.push_str("Later(");
                if let Some(c) = clock {
                    out.push_str(c.as_str());
                    out.push(' ');
                }
                canon_ty(inner, out);
                out.push(')');
            }
            Ty::Ref(r, inner) => {
                out.push_str("Ref(");
                out.push_str(r.as_str());
                out.push(' ');
                canon_ty(inner, out);
                out.push(')');
            }
            Ty::Mut(r, inner) => {
                out.push_str("Mut(");
                out.push_str(r.as_str());
                out.push(' ');
                canon_ty(inner, out);
                out.push(')');
            }
            Ty::Via(inner, inst) => {
                out.push_str("Via(");
                canon_ty(inner, out);
                out.push(' ');
                out.push_str(inst.as_str());
                out.push(')');
            }
            Ty::Ptr { role, pointee } => {
                use std::fmt::Write;
                let _ = write!(out, "Ptr({role} ");
                canon_ty(pointee, out);
                out.push(')');
            }
            Ty::Handler { label, input, output, eff, resumption } => {
                out.push_str("Handler(");
                out.push_str(label.head.as_str());
                if let Some(a) = &label.arg {
                    out.push(' ');
                    out.push_str(a.as_str());
                } else if let Some(t) = &label.ty_arg {
                    out.push(' ');
                    canon_ty(t, out);
                }
                out.push(' ');
                canon_ty(input, out);
                out.push_str("=>");
                canon_ty(output, out);
                if !eff.is_pure() {
                    out.push(' ');
                    canon_eff_row(eff, out);
                }
                canon_mult(*resumption, out);
                out.push(')');
            }
            other => {
                use std::fmt::Write;
                let _ = write!(out, "{other}");
            }
        }
    }
    let mut h: u64 = 0xcbf29ce484222325;
    h = fnv1a_bytes(h, head.as_bytes());
    if let Some(t) = ty_arg {
        let mut buf = String::new();
        canon_ty(t, &mut buf);
        h = fnv1a_bytes(h, b" ");
        h = fnv1a_bytes(h, buf.as_bytes());
    }
    if h == 0 { 1 } else { h as i64 }
}

impl fmt::Display for EffLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(a) = &self.arg {
            write!(f, "{} {}", self.head, a)
        } else if let Some(t) = &self.ty_arg {
            write!(f, "{} {}", self.head, t)
        } else {
            write!(f, "{}", self.head)
        }
    }
}

/// The tail of an effect row: closed, a rigid row variable from a
/// signature, or a row metavariable.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum RowTail {
    /// No tail: the row is exactly its labels.
    #[default]
    Closed,
    /// A rigid row variable named by a `forall` (`{|e}` in a signature).
    Rigid(Interned),
    /// An inference variable.
    Meta(RowMetaId),
    /// Set union of two or more independent open rows. Construct via join.
    Join(Vec<RowTail>),
}

impl RowTail {
    pub fn parts(&self) -> &[Self] {
        match self {
            Self::Join(parts) => parts,
            Self::Closed => &[],
            other => std::slice::from_ref(other),
        }
    }

    pub fn join(tails: impl IntoIterator<Item = Self>) -> Self {
        let mut parts = Vec::new();
        for tail in tails {
            for part in tail.parts() {
                if !parts.contains(part) { parts.push(part.clone()); }
            }
        }
        match parts.len() {
            0 => Self::Closed,
            1 => parts.pop().unwrap(),
            _ => {
                parts.sort_by(|a, b| match (a, b) {
                    (Self::Rigid(l), Self::Rigid(r)) => l.as_str().cmp(r.as_str()),
                    (Self::Meta(l), Self::Meta(r)) => l.0.cmp(&r.0),
                    (Self::Rigid(_), _) => std::cmp::Ordering::Less,
                    _ => std::cmp::Ordering::Greater,
                });
                Self::Join(parts)
            }
        }
    }
}

/// An effect row: a set of labels plus a tail.
#[derive(crate::StackClone, Debug, PartialEq, Default)]
pub struct EffRow {
    pub labels: Vec<EffLabel>,
    pub tail: RowTail,
}

impl EffRow {
    pub fn pure() -> EffRow {
        EffRow::default()
    }

    pub fn is_pure(&self) -> bool {
        self.labels.is_empty() && self.tail == RowTail::Closed
    }

    pub fn closed(labels: Vec<EffLabel>) -> EffRow {
        let mut deduped = Vec::with_capacity(labels.len());
        for l in labels {
            if !deduped.contains(&l) {
                deduped.push(l);
            }
        }
        EffRow { labels: deduped, tail: RowTail::Closed }
    }

    #[crate::grows_stack]
    pub fn contains(&self, label: &EffLabel) -> bool {
        self.labels.contains(label)
    }

    /// Rename rigid region arguments, row variables and tails.
    pub fn rename(&self, map: &HashMap<String, String>) -> EffRow {
        EffRow {
            labels: self
                .labels
                .iter()
                .map(|l| EffLabel {
                    head: l.head.clone(),
                    arg: l.arg.as_ref().map(|a| map.get(a.as_str()).cloned().unwrap_or_else(|| a.to_string()).into()),
                    ty_arg: l.ty_arg.clone(),
                })
                .collect(),
            tail: RowTail::join(self.tail.parts().iter().cloned().map(|part| match part {
                RowTail::Rigid(t) => {
                    RowTail::Rigid(map.get(t.as_str()).cloned().unwrap_or_else(|| t.to_string()).into())
                }
                other => other.clone(),
            })),
        }
    }
}

impl fmt::Display for EffRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (i, l) in self.labels.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{l}")?;
        }
        for (i, part) in self.tail.parts().iter().enumerate() {
            if i > 0 || !self.labels.is_empty() { write!(f, ", ")?; }
            match part {
                RowTail::Rigid(t) => write!(f, "..{t}")?,
                RowTail::Meta(RowMetaId(m)) => write!(f, "..?r{m}")?,
                _ => unreachable!(),
            }
        }
        write!(f, "]")
    }
}

// ------------------------------------------------- dependent core vocabulary

/// A universe: `Type i` is the universe of computational types at level
/// `i`, `Prop` the universe of erased propositions (dependent core kernel
/// design, section 2). `Type i : Type (i + 1)`, so `Type : Type` is never
/// admitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sort {
    Type(u32),
    Prop,
}

impl fmt::Display for Sort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Sort::Type(0) => write!(f, "Type"),
            Sort::Type(n) => write!(f, "Type {n}"),
            Sort::Prop => write!(f, "Prop"),
        }
    }
}

/// Mathematical `Nat`/`Int` arithmetic in type-level positions
/// (`Vec (k + 1) a`): these reduce on numerals only (dependent core kernel
/// design, section 4), never through class dictionaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdxOp {
    Add,
    Sub,
    Mul,
}

impl fmt::Display for IdxOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdxOp::Add => write!(f, "+"),
            IdxOp::Sub => write!(f, "-"),
            IdxOp::Mul => write!(f, "*"),
        }
    }
}

/// Comparison on index values; the proposition `a < b` and friends
/// (`Eq x y` has its own form because it is type-parametric).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdxCmp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl fmt::Display for IdxCmp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdxCmp::Eq => write!(f, "=="),
            IdxCmp::Ne => write!(f, "/="),
            IdxCmp::Lt => write!(f, "<"),
            IdxCmp::Le => write!(f, "<="),
            IdxCmp::Gt => write!(f, ">"),
            IdxCmp::Ge => write!(f, ">="),
        }
    }
}

/// A semantic primitive key, outside the source module-name grammar.
/// Only checked `BytesOp::Len` declarations may introduce it. Public
/// diagnostic rendering keeps the ordinary base-library spelling.
pub(crate) const BYTE_LENGTH_INDEX: &str = "<intrinsic>.bytes-length";
pub(crate) const EXACT_INT_INDEX: &str = "<builtin>.toInt";

pub(crate) fn exact_int_operand(t: ITerm) -> ITerm {
    match &t {
        ITerm::Num(_) | ITerm::Bin(..) => t,
        ITerm::App(f, args)
            if args.len() == 1
                && matches!(
                    &**f,
                    ITerm::Fn(h)
                        if matches!(
                            h.as_str(),
                            "<builtin>.length" | "<builtin>.toNat" | BYTE_LENGTH_INDEX | EXACT_INT_INDEX
                        )
                ) =>
        {
            t
        }
        _ => ITerm::app_fn(EXACT_INT_INDEX, vec![t]),
    }
}

/// A first-order value embedded in a type (an index): variables shared
/// with term syntax (the surface shares term syntax between kinds, types
/// and values), numerals, mathematical arithmetic, and applications of
/// named total definitions. Inference variables support implicit-argument
/// solving (design section 2: elaboration is insert-and-solve).
#[derive(crate::StackClone, Debug, PartialEq)]
pub enum ITerm {
    Var(Interned),
    /// A checked runtime value, independent of spelling and of the dictionary
    /// namespace. Only elaboration can introduce this local identity.
    LocalValue(crate::core::LocalId),
    /// Checked dictionary identity. Descriptive value names cannot construct
    /// this namespace or impersonate a dictionary binder.
    Evidence(IndexEvidence),
    Num(Interned),
    /// A named total definition used as a function value (the head of an
    /// index-level application).
    Fn(Interned),
    /// A checked global instantiation. Type arguments and runtime evidence
    /// belong to the index's identity, even when the visible arguments agree.
    /// The visible source application remains an outer `App`, so dictionary
    /// and implicit-value arguments never change its source arity.
    Inst(Box<IndexInstantiation>),
    /// `\x -> body`, an index-level lambda (a lifting function like
    /// `congr`'s, or a type-position lambda).
    Lam(Interned, Box<ITerm>),
    App(Box<ITerm>, Vec<ITerm>),
    Bin(IdxOp, Box<ITerm>, Box<ITerm>),
    /// Application of a `Nat`/index-returning type family (e.g. `Rank sh`, `Size sh`).
    /// Reduces via `Unifier::resolve_idx` once its type/index arguments match an equation.
    TyFamily(Interned, Vec<Ty>),
    /// Observation / field projection (`xs.head`, `(from n).tail`).
    Proj(Box<ITerm>, Interned),
    /// Forcing a pure `Later` observation (`force xs.tail`).
    Force(Box<ITerm>),
    /// Suspended pure `Later` thunk (`delay (\() -> e)`), reduced only when forced.
    Delay(Box<ITerm>),
    /// Unfolded codata observation layer (`Stream { head = e1, tail = e2 }`).
    Codata(Interned, Vec<(Interned, ITerm)>),
    MVar(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum IndexEvidence {
    Parameter(String),
    Local(usize),
}

#[derive(Clone, Copy)]
enum IndexSubstitution<'a> {
    Value(&'a str, &'a ITerm),
    Evidence(&'a HashMap<IndexEvidence, ITerm>),
    Inference(&'a HashMap<usize, ITerm>),
    LocalValues(&'a HashMap<crate::core::LocalId, ITerm>),
}

impl IndexSubstitution<'_> {
    fn shadows_value(self, name: &str) -> bool {
        matches!(self, Self::Value(bound, _) if bound == name)
    }
    fn captures_value(self, name: &str) -> bool {
        match self {
            Self::Value(_, value) => value.mentions(name),
            Self::Evidence(values) => values.values().any(|value| value.mentions(name)),
            Self::Inference(values) => values.values().any(|value| value.mentions(name)),
            Self::LocalValues(values) => values.values().any(|value| value.mentions(name)),
        }
    }
    fn replacement(self, term: &ITerm) -> Option<ITerm> {
        match (self, term) {
            (Self::Value(name, value), ITerm::Var(candidate)) if candidate == name => Some(value.clone()),
            (Self::Evidence(values), ITerm::Evidence(binding)) => values.get(binding).cloned(),
            (Self::Inference(values), ITerm::MVar(variable)) => values.get(variable).cloned(),
            (Self::LocalValues(values), ITerm::LocalValue(local)) => values.get(local).cloned(),
            _ => None,
        }
    }
}

#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub enum IndexHead {
    Function(String),
    Dictionary(String),
    Marker,
    /// A provisional declaration pass has not selected this dictionary.
    /// Strict elaboration must reconstruct the header without this node.
    DeclarationPending(usize),
}

#[derive(crate::StackClone, Debug, PartialEq)]
pub struct IndexInstantiation {
    pub head: IndexHead,
    pub types: Vec<Ty>,
    pub dictionaries: Vec<ITerm>,
    pub arguments: Vec<IndexArgument>,
}

/// The non-type portion of a checked global's quantified telescope. Value
/// carriers select their actual runtime representation; erased arguments still
/// contribute to type identity, substitution and metavariable ownership.
#[derive(crate::StackClone, Debug, PartialEq)]
pub enum IndexArgument {
    Value { value: ITerm, carrier: Ty, runtime: bool },
    Proposition(PTerm),
    Row(EffRow),
    Region(Interned),
    Evidence(ITerm),
}

impl IndexArgument {
    pub fn kind(&self) -> u8 {
        match self { Self::Value { runtime: false, .. } => 0, Self::Value { runtime: true, .. } => 1,
            Self::Proposition(_) => 2, Self::Row(_) => 3, Self::Region(_) => 4, Self::Evidence(_) => 5 }
    }

    /// Reuse the native type walkers for every namespace. The effect row's
    /// ordinary function carrier is only a traversal view, never runtime code.
    pub fn as_type(&self) -> Ty {
        match self {
            Self::Value { value, carrier, .. } => Ty::Tuple(vec![carrier.clone(), Ty::Idx(Box::new(value.clone()))]),
            Self::Proposition(prop) => Ty::Prp(Box::new(prop.clone())),
            Self::Row(row) => Ty::fun_eff(Ty::Unit, row.clone(), Ty::Unit),
            Self::Region(region) => Ty::Region(region.clone()),
            Self::Evidence(value) => Ty::Idx(Box::new(value.clone())),
        }
    }

    fn map<T: FnMut(&Ty) -> Ty + ?Sized, U: FnMut(&ITerm) -> ITerm + ?Sized>(&self, ty: &mut T, term: &mut U) -> Self {
        match self {
            Self::Value { value, carrier, runtime } => Self::Value { value: term(value), carrier: ty(carrier), runtime: *runtime },
            Self::Evidence(value) => Self::Evidence(term(value)),
            Self::Proposition(_) => {
                let Ty::Prp(prop) = ty(&self.as_type()) else { unreachable!("type traversal preserves proposition shape") };
                Self::Proposition(*prop)
            }
            Self::Row(_) => {
                let Ty::Fun(_, _, row, _) = ty(&self.as_type()) else { unreachable!("type traversal preserves row carrier shape") };
                Self::Row(row)
            }
            Self::Region(_) => {
                let Ty::Region(region) = ty(&self.as_type()) else { unreachable!("type traversal preserves region shape") };
                Self::Region(region)
            }
        }
    }

    #[crate::grows_stack]
    fn map_types(&self, map: &mut impl FnMut(&Ty) -> Ty) -> Self {
        match self {
            Self::Value { value, carrier, runtime } => {
                let carrier = map(carrier);
                Self::Value { value: value.map_types(map), carrier, runtime: *runtime }
            }
            Self::Evidence(value) => Self::Evidence(value.map_types(map)),
            _ => self.map(map, &mut |term| term.clone()),
        }
    }
}

impl IndexInstantiation {
    pub fn runtime_values(&self) -> impl Iterator<Item = (&ITerm, &Ty)> {
        self.arguments.iter().filter_map(|argument| match argument {
            IndexArgument::Value { value, carrier, runtime: true } => Some((value, carrier)), _ => None,
        })
    }
    #[crate::grows_stack]
    pub fn map(&self, ty: &mut impl FnMut(&Ty) -> Ty, term: &mut impl FnMut(&ITerm) -> ITerm) -> Self {
        Self {
            head: self.head.clone(),
            types: self.types.iter().map(&mut *ty).collect(),
            dictionaries: self.dictionaries.iter().map(&mut *term).collect(),
            arguments: self.arguments.iter().map(|argument| argument.map(ty, term)).collect(),
        }
    }

    pub fn terms(&self) -> impl Iterator<Item = &ITerm> {
        self.dictionaries.iter().chain(self.arguments.iter().filter_map(|argument| match argument {
            IndexArgument::Value { value, .. } | IndexArgument::Evidence(value) => Some(value), _ => None,
        }))
    }

    pub fn embedded_types(&self) -> impl Iterator<Item = Ty> + '_ {
        self.types.iter().cloned().chain(self.arguments.iter().filter_map(|argument| match argument {
            IndexArgument::Value { carrier, .. } => Some(carrier.clone()),
            IndexArgument::Evidence(_) => None,
            _ => Some(argument.as_type()),
        }))
    }
}

impl ITerm {
    #[crate::grows_stack]
    pub fn has_declaration_pending(&self) -> bool {
        match self {
            Self::Inst(call) => matches!(call.head, IndexHead::DeclarationPending(_))
                || call.embedded_types().any(|ty| ty.has_declaration_pending())
                || call.terms().any(Self::has_declaration_pending),
            Self::Lam(_, body) | Self::Proj(body, _) | Self::Force(body) | Self::Delay(body) => body.has_declaration_pending(),
            Self::Codata(_, fields) => fields.iter().any(|(_, v)| v.has_declaration_pending()),
            Self::App(head, arguments) => head.has_declaration_pending() || arguments.iter().any(Self::has_declaration_pending),
            Self::Bin(_, left, right) => left.has_declaration_pending() || right.has_declaration_pending(),
            _ => false,
        }
    }
    /// Visit embedded type arguments, including those in nested dictionaries.
    #[crate::grows_stack]
    pub fn visit_types(&self, visit: &mut impl FnMut(&Ty)) {
        match self {
            ITerm::Inst(call) => {
                for ty in call.embedded_types() { visit(&ty); }
                for term in call.terms() { term.visit_types(visit); }
            }
            ITerm::App(head, args) => {
                head.visit_types(visit);
                for arg in args { arg.visit_types(visit); }
            }
            ITerm::Lam(_, body) | ITerm::Proj(body, _) | ITerm::Force(body) | ITerm::Delay(body) => body.visit_types(visit),
            ITerm::Codata(_, fields) => { for (_, v) in fields { v.visit_types(visit); } }
            ITerm::Bin(_, a, b) => { a.visit_types(visit); b.visit_types(visit); }
            ITerm::TyFamily(_, args) => { for ty in args { visit(ty); } }
            _ => {}
        }
    }

    #[crate::grows_stack]
    pub fn map_types(&self, map: &mut impl FnMut(&Ty) -> Ty) -> Self {
        match self {
            ITerm::Inst(call) => {
                let types = call.types.iter().map(&mut *map).collect();
                let dictionaries = call.dictionaries.iter().map(|term| term.map_types(map)).collect();
                let arguments = call.arguments.iter().map(|argument| argument.map_types(map)).collect();
                ITerm::Inst(Box::new(IndexInstantiation { head: call.head.clone(), types, dictionaries, arguments }))
            }
            ITerm::App(head, args) => ITerm::App(Box::new(head.map_types(map)), args.iter().map(|arg| arg.map_types(map)).collect()),
            ITerm::Lam(name, body) => ITerm::Lam(name.clone(), Box::new(body.map_types(map))),
            ITerm::Proj(base, field) => ITerm::Proj(Box::new(base.map_types(map)), field.clone()),
            ITerm::Force(inner) => ITerm::Force(Box::new(inner.map_types(map))),
            ITerm::Delay(body) => ITerm::Delay(Box::new(body.map_types(map))),
            ITerm::Codata(name, fields) => ITerm::Codata(name.clone(), fields.iter().map(|(k, v)| (k.clone(), v.map_types(map))).collect()),
            ITerm::Bin(op, a, b) => ITerm::Bin(*op, Box::new(a.map_types(map)), Box::new(b.map_types(map))),
            ITerm::TyFamily(name, args) => ITerm::TyFamily(name.clone(), args.iter().map(&mut *map).collect()),
            _ => self.clone(),
        }
    }

    pub fn num(n: i128) -> ITerm {
        ITerm::Num(n.to_string().into())
    }

    /// A named application: `f a b`.
    pub fn app_fn(head: impl Into<String>, args: Vec<ITerm>) -> ITerm {
        // A nullary reference is the bare head: `App(f, [])` and `f`
        // denote the same index value (a `law` equation over a nullary
        // method like `mempty` must unify with a term's plain
        // reference).
        if args.is_empty() {
            ITerm::Fn(head.into().into())
        } else {
            ITerm::App(Box::new(ITerm::Fn(head.into().into())), args)
        }
    }

    /// Free value names, in first-appearance order.
    #[crate::grows_stack]
    pub fn free_vars(&self, out: &mut Vec<String>) {
        match self {
            ITerm::Var(n) => {
                if !out.iter().any(|present| present.as_str() == n.as_str()) {
                    out.push(n.to_string());
                }
            }
            ITerm::LocalValue(_) | ITerm::Evidence(_) | ITerm::Num(_) | ITerm::Fn(_) | ITerm::MVar(_) => {}
            ITerm::Inst(call) => {
                for ty in call.embedded_types() { ty.free_index_vars(out); }
                for term in call.terms() { term.free_vars(out); }
            }
            ITerm::Lam(x, body) => {
                let mut inner = Vec::new();
                body.free_vars(&mut inner);
                for v in inner {
                    if v != *x && !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
            ITerm::Proj(base, _) | ITerm::Force(base) | ITerm::Delay(base) => base.free_vars(out),
            ITerm::Codata(_, fields) => {
                for (_, v) in fields {
                    v.free_vars(out);
                }
            }
            ITerm::App(f, args) => {
                f.free_vars(out);
                for a in args {
                    a.free_vars(out);
                }
            }
            ITerm::Bin(_, a, b) => {
                a.free_vars(out);
                b.free_vars(out);
            }
            ITerm::TyFamily(_, args) => {
                for ty in args {
                    ty.free_index_vars(out);
                }
            }
        }
    }

    pub fn mentions(&self, name: &str) -> bool {
        let mut out = Vec::new();
        self.free_vars(&mut out);
        out.iter().any(|v| v == name)
    }

    #[crate::grows_stack]
    pub fn free_mvars(&self, out: &mut Vec<usize>) {
        match self {
            ITerm::MVar(m) => {
                if !out.contains(m) {
                    out.push(*m);
                }
            }
            ITerm::Var(_) | ITerm::LocalValue(_) | ITerm::Evidence(_) | ITerm::Num(_) | ITerm::Fn(_) => {}
            ITerm::Inst(call) => {
                for ty in call.embedded_types() { ty.free_idx_metas(out); }
                for term in call.terms() { term.free_mvars(out); }
            }
            ITerm::Lam(_, body) | ITerm::Proj(body, _) | ITerm::Force(body) | ITerm::Delay(body) => body.free_mvars(out),
            ITerm::Codata(_, fields) => {
                for (_, v) in fields {
                    v.free_mvars(out);
                }
            }
            ITerm::App(f, args) => {
                f.free_mvars(out);
                for a in args {
                    a.free_mvars(out);
                }
            }
            ITerm::Bin(_, a, b) => {
                a.free_mvars(out);
                b.free_mvars(out);
            }
            ITerm::TyFamily(_, args) => {
                for ty in args {
                    ty.free_idx_metas(out);
                }
            }
        }
    }

    #[crate::grows_stack]
    pub fn collect_idx_prop_metas(&self, idx_out: &mut Vec<usize>, prop_out: &mut Vec<usize>) {
        match self {
            ITerm::MVar(m) => {
                if !idx_out.contains(m) {
                    idx_out.push(*m);
                }
            }
            ITerm::Var(_) | ITerm::LocalValue(_) | ITerm::Evidence(_) | ITerm::Num(_) | ITerm::Fn(_) => {}
            ITerm::Inst(call) => {
                for ty in call.embedded_types() {
                    ty.collect_idx_prop_metas(idx_out, prop_out);
                }
                for term in call.terms() {
                    term.collect_idx_prop_metas(idx_out, prop_out);
                }
            }
            ITerm::Lam(_, body) | ITerm::Proj(body, _) | ITerm::Force(body) | ITerm::Delay(body) => {
                body.collect_idx_prop_metas(idx_out, prop_out);
            }
            ITerm::Codata(_, fields) => {
                for (_, v) in fields {
                    v.collect_idx_prop_metas(idx_out, prop_out);
                }
            }
            ITerm::App(f, args) => {
                f.collect_idx_prop_metas(idx_out, prop_out);
                for a in args {
                    a.collect_idx_prop_metas(idx_out, prop_out);
                }
            }
            ITerm::Bin(_, a, b) => {
                a.collect_idx_prop_metas(idx_out, prop_out);
                b.collect_idx_prop_metas(idx_out, prop_out);
            }
            ITerm::TyFamily(_, args) => {
                for ty in args {
                    ty.collect_idx_prop_metas(idx_out, prop_out);
                }
            }
        }
    }

    /// Substitute a value name (beta at the index level): capture
    /// avoiding under lambdas (a shadowed binder stops the walk; a
    /// binder the substitution would capture renames apart).
    #[crate::grows_stack]
    pub fn subst(&self, name: &str, by: &ITerm) -> ITerm {
        self.substitute(IndexSubstitution::Value(name, by))
    }

    pub fn subst_evidence(&self, bindings: &HashMap<IndexEvidence, ITerm>) -> ITerm {
        self.substitute(IndexSubstitution::Evidence(bindings))
    }

    pub fn subst_local_values(&self, bindings: &HashMap<crate::core::LocalId, ITerm>) -> ITerm {
        self.substitute(IndexSubstitution::LocalValues(bindings))
    }

    #[crate::grows_stack]
    pub fn local_values(&self, out: &mut Vec<crate::core::LocalId>) {
        match self {
            Self::LocalValue(local) => { if !out.contains(local) { out.push(*local); } }
            Self::Inst(call) => {
                for ty in call.embedded_types() { ty.local_values(out); }
                for term in call.terms() { term.local_values(out); }
            }
            Self::Lam(_, body) | Self::Proj(body, _) | Self::Force(body) | Self::Delay(body) => body.local_values(out),
            Self::Codata(_, fields) => { for (_, v) in fields { v.local_values(out); } }
            Self::App(head, args) => { head.local_values(out); for arg in args { arg.local_values(out); } }
            Self::Bin(_, left, right) => { left.local_values(out); right.local_values(out); }
            Self::TyFamily(_, args) => { for ty in args { ty.local_values(out); } }
            _ => {}
        }
    }

    #[crate::grows_stack]
    fn substitute(&self, substitution: IndexSubstitution<'_>) -> ITerm {
        if let Some(value) = substitution.replacement(self) { return value; }
        match self {
            ITerm::Var(_) | ITerm::LocalValue(_) | ITerm::Evidence(_) | ITerm::Num(_) | ITerm::Fn(_) | ITerm::MVar(_) => self.clone(),
            ITerm::Inst(call) => ITerm::Inst(Box::new(call.map(
                &mut |ty| ty.substitute_index(substitution), &mut |term| term.substitute(substitution),
            ))),
            ITerm::Lam(name, _) if substitution.shadows_value(name) => self.clone(),
            ITerm::Lam(name, body) => {
                let mut body = (**body).clone();
                if substitution.captures_value(name) {
                    let mut fresh = format!("{name}$sub");
                    while body.mentions(&fresh) || substitution.captures_value(&fresh) || substitution.shadows_value(&fresh) {
                        fresh.push('$');
                    }
                    body = body.subst(name, &ITerm::Var(fresh.clone().into()));
                    ITerm::Lam(fresh.into(), Box::new(body.substitute(substitution)))
                } else {
                    ITerm::Lam(name.clone(), Box::new(body.substitute(substitution)))
                }
            }
            ITerm::Proj(base, field) => ITerm::Proj(Box::new(base.substitute(substitution)), field.clone()),
            ITerm::Force(inner) => ITerm::Force(Box::new(inner.substitute(substitution))),
            ITerm::Delay(body) => ITerm::Delay(Box::new(body.substitute(substitution))),
            ITerm::Codata(name, fields) => ITerm::Codata(
                name.clone(),
                fields.iter().map(|(k, v)| (k.clone(), v.substitute(substitution))).collect(),
            ),
            ITerm::App(head, args) => ITerm::App(Box::new(head.substitute(substitution)), args.iter().map(|arg| arg.substitute(substitution)).collect()),
            ITerm::Bin(op, a, b) => ITerm::Bin(*op, Box::new(a.substitute(substitution)), Box::new(b.substitute(substitution))),
            ITerm::TyFamily(name, args) => ITerm::TyFamily(
                name.clone(),
                args.iter().map(|ty| ty.substitute_index(substitution)).collect(),
            ),
        }
    }

    /// Fold arithmetic on numerals (iota, dependent core kernel design
    /// section 4: mathematical operations reduce on numerals only) and
    /// beta-reduce lambda applications. Bounded by fuel, so reduction
    /// terminates by construction: a redex past the bound stays
    /// unreduced and compares syntactically.
    /// Count AST nodes up to `limit` (stopping early as soon as `limit` is reached).
    pub fn node_count_bounded(&self, limit: usize) -> usize {
        fn go(t: &ITerm, acc: &mut usize, limit: usize) {
            if *acc >= limit {
                return;
            }
            *acc += 1;
            match t {
                ITerm::Bin(_, a, b) => {
                    go(a, acc, limit);
                    go(b, acc, limit);
                }
                ITerm::App(f, args) => {
                    go(f, acc, limit);
                    for a in args {
                        if *acc >= limit {
                            break;
                        }
                        go(a, acc, limit);
                    }
                }
                ITerm::Lam(_, b) | ITerm::Proj(b, _) | ITerm::Force(b) | ITerm::Delay(b) => {
                    go(b, acc, limit);
                }
                ITerm::Codata(_, fields) => {
                    for (_, v) in fields {
                        if *acc >= limit {
                            break;
                        }
                        go(v, acc, limit);
                    }
                }
                ITerm::Inst(call) => {
                    for term in call.terms() {
                        if *acc >= limit {
                            break;
                        }
                        go(term, acc, limit);
                    }
                }
                _ => {}
            }
        }
        let mut acc = 0;
        go(self, &mut acc, limit);
        acc
    }

    pub fn normalize(&self) -> ITerm {
        let mut steps = 8192u32;
        self.normalize_fuel(64, &mut steps)
    }

    #[crate::grows_stack]
    fn normalize_fuel(&self, fuel: u32, steps: &mut u32) -> ITerm {
        if fuel == 0 || *steps == 0 {
            return self.clone();
        }
        *steps -= 1;
        match self {
            ITerm::Bin(op, a, b) => {
                let a = a.normalize_fuel(fuel - 1, steps);
                let b = b.normalize_fuel(fuel - 1, steps);
                let (x, y) = match (&a, &b) {
                    (ITerm::Num(x), ITerm::Num(y)) => {
                        let (Ok(x), Ok(y)) = (x.parse::<i128>(), y.parse::<i128>()) else {
                            return ITerm::Bin(*op, Box::new(a), Box::new(b));
                        };
                        let v = match op {
                            IdxOp::Add => x.checked_add(y),
                            IdxOp::Sub => x.checked_sub(y),
                            IdxOp::Mul => x.checked_mul(y),
                        };
                        return match v {
                            Some(v) => ITerm::num(v),
                            None => ITerm::Bin(*op, Box::new(a), Box::new(b)),
                        };
                    }
                    _ => (a, b),
                };
                ITerm::Bin(*op, Box::new(x), Box::new(y))
            }
            ITerm::App(f, args) => {
                let f = f.normalize_fuel(fuel - 1, steps);
                let args: Vec<ITerm> = args.iter().map(|a| a.normalize_fuel(fuel - 1, steps)).collect();
                match f {
                    ITerm::Lam(x, body) if !args.is_empty() && *steps > 0 => {
                        let (first, rest) = args.split_first().expect("nonempty");
                        let reduced = body.subst(&x, first);
                        if rest.is_empty() {
                            reduced.normalize_fuel(fuel - 1, steps)
                        } else {
                            ITerm::App(Box::new(reduced), rest.to_vec()).normalize_fuel(fuel - 1, steps)
                        }
                    }
                    f => ITerm::App(Box::new(f), args),
                }
            }
            ITerm::Lam(x, body) => ITerm::Lam(x.clone(), Box::new(body.normalize_fuel(fuel - 1, steps))),
            ITerm::Proj(base, field) => {
                let base = base.normalize_fuel(fuel - 1, steps);
                if let ITerm::Codata(_, ref fields) = base {
                    if let Some((_, val)) = fields.iter().find(|(k, _)| k == field) {
                        return val.normalize_fuel(fuel - 1, steps);
                    }
                }
                ITerm::Proj(Box::new(base), field.clone())
            }
            ITerm::Force(inner) => {
                let inner = inner.normalize_fuel(fuel - 1, steps);
                if let ITerm::Delay(body) = inner {
                    return body.normalize_fuel(fuel - 1, steps);
                }
                ITerm::Force(Box::new(inner))
            }
            ITerm::Delay(body) => ITerm::Delay(Box::new(body.normalize_fuel(fuel - 1, steps))),
            ITerm::Codata(name, fields) => ITerm::Codata(
                name.clone(),
                fields.iter().map(|(k, v)| (k.clone(), v.normalize_fuel(fuel - 1, steps))).collect(),
            ),
            ITerm::Inst(call) => ITerm::Inst(Box::new(call.map(
                &mut |ty| ty.clone(), &mut |term| term.normalize_fuel(fuel - 1, steps),
            ))),
            other => other.clone(),
        }
    }

    /// Definitional equality of index terms: beta (substitution happens at
    /// elaboration), iota on numerals, alpha for lambdas, and syntactic
    /// equality elsewhere. Stuck terms compare syntactically; conversion
    /// never unfolds user definitions (decision D28).
    #[crate::grows_stack]
    pub fn eq(&self, other: &ITerm) -> bool {
        if std::ptr::eq(self, other) {
            return true;
        }
        Self::eq_normalized(&self.normalize(), &other.normalize())
    }

    #[crate::grows_stack]
    fn eq_normalized(lhs: &ITerm, rhs: &ITerm) -> bool {
        match (lhs, rhs) {
            (ITerm::Var(x), ITerm::Var(y)) => x == y,
            (ITerm::LocalValue(x), ITerm::LocalValue(y)) => x == y,
            (ITerm::Evidence(x), ITerm::Evidence(y)) => x == y,
            (ITerm::Num(x), ITerm::Num(y)) => x == y,
            (ITerm::Fn(x), ITerm::Fn(y)) => x == y,
            (ITerm::Inst(x), ITerm::Inst(y)) => {
                x.head == y.head && x.types.len() == y.types.len()
                    && x.embedded_types().zip(y.embedded_types()).all(|(a, b)| ty_eq(&a, &b))
                    && x.dictionaries.len() == y.dictionaries.len()
                    && x.arguments.len() == y.arguments.len() && x.arguments.iter().zip(&y.arguments).all(|(a, b)| a.kind() == b.kind())
                    && x.terms().zip(y.terms()).all(|(a, b)| Self::eq_normalized(a, b))
            }
            (ITerm::MVar(x), ITerm::MVar(y)) => x == y,
            (ITerm::Lam(x, b), ITerm::Lam(y, c)) => {
                let mut name = "$alpha".to_string();
                while b.mentions(&name) || c.mentions(&name) || name == *x || name == *y { name.push('$'); }
                let fresh = ITerm::Var(name.into());
                Self::eq_normalized(&b.subst(&x, &fresh), &c.subst(&y, &fresh))
            }
            (ITerm::App(f, xs), ITerm::App(g, ys)) => {
                Self::eq_normalized(f, g) && xs.len() == ys.len() && xs.iter().zip(ys.iter()).all(|(x, y)| Self::eq_normalized(x, y))
            }
            (ITerm::Bin(op, a, b), ITerm::Bin(op2, c, d)) => {
                op == op2 && Self::eq_normalized(a, c) && Self::eq_normalized(b, d)
            }
            (ITerm::TyFamily(f1, a1), ITerm::TyFamily(f2, a2)) => {
                f1 == f2 && a1.len() == a2.len() && a1.iter().zip(a2.iter()).all(|(x, y)| ty_eq(x, y))
            }
            (ITerm::Proj(a, f1), ITerm::Proj(b, f2)) => f1 == f2 && Self::eq_normalized(a, b),
            (ITerm::Force(a), ITerm::Force(b)) => Self::eq_normalized(a, b),
            (ITerm::Delay(a), ITerm::Delay(b)) => Self::eq_normalized(a, b),
            (ITerm::Codata(n1, fs1), ITerm::Codata(n2, fs2)) => {
                n1 == n2
                    && fs1.len() == fs2.len()
                    && fs1.iter().zip(fs2.iter()).all(|((k1, v1), (k2, v2))| k1 == k2 && Self::eq_normalized(v1, v2))
            }
            _ => false,
        }
    }
}

impl fmt::Display for ITerm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.spell(f, Spelling::Identity)
    }
}

/// Function and constructor heads are written by identity in every
/// spelling; the types embedded in an instantiation follow the spelling.
impl Spell for ITerm {
    fn spell(&self, f: &mut fmt::Formatter<'_>, s: Spelling<'_>) -> fmt::Result {
        match self {
            ITerm::Var(n) => write!(f, "{n}"),
            ITerm::LocalValue(local) => write!(f, "@value[{}]", local.0),
            ITerm::Evidence(binding) => write!(f, "@dictionary[{binding:?}]"),
            ITerm::Num(n) => write!(f, "{n}"),
            ITerm::Fn(n) => {
                // The baked measure vocabulary reads as its spelling
                // (`length xs > 100`, never `<builtin>.length xs > 100`).
                let n = if n == BYTE_LENGTH_INDEX { "data/bytes.len" }
                    else { n.strip_prefix("<builtin>.").unwrap_or(n) };
                write!(f, "{n}")
            }
            ITerm::MVar(m) => write!(f, "?i{m}"),
            ITerm::Inst(call) => {
                match &call.head {
                    IndexHead::Function(name) => write!(f, "{name}")?,
                    IndexHead::Dictionary(name) => write!(f, "dictionary[{name}]")?,
                    IndexHead::Marker => write!(f, "Copy-evidence")?,
                    IndexHead::DeclarationPending(id) => write!(f, "<declaration-evidence:{id}>")?,
                }
                for ty in call.embedded_types() { write!(f, " @({})", s.of(&ty))?; }
                for dictionary in &call.dictionaries { write!(f, " @{{{}}}", s.of(dictionary))?; }
                for argument in &call.arguments { write!(f, " @{}({})", argument.kind(), s.of(&argument.as_type()))?; }
                Ok(())
            }
            ITerm::Lam(x, body) => write!(f, "(\\{x} -> {})", s.of(&**body)),
            ITerm::App(head, args) => {
                if matches!(&**head, ITerm::Fn(n) if n.starts_with("<builtin>.")) {
                    write!(f, "{}", s.of(&**head))?;
                    for a in args {
                        write!(f, " {}", s.of(a))?;
                    }
                    return Ok(());
                }
                write!(f, "({}", s.of(&**head))?;
                for a in args {
                    write!(f, " {}", s.of(a))?;
                }
                write!(f, ")")
            }
            ITerm::Bin(op, a, b) => write!(f, "({} {op} {})", s.of(&**a), s.of(&**b)),
            ITerm::TyFamily(name, args) => {
                let display = name
                    .as_str()
                    .strip_prefix(crate::promote::PROMOTED_FN_PREFIX)
                    .unwrap_or(name.as_str());
                if args.is_empty() {
                    write!(f, "{display}")
                } else {
                    write!(f, "({display}")?;
                    for a in args {
                        write!(f, " {}", s.of(a))?;
                    }
                    write!(f, ")")
                }
            }
            ITerm::Proj(base, field) => write!(f, "{}.{field}", s.of(&**base)),
            ITerm::Force(inner) => write!(f, "(force {})", s.of(&**inner)),
            ITerm::Delay(body) => write!(f, "(delay (\\() -> {}))", s.of(&**body)),
            ITerm::Codata(name, fields) => {
                write!(f, "{name} {{ ")?;
                for (i, (k, v)) in fields.iter().enumerate() {
                    if i > 0 { write!(f, ", ")?; }
                    write!(f, "{k} = {}", s.of(v))?;
                }
                write!(f, " }}")
            }
        }
    }
}

/// A proposition in `Prop` (dependent core kernel design, section 7):
/// comparisons and equality over index values, negation, conjunction
/// and disjunction (the refinement lattice: compound predicates), and
/// inference variables for implicit solving.
#[derive(crate::StackClone, Debug, PartialEq)]
pub enum PTerm {
    /// Logical constants in Prop, distinct from Bool values.
    Lit(bool),
    Cmp(IdxCmp, Box<ITerm>, Box<ITerm>),
    Eq(Box<ITerm>, Box<ITerm>),
    /// Coinductive bisimilarity over a `codata` type: `Bisim x y` carries
    /// the resolved codata carrier type `Ty` alongside its two operands.
    /// Never part of definitional equality.
    Bisim(Box<Ty>, Box<ITerm>, Box<ITerm>),
    Not(Box<PTerm>),
    /// `p && q` (refinement types design, "compound predicates"): the
    /// conjunction of two admissible predicates; the lattice meet.
    And(Box<PTerm>, Box<PTerm>),
    /// `p || q` (refinement types design, "compound predicates"): the
    /// disjunction of two admissible predicates; the lattice join.
    Or(Box<PTerm>, Box<PTerm>),
    /// Logical implication `p ==> q` in `Prop`.
    Implies(Box<PTerm>, Box<PTerm>),
    /// Logical equivalence `p <-> q` in `Prop`.
    Iff(Box<PTerm>, Box<PTerm>),
    /// Universal quantification `forall (x :: A). p` in `Prop`.
    Forall(String, Box<Ty>, Box<PTerm>),
    /// Existential quantification `exists (x :: A). p` in `Prop`.
    Exists(String, Box<Ty>, Box<PTerm>),
    /// Open user-defined `spec` predicate or inductive `Prop` family application.
    App(String, Vec<ITerm>),
    /// A structural decidable predicate of the refinement vocabulary
    /// (refinement types design, "shape"): `NotNull xs`, `NonZero n`,
    /// `Ascii s`, `Ordered xs`. These decide by structural evaluation
    /// over constructor forms at check time, over sample values in the
    /// law layer, and by their runtime tests under `decide`.
    Pred(PredFn, Box<ITerm>),
    Var(String),
    MVar(usize),
}

/// The closed decidable predicate vocabulary over container values
/// (refinement types design: predicates inhabit the decidable logic;
/// no SMT and no refinement inference). Each predicate is admissible
/// over specific operand shapes only, checked where a refinement or a
/// `decide` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PredFn {
    /// A list-shaped value is not its empty constructor (`List`).
    NotNull,
    /// A numeric value is not zero (`Nat`/`Int`, machine integers, and `F32`/`F64`).
    NonZero,
    /// Every byte of a text value is below 128 (`String`).
    Ascii,
    /// A list of numerics is in non-decreasing order (`List Nat`).
    Ordered,
    /// A floating-point value is not IEEE-754 NaN (`F32`, `F64`).
    NotNaN,
    /// A floating-point value is finite (neither NaN nor ±Infinity) (`F32`, `F64`).
    Finite,
    /// A floating-point value is strictly positive (`x > 0.0`, excluding NaN and ±0.0) (`F32`, `F64`).
    Positive,
    /// A floating-point value is non-negative (`x >= 0.0`, excluding NaN) (`F32`, `F64`).
    NonNegative,
}

impl PredFn {
    /// The surface spelling.
    pub fn name(&self) -> &'static str {
        match self {
            PredFn::NotNull => "NotNull",
            PredFn::NonZero => "NonZero",
            PredFn::Ascii => "Ascii",
            PredFn::Ordered => "Ordered",
            PredFn::NotNaN => "NotNaN",
            PredFn::Finite => "Finite",
            PredFn::Positive => "Positive",
            PredFn::NonNegative => "NonNegative",
        }
    }

    /// Resolve a name in proposition position to the vocabulary.
    pub fn lookup(name: &str) -> Option<PredFn> {
        match name {
            "NotNull" => Some(PredFn::NotNull),
            "NonZero" => Some(PredFn::NonZero),
            "Ascii" => Some(PredFn::Ascii),
            "Ordered" => Some(PredFn::Ordered),
            "NotNaN" => Some(PredFn::NotNaN),
            "Finite" => Some(PredFn::Finite),
            "Positive" => Some(PredFn::Positive),
            "NonNegative" => Some(PredFn::NonNegative),
            _ => None,
        }
    }

    /// Whether this predicate belongs exclusively to the IEEE-754 float family.
    pub fn is_float_only(&self) -> bool {
        matches!(
            self,
            PredFn::NotNaN | PredFn::Finite | PredFn::Positive | PredFn::NonNegative
        )
    }

    /// The operand shapes this predicate decides over, for the error
    /// that refuses a wrong predicate naming it.
    pub fn operand_note(&self) -> &'static str {
        match self {
            PredFn::NotNull => "list-shaped values (`List`)",
            PredFn::NonZero => "numeric values (`Nat`, `Int`, machine integers, `F32`, `F64`)",
            PredFn::Ascii => "text values (`String`) and lists of chars (`List Char`)",
            PredFn::Ordered => "lists of numerics (`List Nat`)",
            PredFn::NotNaN => "floating-point values (`F32`, `F64`)",
            PredFn::Finite => "floating-point values (`F32`, `F64`)",
            PredFn::Positive => "floating-point values (`F32`, `F64`)",
            PredFn::NonNegative => "floating-point values (`F32`, `F64`)",
        }
    }
}

impl fmt::Display for PredFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

// ------------------------------------------------------------------
// The implication theory (refinement types design, "narrowings and the
// implication theory"): a small table-driven decidable procedure over
// predicates, each row decidable, no SMT. This module is the shared
// bounded-arithmetic home of the interval-containment machinery (the
// design note's single home for `bounded(n)` depth bounds and temporal
// `recur` consumers too; those are not rewired here).
//
// The rows, in the order `pred_implies` consults them:
//   1. syntactic identity (atom-set inclusion over conjunctions:
//      `p && q implies p` is this row over the flattened conjuncts);
//   2. interval containment for comparison/measure atoms over one
//      measure expression (`> 1 && < 9` implies `> 0 && < 10` via
//      `lo >= lo'` and `hi <= hi'` on integer-normalized bounds);
//   3. the documented vocabulary rows: `length x > 0` implies
//      `NotNull x`, a range excluding zero implies `NonZero x`, and a
//      range disjoint from an atom refutes it (`Not` row);
//   4. unknown pairs are NOT implied: the cast needs a `Dec`, or
//      refuses (never claim an implication the table cannot justify).

/// Alpha-canonicalize a predicate: its free variables (the refinement
/// binder and any index parameters) are renamed to positional names in
/// first-appearance order, so predicates over differently named binders
/// compare and imply up to renaming.
pub fn pred_canon(p: &PTerm) -> PTerm {
    let mut order: Vec<String> = Vec::new();
    p.free_vars(&mut order);
    let mut out = p.clone();
    for (i, v) in order.iter().enumerate() {
        out = out.subst(v, &ITerm::Var(format!("$b{i}").into()));
    }
    out
}

/// Alpha-equivalence of two predicates (the same lattice point under
/// different binder spellings).
pub fn pred_alpha_eq(p: &PTerm, q: &PTerm) -> bool {
    pred_canon(p).eq(&pred_canon(q))
}

/// The comparison that holds exactly when `op` fails (integer
/// trichotomy; never applied to float comparisons, which give no facts).
fn neg_cmp(op: IdxCmp) -> IdxCmp {
    match op {
        IdxCmp::Lt => IdxCmp::Ge,
        IdxCmp::Le => IdxCmp::Gt,
        IdxCmp::Gt => IdxCmp::Le,
        IdxCmp::Ge => IdxCmp::Lt,
        IdxCmp::Eq => IdxCmp::Ne,
        IdxCmp::Ne => IdxCmp::Eq,
    }
}

/// The top-level conjuncts of a predicate, with negated comparisons
/// folded into their positive forms (`Not (x < 5)` is `x >= 5`) so the
/// interval rows see every bound the predicate carries.
pub fn pred_conjuncts(p: &PTerm) -> Vec<PTerm> {
    #[crate::grows_stack]
    fn go(p: &PTerm, out: &mut Vec<PTerm>) {
        match p {
            PTerm::And(a, b) => {
                go(a, out);
                go(b, out);
            }
            PTerm::Not(q) => match &**q {
                PTerm::Cmp(op, a, b) => {
                    out.push(PTerm::Cmp(neg_cmp(*op), a.clone(), b.clone()))
                }
                PTerm::Not(r) => go(r, out),
                _ => out.push(p.clone()),
            },
            _ => out.push(p.clone()),
        }
    }
    let mut out = Vec::new();
    go(p, &mut out);
    out
}

/// A predicate's binder: the first free name it states its truth over
/// (a named refinement's or the `refined` former's implicit binder
/// keeps `$it`).
pub fn pred_binder(p: &PTerm) -> String {
    let mut fv = Vec::new();
    p.free_vars(&mut fv);
    // A positional argument name (`$a1` in a result refinement naming an
    // argument, `refined (r < $a1) Nat`) is never the refined binder, and
    // a renamed binder (`$it`) is it wherever it appears.
    if fv.iter().any(|v| v == "$it") {
        return "$it".to_string();
    }
    fv.into_iter()
        .find(|v| !is_positional_arg(v))
        .unwrap_or_else(|| "$it".to_string())
}

/// Whether a name is a positional argument binder (`$a{i}`): a
/// signature's `using` obligations and its result refinements name the
/// call's arguments this way.
pub fn is_positional_arg(v: &str) -> bool {
    v.strip_prefix("$a").is_some_and(|i| !i.is_empty() && i.bytes().all(|b| b.is_ascii_digit()))
}

/// The integer interval a predicate states over one measure expression
/// of its binder (`length xs > 100 && length xs <= 200` gives
/// `(101, 200)` over `length xs`; a boundless end is `None`): the
/// preservation check's witness-tier corners.
pub fn pred_measure_bounds(p: &PTerm, measure: &ITerm) -> (Option<i128>, Option<i128>) {
    let conj = pred_conjuncts(p);
    let iv = interval_over(&conj, measure);
    (iv.lo, iv.hi)
}

/// Whether `p` mentions any float-exclusive predicate (`NotNaN`, `Finite`,
/// `Positive`, `NonNegative`).
#[crate::grows_stack]
pub fn pred_has_float_pred(p: &PTerm) -> bool {
    match p {
        PTerm::Pred(pf, _) => pf.is_float_only(),
        PTerm::And(a, b) | PTerm::Or(a, b) | PTerm::Implies(a, b) | PTerm::Iff(a, b) => {
            pred_has_float_pred(a) || pred_has_float_pred(b)
        }
        PTerm::Forall(_, _, a) | PTerm::Exists(_, _, a) => pred_has_float_pred(a),
        PTerm::Not(a) => pred_has_float_pred(a),
        _ => false,
    }
}

/// Whether `p` implies `q` under the table: sound and decidable, never
/// complete (an unknown pair is not implied).
pub fn pred_implies(p: &PTerm, q: &PTerm) -> bool {
    pred_implies_for_base(p, q, pred_has_float_pred(p) || pred_has_float_pred(q))
}

/// Whether `p` implies `q` over a carrier that is either IEEE-754 floating-point
/// (`is_float = true`) or integer/container (`is_float = false`).
pub fn pred_implies_for_base(p: &PTerm, q: &PTerm, is_float: bool) -> bool {
    if is_float {
        float_pred_implies_canon(&pred_canon(p), &pred_canon(q))
    } else {
        pred_implies_canon(&pred_canon(p), &pred_canon(q))
    }
}

/// Whether the fact `p` entails the obligation `q` over the same names
/// (the evidence discharge: both speak about the caller's own values, so
/// no renaming applies; `a < b` must not entail `b < a`). The rows are
/// `pred_implies`'s, which need a numeral on one side of an atom;
/// relations between variables (`i < n` entails `i + 1 <= n`) and the
/// combination of several facts are `linear_entails`, which needs the
/// names' integer sorts.
pub fn pred_entails(p: &PTerm, q: &PTerm) -> bool {
    if pred_has_float_pred(p) || pred_has_float_pred(q) {
        float_pred_implies_canon(p, q)
    } else {
        pred_implies_canon(p, q)
    }
}

/// IEEE-754 float-aware entailment over concrete caller names (no alpha-renaming).
pub fn pred_entails_for_base(p: &PTerm, q: &PTerm, is_float: bool) -> bool {
    if is_float || pred_has_float_pred(p) || pred_has_float_pred(q) {
        float_pred_implies_canon(p, q)
    } else {
        pred_implies_canon(p, q)
    }
}

/// A real-line interval with explicit strict vs inclusive bounds (never applies
/// integer `+1`/`-1` tightening, so `0 < x` never implies `1 <= x`).
#[derive(Clone, Copy, Debug)]
struct FloatInterval {
    lo: Option<(i128, bool)>,
    hi: Option<(i128, bool)>,
}

impl FloatInterval {
    fn top() -> Self {
        Self { lo: None, hi: None }
    }

    fn meet(self, other: Self) -> Self {
        let lo = match (self.lo, other.lo) {
            (Some((a, ai)), Some((b, bi))) => {
                if a > b {
                    Some((a, ai))
                } else if b > a {
                    Some((b, bi))
                } else {
                    Some((a, ai && bi))
                }
            }
            (a, None) => a,
            (None, b) => b,
        };
        let hi = match (self.hi, other.hi) {
            (Some((a, ai)), Some((b, bi))) => {
                if a < b {
                    Some((a, ai))
                } else if b < a {
                    Some((b, bi))
                } else {
                    Some((a, ai && bi))
                }
            }
            (a, None) => a,
            (None, b) => b,
        };
        Self { lo, hi }
    }

    fn contained_in(self, other: Self) -> bool {
        let lo_ok = match (self.lo, other.lo) {
            (Some((a, ai)), Some((b, bi))) => a > b || (a == b && (bi || !ai)),
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => true,
        };
        let hi_ok = match (self.hi, other.hi) {
            (Some((a, ai)), Some((b, bi))) => a < b || (a == b && (bi || !ai)),
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => true,
        };
        lo_ok && hi_ok
    }

    fn is_finite(self) -> bool {
        self.lo.is_some() && self.hi.is_some()
    }

    fn is_positive(self) -> bool {
        matches!(self.lo, Some((b, inc)) if b > 0 || (b == 0 && !inc))
    }

    fn is_non_negative(self) -> bool {
        matches!(self.lo, Some((b, _)) if b >= 0)
    }

    fn excludes_zero(self) -> bool {
        matches!(self.lo, Some((b, inc)) if b > 0 || (b == 0 && !inc))
            || matches!(self.hi, Some((b, inc)) if b < 0 || (b == 0 && !inc))
    }
}

/// Flatten conjunctions and double negations WITHOUT flipping `Not(Cmp(..))`
/// (IEEE-754: `not (x < y)` does not imply `x >= y` without `NotNaN x && NotNaN y`).
pub fn float_pred_conjuncts(p: &PTerm) -> Vec<PTerm> {
    #[crate::grows_stack]
    fn go(p: &PTerm, out: &mut Vec<PTerm>) {
        match p {
            PTerm::And(a, b) => {
                go(a, out);
                go(b, out);
            }
            PTerm::Not(q) => match &**q {
                PTerm::Not(r) => go(r, out),
                _ => out.push(p.clone()),
            },
            _ => out.push(p.clone()),
        }
    }
    let mut out = Vec::new();
    go(p, &mut out);
    out
}

fn float_interval_atom(a: &PTerm) -> Option<(ITerm, FloatInterval)> {
    let (op, l, r) = match a {
        PTerm::Cmp(op, l, r) => (*op, (**l).clone(), (**r).clone()),
        PTerm::Eq(l, r) => (IdxCmp::Eq, (**l).clone(), (**r).clone()),
        _ => return None,
    };
    let (measure, bound, op) = match (bound_value(&l), bound_value(&r)) {
        (Some(_), Some(_)) => return None,
        (None, Some(b)) => (l, b, op),
        (Some(b), None) => (r, b, flip_cmp(op)),
        (None, None) => return None,
    };
    let iv = match op {
        IdxCmp::Lt => FloatInterval { lo: None, hi: Some((bound, false)) },
        IdxCmp::Le => FloatInterval { lo: None, hi: Some((bound, true)) },
        IdxCmp::Gt => FloatInterval { lo: Some((bound, false)), hi: None },
        IdxCmp::Ge => FloatInterval { lo: Some((bound, true)), hi: None },
        IdxCmp::Eq => FloatInterval { lo: Some((bound, true)), hi: Some((bound, true)) },
        IdxCmp::Ne => return None,
    };
    Some((measure, iv))
}

fn float_interval_over(conj: &[PTerm], measure: &ITerm) -> FloatInterval {
    let mut iv = FloatInterval::top();
    for a in conj {
        if let Some((m, ai)) = float_interval_atom(a) {
            if m.eq(measure) {
                iv = iv.meet(ai);
            }
        }
    }
    iv
}

fn float_is_not_nan(conj: &[PTerm], x: &ITerm) -> bool {
    if bound_value(x).is_some() {
        return true;
    }
    conj.iter().any(|pa| match pa {
        PTerm::Pred(
            PredFn::NotNaN | PredFn::Finite | PredFn::NonZero | PredFn::Positive | PredFn::NonNegative,
            y,
        ) => (**y).eq(x),
        PTerm::Cmp(IdxCmp::Lt | IdxCmp::Le | IdxCmp::Gt | IdxCmp::Ge | IdxCmp::Eq, a, b)
        | PTerm::Eq(a, b) => (**a).eq(x) || (**b).eq(x),
        PTerm::Not(inner) => match &**inner {
            PTerm::Cmp(IdxCmp::Ne, a, b) => (**a).eq(x) || (**b).eq(x),
            _ => false,
        },
        _ => false,
    })
}

fn push_unique_pterm(out: &mut Vec<PTerm>, p: PTerm) {
    if !out.iter().any(|existing| existing.eq(&p)) {
        out.push(p);
    }
}

fn float_expand_conj(conj: &[PTerm]) -> Vec<PTerm> {
    let mut cur: Vec<PTerm> = conj.to_vec();
    let zero = ITerm::num(0);
    // Two fixed-point passes so newly derived NotNaN / comparison facts feed
    // IEEE-accurate conditional negation and interval/transitivity closure.
    for _ in 0..2 {
        let snapshot = cur.clone();
        for p in &snapshot {
            match p {
                PTerm::Pred(PredFn::Positive, x) => {
                    push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Gt, x.clone(), Box::new(zero.clone())));
                    push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NonNegative, x.clone()));
                    push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NonZero, x.clone()));
                    push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, x.clone()));
                }
                PTerm::Pred(PredFn::NonNegative, x) => {
                    push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Ge, x.clone(), Box::new(zero.clone())));
                    push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, x.clone()));
                }
                PTerm::Pred(PredFn::Finite, x) | PTerm::Pred(PredFn::NonZero, x) => {
                    push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, x.clone()));
                }
                PTerm::Cmp(op, a, b) => match op {
                    IdxCmp::Lt => {
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, a.clone()));
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, b.clone()));
                        push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Le, a.clone(), b.clone()));
                    }
                    IdxCmp::Gt => {
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, a.clone()));
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, b.clone()));
                        push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Ge, a.clone(), b.clone()));
                    }
                    IdxCmp::Le | IdxCmp::Ge => {
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, a.clone()));
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, b.clone()));
                    }
                    IdxCmp::Eq => {
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, a.clone()));
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, b.clone()));
                        push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Le, a.clone(), b.clone()));
                        push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Ge, a.clone(), b.clone()));
                    }
                    IdxCmp::Ne => {
                        if bound_value(b) == Some(0) && float_is_not_nan(&cur, a) {
                            push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NonZero, a.clone()));
                        }
                        if bound_value(a) == Some(0) && float_is_not_nan(&cur, b) {
                            push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NonZero, b.clone()));
                        }
                    }
                },
                PTerm::Eq(a, b) => {
                    push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, a.clone()));
                    push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, b.clone()));
                    push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Eq, a.clone(), b.clone()));
                }
                PTerm::Not(inner) => match &**inner {
                    PTerm::Cmp(IdxCmp::Ne, a, b) => {
                        // IEEE-754: `not (une a b)` is `oeq a b`, which holds iff
                        // neither is NaN and they are equal.
                        push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Eq, a.clone(), b.clone()));
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, a.clone()));
                        push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NotNaN, b.clone()));
                    }
                    PTerm::Cmp(op @ (IdxCmp::Lt | IdxCmp::Le | IdxCmp::Gt | IdxCmp::Ge), a, b) => {
                        // CRITICAL IEEE SOUNDNESS: `not (a < b)` implies `a >= b`
                        // ONLY when BOTH `NotNaN a` and `NotNaN b` are known!
                        if float_is_not_nan(&cur, a) && float_is_not_nan(&cur, b) {
                            push_unique_pterm(&mut cur, PTerm::Cmp(neg_cmp(*op), a.clone(), b.clone()));
                        }
                    }
                    PTerm::Cmp(IdxCmp::Eq, a, b) | PTerm::Eq(a, b) => {
                        if float_is_not_nan(&cur, a) && float_is_not_nan(&cur, b) {
                            push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Ne, a.clone(), b.clone()));
                            if bound_value(b) == Some(0) {
                                push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NonZero, a.clone()));
                            }
                            if bound_value(a) == Some(0) {
                                push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NonZero, b.clone()));
                            }
                        }
                    }
                    PTerm::Pred(PredFn::Positive, x) => {
                        if float_is_not_nan(&cur, x) {
                            push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Le, x.clone(), Box::new(zero.clone())));
                        }
                    }
                    PTerm::Pred(PredFn::NonNegative, x) => {
                        if float_is_not_nan(&cur, x) {
                            push_unique_pterm(&mut cur, PTerm::Cmp(IdxCmp::Lt, x.clone(), Box::new(zero.clone())));
                            push_unique_pterm(&mut cur, PTerm::Pred(PredFn::NonZero, x.clone()));
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
    cur
}

/// Normalize a comparison to `(strict, lo_term, hi_term)` meaning `lo < hi` or `lo <= hi`.
fn as_ordered_pair(p: &PTerm) -> Option<(bool, ITerm, ITerm)> {
    match p {
        PTerm::Cmp(IdxCmp::Lt, a, b) => Some((true, (**a).clone(), (**b).clone())),
        PTerm::Cmp(IdxCmp::Le, a, b) => Some((false, (**a).clone(), (**b).clone())),
        PTerm::Cmp(IdxCmp::Gt, a, b) => Some((true, (**b).clone(), (**a).clone())),
        PTerm::Cmp(IdxCmp::Ge, a, b) => Some((false, (**b).clone(), (**a).clone())),
        _ => None,
    }
}

#[crate::grows_stack]
fn float_atom_implied_by(conj: &[PTerm], qa: &PTerm) -> bool {
    let expanded = float_expand_conj(conj);
    if expanded.iter().any(|pa| pa.eq(qa)) {
        return true;
    }
    match qa {
        PTerm::Pred(PredFn::NotNaN, x) => float_is_not_nan(&expanded, x),
        PTerm::Pred(PredFn::Finite, x) => {
            expanded.iter().any(|pa| matches!(pa, PTerm::Pred(PredFn::Finite, y) if y.eq(x)))
                || float_interval_over(&expanded, x).is_finite()
        }
        PTerm::Pred(PredFn::Positive, x) => {
            expanded.iter().any(|pa| matches!(pa, PTerm::Pred(PredFn::Positive, y) if y.eq(x)))
                || float_interval_over(&expanded, x).is_positive()
        }
        PTerm::Pred(PredFn::NonNegative, x) => {
            expanded.iter().any(|pa| matches!(pa, PTerm::Pred(PredFn::NonNegative, y) if y.eq(x)))
                || float_interval_over(&expanded, x).is_non_negative()
        }
        PTerm::Pred(PredFn::NonZero, x) => {
            expanded.iter().any(|pa| matches!(pa, PTerm::Pred(PredFn::NonZero, y) if y.eq(x)))
                || float_interval_over(&expanded, x).excludes_zero()
        }
        PTerm::Cmp(op, a, b) => {
            // Direct or flipped match
            let flipped = PTerm::Cmp(flip_cmp(*op), b.clone(), a.clone());
            if expanded.iter().any(|pa| pa.eq(&flipped)) {
                return true;
            }
            // Reflexive equality `x == x` holds iff `NotNaN x`.
            if matches!(op, IdxCmp::Eq | IdxCmp::Le | IdxCmp::Ge) && a.eq(b) {
                if float_is_not_nan(&expanded, a) {
                    return true;
                }
            }
            // Interval containment (strict/inclusive aware, no +1/-1 integer tightening!)
            if let Some((m, qi)) = float_interval_atom(qa) {
                if float_interval_over(&expanded, &m).contained_in(qi) {
                    return true;
                }
            }
            // Ordering weakening & 1-step transitivity
            if let Some((need_strict, lo, hi)) = as_ordered_pair(qa) {
                for p in &expanded {
                    if let Some((p_strict, a1, b1)) = as_ordered_pair(p) {
                        if a1.eq(&lo) && b1.eq(&hi) && (!need_strict || p_strict) {
                            return true;
                        }
                        if a1.eq(&lo) {
                            for q in &expanded {
                                if let Some((q_strict, a2, b2)) = as_ordered_pair(q) {
                                    if a2.eq(&b1) && b2.eq(&hi) && (!need_strict || p_strict || q_strict) {
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // `x /= 0` implied by `NonZero x` or interval excluding 0
            if *op == IdxCmp::Ne {
                if let Some((m, b)) = ne_atom(qa) {
                    if b == 0 && float_atom_implied_by(conj, &PTerm::Pred(PredFn::NonZero, Box::new(m.clone()))) {
                        return true;
                    }
                    let iv = float_interval_over(&expanded, &m);
                    if matches!(iv.lo, Some((lo, inc)) if lo > b || (lo == b && !inc))
                        || matches!(iv.hi, Some((hi, inc)) if hi < b || (hi == b && !inc))
                    {
                        return true;
                    }
                }
            }
            false
        }
        PTerm::Eq(a, b) => {
            float_atom_implied_by(conj, &PTerm::Cmp(IdxCmp::Eq, a.clone(), b.clone()))
        }
        PTerm::Not(r) => match &**r {
            PTerm::Not(s) => float_atom_implied_by(conj, s),
            _ => false,
        },
        _ => false,
    }
}

#[crate::grows_stack]
fn float_pred_implies_canon(p: &PTerm, q: &PTerm) -> bool {
    if matches!(q, PTerm::Lit(true)) || matches!(p, PTerm::Lit(false)) || p.eq(q) {
        return true;
    }
    match q {
        PTerm::And(a, b) => float_pred_implies_canon(p, a) && float_pred_implies_canon(p, b),
        PTerm::Or(a, b) => float_pred_implies_canon(p, a) || float_pred_implies_canon(p, b),
        _ => match p {
            PTerm::Or(a, b) => float_pred_implies_canon(a, q) && float_pred_implies_canon(b, q),
            _ => float_atom_implied_by(&float_pred_conjuncts(p), q),
        },
    }
}

#[crate::grows_stack]
fn pred_implies_canon(p: &PTerm, q: &PTerm) -> bool {
    if matches!(q, PTerm::Lit(true)) || matches!(p, PTerm::Lit(false)) || p.eq(q) {
        return true;
    }
    match q {
        PTerm::And(a, b) => {
            pred_implies_canon(p, a) && pred_implies_canon(p, b)
        }
        PTerm::Or(a, b) => pred_implies_canon(p, a) || pred_implies_canon(p, b),
        _ => match p {
            PTerm::Or(a, b) => {
                pred_implies_canon(a, q) && pred_implies_canon(b, q)
            }
            _ => atom_implied_by(&pred_conjuncts(p), q),
        },
    }
}

/// A measure expression and its integer-normalized inclusive bounds
/// (`x > 1` is `x >= 2`; unbounded ends are `None`).
#[derive(Clone, Copy, Debug)]
struct Interval {
    lo: Option<i128>,
    hi: Option<i128>,
}

impl Interval {
    fn top() -> Interval {
        Interval { lo: None, hi: None }
    }

    fn meet(self, other: Interval) -> Interval {
        Interval {
            lo: match (self.lo, other.lo) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, None) => a,
                (None, b) => b,
            },
            hi: match (self.hi, other.hi) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, None) => a,
                (None, b) => b,
            },
        }
    }

    /// `self` contained in `other` (`lo >= lo'` and `hi <= hi'`).
    fn contained_in(self, other: Interval) -> bool {
        let lo_ok = match (self.lo, other.lo) {
            (Some(a), Some(b)) => a >= b,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => true,
        };
        let hi_ok = match (self.hi, other.hi) {
            (Some(a), Some(b)) => a <= b,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => true,
        };
        lo_ok && hi_ok
    }

    /// Whether the two ranges are provably disjoint.
    fn disjoint(self, other: Interval) -> bool {
        match (self.hi, other.lo) {
            (Some(a), Some(b)) if a < b => true,
            _ => match (self.lo, other.hi) {
                (Some(a), Some(b)) if a > b => true,
                _ => false,
            },
        }
    }

    /// Whether every point of the range is non-zero.
    fn excludes_zero(self) -> bool {
        match (self.lo, self.hi) {
            (Some(lo), _) if lo >= 1 => true,
            (_, Some(hi)) if hi <= -1 => true,
            _ => false,
        }
    }
}

/// The numeral value of a bound index term (numerals and arithmetic
/// over them).
#[crate::grows_stack]
fn bound_value(t: &ITerm) -> Option<i128> {
    match t.normalize() {
        ITerm::Num(d) => d.parse::<i128>().ok(),
        ITerm::Bin(op, a, b) => {
            let x = bound_value(&a)?;
            let y = bound_value(&b)?;
            match op {
                IdxOp::Add => x.checked_add(y),
                IdxOp::Sub => x.checked_sub(y),
                IdxOp::Mul => x.checked_mul(y),
            }
        }
        _ => None,
    }
}

/// One comparison atom read as `(measure, interval)` when one side is a
/// measure expression and the other an integer bound.
fn interval_atom(a: &PTerm) -> Option<(ITerm, Interval)> {
    let (op, l, r) = match a {
        PTerm::Cmp(op, l, r) => (*op, (**l).clone(), (**r).clone()),
        _ => return None,
    };
    let (measure, bound, op) = match (bound_value(&l), bound_value(&r)) {
        (Some(_), Some(_)) => return None,
        (None, Some(_)) => (l, bound_value(&r)?, op),
        (Some(_), None) => (r, bound_value(&l)?, flip_cmp(op)),
        (None, None) => return None,
    };
    let iv = match op {
        IdxCmp::Lt => Interval { lo: None, hi: Some(bound.checked_sub(1)?) },
        IdxCmp::Le => Interval { lo: None, hi: Some(bound) },
        IdxCmp::Gt => Interval { lo: Some(bound.checked_add(1)?), hi: None },
        IdxCmp::Ge => Interval { lo: Some(bound), hi: None },
        IdxCmp::Eq => Interval { lo: Some(bound), hi: Some(bound) },
        IdxCmp::Ne => return None,
    };
    Some((measure, iv))
}

fn flip_cmp(op: IdxCmp) -> IdxCmp {
    match op {
        IdxCmp::Lt => IdxCmp::Gt,
        IdxCmp::Le => IdxCmp::Ge,
        IdxCmp::Gt => IdxCmp::Lt,
        IdxCmp::Ge => IdxCmp::Le,
        IdxCmp::Eq => IdxCmp::Eq,
        IdxCmp::Ne => IdxCmp::Ne,
    }
}

/// The conjuncts' combined interval over one measure expression.
fn interval_over(conj: &[PTerm], measure: &ITerm) -> Interval {
    let mut iv = Interval::top();
    for a in conj {
        if let Some((m, ai)) = interval_atom(a) {
            if m.eq(measure) {
                iv = iv.meet(ai);
            }
        }
    }
    iv
}

/// The table rows that justify one atomic consequent from the
/// hypothesis conjuncts (row 1 is syntactic identity).
#[crate::grows_stack]
fn atom_implied_by(conj: &[PTerm], qa: &PTerm) -> bool {
    if conj.iter().any(|pa| pa.eq(qa)) {
        return true;
    }
    match qa {
        PTerm::Cmp(IdxCmp::Ne, ..) => {
            // A disequality against a bound (row 3): the conjuncts'
            // range misses the bound, or the bound is zero and the
            // measure is `NonZero`.
            let Some((m, b)) = ne_atom(qa) else {
                return false;
            };
            let iv = interval_over(conj, &m);
            iv.disjoint(Interval { lo: Some(b), hi: Some(b) })
                || (b == 0
                    && conj
                        .iter()
                        .any(|pa| matches!(pa, PTerm::Pred(PredFn::NonZero, y) if (**y).eq(&m))))
        }
        PTerm::Cmp(..) | PTerm::Eq(..) => {
            // Interval containment (row 2): the conjuncts' range over
            // the atom's measure sits inside the atom's own range.
            let Some((m, qi)) = interval_atom(qa) else {
                return false;
            };
            interval_over(conj, &m).contained_in(qi)
        }
        PTerm::Not(r) => match &**r {
            PTerm::Not(s) => atom_implied_by(conj, s),
            _ => {
                // Refutation by disjoint ranges (row 3).
                let Some((m, ri)) = interval_atom(r) else {
                    return false;
                };
                interval_over(conj, &m).disjoint(ri)
            }
        },
        PTerm::Pred(PredFn::NotNull, x) => {
            // `length x > 0` implies `NotNull x` (row 3).
            let len_x = ITerm::app_fn("<builtin>.length".to_string(), vec![(**x).clone()]);
            let iv = interval_over(conj, &len_x);
            matches!(iv.lo, Some(lo) if lo >= 1)
        }
        PTerm::Pred(PredFn::NonZero, x) => {
            // A range excluding zero implies `NonZero x` (row 3), and so
            // does `x /= 0` (the predicate's own decision test).
            interval_over(conj, x).excludes_zero()
                || conj.iter().any(|pa| ne_atom(pa).is_some_and(|(m, b)| b == 0 && m.eq(x)))
        }
        PTerm::Pred(PredFn::NotNaN, x) => {
            // Every finite IEEE-754 float is not NaN (`Finite x => NotNaN x`).
            conj.iter()
                .any(|pa| matches!(pa, PTerm::Pred(PredFn::Finite, y) if y.eq(x)))
        }
        _ => false,
    }
}

/// A disequality atom read as `(measure, bound)` (`x /= 5` or `5 /= x`).
fn ne_atom(a: &PTerm) -> Option<(ITerm, i128)> {
    let PTerm::Cmp(IdxCmp::Ne, l, r) = a else {
        return None;
    };
    match (bound_value(l), bound_value(r)) {
        (None, Some(b)) => Some(((**l).clone(), b)),
        (Some(b), None) => Some(((**r).clone(), b)),
        _ => None,
    }
}

// ------------------------------------------------------------------
// Linear facts over variables: difference logic (refinement types
// design, "narrowings and the implication theory"; proof automation
// design section 4 item 2). The interval rows above need a numeral on
// one side of every atom and read one fact at a time. This procedure
// reads every fact in scope together as constraints `x - y <= c` over
// integer terms and refutes them with the obligation's negation: a
// negative cycle in the constraint graph (Bellman-Ford) is the
// refutation, and the cycle itself is the certificate. Difference
// logic is the fragment chosen because it is what index and length
// reasoning needs (`i < n` gives `i + 1 <= n`, `i <= j` and `j < n`
// give `i < n`, a `Nat` is never negative) and it decides in
// polynomial time with a certificate a kernel checks by addition;
// unit-two-variable or full Presburger reasoning (Fourier-Motzkin,
// omega) costs exponential worst-case search for shapes (`i + j < n`,
// `2 * i <= n`) no obligation in the prelude has yet.
//
// What a term means: every term denotes the value it computes at run
// time, read through its sort.
// - `Nat` and `Int` arithmetic is exact (a `Nat` difference only returns
//   when it is exact), so `+`, `-` and multiplication by a numeral
//   linearize, and an opaque `Nat` value is never negative.
// - A machine integer or `Char` is an exact value in its type's range,
//   but its arithmetic is opaque: the prelude gives machine types no
//   `Add`/`Sub`/`Mul` (primitive types specification section 4), so a
//   `+` there is a user instance of an overflow family the solver cannot
//   see (`i + 1` over `I64` may wrap to the minimum). Index arithmetic
//   in a proposition can exceed the carrier. Only an independently
//   bounded step supports the additional goal reading below.
// - A term with no known integer sort (a float, an unknown function's
//   result) gives no constraint: an atom over it is skipped as a
//   hypothesis and refused as a goal.
// A `/=` hypothesis is used by case split (`d <= -1` or `d >= 1`), at
// most `DIFF_SPLITS` deep, splitting only a disequality the current
// model violates; a deeper need is refused, never guessed.

/// The integer domain a term's values range over, which fixes what its
/// arithmetic means to the solver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntSort {
    /// `Nat`: exact arithmetic, never negative.
    Nat,
    /// `Int`: exact arithmetic, unbounded.
    Int,
    /// A machine integer or `Char`: an exact value in `[lo, hi]`, with
    /// opaque arithmetic.
    Bounded(i128, i128),
    /// `U128`: non-negative 128-bit unsigned scalar with opaque arithmetic.
    /// Its upper bound `2^128 - 1` exceeds `i128`, so the difference solver
    /// adds `0 <= t` without overflowing `i128`.
    WideUnsigned,
    /// `I128`: 128-bit signed scalar with opaque arithmetic. Its bounds
    /// `[-2^127, 2^127 - 1]` cannot be safely negated or summed in `i128`,
    /// so the difference solver omits implicit range bounds.
    WideSigned,
}

impl IntSort {
    /// The sort of a scalar type's values (`None` for floats, whose
    /// comparisons are not integer reasoning). `Usize`/`Isize` take the
    /// widest range any target gives them, which holds everywhere.
    pub fn of_scalar(s: Scalar) -> Option<IntSort> {
        if s.is_float() {
            return None;
        }
        if s == Scalar::Char {
            return Some(IntSort::Bounded(0, 0x10FFFF));
        }
        if s == Scalar::U128 {
            return Some(IntSort::WideUnsigned);
        }
        if s == Scalar::I128 {
            return Some(IntSort::WideSigned);
        }
        let w = s.width();
        Some(if s.is_signed() {
            IntSort::Bounded(-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1)
        } else {
            IntSort::Bounded(0, (1i128 << w) - 1)
        })
    }

    fn exact(self) -> bool {
        matches!(self, IntSort::Nat | IntSort::Int)
    }
}

/// The integer sorts of the names a set of facts reads: locals by name
/// (the innermost binding last) and full applications of named
/// functions by head and arity (the baked measures `length` and
/// `toNat` are `Nat` without an entry).
#[derive(Clone, Debug, Default)]
pub struct Sorts {
    pub vars: Vec<(String, IntSort)>,
    pub fns: Vec<(String, usize, IntSort)>,
    pub values: Vec<(crate::core::LocalId, IntSort)>,
}

impl Sorts {
    /// A term's sort: a local's, a function result's, or arithmetic's.
    ///
    /// Machine arithmetic is opaque and keeps its carrier's sort. Exact
    /// arithmetic is `Nat` only when it cannot leave the naturals: a sum or
    /// product of `Nat` operands (a numeral counts by its sign). A
    /// difference is never `Nat`, whatever its operands: `Bin(Sub, ..)` is
    /// the true difference, and a reader that drops a conversion
    /// (`nat-to-int i - 5`) or reads a truncating step under a side
    /// condition (`saturating-sub-u64 n 1`) states it from operands that
    /// say nothing of its sign. Taking the first operand's sort recorded
    /// `k >= 0` for a difference that is negative, and that contradiction
    /// proved anything.
    #[crate::grows_stack]
    pub fn term(&self, t: &ITerm) -> Option<IntSort> {
        match t {
            ITerm::Var(n) => self.vars.iter().rev().find(|(m, _)| m == n).map(|(_, s)| *s),
            ITerm::LocalValue(local) => self.values.iter().rev().find(|(id, _)| id == local).map(|(_, sort)| *sort),
            ITerm::Fn(h) => self.fun(h, 0),
            ITerm::Inst(call) => match &call.head {
                IndexHead::Function(head) => self.fun(head, 0),
                _ => None,
            },
            ITerm::App(f, args) => match &**f {
                ITerm::Fn(h) | ITerm::Var(h) => {
                    if h == "<builtin>.div"
                        && args.len() == 2
                        && (matches!(
                            self.term(&args[0]),
                            Some(IntSort::Nat | IntSort::WideUnsigned)
                        ) || matches!(self.term(&args[0]), Some(IntSort::Bounded(lo, _)) if lo >= 0))
                        && matches!(&args[1], ITerm::Num(k) if k.parse::<i128>().is_ok_and(|k| k >= 1))
                    {
                        return Some(IntSort::Nat);
                    }
                    self.fun(h, args.len())
                }
                ITerm::Inst(call) => match &call.head {
                    IndexHead::Function(head) => self.fun(head, args.len()),
                    _ => None,
                },
                _ => None,
            },
            ITerm::Bin(op, a, b) => {
                let (sa, sb) = (self.term(a), self.term(b));
                if sa.is_none() && sb.is_none() {
                    return None;
                }
                if let Some(machine) = [sa, sb].into_iter().flatten().find(|s| !s.exact()) {
                    return Some(machine);
                }
                let natural = |sort: Option<IntSort>, t: &ITerm| match sort {
                    Some(sort) => sort == IntSort::Nat,
                    None => matches!(t, ITerm::Num(n) if !n.starts_with("-")),
                };
                Some(if *op != IdxOp::Sub && natural(sa, a) && natural(sb, b) { IntSort::Nat } else { IntSort::Int })
            }
            ITerm::TyFamily(h, args) => self.fun(h, args.len()).or(Some(IntSort::Nat)),
            ITerm::Num(_) | ITerm::Evidence(_) | ITerm::Lam(..) | ITerm::Proj(..) | ITerm::Force(_) | ITerm::Delay(_) | ITerm::Codata(..) | ITerm::MVar(_) => None,
        }
    }

    fn fun(&self, head: &str, arity: usize) -> Option<IntSort> {
        if arity == 1 && matches!(head, "<builtin>.length" | "<builtin>.toNat") {
            return Some(IntSort::Nat);
        }
        if arity == 1 && head == EXACT_INT_INDEX {
            return Some(IntSort::Int);
        }
        self.fns.iter().find(|(h, k, _)| h == head && *k == arity).map(|(_, _, s)| *s)
    }
}

/// One difference constraint `x - y <= c`; `None` is the constant zero.
#[derive(Clone, Debug, PartialEq)]
pub struct DiffLe {
    pub x: Option<ITerm>,
    pub y: Option<ITerm>,
    pub c: i128,
}

impl DiffLe {
    /// Whether `by` alone establishes `self`: the same difference under
    /// an equal or tighter bound.
    fn follows_from(&self, by: &DiffLe) -> bool {
        self.x == by.x && self.y == by.y && by.c <= self.c
    }
}

/// Why one constraint of a refutation holds.
#[derive(Clone, Debug, PartialEq)]
pub enum DiffWhy {
    /// Conjunct `conj` (in `pred_conjuncts` order) of hypothesis `hyp`.
    Hyp { hyp: usize, conj: usize },
    /// The range axiom of the term's sort (a `Nat` is non-negative, a
    /// machine integer lies in its type's range).
    Domain(ITerm),
    /// The negation of the goal's disjunct `k`.
    Goal(usize),
    /// The alternative that the enclosing case split at this depth
    /// (counted from the root) assumes.
    Case(usize),
}

/// One cited constraint of a cycle.
#[derive(Clone, Debug, PartialEq)]
pub struct DiffStep {
    pub le: DiffLe,
    pub why: DiffWhy,
}

/// A difference-logic refutation of the hypotheses together with the
/// goal's negation, checkable without search: a cycle's constraints sum
/// to `0 <= c` with `c < 0` (every term cancels), and a split refutes
/// both alternatives of a disequality.
#[derive(crate::StackClone, Debug, PartialEq)]
pub enum DiffCert {
    Cycle(Vec<DiffStep>),
    /// The disequality cited by `on` (a hypothesis `l /= r`, or the
    /// negation of an `==` goal) read as `l - r <= -1` (`lt`) or
    /// `r - l <= -1` (`gt`); each side's steps cite it as `Case(depth)`.
    Split { on: DiffWhy, lt: Box<DiffCert>, gt: Box<DiffCert> },
    /// A refutation outside the difference fragment (a fact or goal over
    /// three or more terms, `i + k <= bytes-len b`): see [`LinCert`].
    Linear(LinCert),
}

/// One linear constraint `sum(a * key) <= c` over the same opaque keys
/// the difference reading uses, with its terms sorted by key and no
/// zero coefficient, so two readings of one atom compare equal.
#[derive(Clone, Debug, PartialEq)]
pub struct LinLe {
    pub terms: Vec<(ITerm, i128)>,
    pub c: i128,
}

impl LinLe {
    /// Whether `by` alone establishes `self`: the same left side under
    /// an equal or tighter bound.
    fn follows_from(&self, by: &LinLe) -> bool {
        self.terms == by.terms && by.c <= self.c
    }
}

/// One cited constraint of a Farkas combination.
#[derive(Clone, Debug, PartialEq)]
pub struct LinStep {
    pub le: LinLe,
    pub why: DiffWhy,
}

/// A linear refutation: positive integer multipliers whose weighted sum
/// of the cited constraints cancels every term and leaves `0 <= c` with
/// `c < 0` (a Farkas certificate), or a split of a disequality whose
/// two strict alternatives are each refuted.
#[derive(crate::StackClone, Debug, PartialEq)]
pub enum LinCert {
    Farkas(Vec<(i128, LinStep)>),
    Split { on: DiffWhy, lt: Box<LinCert>, gt: Box<LinCert> },
}

/// A proof that hypotheses entail one goal clause (an atom, or a
/// disjunction of atoms): the clause and its refutation certificate.
#[derive(Clone, Debug, PartialEq)]
pub struct LinearProof {
    pub goal: PTerm,
    pub cert: DiffCert,
}

impl LinearProof {
    /// The hypotheses the certificate cites (the facts a discharge read,
    /// for the staleness check over mutable places).
    pub fn hyps_used(&self) -> Vec<usize> {
        fn why(w: &DiffWhy, out: &mut Vec<usize>) {
            if let DiffWhy::Hyp { hyp, .. } = w {
                if !out.contains(hyp) {
                    out.push(*hyp);
                }
            }
        }
        #[crate::grows_stack]
        fn go(c: &DiffCert, out: &mut Vec<usize>) {
            match c {
                DiffCert::Cycle(steps) => steps.iter().for_each(|s| why(&s.why, out)),
                DiffCert::Split { on, lt, gt } => {
                    why(on, out);
                    go(lt, out);
                    go(gt, out);
                }
                DiffCert::Linear(l) => lin(l, out),
            }
        }
        #[crate::grows_stack]
        fn lin(c: &LinCert, out: &mut Vec<usize>) {
            match c {
                LinCert::Farkas(steps) => steps.iter().for_each(|(_, s)| why(&s.why, out)),
                LinCert::Split { on, lt, gt } => {
                    why(on, out);
                    lin(lt, out);
                    lin(gt, out);
                }
            }
        }
        let mut out = Vec::new();
        go(&self.cert, &mut out);
        out
    }
}

/// The deepest case split over `/=` facts the search attempts.
const DIFF_SPLITS: usize = 4;

/// A linear form `sum(coef * key) + c` over opaque keys.
struct Lin {
    terms: Vec<(ITerm, i128)>,
    c: i128,
}

impl Lin {
    fn add(mut self, other: Lin, sign: i128) -> Option<Lin> {
        self.c = self.c.checked_add(other.c.checked_mul(sign)?)?;
        for (k, a) in other.terms {
            let a = a.checked_mul(sign)?;
            match self.terms.iter_mut().find(|(j, _)| *j == k) {
                Some((_, b)) => *b = b.checked_add(a)?,
                None => self.terms.push((k, a)),
            }
        }
        Some(self)
    }

    fn scale(mut self, k: i128) -> Option<Lin> {
        self.c = self.c.checked_mul(k)?;
        for (_, a) in self.terms.iter_mut() {
            *a = a.checked_mul(k)?;
        }
        Some(self)
    }
}

/// A normalized term as a linear form: exact arithmetic linearizes,
/// anything else (and every compound term of an opaque sort) is a key.
#[crate::grows_stack]
fn lin_of(t: &ITerm, exact: bool) -> Option<Lin> {
    if let ITerm::Num(d) = t {
        return Some(Lin { terms: Vec::new(), c: d.parse().ok()? });
    }
    if exact {
        match t {
            ITerm::Bin(IdxOp::Add, a, b) => return lin_of(a, true)?.add(lin_of(b, true)?, 1),
            ITerm::Bin(IdxOp::Sub, a, b) => return lin_of(a, true)?.add(lin_of(b, true)?, -1),
            ITerm::Bin(IdxOp::Mul, a, b) => match (&**a, &**b) {
                (ITerm::Num(k), o) | (o, ITerm::Num(k)) => return lin_of(o, true)?.scale(k.parse().ok()?),
                _ => {}
            },
            _ => {}
        }
    }
    Some(Lin { terms: vec![(t.clone(), 1)], c: 0 })
}

/// What `lin <= 0` says as a difference constraint.
enum Fit {
    Le(DiffLe),
    /// Holds of every value (no information).
    True,
    /// Not a difference constraint.
    No,
}

fn fit(lin: Lin) -> Fit {
    let terms: Vec<(ITerm, i128)> = lin.terms.into_iter().filter(|(_, a)| *a != 0).collect();
    // `a * (x - y) + c <= 0` over integers is `x - y <= floor(-c / a)`.
    let bound = |a: i128| lin.c.checked_neg().map(|n| n.div_euclid(a));
    let le = |x: Option<ITerm>, y: Option<ITerm>, a: i128| match bound(a) {
        Some(c) => Fit::Le(DiffLe { x, y, c }),
        None => Fit::No,
    };
    match terms.as_slice() {
        [] if lin.c <= 0 => Fit::True,
        [] => Fit::Le(DiffLe { x: None, y: None, c: -lin.c }),
        [(k, a)] if *a > 0 => le(Some(k.clone()), None, *a),
        [(k, a)] => le(None, Some(k.clone()), -*a),
        [(k, a), (j, b)] if *a == -*b && *a > 0 => le(Some(k.clone()), Some(j.clone()), *a),
        [(k, a), (j, b)] if *a == -*b => le(Some(j.clone()), Some(k.clone()), *b),
        _ => Fit::No,
    }
}

/// `l - r <= d` as a difference constraint, trying the exact reading of
/// both sides first and then each side as one opaque value (`i + j <=
/// 5` is a bound on the value `i + j`).
fn read_le(l: &ITerm, r: &ITerm, d: i128, sorts: &Sorts) -> Fit {
    let (sl, sr) = (sorts.term(l), sorts.term(r));
    if sl.is_none() && sr.is_none() {
        return Fit::No;
    }
    let exact = [sl, sr].into_iter().flatten().any(|s| s.exact());
    for (lx, rx) in [(exact, exact), (false, exact), (exact, false), (false, false)] {
        let (Some(a), Some(b)) = (lin_of(l, lx), lin_of(r, rx)) else {
            return Fit::No;
        };
        let Some(diff) = a.add(b, -1).and_then(|x| x.add(Lin { terms: Vec::new(), c: d }, -1)) else {
            return Fit::No;
        };
        match fit(diff) {
            Fit::No => continue,
            f => return f,
        }
    }
    Fit::No
}

/// An atom's difference reading: constraints that all hold, or a
/// disequality whose two strict alternatives are `lt` and `gt`.
enum DiffReading {
    Les(Vec<DiffLe>),
    Ne(DiffLe, DiffLe),
}

fn read_cmp(op: IdxCmp, l: &ITerm, r: &ITerm, sorts: &Sorts) -> DiffReading {
    let les = |fs: Vec<Fit>| {
        DiffReading::Les(
            fs.into_iter()
                .filter_map(|f| match f {
                    Fit::Le(le) => Some(le),
                    _ => None,
                })
                .collect(),
        )
    };
    match op {
        IdxCmp::Lt => les(vec![read_le(l, r, -1, sorts)]),
        IdxCmp::Le => les(vec![read_le(l, r, 0, sorts)]),
        IdxCmp::Gt => les(vec![read_le(r, l, -1, sorts)]),
        IdxCmp::Ge => les(vec![read_le(r, l, 0, sorts)]),
        IdxCmp::Eq => les(vec![read_le(l, r, 0, sorts), read_le(r, l, 0, sorts)]),
        IdxCmp::Ne => match (read_le(l, r, -1, sorts), read_le(r, l, -1, sorts)) {
            (Fit::Le(a), Fit::Le(b)) => DiffReading::Ne(a, b),
            _ => DiffReading::Les(Vec::new()),
        },
    }
}

/// An atom as one comparison over normalized terms: `NonZero x` is `x
/// /= 0`, `NotNull x` is `length x >= 1`, and `Not` flips the operator.
#[crate::grows_stack]
fn diff_lit(a: &PTerm) -> Option<(IdxCmp, ITerm, ITerm)> {
    match a {
        PTerm::Lit(true) => Some((IdxCmp::Le, ITerm::num(0), ITerm::num(0))),
        PTerm::Lit(false) => Some((IdxCmp::Lt, ITerm::num(0), ITerm::num(0))),
        PTerm::Cmp(op, l, r) => Some((*op, l.normalize(), r.normalize())),
        PTerm::Eq(l, r) => Some((IdxCmp::Eq, l.normalize(), r.normalize())),
        PTerm::Pred(PredFn::NonZero, x) => Some((IdxCmp::Ne, x.normalize(), ITerm::num(0))),
        PTerm::Pred(PredFn::NotNull, x) => Some((
            IdxCmp::Ge,
            ITerm::app_fn("<builtin>.length".to_string(), vec![x.normalize()]),
            ITerm::num(1),
        )),
        PTerm::Not(p) => diff_lit(p).map(|(op, l, r)| (neg_cmp(op), l, r)),
        _ => None,
    }
}

fn read_atom(a: &PTerm, sorts: &Sorts) -> DiffReading {
    match diff_lit(a) {
        Some((op, l, r)) => read_cmp(op, &l, &r, sorts),
        None => DiffReading::Les(Vec::new()),
    }
}

/// A necessary condition for a literal-step bound to fail. For k >= 0,
/// x <= b - k implies lo <= x <= x + k <= b <= hi. Thus if x + k <= b
/// fails, x > b - k. Dually, failure of b <= x - k implies x < b + k.
/// This implication holds for exact and wrapping steps alike. Never use
/// its converse to extract an operand bound from a runtime guard.
fn failed_step_bound(op: IdxCmp, l: &ITerm, r: &ITerm, sorts: &Sorts) -> Option<DiffLe> {
    let (left, right) = match op {
        IdxCmp::Le => (l, r),
        IdxCmp::Ge => (r, l),
        _ => return None,
    };
    let (expr, bound, upper) = match (left, right) {
        (expr, ITerm::Num(b)) => (expr, b, true),
        (ITerm::Num(b), expr) => (expr, b, false),
        _ => return None,
    };
    let ITerm::Bin(operation, x, literal) = expr else { return None };
    let ITerm::Num(k) = &**literal else { return None };
    if !matches!(&**x, ITerm::Var(_) | ITerm::LocalValue(_)) { return None; }
    let IntSort::Bounded(lo, hi) = sorts.term(x)? else { return None };
    let b = bound.parse::<i128>().ok()?;
    let k = k.parse::<i128>().ok()?;
    let step = match operation {
        IdxOp::Add => k,
        IdxOp::Sub => k.checked_neg()?,
        IdxOp::Mul => return None,
    };
    if !(lo..=hi).contains(&b) || (upper && step < 0) || (!upper && step > 0) {
        return None;
    }
    let limit = b.checked_sub(step)?;
    if !(lo..=hi).contains(&limit) { return None; }
    let x = Some((**x).clone());
    Some(if upper {
        DiffLe { x: None, y: x, c: limit.checked_neg()?.checked_sub(1)? }
    } else {
        DiffLe { x, y: None, c: limit.checked_sub(1)? }
    })
}

/// Read the negation of a goal disjunct. Search and certificate replay
/// both reconstruct the extra edge here, never as a sort axiom.
fn read_negated(g: &PTerm, sorts: &Sorts) -> DiffReading {
    let Some((op, l, r)) = diff_lit(g) else { return DiffReading::Les(Vec::new()) };
    let mut reading = read_cmp(neg_cmp(op), &l, &r, sorts);
    if let DiffReading::Les(edges) = &mut reading {
        edges.extend(failed_step_bound(op, &l, &r, sorts));
    }
    reading
}

/// A term's sort axioms: a `Nat` value is non-negative (unless it is a
/// difference, whose exact value may be negative), a machine integer or
/// `Char` lies in its range. Arithmetic over machine integers is exact in
/// a fact (`i + 4` may exceed `I64`), so it has no range axiom; the
/// operands keep theirs.
fn sort_domain(t: &ITerm, sorts: &Sorts) -> Vec<DiffLe> {
    #[crate::grows_stack]
    fn has_sub(t: &ITerm) -> bool {
        match t {
            ITerm::Bin(IdxOp::Sub, ..) => true,
            ITerm::Bin(_, a, b) => has_sub(a) || has_sub(b),
            _ => false,
        }
    }
    if let ITerm::App(f, args) = t {
        if args.len() == 1 && matches!(&**f, ITerm::Fn(h) if h == EXACT_INT_INDEX) {
            return vec![
                DiffLe { x: Some(t.clone()), y: Some(args[0].clone()), c: 0 },
                DiffLe { x: Some(args[0].clone()), y: Some(t.clone()), c: 0 },
            ];
        }
    }
    match sorts.term(t) {
        Some(IntSort::Nat | IntSort::WideUnsigned) if !has_sub(t) => vec![DiffLe { x: None, y: Some(t.clone()), c: 0 }],
        Some(IntSort::Bounded(lo, hi)) if !matches!(t, ITerm::Bin(..)) => vec![
            DiffLe { x: Some(t.clone()), y: None, c: hi },
            DiffLe { x: None, y: Some(t.clone()), c: -lo },
        ],
        _ => Vec::new(),
    }
}

/// A goal's disjuncts when it is a disjunction of atoms.
#[crate::grows_stack]
fn goal_disjuncts(g: &PTerm, out: &mut Vec<PTerm>) -> bool {
    match g {
        PTerm::Or(a, b) => goal_disjuncts(a, out) && goal_disjuncts(b, out),
        PTerm::And(..) => false,
        _ => {
            out.push(g.clone());
            true
        }
    }
}

/// Whether the hypotheses entail `goal` in difference logic, with one
/// checkable proof per goal clause. Sound and, within the fragment and
/// the split bound, complete: a failure means some integer assignment
/// satisfies every readable hypothesis and violates the goal. Of equal
/// hypotheses only the last (innermost) is read, so a fact re-derived
/// after a write is the one a proof cites.
#[crate::grows_stack]
pub fn linear_entails(hyps: &[PTerm], goal: &PTerm, sorts: &Sorts) -> Option<Vec<LinearProof>> {
    if let PTerm::And(a, b) = goal {
        let mut p = linear_entails(hyps, a, sorts)?;
        p.extend(linear_entails(hyps, b, sorts)?);
        return Some(p);
    }
    let mut disjuncts = Vec::new();
    if !goal_disjuncts(goal, &mut disjuncts) {
        let PTerm::Or(a, b) = goal else { return None };
        return linear_entails(hyps, a, sorts).or_else(|| linear_entails(hyps, b, sorts));
    }
    let mut steps: Vec<DiffStep> = Vec::new();
    let mut diseqs: Vec<(DiffWhy, DiffLe, DiffLe)> = Vec::new();
    let mut add = |reading: DiffReading, why: DiffWhy, steps: &mut Vec<DiffStep>| match reading {
        DiffReading::Les(ls) => {
            steps.extend(ls.into_iter().map(|le| DiffStep { le, why: why.clone() }))
        }
        DiffReading::Ne(lt, gt) => diseqs.push((why, lt, gt)),
    };
    for (k, g) in disjuncts.iter().enumerate() {
        add(read_negated(g, sorts), DiffWhy::Goal(k), &mut steps);
    }
    // Innermost first: Bellman-Ford relaxes in edge order, so a cycle
    // through a fresh fact is found before one through an older equal
    // one (equal ones are skipped outright).
    for (i, h) in hyps.iter().enumerate().rev() {
        if hyps[i + 1..].iter().any(|later| later == h) {
            continue;
        }
        for (j, a) in pred_conjuncts(h).iter().enumerate() {
            add(read_atom(a, sorts), DiffWhy::Hyp { hyp: i, conj: j }, &mut steps);
        }
    }
    let mut keys: Vec<ITerm> = Vec::new();
    let mut note = |t: &Option<ITerm>| {
        if let Some(t) = t {
            if !keys.contains(t) {
                keys.push(t.clone());
            }
        }
    };
    for s in &steps {
        note(&s.le.x);
        note(&s.le.y);
    }
    for (_, lt, gt) in &diseqs {
        for le in [lt, gt] {
            note(&le.x);
            note(&le.y);
        }
    }
    let mut ki = 0;
    while ki < keys.len() {
        if let ITerm::App(f, args) = &keys[ki] {
            if args.len() == 1 && matches!(&**f, ITerm::Fn(h) if h == EXACT_INT_INDEX) {
                let inner = args[0].clone();
                if !keys.contains(&inner) {
                    keys.push(inner);
                }
            }
        }
        ki += 1;
    }
    for k in &keys {
        for le in sort_domain(k, sorts) {
            steps.push(DiffStep { le, why: DiffWhy::Domain(k.clone()) });
        }
    }
    // Difference logic first (complete within its fragment and cheap);
    // then the linear procedure, for facts and goals over three or more
    // terms that the difference reading cannot hold.
    let cert = match diff_refute(&mut steps, &diseqs, &keys, 0) {
        Some(c) => c,
        None => DiffCert::Linear(lin_prove(hyps, &disjuncts, sorts)?),
    };
    let proof = LinearProof { goal: goal.clone(), cert };
    // The search is untrusted: only a proof the checker accepts counts.
    check_linear_proof(hyps, &proof, sorts).then(|| vec![proof])
}

/// Refute `steps` together with one alternative of every disequality.
#[crate::grows_stack]
fn diff_refute(
    steps: &mut Vec<DiffStep>,
    diseqs: &[(DiffWhy, DiffLe, DiffLe)],
    keys: &[ITerm],
    depth: usize,
) -> Option<DiffCert> {
    let model = match diff_cycle(steps, keys) {
        Err(cycle) => return Some(DiffCert::Cycle(cycle.into_iter().map(|e| steps[e].clone()).collect())),
        Ok(model) => model,
    };
    // The model satisfies every constraint; it is a counterexample
    // unless it makes some disequality's two sides equal. Split only
    // such a disequality.
    let val = |t: &Option<ITerm>| match t {
        None => Some(0),
        Some(t) => keys.iter().position(|k| k == t).map(|i| model[i + 1] - model[0]),
    };
    let holds = |le: &DiffLe| matches!((val(&le.x), val(&le.y)), (Some(x), Some(y)) if x - y <= le.c);
    let k = diseqs.iter().position(|(_, lt, gt)| !holds(lt) && !holds(gt))?;
    if depth >= DIFF_SPLITS {
        return None;
    }
    let (on, lt, gt) = diseqs[k].clone();
    let rest: Vec<(DiffWhy, DiffLe, DiffLe)> =
        diseqs.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, d)| d.clone()).collect();
    let side = |le: DiffLe, steps: &mut Vec<DiffStep>| {
        steps.push(DiffStep { le, why: DiffWhy::Case(depth) });
        let c = diff_refute(steps, &rest, keys, depth + 1);
        steps.pop();
        c
    };
    let lt = side(lt, steps)?;
    let gt = side(gt, steps)?;
    Some(DiffCert::Split { on, lt: Box::new(lt), gt: Box::new(gt) })
}

/// Bellman-Ford from a virtual source over `x - y <= c` as an edge `y ->
/// x` of weight `c` (node 0 is the constant zero, node `i + 1` is key
/// `i`): a negative cycle's edge indices, or a satisfying assignment.
fn diff_cycle(steps: &[DiffStep], keys: &[ITerm]) -> std::result::Result<Vec<i128>, Vec<usize>> {
    let node = |t: &Option<ITerm>| match t {
        None => 0,
        Some(t) => keys.iter().position(|k| k == t).map_or(0, |i| i + 1),
    };
    let edges: Vec<(usize, usize, i128)> =
        steps.iter().map(|s| (node(&s.le.x), node(&s.le.y), s.le.c)).collect();
    let n = keys.len() + 1;
    let mut dist = vec![0i128; n];
    let mut pred = vec![usize::MAX; n];
    let mut last = None;
    for _ in 0..=n {
        last = None;
        for (e, &(x, y, c)) in edges.iter().enumerate() {
            let cand = dist[y].saturating_add(c);
            if cand < dist[x] {
                dist[x] = cand;
                pred[x] = e;
                last = Some(x);
            }
        }
        if last.is_none() {
            return Ok(dist);
        }
    }
    // Still relaxing after `n + 1` rounds: walking predecessors `n`
    // times from the last relaxed node lands on a negative cycle.
    let mut v = last.expect("relaxed this round");
    for _ in 0..n {
        match pred.get(v) {
            Some(&e) if e != usize::MAX => v = edges[e].1,
            _ => return Err(Vec::new()),
        }
    }
    let start = v;
    let mut cycle = Vec::new();
    loop {
        let e = pred[v];
        if e == usize::MAX || cycle.len() > n {
            return Err(Vec::new());
        }
        cycle.push(e);
        v = edges[e].1;
        if v == start {
            return Err(cycle);
        }
    }
}

/// Check a linear proof without search (the trusted half: what the
/// dependent kernel's evidence check would run on the certificate):
/// every step's constraint follows from what it cites, re-read from the
/// hypotheses, the goal and the sort axioms, and each cycle sums to a
/// contradiction.
pub fn check_linear_proof(hyps: &[PTerm], proof: &LinearProof, sorts: &Sorts) -> bool {
    let mut disjuncts = Vec::new();
    if !goal_disjuncts(&proof.goal, &mut disjuncts) {
        return false;
    }
    let cited = |w: &DiffWhy| -> Option<DiffReading> {
        match w {
            DiffWhy::Hyp { hyp, conj } => {
                let conjs = pred_conjuncts(hyps.get(*hyp)?);
                Some(read_atom(conjs.get(*conj)?, sorts))
            }
            DiffWhy::Goal(k) => Some(read_negated(disjuncts.get(*k)?, sorts)),
            DiffWhy::Domain(t) => Some(DiffReading::Les(sort_domain(t, sorts))),
            DiffWhy::Case(_) => None,
        }
    };
    #[crate::grows_stack]
    fn go(
        cert: &DiffCert,
        cited: &dyn Fn(&DiffWhy) -> Option<DiffReading>,
        cases: &mut Vec<DiffLe>,
    ) -> bool {
        match cert {
            DiffCert::Cycle(steps) => {
                let justified = steps.iter().all(|s| match &s.why {
                    DiffWhy::Case(d) => cases.get(*d).is_some_and(|c| s.le.follows_from(c)),
                    w => matches!(cited(w), Some(DiffReading::Les(ls)) if ls.iter().any(|l| s.le.follows_from(l))),
                });
                let mut sum: i128 = 0;
                let mut net: Vec<(ITerm, i64)> = Vec::new();
                let mut tally = |t: &Option<ITerm>, d: i64| {
                    if let Some(t) = t {
                        match net.iter_mut().find(|(k, _)| k == t) {
                            Some((_, n)) => *n += d,
                            None => net.push((t.clone(), d)),
                        }
                    }
                };
                for s in steps {
                    tally(&s.le.x, 1);
                    tally(&s.le.y, -1);
                    match sum.checked_add(s.le.c) {
                        Some(v) => sum = v,
                        None => return false,
                    }
                }
                justified && !steps.is_empty() && sum < 0 && net.iter().all(|(_, n)| *n == 0)
            }
            DiffCert::Split { on, lt, gt } => {
                let Some(DiffReading::Ne(a, b)) = cited(on) else {
                    return false;
                };
                for (alt, sub) in [(a, lt), (b, gt)] {
                    cases.push(alt);
                    let ok = go(sub, cited, cases);
                    cases.pop();
                    if !ok {
                        return false;
                    }
                }
                true
            }
            // The linear procedure answers at the top level only.
            DiffCert::Linear(_) => false,
        }
    }
    if let DiffCert::Linear(l) = &proof.cert {
        return check_lin_cert(hyps, &disjuncts, l, sorts);
    }
    go(&proof.cert, &cited, &mut Vec::new())
}

// --------------------------------------------------------------------------
// Linear facts beyond the difference fragment (design/proof-automation.md
// section 5, "three-term facts"). Bellman-Ford above only reads `x - y <=
// c`; a bound such as `di + n <= bytes-len dst` has three terms. This
// procedure reads every comparison as `sum(a * key) <= c` over the same
// opaque keys, eliminates keys by Fourier-Motzkin, and returns positive
// integer multipliers (a Farkas certificate) that `check_lin_cert`
// re-checks by summing. It is sound over the integers and incomplete: it
// refutes the rational relaxation, so a set with a rational solution and
// no integer one (`2 * x == 1`) is not refuted, beyond the rounding each
// single constraint gets when it is read.

/// The most rows elimination may hold at once. Passing it abandons the
/// attempt, which is a refusal of the obligation (the caller then names
/// it as unproved), never a long search: every elimination step is
/// bounded by `LIN_ROWS^2` combinations and there are at most as many
/// steps as keys.
const LIN_ROWS: usize = 256;

/// The deepest disequality split the linear procedure attempts, and how
/// many disequalities it tries at each depth.
const LIN_SPLITS: usize = 2;
const LIN_SPLIT_TRIES: usize = 6;

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn gcd(a: i128, b: i128) -> i128 {
    i128::try_from(gcd_u128(a.unsigned_abs(), b.unsigned_abs())).unwrap_or(1)
}

/// `l - r <= d` as a linear constraint, the left side's coefficients
/// divided by their common factor and the bound rounded down (sound over
/// the integers). `None` when it holds of every value.
fn lin_le(l: &ITerm, r: &ITerm, d: i128, sorts: &Sorts) -> Option<LinLe> {
    let (sl, sr) = (sorts.term(l), sorts.term(r));
    if sl.is_none() && sr.is_none() {
        return None;
    }
    let exact = [sl, sr].into_iter().flatten().any(|s| s.exact());
    let diff = lin_of(l, exact)?.add(lin_of(r, exact)?, -1)?;
    let c = d.checked_sub(diff.c)?;
    let mut terms: Vec<(ITerm, i128)> = diff.terms.into_iter().filter(|(_, a)| *a != 0).collect();
    if terms.is_empty() {
        return (c < 0).then_some(LinLe { terms, c });
    }
    let g = terms.iter().fold(0, |g, (_, a)| gcd(g, *a));
    for (_, a) in terms.iter_mut() {
        *a /= g;
    }
    terms.sort_by_cached_key(|(t, _)| format!("{t:?}"));
    Some(LinLe { terms, c: c.div_euclid(g) })
}

enum LinReading {
    Les(Vec<LinLe>),
    Ne(LinLe, LinLe),
}

fn lin_cmp(op: IdxCmp, l: &ITerm, r: &ITerm, sorts: &Sorts) -> LinReading {
    let les = |v: Vec<Option<LinLe>>| LinReading::Les(v.into_iter().flatten().collect());
    match op {
        IdxCmp::Lt => les(vec![lin_le(l, r, -1, sorts)]),
        IdxCmp::Le => les(vec![lin_le(l, r, 0, sorts)]),
        IdxCmp::Gt => les(vec![lin_le(r, l, -1, sorts)]),
        IdxCmp::Ge => les(vec![lin_le(r, l, 0, sorts)]),
        IdxCmp::Eq => les(vec![lin_le(l, r, 0, sorts), lin_le(r, l, 0, sorts)]),
        IdxCmp::Ne => match (lin_le(l, r, -1, sorts), lin_le(r, l, -1, sorts)) {
            (Some(a), Some(b)) => LinReading::Ne(a, b),
            _ => LinReading::Les(Vec::new()),
        },
    }
}

fn lin_atom(a: &PTerm, sorts: &Sorts) -> LinReading {
    match diff_lit(a) {
        Some((op, l, r)) => lin_cmp(op, &l, &r, sorts),
        None => LinReading::Les(Vec::new()),
    }
}

fn lin_negated(g: &PTerm, sorts: &Sorts) -> LinReading {
    match diff_lit(g) {
        Some((op, l, r)) => lin_cmp(neg_cmp(op), &l, &r, sorts),
        None => LinReading::Les(Vec::new()),
    }
}

/// A key's sort axioms as linear constraints.
fn lin_domain(t: &ITerm, sorts: &Sorts) -> Vec<LinLe> {
    sort_domain(t, sorts)
        .into_iter()
        .map(|d| {
            let mut terms = Vec::new();
            if let Some(x) = d.x {
                terms.push((x, 1));
            }
            if let Some(y) = d.y {
                terms.push((y, -1));
            }
            if terms.len() > 1 {
                terms.sort_by_cached_key(|(t, _)| format!("{t:?}"));
            }
            LinLe { terms, c: d.c }
        })
        .collect()
}

/// The linear procedure over the hypotheses and the goal clause's
/// disjuncts: the constraints connected to the goal's keys, refuted with
/// up to `LIN_SPLITS` disequality splits.
fn lin_prove(hyps: &[PTerm], disjuncts: &[PTerm], sorts: &Sorts) -> Option<LinCert> {
    let mut steps: Vec<LinStep> = Vec::new();
    let mut diseqs: Vec<(DiffWhy, LinLe, LinLe)> = Vec::new();
    let add = |r: LinReading, why: DiffWhy, steps: &mut Vec<LinStep>, diseqs: &mut Vec<(DiffWhy, LinLe, LinLe)>| match r {
        LinReading::Les(ls) => steps.extend(ls.into_iter().map(|le| LinStep { le, why: why.clone() })),
        LinReading::Ne(a, b) => diseqs.push((why, a, b)),
    };
    for (k, g) in disjuncts.iter().enumerate() {
        add(lin_negated(g, sorts), DiffWhy::Goal(k), &mut steps, &mut diseqs);
    }
    let goal_rows = steps.len();
    let goal_diseqs = diseqs.len();
    for (i, h) in hyps.iter().enumerate().rev() {
        if hyps[i + 1..].iter().any(|later| later == h) {
            continue;
        }
        for (j, a) in pred_conjuncts(h).iter().enumerate() {
            add(lin_atom(a, sorts), DiffWhy::Hyp { hyp: i, conj: j }, &mut steps, &mut diseqs);
        }
    }
    // Only the constraints that share keys with the goal, transitively,
    // can take part in its refutation.
    let mut keys: Vec<ITerm> = Vec::new();
    for s in &steps[..goal_rows] {
        for (t, _) in &s.le.terms {
            if !keys.contains(t) {
                keys.push(t.clone());
            }
        }
    }
    // Negating equality produces a disequality, not an ordinary row.
    // Its keys must seed the dependency closure too; otherwise all the
    // facts needed for a three-variable equality are silently discarded.
    for (_, a, _) in &diseqs[..goal_diseqs] {
        for (t, _) in &a.terms { if !keys.contains(t) { keys.push(t.clone()); } }
    }
    let touches = |le: &LinLe, keys: &[ITerm]| {
        le.terms.iter().any(|(t, _)| {
            keys.contains(t)
                || matches!(
                    t,
                    ITerm::App(f, args)
                        if args.len() == 1
                            && matches!(&**f, ITerm::Fn(h) if h == EXACT_INT_INDEX)
                            && keys.contains(&args[0])
                )
        })
    };
    let mut used = vec![false; steps.len()];
    let mut used_ne = vec![false; diseqs.len()];
    loop {
        let mut grew = false;
        let mut ki = 0;
        while ki < keys.len() {
            if let ITerm::App(f, args) = &keys[ki] {
                if args.len() == 1 && matches!(&**f, ITerm::Fn(h) if h == EXACT_INT_INDEX) {
                    let inner = args[0].clone();
                    if !keys.contains(&inner) {
                        keys.push(inner);
                        grew = true;
                    }
                }
            }
            ki += 1;
        }
        for (i, s) in steps.iter().enumerate() {
            if !used[i] && (i < goal_rows || touches(&s.le, &keys)) {
                used[i] = true;
                grew = true;
                for (t, _) in &s.le.terms {
                    if !keys.contains(t) {
                        keys.push(t.clone());
                    }
                }
            }
        }
        for (i, (_, a, _)) in diseqs.iter().enumerate() {
            if !used_ne[i] && (i < goal_diseqs || touches(a, &keys)) {
                used_ne[i] = true;
                grew = true;
                for (t, _) in &a.terms {
                    if !keys.contains(t) {
                        keys.push(t.clone());
                    }
                }
            }
        }
        if !grew {
            break;
        }
    }
    let mut rows: Vec<LinStep> =
        steps.into_iter().zip(used).filter(|(_, u)| *u).map(|(s, _)| s).collect();
    for k in &keys {
        for le in lin_domain(k, sorts) {
            rows.push(LinStep { le, why: DiffWhy::Domain(k.clone()) });
        }
    }
    if rows.len() > LIN_ROWS * 4 {
        return None;
    }
    let diseqs: Vec<(DiffWhy, LinLe, LinLe)> =
        diseqs.into_iter().zip(used_ne).filter(|(_, u)| *u).map(|(d, _)| d).collect();
    lin_refute(&mut rows, &diseqs, 0)
}

#[crate::grows_stack]
fn lin_refute(rows: &mut Vec<LinStep>, diseqs: &[(DiffWhy, LinLe, LinLe)], depth: usize) -> Option<LinCert> {
    if let Some(m) = fourier_motzkin(rows) {
        let mut cert: Vec<(i128, LinStep)> = Vec::new();
        for (i, k) in m {
            cert.push((k, rows[i].clone()));
        }
        return Some(LinCert::Farkas(cert));
    }
    if depth >= LIN_SPLITS {
        return None;
    }
    for k in 0..diseqs.len().min(LIN_SPLIT_TRIES) {
        let (on, lt, gt) = diseqs[k].clone();
        let rest: Vec<(DiffWhy, LinLe, LinLe)> =
            diseqs.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, d)| d.clone()).collect();
        let side = |le: LinLe, rows: &mut Vec<LinStep>| {
            rows.push(LinStep { le, why: DiffWhy::Case(depth) });
            let c = lin_refute(rows, &rest, depth + 1);
            rows.pop();
            c
        };
        let Some(l) = side(lt, rows) else { continue };
        let Some(g) = side(gt, rows) else { continue };
        return Some(LinCert::Split { on, lt: Box::new(l), gt: Box::new(g) });
    }
    None
}

/// Fourier-Motzkin elimination over `rows`: the multipliers (row index,
/// positive integer) of a combination that cancels every key and leaves
/// a negative bound, or `None` when the rows are rationally feasible, a
/// coefficient overflows, or the row cap is passed.
fn fourier_motzkin(rows: &[LinStep]) -> Option<Vec<(usize, i128)>> {
    struct FmRow {
        /// Sorted strictly ascending by variable ID; all coefficients non-zero.
        terms: Vec<(usize, i128)>,
        c: i128,
        /// Sorted strictly ascending by original row index; all weights > 0.
        deriv: Vec<(usize, i128)>,
    }

    enum InsertOutcome {
        Ok,
        Contradiction(Vec<(usize, i128)>),
        LimitExceeded,
    }

    fn normalize_row(terms: &mut [(usize, i128)], c: &mut i128, deriv: &mut [(usize, i128)]) {
        let g = terms
            .iter()
            .map(|(_, a)| a.unsigned_abs())
            .chain(deriv.iter().map(|(_, m)| m.unsigned_abs()))
            .chain(std::iter::once(c.unsigned_abs()))
            .fold(0u128, gcd_u128);
        if g > 1 {
            if let Ok(g_i) = i128::try_from(g) {
                for (_, a) in terms.iter_mut() {
                    *a /= g_i;
                }
                *c /= g_i;
                for (_, m) in deriv.iter_mut() {
                    *m /= g_i;
                }
            }
        }
    }

    fn merge_scaled(
        a: &[(usize, i128)],
        ma: i128,
        b: &[(usize, i128)],
        mb: i128,
    ) -> Option<Vec<(usize, i128)>> {
        let mut out = Vec::with_capacity(a.len() + b.len());
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            match a[i].0.cmp(&b[j].0) {
                std::cmp::Ordering::Less => {
                    let v = a[i].1.checked_mul(ma)?;
                    if v != 0 {
                        out.push((a[i].0, v));
                    }
                    i += 1;
                }
                std::cmp::Ordering::Greater => {
                    let v = b[j].1.checked_mul(mb)?;
                    if v != 0 {
                        out.push((b[j].0, v));
                    }
                    j += 1;
                }
                std::cmp::Ordering::Equal => {
                    let va = a[i].1.checked_mul(ma)?;
                    let vb = b[j].1.checked_mul(mb)?;
                    let sum = va.checked_add(vb)?;
                    if sum != 0 {
                        out.push((a[i].0, sum));
                    }
                    i += 1;
                    j += 1;
                }
            }
        }
        for &(k, v) in &a[i..] {
            let sv = v.checked_mul(ma)?;
            if sv != 0 {
                out.push((k, sv));
            }
        }
        for &(k, v) in &b[j..] {
            let sv = v.checked_mul(mb)?;
            if sv != 0 {
                out.push((k, sv));
            }
        }
        Some(out)
    }

    struct RowSet {
        rows: Vec<FmRow>,
        /// Canonical positive-leading primitive direction -> `(pos_slot, neg_slot)`,
        /// where each slot stores `(row_index, terms_gcd)` of the tightest row in that direction.
        dirs: HashMap<Vec<(usize, i128)>, (Option<(usize, i128)>, Option<(usize, i128)>)>,
        limit: usize,
    }

    impl RowSet {
        #[crate::grows_stack]
        fn new(limit: usize) -> Self {
            Self { rows: Vec::new(), dirs: HashMap::new(), limit }
        }

        fn insert(&mut self, mut row: FmRow) -> InsertOutcome {
            // Immediate contradiction short-circuit and tautology dropping.
            if row.terms.is_empty() {
                if row.c < 0 {
                    normalize_row(&mut row.terms, &mut row.c, &mut row.deriv);
                    return InsertOutcome::Contradiction(row.deriv);
                }
                return InsertOutcome::Ok;
            }
            let g_u = row.terms.iter().fold(0u128, |g, (_, a)| gcd_u128(g, a.unsigned_abs()));
            let Ok(g_terms) = i128::try_from(g_u) else {
                if self.rows.len() >= self.limit {
                    return InsertOutcome::LimitExceeded;
                }
                self.rows.push(row);
                return InsertOutcome::Ok;
            };
            let neg = row.terms[0].1 < 0;
            let mut dir = Vec::with_capacity(row.terms.len());
            let mut dir_ok = true;
            for &(v, a) in &row.terms {
                let q = a / g_terms;
                let dq = if neg {
                    match q.checked_neg() {
                        Some(x) => x,
                        None => {
                            dir_ok = false;
                            break;
                        }
                    }
                } else {
                    q
                };
                dir.push((v, dq));
            }
            if !dir_ok {
                if self.rows.len() >= self.limit {
                    return InsertOutcome::LimitExceeded;
                }
                self.rows.push(row);
                return InsertOutcome::Ok;
            }
            let entry = self.dirs.entry(dir).or_insert((None, None));
            // Check opposite direction for an immediate multi-term contradiction:
            // `g_terms * (dir . x) <= c` and `-g_opp * (dir . x) <= c_opp`.
            let opp_slot = if neg { entry.0 } else { entry.1 };
            if let Some((opp_idx, g_opp)) = opp_slot {
                let opp = &self.rows[opp_idx];
                let d = gcd_u128(g_terms.unsigned_abs(), g_opp.unsigned_abs()) as i128;
                let m_new = g_opp / d;
                let m_opp = g_terms / d;
                let c_sum = row
                    .c
                    .checked_mul(m_new)
                    .and_then(|x| opp.c.checked_mul(m_opp).and_then(|y| x.checked_add(y)));
                if let Some(mut c_total) = c_sum {
                    if c_total < 0 {
                        if let Some(mut deriv) = merge_scaled(&row.deriv, m_new, &opp.deriv, m_opp) {
                            normalize_row(&mut [], &mut c_total, &mut deriv);
                            return InsertOutcome::Contradiction(deriv);
                        }
                    }
                }
            }
            // Proportional / duplicate subsumption in the same direction:
            // keep only the single tightest bound (and smallest gcd on ties),
            // never altering a kept row's original terms, constant, or weights.
            let same_slot = if neg { &mut entry.1 } else { &mut entry.0 };
            if let Some((old_idx, g_old)) = *same_slot {
                let old_c = self.rows[old_idx].c;
                if let (Some(lhs), Some(rhs)) = (row.c.checked_mul(g_old), old_c.checked_mul(g_terms)) {
                    if lhs < rhs || (lhs == rhs && g_terms < g_old) {
                        self.rows[old_idx] = row;
                        *same_slot = Some((old_idx, g_terms));
                    }
                    return InsertOutcome::Ok;
                }
                // Overflow during rational comparison: conservatively keep both.
                if self.rows.len() >= self.limit {
                    return InsertOutcome::LimitExceeded;
                }
                self.rows.push(row);
                return InsertOutcome::Ok;
            }
            if self.rows.len() >= self.limit {
                return InsertOutcome::LimitExceeded;
            }
            let idx = self.rows.len();
            self.rows.push(row);
            *same_slot = Some((idx, g_terms));
            InsertOutcome::Ok
        }
    }

    // Intern all distinct variable keys once so inner-loop operations work on
    // sorted `Vec<(usize, i128)>` without cloning or formatting `ITerm`s.
    let mut var_table: Vec<&ITerm> = Vec::new();
    let mut init_set = RowSet::new(usize::MAX);
    for (i, step) in rows.iter().enumerate() {
        let mut terms: Vec<(usize, i128)> = Vec::with_capacity(step.le.terms.len());
        for (t, a) in &step.le.terms {
            if *a == 0 {
                continue;
            }
            let id = if let Some(pos) = var_table.iter().position(|existing| *existing == t) {
                pos
            } else {
                let pos = var_table.len();
                var_table.push(t);
                pos
            };
            terms.push((id, *a));
        }
        terms.sort_unstable_by_key(|&(v, _)| v);
        // Coalesce any duplicate keys that might appear in manually constructed rows.
        let mut coalesced: Vec<(usize, i128)> = Vec::with_capacity(terms.len());
        for (v, a) in terms {
            if let Some(last) = coalesced.last_mut() {
                if last.0 == v {
                    last.1 = last.1.checked_add(a)?;
                    continue;
                }
            }
            coalesced.push((v, a));
        }
        coalesced.retain(|&(_, a)| a != 0);
        let row = FmRow { terms: coalesced, c: step.le.c, deriv: vec![(i, 1)] };
        match init_set.insert(row) {
            InsertOutcome::Ok => {}
            InsertOutcome::Contradiction(deriv) => return Some(deriv),
            InsertOutcome::LimitExceeded => return None,
        }
    }

    let num_vars = var_table.len();
    let mut cur = init_set.rows;
    let mut pos_count = vec![0usize; num_vars];
    let mut neg_count = vec![0usize; num_vars];

    // Cascading pure-variable elimination: any variable appearing with only
    // positive or only negative coefficients can never be cancelled by a
    // positive Farkas combination, so all rows mentioning it drop for free.
    let eliminate_pure_vars = |cur: &mut Vec<FmRow>, pos_count: &mut [usize], neg_count: &mut [usize]| {
        loop {
            pos_count.fill(0);
            neg_count.fill(0);
            for r in cur.iter() {
                for &(v, a) in &r.terms {
                    if a > 0 {
                        pos_count[v] += 1;
                    } else if a < 0 {
                        neg_count[v] += 1;
                    }
                }
            }
            let has_pure = (0..num_vars).any(|v| (pos_count[v] > 0) ^ (neg_count[v] > 0));
            if !has_pure {
                break;
            }
            cur.retain(|r| r.terms.iter().all(|&(v, _)| pos_count[v] > 0 && neg_count[v] > 0));
            if cur.is_empty() {
                pos_count.fill(0);
                neg_count.fill(0);
                break;
            }
        }
    };

    eliminate_pure_vars(&mut cur, &mut pos_count, &mut neg_count);
    if cur.len() > LIN_ROWS {
        return None;
    }

    loop {
        if cur.is_empty() {
            return None;
        }
        // Pick the non-pure variable minimizing net row growth `pos * neg - (pos + neg)`
        // (equivalently `zero + pos * neg`), breaking ties by fewest pairings `pos * neg`.
        let best_var = (0..num_vars)
            .filter(|&v| pos_count[v] > 0 && neg_count[v] > 0)
            .min_by_key(|&v| {
                let prod = pos_count[v] * neg_count[v];
                let net = prod as isize - (pos_count[v] + neg_count[v]) as isize;
                (net, prod)
            })?;

        let mut next_set = RowSet::new(LIN_ROWS);
        let mut pos: Vec<(i128, FmRow)> = Vec::with_capacity(pos_count[best_var]);
        let mut neg: Vec<(i128, FmRow)> = Vec::with_capacity(neg_count[best_var]);
        for r in cur {
            match r.terms.binary_search_by_key(&best_var, |&(v, _)| v) {
                Ok(idx) => {
                    let a = r.terms[idx].1;
                    if a > 0 {
                        pos.push((a, r));
                    } else {
                        neg.push((a, r));
                    }
                }
                Err(_) => match next_set.insert(r) {
                    InsertOutcome::Ok => {}
                    InsertOutcome::Contradiction(deriv) => return Some(deriv),
                    InsertOutcome::LimitExceeded => return None,
                },
            }
        }

        for (ap, p) in &pos {
            for (an_neg, n) in &neg {
                let Some(an) = an_neg.checked_neg() else {
                    continue;
                };
                // GCD-scaled pairing (`lcm` multipliers): multiply p by `an / g` and n by `ap / g`.
                let g_pair = gcd_u128(ap.unsigned_abs(), an.unsigned_abs()) as i128;
                let mp = an / g_pair;
                let mn = *ap / g_pair;
                let Some(mut c) = p
                    .c
                    .checked_mul(mp)
                    .and_then(|x| n.c.checked_mul(mn).and_then(|y| x.checked_add(y)))
                else {
                    continue;
                };
                let Some(mut terms) = merge_scaled(&p.terms, mp, &n.terms, mn) else {
                    continue;
                };
                let Some(mut deriv) = merge_scaled(&p.deriv, mp, &n.deriv, mn) else {
                    continue;
                };
                normalize_row(&mut terms, &mut c, &mut deriv);
                match next_set.insert(FmRow { terms, c, deriv }) {
                    InsertOutcome::Ok => {}
                    InsertOutcome::Contradiction(deriv) => return Some(deriv),
                    InsertOutcome::LimitExceeded => return None,
                }
            }
        }

        cur = next_set.rows;
        eliminate_pure_vars(&mut cur, &mut pos_count, &mut neg_count);
    }
}

/// Check a linear certificate without search: every cited constraint
/// follows from its source re-read, every multiplier is positive, and the
/// weighted sum cancels every key and bounds zero by a negative number.
fn check_lin_cert(hyps: &[PTerm], disjuncts: &[PTerm], cert: &LinCert, sorts: &Sorts) -> bool {
    let cited = |w: &DiffWhy| -> Option<LinReading> {
        match w {
            DiffWhy::Hyp { hyp, conj } => {
                let conjs = pred_conjuncts(hyps.get(*hyp)?);
                Some(lin_atom(conjs.get(*conj)?, sorts))
            }
            DiffWhy::Goal(k) => Some(lin_negated(disjuncts.get(*k)?, sorts)),
            DiffWhy::Domain(t) => Some(LinReading::Les(lin_domain(t, sorts))),
            DiffWhy::Case(_) => None,
        }
    };
    #[crate::grows_stack]
    fn go(cert: &LinCert, cited: &dyn Fn(&DiffWhy) -> Option<LinReading>, cases: &mut Vec<LinLe>) -> bool {
        match cert {
            LinCert::Farkas(steps) => {
                let justified = steps.iter().all(|(k, s)| {
                    *k > 0
                        && match &s.why {
                            DiffWhy::Case(d) => cases.get(*d).is_some_and(|c| s.le.follows_from(c)),
                            w => matches!(cited(w), Some(LinReading::Les(ls)) if ls.iter().any(|l| s.le.follows_from(l))),
                        }
                });
                let mut sum: i128 = 0;
                let mut net: Vec<(ITerm, i128)> = Vec::new();
                for (k, s) in steps {
                    for (t, a) in &s.le.terms {
                        let Some(v) = a.checked_mul(*k) else { return false };
                        match net.iter_mut().find(|(j, _)| j == t) {
                            Some((_, b)) => match b.checked_add(v) {
                                Some(x) => *b = x,
                                None => return false,
                            },
                            None => net.push((t.clone(), v)),
                        }
                    }
                    match s.le.c.checked_mul(*k).and_then(|v| sum.checked_add(v)) {
                        Some(v) => sum = v,
                        None => return false,
                    }
                }
                justified && !steps.is_empty() && sum < 0 && net.iter().all(|(_, n)| *n == 0)
            }
            LinCert::Split { on, lt, gt } => {
                let Some(LinReading::Ne(a, b)) = cited(on) else {
                    return false;
                };
                for (alt, sub) in [(a, lt), (b, gt)] {
                    cases.push(alt);
                    let ok = go(sub, cited, cases);
                    cases.pop();
                    if !ok {
                        return false;
                    }
                }
                true
            }
        }
    }
    go(cert, &cited, &mut Vec::new())
}

impl PTerm {
    #[crate::grows_stack]
    pub fn has_declaration_pending(&self) -> bool {
        match self {
            Self::Eq(left, right) | Self::Cmp(_, left, right) => left.has_declaration_pending() || right.has_declaration_pending(),
            Self::Bisim(ty, left, right) => ty.has_declaration_pending() || left.has_declaration_pending() || right.has_declaration_pending(),
            Self::Pred(_, argument) => argument.has_declaration_pending(),
            Self::Not(body) => body.has_declaration_pending(),
            Self::And(left, right) | Self::Or(left, right) | Self::Implies(left, right) | Self::Iff(left, right) => {
                left.has_declaration_pending() || right.has_declaration_pending()
            }
            Self::Forall(_, ty, body) | Self::Exists(_, ty, body) => {
                ty.has_declaration_pending() || body.has_declaration_pending()
            }
            Self::App(_, args) => args.iter().any(|a| a.has_declaration_pending()),
            _ => false,
        }
    }
    #[crate::grows_stack]
    pub fn visit_types(&self, visit: &mut impl FnMut(&Ty)) {
        match self {
            PTerm::Cmp(_, a, b) | PTerm::Eq(a, b) => { a.visit_types(visit); b.visit_types(visit); }
            PTerm::Bisim(ty, a, b) => { visit(ty); a.visit_types(visit); b.visit_types(visit); }
            PTerm::Not(prop) => prop.visit_types(visit),
            PTerm::And(a, b) | PTerm::Or(a, b) | PTerm::Implies(a, b) | PTerm::Iff(a, b) => {
                a.visit_types(visit);
                b.visit_types(visit);
            }
            PTerm::Forall(_, ty, body) | PTerm::Exists(_, ty, body) => {
                visit(ty);
                body.visit_types(visit);
            }
            PTerm::App(_, args) => {
                for a in args {
                    a.visit_types(visit);
                }
            }
            PTerm::Pred(_, term) => term.visit_types(visit),
            PTerm::Lit(_) | PTerm::Var(_) | PTerm::MVar(_) => {}
        }
    }

    #[crate::grows_stack]
    pub fn map_types(&self, map: &mut impl FnMut(&Ty) -> Ty) -> Self {
        match self {
            PTerm::Cmp(op, a, b) => PTerm::Cmp(*op, Box::new(a.map_types(map)), Box::new(b.map_types(map))),
            PTerm::Eq(a, b) => PTerm::Eq(Box::new(a.map_types(map)), Box::new(b.map_types(map))),
            PTerm::Bisim(ty, a, b) => PTerm::Bisim(Box::new(map(ty)), Box::new(a.map_types(map)), Box::new(b.map_types(map))),
            PTerm::Not(prop) => PTerm::Not(Box::new(prop.map_types(map))),
            PTerm::And(a, b) => PTerm::And(Box::new(a.map_types(map)), Box::new(b.map_types(map))),
            PTerm::Or(a, b) => PTerm::Or(Box::new(a.map_types(map)), Box::new(b.map_types(map))),
            PTerm::Implies(a, b) => PTerm::Implies(Box::new(a.map_types(map)), Box::new(b.map_types(map))),
            PTerm::Iff(a, b) => PTerm::Iff(Box::new(a.map_types(map)), Box::new(b.map_types(map))),
            PTerm::Forall(x, ty, body) => PTerm::Forall(x.clone(), Box::new(map(ty)), Box::new(body.map_types(map))),
            PTerm::Exists(x, ty, body) => PTerm::Exists(x.clone(), Box::new(map(ty)), Box::new(body.map_types(map))),
            PTerm::App(name, args) => PTerm::App(name.clone(), args.iter().map(|a| a.map_types(map)).collect()),
            PTerm::Pred(pred, term) => PTerm::Pred(*pred, Box::new(term.map_types(map))),
            _ => self.clone(),
        }
    }

    #[crate::grows_stack]
    pub fn free_vars(&self, out: &mut Vec<String>) {
        match self {
            PTerm::Cmp(_, a, b) => {
                a.free_vars(out);
                b.free_vars(out);
            }
            PTerm::Eq(a, b) => {
                a.free_vars(out);
                b.free_vars(out);
            }
            PTerm::Bisim(ty, a, b) => {
                ty.free_index_vars(out);
                a.free_vars(out);
                b.free_vars(out);
            }
            PTerm::Not(p) => p.free_vars(out),
            PTerm::And(a, b) | PTerm::Or(a, b) | PTerm::Implies(a, b) | PTerm::Iff(a, b) => {
                a.free_vars(out);
                b.free_vars(out);
            }
            PTerm::Forall(x, ty, body) | PTerm::Exists(x, ty, body) => {
                ty.free_index_vars(out);
                let mut inner = Vec::new();
                body.free_vars(&mut inner);
                for v in inner {
                    if v != *x && !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
            PTerm::App(_, args) => {
                for a in args {
                    a.free_vars(out);
                }
            }
            PTerm::Pred(_, a) => {
                a.free_vars(out);
            }
            PTerm::Var(n) => {
                if !out.contains(n) {
                    out.push(n.clone());
                }
            }
            PTerm::Lit(_) | PTerm::MVar(_) => {}
        }
    }

    pub fn mentions(&self, name: &str) -> bool {
        let mut out = Vec::new();
        self.free_vars(&mut out);
        out.iter().any(|v| v == name)
    }

    /// Free index metavariables in the proposition's operands. Proposition
    /// metavariables have a separate namespace and are not index variables.
    #[crate::grows_stack]
    pub fn free_mvars(&self, out: &mut Vec<usize>) {
        match self {
            PTerm::Lit(_) | PTerm::MVar(_) | PTerm::Var(_) => {}
            PTerm::Cmp(_, a, b) | PTerm::Eq(a, b) => {
                a.free_mvars(out);
                b.free_mvars(out);
            }
            PTerm::Bisim(ty, a, b) => {
                ty.free_idx_metas(out);
                a.free_mvars(out);
                b.free_mvars(out);
            }
            PTerm::Not(p) => p.free_mvars(out),
            PTerm::And(a, b) | PTerm::Or(a, b) | PTerm::Implies(a, b) | PTerm::Iff(a, b) => {
                a.free_mvars(out);
                b.free_mvars(out);
            }
            PTerm::Forall(_, ty, body) | PTerm::Exists(_, ty, body) => {
                ty.free_idx_metas(out);
                body.free_mvars(out);
            }
            PTerm::App(_, args) => {
                for a in args {
                    a.free_mvars(out);
                }
            }
            PTerm::Pred(_, a) => a.free_mvars(out),
        }
    }

    #[crate::grows_stack]
    pub fn collect_idx_prop_metas(&self, idx_out: &mut Vec<usize>, prop_out: &mut Vec<usize>) {
        match self {
            PTerm::MVar(m) => {
                if !prop_out.contains(m) {
                    prop_out.push(*m);
                }
            }
            PTerm::Lit(_) | PTerm::Var(_) => {}
            PTerm::Cmp(_, a, b) | PTerm::Eq(a, b) => {
                a.collect_idx_prop_metas(idx_out, prop_out);
                b.collect_idx_prop_metas(idx_out, prop_out);
            }
            PTerm::Bisim(ty, a, b) => {
                ty.collect_idx_prop_metas(idx_out, prop_out);
                a.collect_idx_prop_metas(idx_out, prop_out);
                b.collect_idx_prop_metas(idx_out, prop_out);
            }
            PTerm::Not(p) => p.collect_idx_prop_metas(idx_out, prop_out),
            PTerm::And(a, b) | PTerm::Or(a, b) | PTerm::Implies(a, b) | PTerm::Iff(a, b) => {
                a.collect_idx_prop_metas(idx_out, prop_out);
                b.collect_idx_prop_metas(idx_out, prop_out);
            }
            PTerm::Forall(_, ty, body) | PTerm::Exists(_, ty, body) => {
                ty.collect_idx_prop_metas(idx_out, prop_out);
                body.collect_idx_prop_metas(idx_out, prop_out);
            }
            PTerm::App(_, args) => {
                for a in args {
                    a.collect_idx_prop_metas(idx_out, prop_out);
                }
            }
            PTerm::Pred(_, a) => a.collect_idx_prop_metas(idx_out, prop_out),
        }
    }

    #[crate::grows_stack]
    pub fn subst(&self, name: &str, by: &ITerm) -> PTerm {
        self.substitute(IndexSubstitution::Value(name, by))
    }

    pub fn subst_evidence(&self, bindings: &HashMap<IndexEvidence, ITerm>) -> PTerm {
        self.substitute(IndexSubstitution::Evidence(bindings))
    }

    pub fn subst_local_values(&self, bindings: &HashMap<crate::core::LocalId, ITerm>) -> PTerm {
        self.substitute(IndexSubstitution::LocalValues(bindings))
    }

    #[crate::grows_stack]
    pub fn local_values(&self, out: &mut Vec<crate::core::LocalId>) {
        match self {
            Self::Cmp(_, left, right) | Self::Eq(left, right) => { left.local_values(out); right.local_values(out); }
            Self::Bisim(ty, left, right) => { ty.local_values(out); left.local_values(out); right.local_values(out); }
            Self::Not(body) => body.local_values(out),
            Self::And(left, right) | Self::Or(left, right) | Self::Implies(left, right) | Self::Iff(left, right) => {
                left.local_values(out);
                right.local_values(out);
            }
            Self::Forall(_, ty, body) | Self::Exists(_, ty, body) => {
                ty.local_values(out);
                body.local_values(out);
            }
            Self::App(_, args) => {
                for a in args {
                    a.local_values(out);
                }
            }
            Self::Pred(_, value) => value.local_values(out),
            Self::Lit(_) | Self::Var(_) | Self::MVar(_) => {}
        }
    }

    #[crate::grows_stack]
    fn substitute(&self, substitution: IndexSubstitution<'_>) -> PTerm {
        match self {
            PTerm::Cmp(op, a, b) => PTerm::Cmp(
                *op,
                Box::new(a.substitute(substitution)),
                Box::new(b.substitute(substitution)),
            ),
            PTerm::Eq(a, b) => {
                PTerm::Eq(Box::new(a.substitute(substitution)), Box::new(b.substitute(substitution)))
            }
            PTerm::Bisim(ty, a, b) => PTerm::Bisim(
                Box::new(ty.substitute_index(substitution)),
                Box::new(a.substitute(substitution)),
                Box::new(b.substitute(substitution)),
            ),
            PTerm::Not(p) => PTerm::Not(Box::new(p.substitute(substitution))),
            PTerm::And(a, b) => PTerm::And(
                Box::new(a.substitute(substitution)),
                Box::new(b.substitute(substitution)),
            ),
            PTerm::Or(a, b) => PTerm::Or(
                Box::new(a.substitute(substitution)),
                Box::new(b.substitute(substitution)),
            ),
            PTerm::Implies(a, b) => PTerm::Implies(
                Box::new(a.substitute(substitution)),
                Box::new(b.substitute(substitution)),
            ),
            PTerm::Iff(a, b) => PTerm::Iff(
                Box::new(a.substitute(substitution)),
                Box::new(b.substitute(substitution)),
            ),
            PTerm::Forall(x, ty, body) => {
                let new_ty = Box::new(ty.substitute_index(substitution));
                match substitution {
                    IndexSubstitution::Value(name, _) if name == x => {
                        PTerm::Forall(x.clone(), new_ty, body.clone())
                    }
                    IndexSubstitution::Value(_, by) if by.mentions(x) => {
                        let mut fresh = format!("{x}$");
                        while body.mentions(&fresh) || by.mentions(&fresh) {
                            fresh.push('$');
                        }
                        let renamed = body.subst(x, &ITerm::Var(fresh.clone().into()));
                        PTerm::Forall(fresh, new_ty, Box::new(renamed.substitute(substitution)))
                    }
                    _ => PTerm::Forall(x.clone(), new_ty, Box::new(body.substitute(substitution))),
                }
            }
            PTerm::Exists(x, ty, body) => {
                let new_ty = Box::new(ty.substitute_index(substitution));
                match substitution {
                    IndexSubstitution::Value(name, _) if name == x => {
                        PTerm::Exists(x.clone(), new_ty, body.clone())
                    }
                    IndexSubstitution::Value(_, by) if by.mentions(x) => {
                        let mut fresh = format!("{x}$");
                        while body.mentions(&fresh) || by.mentions(&fresh) {
                            fresh.push('$');
                        }
                        let renamed = body.subst(x, &ITerm::Var(fresh.clone().into()));
                        PTerm::Exists(fresh, new_ty, Box::new(renamed.substitute(substitution)))
                    }
                    _ => PTerm::Exists(x.clone(), new_ty, Box::new(body.substitute(substitution))),
                }
            }
            PTerm::App(name, args) => PTerm::App(
                name.clone(),
                args.iter().map(|a| a.substitute(substitution)).collect(),
            ),
            PTerm::Pred(pf, a) => PTerm::Pred(*pf, Box::new(a.substitute(substitution))),
            PTerm::Lit(_) | PTerm::Var(_) | PTerm::MVar(_) => self.clone(),
        }
    }

    #[crate::grows_stack]
    pub fn normalize(&self) -> PTerm {
        match self {
            PTerm::Cmp(op, a, b) => PTerm::Cmp(
                *op,
                Box::new(a.normalize()),
                Box::new(b.normalize()),
            ),
            PTerm::Eq(a, b) => PTerm::Eq(Box::new(a.normalize()), Box::new(b.normalize())),
            PTerm::Bisim(ty, a, b) => PTerm::Bisim(ty.clone(), Box::new(a.normalize()), Box::new(b.normalize())),
            PTerm::Not(p) => PTerm::Not(Box::new(p.normalize())),
            PTerm::And(a, b) => PTerm::And(Box::new(a.normalize()), Box::new(b.normalize())),
            PTerm::Or(a, b) => PTerm::Or(Box::new(a.normalize()), Box::new(b.normalize())),
            PTerm::Implies(a, b) => PTerm::Implies(Box::new(a.normalize()), Box::new(b.normalize())),
            PTerm::Iff(a, b) => PTerm::Iff(Box::new(a.normalize()), Box::new(b.normalize())),
            PTerm::Forall(x, ty, body) => PTerm::Forall(x.clone(), ty.clone(), Box::new(body.normalize())),
            PTerm::Exists(x, ty, body) => PTerm::Exists(x.clone(), ty.clone(), Box::new(body.normalize())),
            PTerm::App(name, args) => PTerm::App(name.clone(), args.iter().map(|a| a.normalize()).collect()),
            PTerm::Pred(pf, a) => PTerm::Pred(*pf, Box::new(a.normalize())),
            other => other.clone(),
        }
    }

    #[crate::grows_stack]
    pub fn eq(&self, other: &PTerm) -> bool {
        match (self.normalize(), other.normalize()) {
            (PTerm::Cmp(op, a, b), PTerm::Cmp(op2, c, d)) => {
                op == op2 && (*a).eq(&*c) && (*b).eq(&*d)
            }
            (PTerm::Eq(a, b), PTerm::Eq(c, d))
            | (PTerm::Eq(a, b), PTerm::Cmp(IdxCmp::Eq, c, d))
            | (PTerm::Cmp(IdxCmp::Eq, a, b), PTerm::Eq(c, d)) => (*a).eq(&*c) && (*b).eq(&*d),
            (PTerm::Bisim(t1, a, b), PTerm::Bisim(t2, c, d)) => {
                ty_eq(&t1, &t2) && (*a).eq(&*c) && (*b).eq(&*d)
            }
            (PTerm::Not(a), PTerm::Not(b)) => (*a).eq(&*b),
            (PTerm::And(a, b), PTerm::And(c, d))
            | (PTerm::Or(a, b), PTerm::Or(c, d))
            | (PTerm::Implies(a, b), PTerm::Implies(c, d))
            | (PTerm::Iff(a, b), PTerm::Iff(c, d)) => {
                (*a).eq(&*c) && (*b).eq(&*d)
            }
            (PTerm::Forall(x1, t1, b1), PTerm::Forall(x2, t2, b2))
            | (PTerm::Exists(x1, t1, b1), PTerm::Exists(x2, t2, b2)) => {
                if !ty_eq(&t1, &t2) {
                    return false;
                }
                let mut name = "$q".to_string();
                while b1.mentions(&name) || b2.mentions(&name) || name == x1 || name == x2 {
                    name.push('$');
                }
                let fresh = ITerm::Var(name.into());
                b1.subst(&x1, &fresh).eq(&b2.subst(&x2, &fresh))
            }
            (PTerm::App(f1, a1), PTerm::App(f2, a2)) => {
                f1 == f2 && a1.len() == a2.len() && a1.iter().zip(a2.iter()).all(|(x, y)| x.eq(y))
            }
            (PTerm::Pred(pf, a), PTerm::Pred(pf2, b)) => pf == pf2 && (*a).eq(&*b),
            (PTerm::Lit(x), PTerm::Lit(y)) => x == y,
            (PTerm::Var(x), PTerm::Var(y)) => x == y,
            (PTerm::MVar(x), PTerm::MVar(y)) => x == y,
            _ => false,
        }
    }
}

impl fmt::Display for PTerm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.spell(f, Spelling::Identity)
    }
}

impl Spell for PTerm {
    fn spell(&self, f: &mut fmt::Formatter<'_>, s: Spelling<'_>) -> fmt::Result {
        match self {
            PTerm::Cmp(op, a, b) => write!(f, "{} {op} {}", s.of(a), s.of(b)),
            PTerm::Eq(a, b) => write!(f, "Eq {} {}", s.of(a), s.of(b)),
            PTerm::Bisim(_, a, b) => write!(f, "Bisim {} {}", s.of(a), s.of(b)),
            PTerm::Not(p) => write!(f, "Not ({})", s.of(p)),
            PTerm::And(a, b) => write!(f, "({} && {})", s.of(a), s.of(b)),
            PTerm::Or(a, b) => write!(f, "({} || {})", s.of(a), s.of(b)),
            PTerm::Implies(a, b) => write!(f, "({} ==> {})", s.of(a), s.of(b)),
            PTerm::Iff(a, b) => write!(f, "({} <-> {})", s.of(a), s.of(b)),
            PTerm::Forall(x, ty, body) => write!(f, "(forall ({x}: {}). {})", s.of(ty), s.of(body)),
            PTerm::Exists(x, ty, body) => write!(f, "(exists ({x}: {}). {})", s.of(ty), s.of(body)),
            PTerm::App(name, args) => {
                if args.is_empty() {
                    write!(f, "{name}")
                } else {
                    write!(f, "({name}")?;
                    for a in args {
                        write!(f, " {}", s.of(a))?;
                    }
                    write!(f, ")")
                }
            }
            PTerm::Pred(pf, a) => write!(f, "{pf} {}", s.of(a)),
            PTerm::Lit(value) => f.write_str(if *value { "True" } else { "False" }),
            PTerm::Var(n) => write!(f, "{n}"),
            PTerm::MVar(m) => write!(f, "?p{m}"),
        }
    }
}

/// The role of a boundary pointer (foreign function interface
/// specification section 3): every pointer argument or result carries
/// one. Safe callers never construct these roles from integer casts;
/// roles only arise from foreign results, out-cells, and buffer borrows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PtrRole {
    /// `RawPtr t`: a raw unchecked pointer (the value is not claimed to
    /// be valid, aligned, or owned).
    Raw,
    /// `Borrowed t`: a call-scoped borrow, valid only for the duration
    /// of the call that produced or consumes it.
    Borrowed,
    /// `Retained t`: a retained borrow, valid until the foreign side
    /// acknowledges release (foreign function interface specification
    /// section 8).
    Retained,
    /// `Owned <allocator> t`: transferred ownership; released only by
    /// the deallocator of the same allocator identity (foreign function
    /// interface specification section 4).
    Owned(String),
    /// `Out t`: a caller-allocated one-word out-cell, initialized before
    /// the call and read afterward.
    Out,
    /// `MaybeNull t`: a nullable raw pointer (`null` is the absence).
    MaybeNull,
}

impl fmt::Display for PtrRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PtrRole::Raw => write!(f, "RawPtr"),
            PtrRole::Borrowed => write!(f, "Borrowed"),
            PtrRole::Retained => write!(f, "Retained"),
            PtrRole::Owned(a) => write!(f, "Owned {a}"),
            PtrRole::Out => write!(f, "Out"),
            PtrRole::MaybeNull => write!(f, "MaybeNull"),
        }
    }
}

impl PtrRole {
    /// Whether values of this role may be absent (the null pointer).
    pub fn nullable(&self) -> bool {
        matches!(self, PtrRole::MaybeNull)
    }

    /// Whether the callee takes ownership (a deallocator must exist).
    pub fn owned(&self) -> bool {
        matches!(self, PtrRole::Owned(_))
    }
}

/// The C ABI scalar spellings accepted at a `foreign` boundary (foreign
/// function interface specification section 2: bindings specify integer
/// widths and signedness). Each maps to its target scalar; the foreign
/// contract records the width and signedness explicitly.
pub fn c_abi_scalar(name: &str) -> Option<Scalar> {
    use Scalar::*;
    Some(match name {
        "CChar" => I8,
        "CUchar" => U8,
        "CShort" => I16,
        "CUshort" => U16,
        "CInt" => I32,
        "CUint" => U32,
        "CLong" | "CLongLong" => I64,
        "CULong" | "CULongLong" => U64,
        "CSize" | "SizeT" => Usize,
        "CSsize" => Isize,
        "CFloat" => F32,
        "CDouble" => F64,
        _ => return None,
    })
}

/// Monomorphic type: rigid parameters, unification variables, primitives,
/// algebraic data types, functions with effect rows and parameter usage
/// multiplicities, affine thunks, memo cells and borrows, plus the
/// dependent core: universes, embedded index values, propositions, and
/// dependent function and pair types.
#[derive(crate::StackClone, Debug, PartialEq)]
pub enum Ty {
    /// The mathematical `Int`: a boxed bignum word (sign-magnitude),
    /// distinct from the machine `Prim` scalars (primitive types
    /// specification, section 1).
    Int,
    /// The mathematical `Nat`: a boxed bignum word (non-negative),
    /// distinct from the machine `Prim` scalars (primitive types
    /// specification, section 1).
    Nat,
    Bool,
    Unit,
    /// `Bytes`: a boxed byte buffer word.
    Bytes,
    /// `Symbol`: a one-word handle to a process-wide interned name cell
    /// (primitive types specification, section 9). Not a machine scalar:
    /// `Eq` is identity, `Ord` is lexicographic by name.
    Sym,
    /// A machine scalar primitive (`I32`, `U8`, `F64`, `Char`, ...).
    Prim(Scalar),
    /// Rigid type parameter bound by a `forall`.
    Param(Interned),
    /// Runtime identity (a region-like name) in argument position, as in
    /// `Io r`: identities unify by the region rules (flexible names take a
    /// rigid identity; distinct rigid identities never merge).
    Region(Interned),
    /// Unification variable.
    Meta(MetaId),
    /// `T a b ...`.
    Adt(Interned, Vec<Ty>),
    /// `(T1, ..., Tn)`, n >= 2: a structural product.
    Tuple(Vec<Ty>),
    /// `a %m ->{|e} b`: the multiplicity is the parameter's usage class.
    Fun(Box<Ty>, Mult, EffRow, Box<Ty>),
    /// `[e] a`.
    Thunk { eff: EffRow, inner: Box<Ty> },
    /// Effect row value in row-kinded constraint position (`Direct [IO r, ..e]`).
    Row(EffRow),
    /// `Later a` or clocked `Later k a`: the guarded observation modality
    /// (core language specification section 9). When `clock` is `Some(k)`,
    /// `k` is a rigid/quantified clock variable preventing guarded values
    /// from escaping their clock scope while enabling applicative guarded
    /// composition (`laterPure`, `laterAp`), Löb induction (`laterFix`),
    /// and safe clock elimination (`forceClock`).
    Later { clock: Option<Interned>, inner: Box<Ty> },
    /// `Lazy {e} r a`: a memo cell in region `r`.
    Lazy { eff: EffRow, region: Interned, inner: Box<Ty> },
    /// `Ref r a`: a shared borrow of `a` in region `r`.
    Ref(Interned, Box<Ty>),
    /// `Mut r a`: an exclusive borrow of `a` in region `r`.
    Mut(Interned, Box<Ty>),
    /// A handler value for one effect label: operation clauses plus a
    /// return clause. `input` is the handled computation's result, `output`
    /// the result of handling, `eff` the effects the clause bodies perform
    /// (core specification section 6: introduced effects appear in the
    /// handler's type), and `resumption` the clause's promise about its
    /// one-shot continuation: `%aff` at most once, `%1` exactly once.
    Handler {
        label: Box<EffLabel>,
        input: Box<Ty>,
        output: Box<Ty>,
        eff: Box<EffRow>,
        resumption: Mult,
    },
    /// A universe as a type: `Type i` or `Prop` (the kind of types and of
    /// propositions).
    Sort(Sort),
    /// A value in type position: the `n` of `Vec n a`, the `k + 1` of
    /// `Vec (k + 1) a`.
    Idx(Box<ITerm>),
    /// A proposition: a type whose universe is `Prop`, e.g. `i < n` or
    /// `Eq x y`.
    Prp(Box<PTerm>),
    /// Dependent function `(x :: A) -> B`, where `B` may mention `x`.
    Pi {
        var: Interned,
        dom: Box<Ty>,
        mult: Mult,
        eff: EffRow,
        cod: Box<Ty>,
    },
    /// Dependent pair `Sigma (x :: A). B`, where `B` may mention `x`.
    Sigma {
        var: Interned,
        dom: Box<Ty>,
        cod: Box<Ty>,
    },
    /// A boundary pointer to `pointee` with an ownership role (foreign
    /// function interface specification sections 2 and 3). All pointer
    /// roles cross the C ABI as `ptr`; the role is contract metadata and
    /// a static discipline, never a runtime difference.
    Ptr { role: PtrRole, pointee: Box<Ty> },
    /// `f a b ...` where the head is a type parameter, a unification
    /// variable, or a partially applied type former: a higher-kinded
    /// application spine (modules and compilation specification section
    /// 1). Named type constructors keep the flattened `Adt` form;
    /// [`Ty::apply_spine`] builds these with beta-reduction, so a spine's
    /// head is never itself a saturated application.
    App(Box<Ty>, Vec<Ty>),
    /// A bare type former in prefix form: `(->)` (the pure total arrow
    /// family) or a structural tuple former `(,)`, `(,,)`, ...
    Former(Former),
    /// A nested polymorphic type `forall as. T` (design/rank-n-polymorphism.md).
    /// The scheme binds only `params` (with `con_params` naming the
    /// higher-kinded ones), `row_params` and `region_params`; every other
    /// namespace is empty. Binder names are fresh at conversion, and every
    /// substitution is shadow-aware. At run time the value is a dictionary
    /// block of the polytype's family (class `Obj`).
    Forall(Box<Scheme>),
    /// A higher-rank qualified / context-function type
    /// `using (x1 :: C1, ...) => T`. At run time a value of this type is
    /// an ordinary closure taking the supplied dictionary/capability
    /// arguments and returning `T` (class `Obj`).
    Qual(Vec<(String, ClassApp)>, Box<Ty>),
    /// Explicit representation selection (`List Bool via Main.Dense`):
    /// semantically the inner type, carried at runtime in the named
    /// `Represent` instance's carrier.
    Via(Box<Ty>, Interned),
}

/// A bare type constructor former spellable in prefix position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Former {
    /// The pure total arrow family `(->)`: `((->) r) a` is the pure
    /// total arrow `r -> a` with its default parameter multiplicity and
    /// a pure row. Effectful arrows are a distinct shape and never arise
    /// from this former.
    Arrow,
    /// The structural tuple former `(,,,...)` of the given arity.
    Tuple(usize),
}

impl Former {
    /// The former's total argument count.
    pub fn arity(&self) -> usize {
        match self {
            Former::Arrow => 2,
            Former::Tuple(n) => *n,
        }
    }
}

impl Ty {
    /// The two reserved type constructors cannot be named by a user ADT.
    /// Keeping them outside the arrow preserves the parameter multiplicity
    /// through substitution, generalisation and interface serialization.
    pub(crate) fn closure_parts(&self) -> Option<(Mult, &Ty)> {
        let Ty::Adt(head, args) = self else { return None };
        let [arrow] = args.as_slice() else { return None };
        match head.as_str() {
            "%1" => Some((Mult::One, arrow)),
            "%aff" => Some((Mult::Aff, arrow)),
            _ => None,
        }
    }

    #[crate::grows_stack]
    pub(crate) fn contains_closure_field(&self) -> bool {
        match self {
            Ty::Tuple(items) => items.iter().any(Ty::contains_closure_field),
            _ => self.closure_parts().is_some(),
        }
    }

    #[crate::grows_stack]
    pub fn has_declaration_pending(&self) -> bool {
        match self {
            Self::Idx(index) => index.has_declaration_pending(),
            Self::Prp(proposition) => proposition.has_declaration_pending(),
            Self::Adt(_, arguments) | Self::Tuple(arguments) => arguments.iter().any(Self::has_declaration_pending),
            Self::App(head, arguments) => head.has_declaration_pending() || arguments.iter().any(Self::has_declaration_pending),
            Self::Fun(domain, _, _, result) | Self::Pi { dom: domain, cod: result, .. }
            | Self::Sigma { dom: domain, cod: result, .. } => domain.has_declaration_pending() || result.has_declaration_pending(),
            Self::Ptr { pointee: inner, .. } | Self::Thunk { inner, .. } | Self::Lazy { inner, .. }
            | Self::Later { inner, .. } | Self::Ref(_, inner) | Self::Mut(_, inner) => inner.has_declaration_pending(),
            Self::Handler { input, output, .. } => input.has_declaration_pending() || output.has_declaration_pending(),
            Self::Qual(ctx, body) => ctx.iter().any(|(_, c)| c.args.iter().any(Self::has_declaration_pending)) || body.has_declaration_pending(),
            _ => false,
        }
    }
    /// Free value names inside type arguments. Pi/Sigma bind only their
    /// codomain; they must not hide an outer name in their own domain.
    #[crate::grows_stack]
    pub fn free_index_vars(&self, out: &mut Vec<String>) {
        match self {
            Ty::Idx(term) => term.free_vars(out),
            Ty::Prp(prop) => prop.free_vars(out),
            Ty::Adt(_, args) | Ty::Tuple(args) => {
                for arg in args { arg.free_index_vars(out); }
            }
            Ty::App(head, args) => {
                head.free_index_vars(out);
                for arg in args { arg.free_index_vars(out); }
            }
            Ty::Fun(dom, _, _, cod) => { dom.free_index_vars(out); cod.free_index_vars(out); }
            Ty::Pi { var, dom, cod, .. } | Ty::Sigma { var, dom, cod } => {
                dom.free_index_vars(out);
                let mut inner = Vec::new();
                cod.free_index_vars(&mut inner);
                for name in inner {
                    if name != *var && !out.contains(&name) { out.push(name); }
                }
            }
            Ty::Thunk { inner, .. } | Ty::Lazy { inner, .. } | Ty::Later { inner, .. }
                | Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Via(inner, _) => inner.free_index_vars(out),
            Ty::Forall(scheme) => scheme.ty.free_index_vars(out),
            Ty::Qual(ctx, body) => {
                for (_, c) in ctx {
                    for arg in &c.args { arg.free_index_vars(out); }
                }
                body.free_index_vars(out);
            }
            Ty::Ptr { pointee, .. } => pointee.free_index_vars(out),
            Ty::Handler { input, output, .. } => { input.free_index_vars(out); output.free_index_vars(out); }
            _ => {}
        }
    }

    /// Strip any outer `Ty::Via` representation annotations.
    pub fn strip_via(&self) -> &Ty {
        let mut cur = self;
        while let Ty::Via(inner, _) = cur {
            cur = inner;
        }
        cur
    }

    /// If this type carries an explicit `via Inst` representation annotation, return `Inst`.
    pub fn via_inst(&self) -> Option<&str> {
        match self {
            Ty::Via(_, inst) => Some(inst.as_str()),
            _ => None,
        }
    }

    /// Whether this type contains any unresolved unification variable.
    pub fn has_meta(&self) -> bool {
        let mut metas = Vec::new();
        self.free_metas(&mut metas);
        !metas.is_empty()
    }

    /// The value range `[lo, hi)` of canonical `i64` words this type's
    /// values occupy, when the type statically bounds them (`Bool` and
    /// the primitive scalars narrower than the word). `None` when the
    /// words span the `i64` space (`Int`, `Nat`, `U64`) or the value is
    /// boxed (`Fin n` included: a `Fin` word is its constructor-block
    /// pointer, not the bounded index, so no range covers it): a range
    /// the analysis cannot state is never guessed (the `!range`/`range`
    /// facts of `design/llvm-contract-attributes.md`).
    pub fn value_range(&self) -> Option<(i64, i64)> {
        match self {
            Ty::Bool => Some((0, 2)),
            Ty::Prim(s) => match s {
                Scalar::U8 => Some((0, 256)),
                Scalar::U16 => Some((0, 65536)),
                Scalar::U32 => Some((0, 4294967296)),
                Scalar::I8 => Some((-128, 128)),
                Scalar::I16 => Some((-32768, 32768)),
                Scalar::I32 => Some((-2147483648, 2147483648)),
                Scalar::Char => Some((0, 0x110000)),
                _ => None,
            },
            _ => None,
        }
    }

    /// A pure arrow `a -> b` with an unrestricted parameter.
    pub fn fun(a: Ty, b: Ty) -> Ty {
        Ty::Fun(Box::new(a), Mult::Many, EffRow::pure(), Box::new(b))
    }

    /// A pure arrow `a -> b` whose parameter multiplicity is still open.
    pub fn fun_gen(a: Ty, b: Ty) -> Ty {
        Ty::Fun(Box::new(a), Mult::Flex, EffRow::pure(), Box::new(b))
    }

    /// An arrow `a ->{|e} b` with an unrestricted parameter.
    pub fn fun_eff(a: Ty, eff: EffRow, b: Ty) -> Ty {
        Ty::Fun(Box::new(a), Mult::Many, eff, Box::new(b))
    }

    /// An arrow `a %m ->{|e} b`.
    pub fn fun_mult(a: Ty, m: Mult, eff: EffRow, b: Ty) -> Ty {
        Ty::Fun(Box::new(a), m, eff, Box::new(b))
    }

    /// Build `a1 -> a2 -> ... -> res` with unrestricted pure arrows.
    pub fn funs(args: &[Ty], res: Ty) -> Ty {
        args.iter().rev().fold(res, |acc, a| Ty::fun(a.clone(), acc))
    }

    /// Apply one type-level argument to a head, with beta-reduction:
    /// named constructors collect the argument into their `Adt` spine, a
    /// saturated arrow or tuple former collapses to `Fun`/`Tuple`, and
    /// anything else (a parameter, a metavariable, an unsaturated former)
    /// becomes an `App` spine. Substituting a constructor application
    /// for a parameter runs through here, so `f a` with `f := Result e`
    /// becomes `Result e a` and `f := (->) r` becomes `r -> a`.
    pub fn apply1(head: Ty, arg: Ty) -> Ty {
        match head {
            Ty::Adt(name, mut args) => {
                args.push(arg);
                Ty::Adt(name, args)
            }
            Ty::App(h, mut args) => {
                if let Ty::Former(f) = &*h {
                    let n = f.arity();
                    args.push(arg);
                    if args.len() == n {
                        return Ty::former_apply(*f, args);
                    }
                    return Ty::App(h, args);
                }
                args.push(arg);
                Ty::App(h, args)
            }
            Ty::Former(f) => {
                if f.arity() == 1 {
                    return Ty::former_apply(f, vec![arg]);
                }
                Ty::App(Box::new(Ty::Former(f)), vec![arg])
            }
            other => Ty::App(Box::new(other), vec![arg]),
        }
    }

    /// The saturated image of a type former.
    fn former_apply(f: Former, args: Vec<Ty>) -> Ty {
        match f {
            Former::Arrow => {
                let mut it = args.into_iter();
                let a = it.next().expect("arrow argument");
                let b = it.next().expect("arrow argument");
                let m = default_mult(&a);
                Ty::fun_mult(a, m, EffRow::pure(), b)
            }
            Former::Tuple(_) => Ty::Tuple(args),
        }
    }

    /// Apply a spine of type-level arguments to a head, left to right.
    pub fn apply_spine(head: Ty, args: impl IntoIterator<Item = Ty>) -> Ty {
        args.into_iter().fold(head, Ty::apply1)
    }

    /// Count the arrows of a function type.
    #[crate::grows_stack]
    pub fn arity(&self) -> usize {
        match self {
            Ty::Fun(_, _, _, b) => 1 + b.arity(),
            Ty::Pi { cod, .. } => 1 + cod.arity(),
            _ => 0,
        }
    }

    /// A dependent function type whose binder is `var`.
    pub fn pi(var: impl Into<String>, dom: Ty, mult: Mult, eff: EffRow, cod: Ty) -> Ty {
        Ty::Pi {
            var: var.into().into(),
            dom: Box::new(dom),
            mult,
            eff,
            cod: Box::new(cod),
        }
    }

    /// A dependent pair type.
    pub fn sigma(var: impl Into<String>, dom: Ty, cod: Ty) -> Ty {
        Ty::Sigma {
            var: var.into().into(),
            dom: Box::new(dom),
            cod: Box::new(cod),
        }
    }

    /// View any function type as a (possibly non-dependent) Pi: `Ty::Fun`
    /// is a Pi whose binder nothing mentions.
    pub fn as_pi(&self) -> (String, &Ty, Mult, &EffRow, &Ty) {
        match self {
            Ty::Fun(a, m, e, b) => ("$".to_string(), a, *m, e, b),
            Ty::Pi { var, dom, mult, eff, cod } => (var.clone().to_string(), dom, *mult, eff, cod),
            _ => unreachable!("as_pi on a non-function type"),
        }
    }

    /// Does this type mention the index-level variable `name`?
    pub fn mentions_idx(&self, name: &str) -> bool {
        let mut names = Vec::new();
        self.free_index_vars(&mut names);
        names.iter().any(|candidate| candidate == name)
    }

    /// Alpha-rename a dependent binder before an index substitution, when
    /// needed to prevent capture of a free name in the replacement.
    #[crate::grows_stack]
    fn substituted_codomain(var: &str, dom: &Ty, cod: &Ty, substitution: IndexSubstitution<'_>) -> (String, Ty) {
        if substitution.shadows_value(var) { return (var.to_owned(), cod.clone()); }
        if !substitution.captures_value(var) { return (var.to_owned(), cod.substitute_index(substitution)); }
        let mut fresh = format!("{var}$sub");
        while dom.mentions_idx(&fresh) || cod.mentions_idx(&fresh) || substitution.captures_value(&fresh) || substitution.shadows_value(&fresh) {
            fresh.push('$');
        }
        let renamed = cod.subst_idx(var, &ITerm::Var(fresh.clone().into()));
        (fresh, renamed.substitute_index(substitution))
    }

    /// Substitute the index-level variable `name` by the index term `by`
    /// (beta for dependent application and elimination).
    #[crate::grows_stack]
    pub fn subst_idx(&self, name: &str, by: &ITerm) -> Ty {
        self.substitute_index(IndexSubstitution::Value(name, by))
    }

    pub fn subst_evidence(&self, bindings: &HashMap<IndexEvidence, ITerm>) -> Ty {
        self.substitute_index(IndexSubstitution::Evidence(bindings))
    }

    pub fn subst_local_values(&self, bindings: &HashMap<crate::core::LocalId, ITerm>) -> Ty {
        self.substitute_index(IndexSubstitution::LocalValues(bindings))
    }

    #[crate::grows_stack]
    pub fn local_values(&self, out: &mut Vec<crate::core::LocalId>) {
        match self {
            Self::Idx(value) => value.local_values(out),
            Self::Prp(prop) => prop.local_values(out),
            Self::Adt(_, args) | Self::Tuple(args) => for arg in args { arg.local_values(out); },
            Self::App(head, args) => { head.local_values(out); for arg in args { arg.local_values(out); } }
            Self::Fun(dom, _, _, cod) | Self::Pi { dom, cod, .. } | Self::Sigma { dom, cod, .. } => {
                dom.local_values(out); cod.local_values(out);
            }
            Self::Thunk { inner, .. } | Self::Lazy { inner, .. } | Self::Later { inner, .. }
                | Self::Ref(_, inner) | Self::Mut(_, inner) => inner.local_values(out),
            Self::Ptr { pointee, .. } => pointee.local_values(out),
            Self::Handler { input, output, .. } => { input.local_values(out); output.local_values(out); }
            _ => {}
        }
    }

    /// Freshen deferred dictionary witnesses when copying their owning code.
    /// As with value/evidence substitution, replacements are simultaneous.
    pub fn subst_index_metas(&self, variables: &HashMap<usize, ITerm>) -> Ty {
        self.substitute_index(IndexSubstitution::Inference(variables))
    }

    pub fn mentions_evidence(&self, binding: &IndexEvidence) -> bool {
        *self != self.subst_evidence(&HashMap::from([(binding.clone(), ITerm::num(0))]))
    }

    #[crate::grows_stack]
    fn substitute_index(&self, substitution: IndexSubstitution<'_>) -> Ty {
        match self {
            Ty::Idx(t) => Ty::Idx(Box::new(t.substitute(substitution))),
            Ty::Prp(p) => Ty::Prp(Box::new(p.substitute(substitution))),
            Ty::Adt(n, args) => {
                Ty::Adt(n.clone(), args.iter().map(|a| a.substitute_index(substitution)).collect())
            }
            Ty::Tuple(args) => {
                Ty::Tuple(args.iter().map(|a| a.substitute_index(substitution)).collect())
            }
            Ty::Fun(a, m, e, b) => Ty::fun_mult(
                a.substitute_index(substitution),
                *m,
                e.clone(),
                b.substitute_index(substitution),
            ),
            Ty::Pi { var, dom, mult, eff, cod } => {
                let (var, cod) = Self::substituted_codomain(var, dom, cod, substitution);
                Ty::Pi { var: var.into(), dom: Box::new(dom.substitute_index(substitution)), mult: *mult, eff: eff.clone(), cod: Box::new(cod) }
            }
            Ty::Ptr { role, pointee } => Ty::Ptr {
                role: role.clone(),
                pointee: Box::new(pointee.substitute_index(substitution)),
            },
            Ty::Sigma { var, dom, cod } => {
                let (var, cod) = Self::substituted_codomain(var, dom, cod, substitution);
                Ty::Sigma { var: var.into(), dom: Box::new(dom.substitute_index(substitution)), cod: Box::new(cod) }
            }
            Ty::Forall(scheme) => scheme.map_forall_body(|body| body.substitute_index(substitution)),
            Ty::Qual(ctx, body) => Ty::Qual(
                ctx.iter().map(|(n, c)| (n.clone(), ClassApp { class: c.class.clone(), args: c.args.iter().map(|a| a.substitute_index(substitution)).collect() })).collect(),
                Box::new(body.substitute_index(substitution)),
            ),
            Ty::Thunk { eff, inner } => Ty::Thunk {
                eff: eff.clone(),
                inner: Box::new(inner.substitute_index(substitution)),
            },
            Ty::Row(eff) => Ty::Row(eff.clone()),
            Ty::Later { clock, inner } => Ty::Later {
                clock: *clock,
                inner: Box::new(inner.substitute_index(substitution)),
            },
            Ty::Lazy { eff, region, inner } => Ty::Lazy {
                eff: eff.clone(),
                region: region.clone(),
                inner: Box::new(inner.substitute_index(substitution)),
            },
            Ty::Ref(region, inner) => {
                Ty::Ref(region.clone(), Box::new(inner.substitute_index(substitution)))
            }
            Ty::Mut(region, inner) => {
                Ty::Mut(region.clone(), Box::new(inner.substitute_index(substitution)))
            }
            Ty::Via(inner, inst) => {
                Ty::Via(Box::new(inner.substitute_index(substitution)), inst.clone())
            }
            Ty::Handler { label, input, output, eff, resumption } => Ty::Handler {
                label: label.clone(),
                input: Box::new(input.substitute_index(substitution)),
                output: Box::new(output.substitute_index(substitution)),
                eff: eff.clone(),
                resumption: *resumption,
            },
            Ty::App(h, args) => Ty::App(
                Box::new(h.substitute_index(substitution)),
                args.iter().map(|a| a.substitute_index(substitution)).collect(),
            ),
            other => other.clone(),
        }
    }

    /// Collect the index metavariables free in this type.
    #[crate::grows_stack]
    pub fn free_idx_metas(&self, out: &mut Vec<usize>) {
        match self {
            Ty::Idx(t) => t.free_mvars(out),
            Ty::Prp(p) => p.free_mvars(out),
            Ty::Adt(_, args) | Ty::Tuple(args) => {
                for a in args {
                    a.free_idx_metas(out);
                }
            }
            Ty::Fun(a, _, _, b) | Ty::Pi { dom: a, cod: b, .. } => {
                a.free_idx_metas(out);
                b.free_idx_metas(out);
            }
            Ty::Sigma { dom, cod, .. } => {
                dom.free_idx_metas(out);
                cod.free_idx_metas(out);
            }
            Ty::Forall(scheme) => scheme.ty.free_idx_metas(out),
            Ty::Qual(ctx, body) => {
                for (_, c) in ctx { for a in &c.args { a.free_idx_metas(out); } }
                body.free_idx_metas(out);
            }
            Ty::Thunk { inner, .. } | Ty::Later { inner, .. } => inner.free_idx_metas(out),
            Ty::Lazy { inner, .. } => inner.free_idx_metas(out),
            Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Via(inner, _) => inner.free_idx_metas(out),
            Ty::Ptr { pointee, .. } => pointee.free_idx_metas(out),
            Ty::Handler { input, output, .. } => {
                input.free_idx_metas(out);
                output.free_idx_metas(out);
            }
            Ty::App(h, args) => {
                h.free_idx_metas(out);
                for a in args {
                    a.free_idx_metas(out);
                }
            }
            _ => {}
        }
    }

    /// Collect the metavariables and row metavariables free in this type.
    #[crate::grows_stack]
    pub fn free_metas(&self, out: &mut Vec<EitherMeta>) {
        match self {
            Ty::Meta(m) => out.push(EitherMeta::Type(*m)),
            Ty::Idx(term) => term.visit_types(&mut |ty| ty.free_metas(out)),
            Ty::Prp(prop) => prop.visit_types(&mut |ty| ty.free_metas(out)),
            Ty::Adt(_, args) | Ty::Tuple(args) => {
                for a in args {
                    a.free_metas(out);
                }
            }
            Ty::Fun(a, _, e, b) => {
                a.free_metas(out);
                e.free_metas(out);
                b.free_metas(out);
            }
            Ty::Pi { dom, eff, cod, .. } => {
                dom.free_metas(out);
                eff.free_metas(out);
                cod.free_metas(out);
            }
            Ty::Sigma { dom, cod, .. } => {
                dom.free_metas(out);
                cod.free_metas(out);
            }
            Ty::Forall(scheme) => {
                for (_, c) in &scheme.ctx {
                    for a in &c.args {
                        a.free_metas(out);
                    }
                }
                scheme.ty.free_metas(out);
            }
            Ty::Qual(ctx, body) => {
                for (_, c) in ctx { for a in &c.args { a.free_metas(out); } }
                body.free_metas(out);
            }
            Ty::Thunk { eff, inner } => {
                eff.free_metas(out);
                inner.free_metas(out);
            }
            Ty::Row(eff) => eff.free_metas(out),
            Ty::Later { inner, .. } => {
                inner.free_metas(out);
            }
            Ty::Lazy { eff, inner, .. } => {
                eff.free_metas(out);
                inner.free_metas(out);
            }
            Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Via(inner, _) => inner.free_metas(out),
            Ty::Ptr { pointee, .. } => pointee.free_metas(out),
            Ty::Handler { label, input, output, eff, .. } => {
                label.free_metas(out);
                input.free_metas(out);
                eff.free_metas(out);
                output.free_metas(out);
            }
            Ty::App(h, args) => {
                h.free_metas(out);
                for a in args {
                    a.free_metas(out);
                }
            }
            _ => {}
        }
    }

    #[crate::grows_stack]
    pub fn collect_idx_prop_metas(&self, idx_out: &mut Vec<usize>, prop_out: &mut Vec<usize>) {
        match self {
            Ty::Idx(term) => term.collect_idx_prop_metas(idx_out, prop_out),
            Ty::Prp(prop) => prop.collect_idx_prop_metas(idx_out, prop_out),
            Ty::Forall(scheme) => {
                for (_, c) in &scheme.ctx {
                    for a in &c.args {
                        a.collect_idx_prop_metas(idx_out, prop_out);
                    }
                }
                scheme.ty.collect_idx_prop_metas(idx_out, prop_out);
            }
            _ => self.visit_shallow(&mut |inner| inner.collect_idx_prop_metas(idx_out, prop_out)),
        }
    }

    /// Construct `In r a` (destination-typed allocation in region `r`).
    pub fn in_region(region: impl Into<Interned>, inner: Ty) -> Ty {
        Ty::Adt("In".into(), vec![Ty::Region(region.into()), inner])
    }

    /// Destructure `In r a` into `(r, a)`.
    pub fn in_region_parts(&self) -> Option<(&Interned, &Ty)> {
        match self {
            Ty::Adt(name, args) if name.as_str() == "In" && args.len() == 2 => {
                if let Ty::Region(r) = &args[0] {
                    Some((r, &args[1]))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Strip any outer `In r` wrappers to obtain the carrier type.
    pub fn strip_in(&self) -> &Ty {
        match self.in_region_parts() {
            Some((_, inner)) => inner.strip_in(),
            None => self,
        }
    }

    /// If `self` is canonical `mem/heap.Handle r`, return `Some(r)`.
    pub fn handle_region(&self) -> Option<&Interned> {
        match self {
            Ty::Adt(name, args) if name.as_str() == "mem/heap.Handle" && args.len() == 1 => {
                if let Ty::Region(r) = &args[0] {
                    Some(r)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    #[crate::grows_stack]
    pub(crate) fn collect_regions(&self, out: &mut Vec<Interned>) {
        fn push_region(out: &mut Vec<Interned>, r: Interned) {
            if r.as_str() == "Global" {
                return;
            }
            if !out.contains(&r) {
                out.push(r);
            }
        }
        fn walk_row(r: &EffRow, out: &mut Vec<Interned>) {
            for l in &r.labels {
                if let Some(a) = &l.arg {
                    push_region(out, a.clone());
                }
                if let Some(t) = &l.ty_arg {
                    t.collect_regions(out);
                }
            }
        }
        match self {
            Ty::Region(r) => push_region(out, *r),
            Ty::Ref(r, inner) | Ty::Mut(r, inner) => {
                push_region(out, *r);
                inner.collect_regions(out);
            }
            Ty::Lazy { eff, region, inner } => {
                walk_row(eff, out);
                push_region(out, *region);
                inner.collect_regions(out);
            }
            Ty::Later { clock, inner } => {
                if let Some(k) = clock {
                    push_region(out, *k);
                }
                inner.collect_regions(out);
            }
            Ty::Handler { label, input, output, eff, .. } => {
                if let Some(a) = &label.arg {
                    push_region(out, a.clone());
                }
                if let Some(t) = &label.ty_arg {
                    t.collect_regions(out);
                }
                walk_row(eff, out);
                input.collect_regions(out);
                output.collect_regions(out);
            }
            Ty::Thunk { eff, inner } => {
                walk_row(eff, out);
                inner.collect_regions(out);
            }
            Ty::Row(eff) => walk_row(eff, out),
            Ty::Fun(a, _, eff, b) | Ty::Pi { dom: a, eff, cod: b, .. } => {
                a.collect_regions(out);
                walk_row(eff, out);
                b.collect_regions(out);
            }
            Ty::Sigma { dom, cod, .. } => {
                dom.collect_regions(out);
                cod.collect_regions(out);
            }
            Ty::Adt(_, args) | Ty::Tuple(args) => {
                for a in args {
                    a.collect_regions(out);
                }
            }
            Ty::App(h, args) => {
                h.collect_regions(out);
                for a in args {
                    a.collect_regions(out);
                }
            }
            Ty::Via(inner, _) | Ty::Ptr { pointee: inner, .. } => inner.collect_regions(out),
            Ty::Idx(term) => term.visit_types(&mut |ty| ty.collect_regions(out)),
            Ty::Prp(prop) => prop.visit_types(&mut |ty| ty.collect_regions(out)),
            Ty::Qual(ctx, body) => {
                for (_, c) in ctx {
                    for a in &c.args {
                        a.collect_regions(out);
                    }
                }
                body.collect_regions(out);
            }
            Ty::Forall(scheme) => {
                let mut inner = Vec::new();
                for (_, c) in &scheme.ctx {
                    for a in &c.args {
                        a.collect_regions(&mut inner);
                    }
                }
                scheme.ty.collect_regions(&mut inner);
                for r in inner {
                    if !scheme.region_params.iter().any(|p| p == r.as_str()) {
                        push_region(out, r);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The default multiplicity of an unannotated binder (ownership and usage
/// design, section 2): thunks are affine because `force` consumes and
/// dropping an unforced thunk destroys it (laziness specification,
/// section 3); a value whose type mentions a task handle is linear
/// because dropping a handle would silently detach execution
/// (concurrency specification, section 2); everything else is
/// unrestricted in this slice.
pub fn default_mult(ty: &Ty) -> Mult {
    match ty {
        // A thunk is consumed by `force`; a `Later` observation likewise
        // (the usage-multiplicity rule keeping `Later` from unrestricted
        // thunk semantics).
        Ty::Thunk { .. } | Ty::Later { .. } => Mult::Aff,
        _ => {
            if mentions_task(ty) {
                Mult::One
            } else {
                Mult::Many
            }
        }
    }
}

/// Whether a type mentions a `Task` handle anywhere inside it (so its
/// binders default to the handle discipline: consumed exactly once by
/// joining).
#[crate::grows_stack]
pub fn mentions_task(ty: &Ty) -> bool {
    match ty {
        Ty::Adt(n, args) => n == "Task" || args.iter().any(mentions_task),
        Ty::Tuple(args) => args.iter().any(mentions_task),
        Ty::Fun(a, _, _, b) | Ty::Pi { dom: a, cod: b, .. } => {
            mentions_task(a) || mentions_task(b)
        }
        Ty::Sigma { dom, cod, .. } => mentions_task(dom) || mentions_task(cod),
        Ty::Forall(scheme) => mentions_task(&scheme.ty),
        Ty::Qual(ctx, body) => ctx.iter().any(|(_, c)| c.args.iter().any(mentions_task)) || mentions_task(body),
        Ty::Thunk { inner, .. } | Ty::Later { inner, .. } | Ty::Lazy { inner, .. } => {
            mentions_task(inner)
        }
        Ty::Ref(_, i) | Ty::Mut(_, i) | Ty::Via(i, _) => mentions_task(i),
        Ty::Ptr { pointee, .. } => mentions_task(pointee),
        Ty::Handler { input, output, .. } => {
            mentions_task(input) || mentions_task(output)
        }
        Ty::App(h, args) => mentions_task(h) || args.iter().any(mentions_task),
        _ => false,
    }
}

/// Whether a type mentions a `Lazy {e} r a` memo cell anywhere inside it.
/// A memo cell is single-threaded by construction and does not cross its
/// region's thread (lazy specification, sections 5 and 9).
#[crate::grows_stack]
pub fn mentions_memo(ty: &Ty) -> bool {
    match ty {
        Ty::Lazy { .. } => true,
        Ty::Adt(_, args) | Ty::Tuple(args) => args.iter().any(mentions_memo),
        Ty::Fun(a, _, _, b) | Ty::Pi { dom: a, cod: b, .. } => {
            mentions_memo(a) || mentions_memo(b)
        }
        Ty::Sigma { dom, cod, .. } => mentions_memo(dom) || mentions_memo(cod),
        Ty::Forall(scheme) => mentions_memo(&scheme.ty),
        Ty::Qual(ctx, body) => ctx.iter().any(|(_, c)| c.args.iter().any(mentions_memo)) || mentions_memo(body),
        Ty::Thunk { inner, .. } | Ty::Later { inner, .. } => mentions_memo(inner),
        Ty::Ref(_, i) | Ty::Mut(_, i) | Ty::Via(i, _) => mentions_memo(i),
        Ty::Ptr { pointee, .. } => mentions_memo(pointee),
        Ty::Handler { input, output, .. } => {
            mentions_memo(input) || mentions_memo(output)
        }
        Ty::App(h, args) => mentions_memo(h) || args.iter().any(mentions_memo),
        _ => false,
    }
}

/// A type or row metavariable, for generalization.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EitherMeta {
    Type(MetaId),
    Row(RowMetaId),
}

impl EffRow {
    #[crate::grows_stack]
    pub fn free_metas(&self, out: &mut Vec<EitherMeta>) {
        for l in &self.labels {
            l.free_metas(out);
        }
        for part in self.tail.parts() {
            if let RowTail::Meta(m) = part { out.push(EitherMeta::Row(*m)); }
        }
    }
}

/// Canonical promoted type identities for `Data.Core.Nil` and `Data.Core.Cons`
/// used when desugaring type-level list literals (`[]`, `[a, b, c]`).
pub const PROMOTED_NIL: &str = "ctor:data/core.Nil";
pub const PROMOTED_CONS: &str = "ctor:data/core.Cons";

/// If `ty` is a proper promoted type-level list (`Nil` or right-nested `Cons`
/// ending in `Nil`), return its element slice in order.
pub fn extract_promoted_list<'a>(mut ty: &'a Ty) -> Option<Vec<&'a Ty>> {
    let mut elems = Vec::new();
    loop {
        match ty {
            Ty::Adt(t, args) if t == PROMOTED_NIL && args.is_empty() => return Some(elems),
            Ty::Adt(t, args) if t == PROMOTED_CONS && args.len() == 2 => {
                elems.push(&args[0]);
                ty = &args[1];
            }
            _ => return None,
        }
    }
}

/// Whether a type needs parentheses when it appears as an ARGUMENT of an
/// applied type constructor (`List (List a)`, `Option (List a)`,
/// `List (a -> b)` in the arrows it emits itself). Types that already
/// print their own delimiters (tuples, lists, arrows, Pis, Sigmas, handlers) do
/// not; a nullary constructor or a variable is atomic. Without this the
/// rendered contract text is not re-parseable, which matters because an
/// interface's rendered scheme is the contract a consumer reads.
fn needs_parens_as_argument(t: &Ty) -> bool {
    match t {
        Ty::Adt(_, args) => {
            if extract_promoted_list(t).is_some() {
                false
            } else {
                !args.is_empty()
            }
        }
        Ty::App(..)
        | Ty::Thunk { .. }
        | Ty::Later { .. }
        | Ty::Lazy { .. }
        | Ty::Ref(..)
        | Ty::Mut(..)
        | Ty::Ptr { .. }
        | Ty::Handler { .. } => true,
        _ => false,
    }
}

/// `Display` writes every nominal by its identity: the rendering an
/// interface, a Core dump and every other machine-read text carries. A
/// diagnostic renders through `diagnostic!` instead (`crate::spelling`).
impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.spell(f, Spelling::Identity)
    }
}

impl Spell for Ty {
    fn spell(&self, f: &mut fmt::Formatter<'_>, s: Spelling<'_>) -> fmt::Result {
        match self {
            Ty::Int => write!(f, "Int"),
            Ty::Nat => write!(f, "Nat"),
            Ty::Bool => write!(f, "Bool"),
            Ty::Unit => write!(f, "Unit"),
            Ty::Bytes => write!(f, "Bytes"),
            Ty::Sym => write!(f, "Symbol"),
            Ty::Prim(scalar) => write!(f, "{scalar}"),
            Ty::Param(p) => write!(f, "{p}"),
            Ty::Region(r) => write!(f, "{r}"),
            Ty::Meta(MetaId(m)) => write!(f, "?m{m}"),
            Ty::Adt(t, args) => {
                // Proper promoted type-level lists print as `[t1, t2, ...]`.
                if let Some(elems) = extract_promoted_list(self) {
                    write!(f, "[")?;
                    for (i, a) in elems.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{}", s.of(*a))?;
                    }
                    return write!(f, "]");
                }
                // Promoted type-level string literals (`"batch"`).
                if t.starts_with("\"") && args.is_empty() {
                    return write!(f, "{t}");
                }
                // The anonymous former prints as it is written: the
                // predicate parenthesized and a renamed binder (`$it`)
                // back to a plain name, so an interface's rendering reads
                // back.
                if let (true, [Ty::Prp(p), base]) = (t == "refined", args.as_slice()) {
                    let mut free = Vec::new();
                    p.free_vars(&mut free);
                    let mut binder = "r".to_string();
                    while free.contains(&binder) { binder.push_str("-r"); }
                    let p = p.subst("$it", &ITerm::Var(binder.clone().into()));
                    return write!(f, "{{ {binder}: {} | {} }}", s.of(base), s.of(&p));
                }
                // Zero-cost runtime singleton prints as `Sing <val>` (hiding the internal carrier).
                if let (true, [_, val]) = (t == "Sing", args.as_slice()) {
                    return if needs_parens_as_argument(val) {
                        write!(f, "Sing ({})", s.of(val))
                    } else {
                        write!(f, "Sing {}", s.of(val))
                    };
                }
                // Promoted `Bool` literals.
                if t == crate::promote::PROMOTED_TRUE && args.is_empty() {
                    return write!(f, "True");
                }
                if t == crate::promote::PROMOTED_FALSE && args.is_empty() {
                    return write!(f, "False");
                }
                let display_head = t
                    .strip_prefix("ctor:")
                    .or_else(|| t.strip_prefix(crate::promote::PROMOTED_FN_PREFIX))
                    .or_else(|| t.strip_prefix(crate::promote::PROMOTED_FNREF_PREFIX))
                    .unwrap_or(t.as_str());
                s.nominal(f, display_head)?;
                for a in args {
                    if needs_parens_as_argument(a) {
                        write!(f, " ({})", s.of(a))?;
                    } else {
                        write!(f, " {}", s.of(a))?;
                    }
                }
                Ok(())
            }
            Ty::App(h, args) => {
                write!(f, "({}", s.of(h))?;
                for a in args {
                    if needs_parens_as_argument(a) {
                        write!(f, " ({})", s.of(a))?;
                    } else {
                        write!(f, " {}", s.of(a))?;
                    }
                }
                write!(f, ")")
            }
            Ty::Former(Former::Arrow) => write!(f, "(->)"),
            Ty::Former(Former::Tuple(n)) => {
                write!(f, "(")?;
                for _ in 0..*n {
                    write!(f, ",")?;
                }
                write!(f, ")")
            }
            Ty::Tuple(items) => {
                write!(f, "(")?;
                for (i, a) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", s.of(a))?;
                }
                write!(f, ")")
            }
            // A result refinement naming arguments by position prints
            // with those arguments named (`(a0 :: I64) -> refined (r ==
            // a0) Nat`), the form it was written in.
            Ty::Fun(a, m, e, b) => {
                if mentions_positional_result(self, 0) {
                    let named = name_positional(self, 0);
                    if &named != self {
                        return write!(f, "{}", s.of(&named));
                    }
                }
                match (m, e.is_pure()) {
                    (Mult::Many, true) => write!(f, "({} -> {})", s.of(a), s.of(b)),
                    (Mult::Many, false) => write!(f, "({} -> {e} {})", s.of(a), s.of(b)),
                    (_, true) => write!(f, "({} {m} -> {})", s.of(a), s.of(b)),
                    (_, false) => write!(f, "({} {m} -> {e} {})", s.of(a), s.of(b)),
                }
            }
            Ty::Thunk { eff, inner } => write!(f, "{eff} {}", s.of(inner)),
            Ty::Row(eff) => write!(f, "{eff}"),
            Ty::Later { clock: None, inner } => write!(f, "Later {}", s.of(inner)),
            Ty::Later { clock: Some(k), inner } => write!(f, "Later {k} {}", s.of(inner)),
            Ty::Lazy { eff, region, inner } => write!(f, "Lazy {eff} {region} {}", s.of(inner)),
            Ty::Ref(region, inner) => write!(f, "Ref {region} {}", s.of(inner)),
            Ty::Mut(region, inner) => write!(f, "Mut {region} {}", s.of(inner)),
            Ty::Ptr { role, pointee } => match pointee.as_ref() {
                Ty::Ptr { .. } | Ty::Fun(..) | Ty::Pi { .. } | Ty::Sigma { .. } => {
                    write!(f, "{role} ({})", s.of(pointee))
                }
                other => write!(f, "{role} {}", s.of(other)),
            },
            Ty::Handler { label, input, output, eff, resumption } => {
                write!(f, "(handle {label} {} => {} adding {eff} resuming {resumption})", s.of(input), s.of(output))
            }
            Ty::Sort(sort) => write!(f, "{sort}"),
            Ty::Idx(t) => write!(f, "{}", s.of(t)),
            Ty::Prp(p) => write!(f, "{}", s.of(p)),
            Ty::Pi { var, dom, mult, eff, cod } => {
                if *mult == Mult::Many && eff.is_pure() {
                    write!(f, "(({var}: {}) -> {})", s.of(dom), s.of(cod))
                } else if eff.is_pure() {
                    write!(f, "(({var}: {}) {mult} -> {})", s.of(dom), s.of(cod))
                } else if *mult == Mult::Many {
                    write!(f, "(({var}: {}) -> {eff} {})", s.of(dom), s.of(cod))
                } else {
                    write!(f, "(({var}: {}) {mult} -> {eff} {})", s.of(dom), s.of(cod))
                }
            }
            Ty::Sigma { var, dom, cod } => {
                write!(f, "(Sigma ({var}: {}). {})", s.of(dom), s.of(cod))
            }
            Ty::Forall(scheme) => {
                // Binders print by their source spelling, renamed apart from
                // every free name of the body, so the rendering (an
                // interface's scheme text) parses back to the same polytype.
                let mut renaming = VarRenaming::default();
                let mut spelled: Vec<String> = Vec::new();
                let mut write_binder = |f: &mut fmt::Formatter<'_>, name: &str, slot: QuantSlot, spec: Specificity| -> fmt::Result {
                    let base = skolem_spelling(name).to_string();
                    let mut candidate = base.clone();
                    let mut n = 0;
                    while spelled.contains(&candidate) || (candidate != name && scheme.ty.mentions_param(&candidate)) {
                        n += 1;
                        candidate = format!("{base}{n}");
                    }
                    let target: Interned = candidate.clone().into();
                    let kind_ann = match slot {
                        QuantSlot::Row(_) => {
                            renaming.rows.insert(name.to_string(), target);
                            None
                        }
                        QuantSlot::Region(_) => {
                            renaming.regions.insert(name.to_string(), target);
                            None
                        }
                        QuantSlot::Con(ci) => {
                            renaming.types.insert(name.to_string(), target);
                            let arity = scheme.con_params.get(ci).map(|(_, k)| *k).unwrap_or(0);
                            (arity > 0).then(|| vec!["Type"; arity + 1].join(" -> "))
                        }
                        _ => {
                            renaming.types.insert(name.to_string(), target);
                            None
                        }
                    };
                    match (spec, kind_ann) {
                        (Specificity::Inferred, Some(k)) => write!(f, " {{{candidate}: {k}}}")?,
                        (Specificity::Inferred, None) => write!(f, " {{{candidate}}}")?,
                        (Specificity::Specified, Some(k)) => write!(f, " ({candidate}: {k})")?,
                        (Specificity::Specified, None) => write!(f, " {candidate}")?,
                    }
                    spelled.push(candidate);
                    Ok(())
                };
                write!(f, "(forall")?;
                if !scheme.quantifiers.is_empty() {
                    for q in &scheme.quantifiers {
                        write_binder(f, &q.name, q.slot, q.specificity)?;
                    }
                } else {
                    for (i, name) in scheme.params.iter().enumerate() {
                        let slot = scheme.con_params.iter().position(|(n, _)| n == name)
                            .map(QuantSlot::Con).unwrap_or(QuantSlot::Type(i));
                        write_binder(f, name, slot, Specificity::Specified)?;
                    }
                    for (i, name) in scheme.row_params.iter().enumerate() {
                        write_binder(f, name, QuantSlot::Row(i), Specificity::Specified)?;
                    }
                    for (i, name) in scheme.region_params.iter().enumerate() {
                        write_binder(f, name, QuantSlot::Region(i), Specificity::Specified)?;
                    }
                }
                write!(f, ". {})", s.of(&scheme.ty.rename_vars(&renaming)))
            }
            Ty::Qual(ctx, body) => {
                let has_named = ctx.iter().any(|(n, _)| !n.is_empty() && n != "_");
                if ctx.len() == 1 && !has_named {
                    write!(f, "({} => {})", s.of(&ctx[0].1), s.of(body))
                } else {
                    write!(f, "((")?;
                    for (i, (name, class)) in ctx.iter().enumerate() {
                        if i > 0 { write!(f, ", ")?; }
                        if name.is_empty() || name == "_" {
                            write!(f, "{}", s.of(class))?;
                        } else {
                            write!(f, "{name}: {}", s.of(class))?;
                        }
                    }
                    write!(f, ") => {})", s.of(body))
                }
            }
            Ty::Via(inner, inst) => write!(f, "({} via {inst})", s.of(inner)),
        }
    }
}

/// The source spelling of a skolem or nested binder name (`a` for
/// `a#f3#17` and for a comparison's `$q4.a`).
pub fn skolem_spelling(name: &str) -> &str {
    let name = name.rsplit_once('.').map_or(name, |(_, last)| last);
    name.split('#').next().unwrap_or(name)
}

/// A renaming of free type parameters, rigid row variables and region
/// names, as [`Ty::rename_vars`] applies it.
#[derive(Clone, Debug, Default)]
pub struct VarRenaming {
    pub types: HashMap<String, Interned>,
    pub rows: HashMap<String, Interned>,
    pub regions: HashMap<String, Interned>,
}

impl VarRenaming {
    /// This renaming without the names a nested quantifier binds.
    fn under(&self, scheme: &Scheme) -> VarRenaming {
        let mut inner = self.clone();
        for p in &scheme.params { inner.types.remove(p); }
        for p in &scheme.row_params { inner.rows.remove(p); }
        for p in &scheme.region_params { inner.regions.remove(p); }
        inner
    }

    fn region(&self, r: &Interned) -> Interned {
        self.regions.get(r.as_str()).cloned().unwrap_or_else(|| r.clone())
    }

    #[crate::grows_stack]
    fn row(&self, row: &EffRow) -> EffRow {
        EffRow {
            labels: row.labels.iter().map(|l| EffLabel {
                head: l.head.clone(),
                arg: l.arg.as_ref().map(|a| self.region(a)),
                ty_arg: l.ty_arg.as_ref().map(|t| Box::new(t.rename_vars(self))),
            }).collect(),
            tail: RowTail::join(row.tail.parts().iter().cloned().map(|part| match part {
                RowTail::Rigid(t) => RowTail::Rigid(self.rows.get(t.as_str()).cloned().unwrap_or_else(|| t.clone())),
                other => other.clone(),
            })),
        }
    }
}

impl Ty {
    /// Whether a polytype occurs anywhere inside this type (the
    /// predicativity check of design/rank-n-polymorphism.md section 3).
    #[crate::grows_stack]
    pub fn contains_forall(&self) -> bool {
        let mut found = false;
        self.visit_shallow(&mut |t| found |= matches!(t, Ty::Forall(_) | Ty::Qual(_, _)) || t.contains_forall());
        found
    }

    /// Whether a rigid type parameter of this name occurs free.
    #[crate::grows_stack]
    pub fn mentions_param(&self, name: &str) -> bool {
        match self {
            Ty::Param(p) => p.as_str() == name,
            Ty::Forall(scheme) if scheme.params.iter().any(|p| p == name) => false,
            _ => {
                let mut found = false;
                self.visit_shallow(&mut |t| found |= t.mentions_param(name));
                found
            }
        }
    }

    /// Whether any rigid type parameter occurs free: a `forall` binder or a
    /// signature's type variable, never solved by unification. An index or a
    /// handler label carrying one names a family of types rather than one,
    /// so nothing can be concluded from a failed unification against it.
    #[crate::grows_stack]
    pub fn mentions_rigid_parameter(&self) -> bool {
        self.mentions_rigid_parameter_bound(&[])
    }

    #[crate::grows_stack]
    fn mentions_rigid_parameter_bound(&self, bound: &[&str]) -> bool {
        match self {
            Ty::Param(p) => !bound.contains(&p.as_str()),
            Ty::Forall(scheme) => {
                let mut inner_bound = bound.to_vec();
                for p in &scheme.params {
                    inner_bound.push(p.as_str());
                }
                scheme.ctx.iter().any(|(_, c)| c.args.iter().any(|a| a.mentions_rigid_parameter_bound(&inner_bound)))
                    || scheme.ty.mentions_rigid_parameter_bound(&inner_bound)
            }
            Ty::Idx(term) => {
                let mut found = false;
                term.visit_types(&mut |t| found |= t.mentions_rigid_parameter_bound(bound));
                found
            }
            Ty::Prp(prop) => {
                let mut found = false;
                prop.visit_types(&mut |t| found |= t.mentions_rigid_parameter_bound(bound));
                found
            }
            _ => {
                let mut found = false;
                self.visit_shallow(&mut |t| found |= t.mentions_rigid_parameter_bound(bound));
                found
            }
        }
    }

    /// Whether a rigid type or region skolem of this name occurs free.
    #[crate::grows_stack]
    pub fn mentions_skolem(&self, name: &str) -> bool {
        let row_mentions = |row: &EffRow| -> bool {
            row.tail.parts().iter().any(|t| matches!(t, RowTail::Rigid(r) if r.as_str() == name))
                || row.labels.iter().any(|l| {
                    l.arg.as_ref().is_some_and(|r| r.as_str() == name)
                        || l.ty_arg.as_ref().is_some_and(|t| t.mentions_skolem(name))
                })
        };
        match self {
            Ty::Param(p) => p.as_str() == name,
            Ty::Region(r) => r.as_str() == name,
            Ty::Ref(r, inner) | Ty::Mut(r, inner) => r.as_str() == name || inner.mentions_skolem(name),
            Ty::Fun(a, _, eff, b) | Ty::Pi { dom: a, eff, cod: b, .. } => {
                a.mentions_skolem(name) || row_mentions(eff) || b.mentions_skolem(name)
            }
            Ty::Thunk { eff, inner } => row_mentions(eff) || inner.mentions_skolem(name),
            Ty::Lazy { eff, region, inner } => {
                region.as_str() == name || row_mentions(eff) || inner.mentions_skolem(name)
            }
            Ty::Later { clock, inner } => {
                clock.as_ref().is_some_and(|c| c.as_str() == name) || inner.mentions_skolem(name)
            }
            Ty::Row(eff) => row_mentions(eff),
            Ty::Handler { label, input, output, eff, .. } => {
                label.arg.as_ref().is_some_and(|r| r.as_str() == name)
                    || label.ty_arg.as_ref().is_some_and(|t| t.mentions_skolem(name))
                    || row_mentions(eff)
                    || input.mentions_skolem(name)
                    || output.mentions_skolem(name)
            }
            Ty::Forall(scheme)
                if scheme.params.iter().any(|p| p == name)
                    || scheme.region_params.iter().any(|r| r == name)
                    || scheme.row_params.iter().any(|r| r == name) =>
            {
                false
            }
            Ty::Forall(scheme) => {
                scheme
                    .ctx
                    .iter()
                    .any(|(_, c)| c.args.iter().any(|a| a.mentions_skolem(name)))
                    || scheme.ty.mentions_skolem(name)
            }
            Ty::Idx(term) => {
                let mut found = false;
                term.visit_types(&mut |t| found |= t.mentions_skolem(name));
                found
            }
            Ty::Prp(prop) => {
                let mut found = false;
                prop.visit_types(&mut |t| found |= t.mentions_skolem(name));
                found
            }
            _ => {
                let mut found = false;
                self.visit_shallow(&mut |t| found |= t.mentions_skolem(name));
                found
            }
        }
    }

    /// Visit the immediate component types (not index or proposition
    /// terms, which carry no polytypes and no rigid type parameters that
    /// a polytype could bind).
    pub(crate) fn visit_shallow(&self, f: &mut impl FnMut(&Ty)) {
        let visit_row = |row: &EffRow, f: &mut dyn FnMut(&Ty)| {
            for l in &row.labels {
                if let Some(t) = &l.ty_arg { f(t); }
            }
        };
        match self {
            Ty::Adt(_, args) | Ty::Tuple(args) => args.iter().for_each(|a| f(a)),
            Ty::App(h, args) => { f(h); args.iter().for_each(|a| f(a)); }
            Ty::Fun(a, _, eff, b) | Ty::Pi { dom: a, eff, cod: b, .. } => { f(a); visit_row(eff, f); f(b); }
            Ty::Sigma { dom: a, cod: b, .. } => { f(a); f(b); }
            Ty::Thunk { eff, inner } | Ty::Lazy { eff, inner, .. } => { visit_row(eff, f); f(inner); }
            Ty::Row(eff) => visit_row(eff, f),
            Ty::Later { inner, .. } | Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Via(inner, _) => f(inner),
            Ty::Ptr { pointee, .. } => f(pointee),
            Ty::Handler { label, input, output, eff, .. } => {
                if let Some(t) = &label.ty_arg { f(t); }
                visit_row(eff, f);
                f(input);
                f(output);
            }
            Ty::Forall(scheme) => f(&scheme.ty),
            Ty::Qual(ctx, body) => {
                for (_, c) in ctx { c.args.iter().for_each(|a| f(a)); }
                f(body);
            }
            _ => {}
        }
    }

    /// Rename free type parameters, rigid row variables and region names.
    /// A nested quantifier's own binders shadow the renaming. The new
    /// names are always fresh skolems, so no capture can occur.
    #[crate::grows_stack]
    pub fn rename_vars(&self, r: &VarRenaming) -> Ty {
        let go = |t: &Ty| t.rename_vars(r);
        match self {
            Ty::Param(p) => match r.types.get(p.as_str()) { Some(n) => Ty::Param(n.clone()), None => self.clone() },
            Ty::Region(x) => Ty::Region(r.region(x)),
            Ty::Adt(n, args) => Ty::Adt(n.clone(), args.iter().map(go).collect()),
            Ty::Tuple(args) => Ty::Tuple(args.iter().map(go).collect()),
            Ty::App(h, args) => Ty::App(Box::new(go(h)), args.iter().map(go).collect()),
            Ty::Fun(a, m, e, b) => Ty::Fun(Box::new(go(a)), *m, r.row(e), Box::new(go(b))),
            Ty::Pi { var, dom, mult, eff, cod } => Ty::Pi { var: var.clone(), dom: Box::new(go(dom)), mult: *mult, eff: r.row(eff), cod: Box::new(go(cod)) },
            Ty::Sigma { var, dom, cod } => Ty::Sigma { var: var.clone(), dom: Box::new(go(dom)), cod: Box::new(go(cod)) },
            Ty::Thunk { eff, inner } => Ty::Thunk { eff: r.row(eff), inner: Box::new(go(inner)) },
            Ty::Row(eff) => Ty::Row(r.row(eff)),
            Ty::Later { clock, inner } => Ty::Later {
                clock: clock.map(|k| r.region(&k)),
                inner: Box::new(go(inner)),
            },
            Ty::Lazy { eff, region, inner } => Ty::Lazy { eff: r.row(eff), region: r.region(region), inner: Box::new(go(inner)) },
            Ty::Ref(x, inner) => Ty::Ref(r.region(x), Box::new(go(inner))),
            Ty::Mut(x, inner) => Ty::Mut(r.region(x), Box::new(go(inner))),
            Ty::Via(inner, inst) => Ty::Via(Box::new(go(inner)), inst.clone()),
            Ty::Ptr { role, pointee } => Ty::Ptr { role: role.clone(), pointee: Box::new(go(pointee)) },
            Ty::Handler { label, input, output, eff, resumption } => Ty::Handler {
                label: Box::new(EffLabel {
                    head: label.head.clone(),
                    arg: label.arg.as_ref().map(|a| r.region(a)),
                    ty_arg: label.ty_arg.as_ref().map(|t| Box::new(go(t))),
                }),
                input: Box::new(go(input)), output: Box::new(go(output)), eff: Box::new(r.row(eff)), resumption: *resumption,
            },
            Ty::Idx(term) => Ty::Idx(Box::new(term.map_types(&mut |t| t.rename_vars(r)))),
            Ty::Prp(prop) => Ty::Prp(Box::new(prop.map_types(&mut |t| t.rename_vars(r)))),
            Ty::Forall(scheme) => {
                let inner = r.under(scheme);
                scheme.map_forall_body(|body| body.rename_vars(&inner))
            }
            Ty::Qual(ctx, body) => Ty::Qual(
                ctx.iter().map(|(n, c)| (n.clone(), ClassApp { class: c.class.clone(), args: c.args.iter().map(go).collect() })).collect(),
                Box::new(go(body)),
            ),
            _ => self.clone(),
        }
    }
}

/// Whether an arrow chain's final result mentions a positional argument
/// name (`$a{i}`) whose index `i` falls within the `depth` arrows traversed.
#[crate::grows_stack]
fn mentions_positional_result(t: &Ty, depth: usize) -> bool {
    match t {
        Ty::Fun(_, _, _, c) | Ty::Pi { cod: c, .. } => mentions_positional_result(c, depth + 1),
        Ty::Adt(n, args) if n == "refined" => match args.as_slice() {
            [Ty::Prp(p), _] => {
                let mut fv = Vec::new();
                p.free_vars(&mut fv);
                fv.iter().any(|v| {
                    v.strip_prefix("$a")
                        .and_then(|rest| rest.parse::<usize>().ok())
                        .is_some_and(|idx| idx < depth)
                })
            }
            _ => false,
        },
        _ => false,
    }
}

/// The arrow chain with each positionally named argument (`$a{i}`) bound
/// by a dependent arrow named `a{i}`, for display.
#[crate::grows_stack]
fn name_positional(t: &Ty, i: usize) -> Ty {
    match t {
        Ty::Fun(a, m, e, b) => {
            let pos = format!("$a{i}");
            let name = format!("a{i}");
            let cod = name_positional(b, i + 1);
            if cod.mentions_idx(&pos) {
                Ty::Pi {
                    var: name.clone().into(),
                    dom: a.clone(),
                    mult: *m,
                    eff: e.clone(),
                    cod: Box::new(cod.subst_idx(&pos, &ITerm::Var(name.into()))),
                }
            } else {
                Ty::Fun(a.clone(), *m, e.clone(), Box::new(cod))
            }
        }
        Ty::Pi { var, dom, mult, eff, cod } => Ty::Pi {
            var: var.clone(),
            dom: dom.clone(),
            mult: *mult,
            eff: eff.clone(),
            cod: Box::new(name_positional(cod, i + 1)),
        },
        other => other.clone(),
    }
}

/// A class application in a constraint, e.g. `Add a`.
#[derive(crate::StackClone, Debug, PartialEq)]
pub struct ClassApp {
    pub class: String,
    pub args: Vec<Ty>,
}

/// `Display` writes the class key and every argument by identity; a
/// diagnostic renders through `diagnostic!` (`crate::spelling`).
impl fmt::Display for ClassApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.spell(f, Spelling::Identity)
    }
}

impl Spell for ClassApp {
    fn spell(&self, f: &mut fmt::Formatter<'_>, s: Spelling<'_>) -> fmt::Result {
        s.nominal(f, &self.class)?;
        for a in &self.args {
            if needs_parens_as_argument(a) {
                write!(f, " ({})", s.of(a))?;
            } else {
                write!(f, " {}", s.of(a))?;
            }
        }
        Ok(())
    }
}

/// Index-level quantification (dependent core kernel design, section 2):
/// `idx_params` are schema-level index and proposition parameters
/// (constructor family parameters and constructor-local `forall` binders);
/// they elaborate to metavariables and take no runtime argument.
#[derive(crate::StackClone, Debug, PartialEq)]
pub enum IxParam {
    /// `forall k.` or `forall (n :: Nat).`, with its value type.
    Val(String, Ty),
    /// `forall (p :: Prop).`
    Prop(String),
}

impl IxParam {
    pub fn name(&self) -> &str {
        match self {
            IxParam::Val(n, _) | IxParam::Prop(n) => n,
        }
    }
}

/// A refinement obligation of a `using` context (refinement types
/// design, "instance heads at refinements"): either a decidable
/// predicate over the carrier values (`Ordered xs`, `Sorted xs`) or the
/// generic transfer's preservation obligation (`Preserves (<>) p`).
#[derive(crate::StackClone, Debug, PartialEq)]
pub enum PropOblig {
    /// Every carrier-typed argument must establish the predicate (the
    /// binder is the predicate's own: the obligation names no argument).
    Pred(PTerm),
    /// The generic transfer's validity condition: the named method must
    /// preserve the predicate (the closure `post p p` implies `p`).
    Preserves { method: String, pred: PTerm },
}

pub use crate::ast::Specificity;

/// Which per-kind parameter vector in [`Scheme`] a [`QuantParam`] indexes into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuantSlot {
    Type(usize),
    Con(usize),
    Idx(usize),
    Val(usize),
    Prop(usize),
    Row(usize),
    Region(usize),
}

/// A single quantified parameter of a [`Scheme`] in canonical declaration /
/// first-occurrence order, carrying its source name, per-kind slot, and
/// positional `@` specificity (`Specified` vs `{Inferred}`).
#[derive(crate::StackClone, Debug, PartialEq, Eq, Hash)]
pub struct QuantParam {
    pub name: String,
    pub slot: QuantSlot,
    pub specificity: Specificity,
}

/// A polymorphic scheme. `params`, `row_params` and `region_params` are the
/// quantified type, row and region variables; `ctx` holds `=>`
/// constraints. `val_params` are implicit value arguments (a
/// `forall (n: Nat)`): inserted at every call and passed at runtime
/// (core specification section 3: witnesses execution needs are retained);
/// `prop_params` are erased proposition binders. `quantifiers` preserves
/// exact left-to-right binder order and specificity across all kinds.
#[derive(crate::StackClone, Debug, PartialEq)]
pub struct Scheme {
    pub params: Vec<String>,
    /// Erased dictionary identities quantified by a native Code carrier.
    /// This namespace is separate from source value/index parameter names.
    pub evidence_params: Vec<IndexEvidence>,
    /// Resolved higher-kinded type parameters and their argument counts.
    /// The ordinary type parameters in `params` have kind Type.
    pub con_params: Vec<(String, usize)>,
    /// Schema-level index parameters (no runtime argument).
    pub idx_params: Vec<IxParam>,
    /// Implicit runtime value arguments, name and type.
    pub val_params: Vec<(String, Ty)>,
    /// Implicit proposition binders (`forall (p: Prop)`): erased.
    pub prop_params: Vec<String>,
    pub row_params: Vec<String>,
    pub region_params: Vec<String>,
    /// Canonical ordered quantifier table (for `@T`, `@{...}`, equality, and interfaces).
    pub quantifiers: Vec<QuantParam>,
    pub ctx: Vec<(String, ClassApp)>,
    /// Refinement obligations of the signature's `=>` context (the
    /// caller discharges them through the `Dec` evidence path).
    pub obligs: Vec<PropOblig>,
    pub ty: Ty,
}

impl Scheme {
    /// A polytype with this scheme's binders over a transformed body.
    pub fn map_forall_body(&self, f: impl FnOnce(&Ty) -> Ty) -> Ty {
        Ty::Forall(Box::new(Scheme { ty: f(&self.ty), ..self.clone() }))
    }

    /// Whether this scheme binds only what a nested quantifier may bind
    /// (design/rank-n-polymorphism.md section 1).
    pub fn is_nested_quantifier(&self) -> bool {
        self.evidence_params.is_empty() && self.idx_params.is_empty() && self.val_params.is_empty()
            && self.prop_params.is_empty() && self.ctx.is_empty() && self.obligs.is_empty()
    }

    /// Populate `quantifiers` from the legacy per-kind vectors when empty,
    /// deduplicating `con_params` from `params` so each HKT binder receives one
    /// `QuantSlot::Con(i)` entry.
    pub fn sync_legacy_quantifiers(mut self) -> Self {
        if self.quantifiers.is_empty() {
            for (i, p) in self.params.iter().enumerate() {
                let slot = if let Some(ci) = self.con_params.iter().position(|(n, _)| n == p) {
                    QuantSlot::Con(ci)
                } else {
                    QuantSlot::Type(i)
                };
                self.quantifiers.push(QuantParam {
                    name: p.clone(),
                    slot,
                    specificity: Specificity::Specified,
                });
            }
            for (i, p) in self.idx_params.iter().enumerate() {
                let name = match p {
                    IxParam::Val(n, _) | IxParam::Prop(n) => n.to_string(),
                };
                self.quantifiers.push(QuantParam {
                    name,
                    slot: QuantSlot::Idx(i),
                    specificity: Specificity::Specified,
                });
            }
            for (i, (n, _)) in self.val_params.iter().enumerate() {
                self.quantifiers.push(QuantParam {
                    name: n.clone(),
                    slot: QuantSlot::Val(i),
                    specificity: Specificity::Specified,
                });
            }
            for (i, n) in self.prop_params.iter().enumerate() {
                self.quantifiers.push(QuantParam {
                    name: n.clone(),
                    slot: QuantSlot::Prop(i),
                    specificity: Specificity::Specified,
                });
            }
            for (i, n) in self.row_params.iter().enumerate() {
                self.quantifiers.push(QuantParam {
                    name: n.clone(),
                    slot: QuantSlot::Row(i),
                    specificity: Specificity::Specified,
                });
            }
            for (i, n) in self.region_params.iter().enumerate() {
                self.quantifiers.push(QuantParam {
                    name: n.clone(),
                    slot: QuantSlot::Region(i),
                    specificity: Specificity::Specified,
                });
            }
        }
        self
    }

    pub fn mono(ty: Ty) -> Scheme {
        Scheme {
            evidence_params: Vec::new(),
            con_params: Vec::new(),
            params: Vec::new(),
            idx_params: Vec::new(),
            val_params: Vec::new(),
            prop_params: Vec::new(),
            row_params: Vec::new(),
            region_params: Vec::new(),
            quantifiers: Vec::new(),
            ctx: Vec::new(),
            obligs: Vec::new(),
            ty,
        }
    }
}

/// Rewrite the region-classified parameters of a converted type into
/// runtime identities: `Io r`'s argument and effect label arguments are
/// regions, so a parameter used in those positions is a region everywhere
/// it appears in argument position (decision D21).
#[crate::grows_stack]
pub fn regionize(t: &Ty, regions: &[String]) -> Ty {
    match t {
        Ty::Idx(term) => Ty::Idx(Box::new(term.map_types(&mut |ty| regionize(ty, regions)))),
        Ty::Prp(prop) => Ty::Prp(Box::new(prop.map_types(&mut |ty| regionize(ty, regions)))),
        Ty::Param(p) if regions.iter().any(|region| region.as_str() == p.as_str()) => Ty::Region(*p),
        Ty::Adt(n, args) => {
            Ty::Adt(n.clone(), args.iter().map(|a| regionize(a, regions)).collect())
        }
        Ty::Tuple(args) => Ty::Tuple(args.iter().map(|a| regionize(a, regions)).collect()),
        Ty::Fun(a, m, e, b) => Ty::fun_mult(regionize(a, regions), *m, e.clone(), regionize(b, regions)),
        Ty::Thunk { eff, inner } => Ty::Thunk {
            eff: eff.clone(),
            inner: Box::new(regionize(inner, regions)),
        },
        Ty::Later { clock, inner } => Ty::Later {
            clock: *clock,
            inner: Box::new(regionize(inner, regions)),
        },
        Ty::Lazy { eff, region, inner } => Ty::Lazy {
            eff: eff.clone(),
            region: region.clone(),
            inner: Box::new(regionize(inner, regions)),
        },
        Ty::Ref(region, inner) => {
            Ty::Ref(region.clone(), Box::new(regionize(inner, regions)))
        }
        Ty::Mut(region, inner) => {
            Ty::Mut(region.clone(), Box::new(regionize(inner, regions)))
        }
        Ty::Ptr { role, pointee } => Ty::Ptr {
            role: role.clone(),
            pointee: Box::new(regionize(pointee, regions)),
        },
        Ty::Handler { label, input, output, eff, resumption } => Ty::Handler {
            label: label.clone(),
            input: Box::new(regionize(input, regions)),
            output: Box::new(regionize(output, regions)),
            eff: eff.clone(),
            resumption: *resumption,
        },
        Ty::Pi { var, dom, mult, eff, cod } => Ty::Pi {
            var: var.clone(),
            dom: Box::new(regionize(dom, regions)),
            mult: *mult,
            eff: eff.clone(),
            cod: Box::new(regionize(cod, regions)),
        },
        Ty::Sigma { var, dom, cod } => Ty::Sigma {
            var: var.clone(),
            dom: Box::new(regionize(dom, regions)),
            cod: Box::new(regionize(cod, regions)),
        },
        Ty::Forall(scheme) => scheme.map_forall_body(|body| regionize(body, regions)),
        Ty::Qual(ctx, body) => Ty::Qual(
            ctx.iter().map(|(n, c)| (n.clone(), regionize_class(c, regions))).collect(),
            Box::new(regionize(body, regions)),
        ),
        Ty::Via(inner, inst) => Ty::Via(Box::new(regionize(inner, regions)), inst.clone()),
        other => other.clone(),
    }
}

/// [`regionize`] for a class application.
#[crate::grows_stack]
pub fn regionize_class(c: &ClassApp, regions: &[String]) -> ClassApp {
    ClassApp {
        class: c.class.clone(),
        args: c.args.iter().map(|a| regionize(a, regions)).collect(),
    }
}

/// Collect the row-variable and region names a type mentions (used to
/// classify `forall` binders after conversion).
#[crate::grows_stack]
pub fn collect_row_names(t: &Ty, rows: &mut Vec<String>, regions: &mut Vec<String>) {
    let note_row = |r: &EffRow, rows: &mut Vec<String>, regions: &mut Vec<String>| {
        for l in &r.labels {
            if let Some(a) = &l.arg {
                if !regions.iter().any(|r| r.as_str() == a.as_str()) {
                    regions.push(a.clone().to_string());
                }
            }
        }
        for part in r.tail.parts() {
            let RowTail::Rigid(t) = part else { continue };
            if !rows.iter().any(|r| r.as_str() == t.as_str()) {
                rows.push(t.clone().to_string());
            }
        }
    };
    match t {
        Ty::Idx(term) => term.visit_types(&mut |ty| collect_row_names(ty, rows, regions)),
        Ty::Prp(prop) => prop.visit_types(&mut |ty| collect_row_names(ty, rows, regions)),
        Ty::Fun(a, _, e, b) => {
            collect_row_names(a, rows, regions);
            note_row(e, rows, regions);
            collect_row_names(b, rows, regions);
        }
        Ty::Thunk { eff, inner } => {
            note_row(eff, rows, regions);
            collect_row_names(inner, rows, regions);
        }
        Ty::Row(eff) => note_row(eff, rows, regions),
        Ty::Later { clock, inner } => {
            if let Some(k) = clock {
                if !regions.iter().any(|present| present.as_str() == k.as_str()) {
                    regions.push(k.to_string());
                }
            }
            collect_row_names(inner, rows, regions);
        }
        Ty::Lazy { eff, region, inner } => {
            note_row(eff, rows, regions);
            if !regions.iter().any(|present| present.as_str() == region.as_str()) {
                regions.push(region.to_string());
            }
            collect_row_names(inner, rows, regions);
        }
        Ty::Ref(region, inner) | Ty::Mut(region, inner) => {
            if !regions.iter().any(|present| present.as_str() == region.as_str()) {
                regions.push(region.to_string());
            }
            collect_row_names(inner, rows, regions);
        }
        Ty::Via(inner, _) => collect_row_names(inner, rows, regions),
        Ty::Ptr { pointee, .. } => {
            collect_row_names(pointee, rows, regions);
        }
        Ty::Adt(_, args) | Ty::Tuple(args) => {
            for a in args {
                collect_row_names(a, rows, regions);
            }
        }
        Ty::Region(r) => {
            if r.as_str() != "Global" && !regions.iter().any(|present| present.as_str() == r.as_str()) {
                regions.push(r.to_string());
            }
        }
        Ty::Handler { label, input, output, eff, .. } => {
            if let Some(a) = &label.arg {
                if !regions.iter().any(|r| r.as_str() == a.as_str()) {
                    regions.push(a.to_string());
                }
            }
            note_row(eff, rows, regions);
            collect_row_names(input, rows, regions);
            collect_row_names(output, rows, regions);
        }
        Ty::Pi { dom, eff, cod, .. } => {
            collect_row_names(dom, rows, regions);
            note_row(eff, rows, regions);
            collect_row_names(cod, rows, regions);
        }
        Ty::Sigma { dom, cod, .. } => {
            collect_row_names(dom, rows, regions);
            collect_row_names(cod, rows, regions);
        }
        // A nested quantifier's own rows and regions are not the
        // signature's: only its free names classify outer binders.
        Ty::Forall(scheme) => {
            let (mut inner_rows, mut inner_regions) = (Vec::new(), Vec::new());
            collect_row_names(&scheme.ty, &mut inner_rows, &mut inner_regions);
            for row in inner_rows {
                if !scheme.row_params.contains(&row) && !rows.contains(&row) { rows.push(row); }
            }
            for region in inner_regions {
                if !scheme.region_params.contains(&region) && !regions.contains(&region) { regions.push(region); }
            }
        }
        Ty::Qual(ctx, body) => {
            for (_, c) in ctx {
                for a in &c.args { collect_row_names(a, rows, regions); }
            }
            collect_row_names(body, rows, regions);
        }
        _ => {}
    }
}

/// Multiplicity unification: the internal `Flex` takes the other side's
/// class; otherwise two arrows must agree on their parameter's usage.
pub(crate) fn unify_mults(a: Mult, b: Mult) -> std::result::Result<(), String> {
    if a == b || a == Mult::Flex || b == Mult::Flex {
        Ok(())
    } else {
        Err(format!("multiplicity mismatch: {a} vs {b}"))
    }
}

/// Hindley-Milner style substitution with row typing.
///
/// Speculation uses snapshots instead of copies: `snapshot` opens a
/// scope, every mutation made while any scope is open is recorded in
/// `undo`, and `rollback_to` replays those records backwards to restore
/// the exact state the snapshot saw (lengths, bindings, lacks order and
/// region identities). `commit` keeps the mutations. Scopes nest and
/// close in LIFO order. With no open scope nothing is recorded.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MetaWatermarks {
    pub subst: usize,
    pub row_subst: usize,
    pub idx_subst: usize,
    pub prop_subst: usize,
    pub flex_regions: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct SkolemScope {
    id: usize,
    depth: usize,
    subst_wm: usize,
    row_wm: usize,
    idx_wm: usize,
    prop_wm: usize,
    names: Vec<String>,
}

#[derive(Clone, Default)]
pub struct Unifier {
    provisional_declarations: bool,
    subst: ChunkVec<Option<Ty>>,
    row_subst: ChunkVec<Option<EffRow>>,
    /// Tail metavariables that must lack a label (memo black-hole rule).
    lacks: Vec<(RowMetaId, EffLabel)>,
    /// Region-name substitution: a flexible name (created when a scheme
    /// is instantiated) may be identified with one rigid region.
    region_subst: HashMap<Interned, Interned>,
    /// Region names that may still be identified with another region, along
    /// with `skolem_scopes` stack depth when noted (outer flex regions cannot
    /// capture inner region skolems).
    flex_regions: Vec<(Interned, usize)>,
    /// Inference variables for index values (implicit index arguments).
    idx_subst: ChunkVec<Option<ITerm>>,
    /// Inference variables for propositions (implicit evidence types).
    prop_subst: ChunkVec<Option<PTerm>>,
    /// How many bound entries of `subst`, `idx_subst` and `prop_subst`
    /// mention provisional declaration evidence.
    pending_bindings: usize,
    /// Inverse of every mutation made since the outermost open snapshot,
    /// oldest first. Empty whenever `open_snapshots` is zero.
    undo: Vec<Undo>,
    /// Number of snapshots taken and not yet rolled back or committed.
    open_snapshots: usize,
    /// Skolem scopes now open, innermost last. A metavariable created before a
    /// scope opened may not be bound to a type, effect row, index, or
    /// proposition mentioning that scope's skolems (design/rank-n-polymorphism.md
    /// section 3).
    skolem_scopes: Vec<SkolemScope>,
    /// Closed skolem scopes within the current definition, retained until
    /// deferred constraint solving (`finish_fn`) verifies no skolem escaped.
    closed_skolem_scopes: Vec<SkolemScope>,
    /// Strictly monotonic identifier assigned to each `enter_skolems` call.
    next_skolem_scope_id: usize,
    /// Names the next polytype comparison's skolems.
    forall_counter: usize,
    /// Metavariables promoted to an older level: binding an outer
    /// metavariable to a type mentioning an inner one makes the inner one
    /// as old as the outer, so it cannot later carry a skolem out by the
    /// back door (level adjustment, as in OCaml's generalisation).
    level_floor: HashMap<usize, usize>,
    /// Earliest constraining skolem `scope_id` for promoted type/row/index/prop
    /// metavariables.
    type_scope_floor: HashMap<usize, usize>,
    row_scope_floor: HashMap<usize, usize>,
    idx_scope_floor: HashMap<usize, usize>,
    prop_scope_floor: HashMap<usize, usize>,
    /// Compiled rewrite rules for closed and open type families (both
    /// `Type`-returning and `Nat`/index-returning). Shared by `Arc` so
    /// cloning a `Unifier` is O(1).
    type_families: std::sync::Arc<HashMap<String, TypeFamilyRuleSet>>,
    /// Active `Represent` instance per canonical target type key (populated from
    /// implicit `Represent` instances in scope and lexical `with (T via Inst)`).
    pub active_reprs: HashMap<String, String>,
    /// Native compile-time evaluator for promoted pure functions.
    promoted: crate::promote::PromotedEnv,
    /// When enabled, `unify` defers stuck type-family equations (e.g.
    /// `Join ?k1 ?k2 ~ K_Lens`, `IxTuple ?is ~ Nat`) until pending optics resolve.
    defer_stuck_families: bool,
    pending_family_eqs: Vec<(Ty, Ty, Option<Span>)>,
    family_eq_span: Option<Span>,
}

/// The right-hand side of a compiled type family equation.
#[derive(Clone, Debug, PartialEq)]
pub enum TypeFamilyRhs {
    Type(Ty),
    Idx(ITerm),
}

/// One compiled equation of a type family.
/// Pattern variables in `lhs_args` appear as `Ty::Param(name)` (for type-kinded
/// variables) or `ITerm::Var(name)` (for index-kinded variables).
#[derive(Clone, Debug, PartialEq)]
pub struct TypeFamilyRule {
    pub pat_vars: Vec<String>,
    pub lhs_args: Vec<Ty>,
    pub rhs: TypeFamilyRhs,
}

/// Reduction rules for a single type family head.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeFamilyRuleSet {
    pub identity: String,
    pub arity: usize,
    pub closed: bool,
    pub returns_idx: bool,
    pub rules: Vec<TypeFamilyRule>,
}

const TYPE_FAMILY_FUEL: u32 = 64;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ApartVarKey {
    Pat1(String),
    Pat2(String),
    Meta(MetaId),
    Rigid(Interned),
}

fn unwrap_apart_ty(ty: &Ty) -> &Ty {
    let mut cur = ty;
    loop {
        match cur {
            Ty::Via(inner, _) => cur = inner,
            Ty::Adt(name, args) if name == "refined" && args.len() == 2 => cur = &args[1],
            Ty::Sigma { dom, cod, .. } if matches!(**cod, Ty::Prp(_)) => cur = dom,
            _ => return cur,
        }
    }
}

fn apart_var_key(ty: &Ty, side: u8, pv1: &[String], pv2: &[String]) -> Option<ApartVarKey> {
    match ty {
        Ty::Param(v) => {
            if side == 1 && pv1.iter().any(|p| p == v.as_str()) {
                Some(ApartVarKey::Pat1(v.to_string()))
            } else if side == 2 && pv2.iter().any(|p| p == v.as_str()) {
                Some(ApartVarKey::Pat2(v.to_string()))
            } else {
                Some(ApartVarKey::Rigid(v.clone()))
            }
        }
        Ty::Meta(m) => Some(ApartVarKey::Meta(*m)),
        Ty::Idx(it) => match it.as_ref() {
            ITerm::Var(v) => {
                if side == 1 && pv1.iter().any(|p| p == v.as_str()) {
                    Some(ApartVarKey::Pat1(v.to_string()))
                } else if side == 2 && pv2.iter().any(|p| p == v.as_str()) {
                    Some(ApartVarKey::Pat2(v.to_string()))
                } else {
                    Some(ApartVarKey::Rigid(Interned::from(v.as_str())))
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn is_opaque_apart_ty(ty: &Ty, families: &HashMap<String, TypeFamilyRuleSet>) -> bool {
    match ty {
        Ty::Adt(n, _) => families.contains_key(n.as_str()) || n.as_str().starts_with("fn:"),
        Ty::Forall(_) | Ty::Qual(..) | Ty::Pi { .. } | Ty::Sigma { .. } | Ty::Row(_) | Ty::Prp(_) => true,
        Ty::Idx(it) => !matches!(it.normalize(), ITerm::Num(_) | ITerm::Var(_)),
        _ => false,
    }
}

fn chase_apart_ty<'a>(
    raw: &'a Ty,
    mut side: u8,
    pv1: &[String],
    pv2: &[String],
    subst: &'a HashMap<ApartVarKey, (u8, Ty)>,
) -> (u8, &'a Ty, Option<ApartVarKey>) {
    let mut cur = unwrap_apart_ty(raw);
    for _ in 0..64 {
        let Some(k) = apart_var_key(cur, side, pv1, pv2) else {
            return (side, cur, None);
        };
        if let Some((next_side, next_ty)) = subst.get(&k) {
            side = *next_side;
            cur = unwrap_apart_ty(next_ty);
        } else {
            return (side, cur, Some(k));
        }
    }
    let k = apart_var_key(cur, side, pv1, pv2);
    (side, cur, k)
}

#[crate::grows_stack]
fn apart_var_occurs(
    target: &ApartVarKey,
    raw: &Ty,
    side: u8,
    pv1: &[String],
    pv2: &[String],
    families: &HashMap<String, TypeFamilyRuleSet>,
    subst: &HashMap<ApartVarKey, (u8, Ty)>,
    depth: u32,
) -> bool {
    if depth == 0 {
        return false;
    }
    let (s, ty, v_opt) = chase_apart_ty(raw, side, pv1, pv2, subst);
    if let Some(v) = v_opt {
        return &v == target;
    }
    if is_opaque_apart_ty(ty, families) {
        return false;
    }
    match ty {
        Ty::Adt(_, args) | Ty::Tuple(args) => args
            .iter()
            .any(|a| apart_var_occurs(target, a, s, pv1, pv2, families, subst, depth - 1)),
        Ty::App(h, args) => {
            apart_var_occurs(target, h, s, pv1, pv2, families, subst, depth - 1)
                || args
                    .iter()
                    .any(|a| apart_var_occurs(target, a, s, pv1, pv2, families, subst, depth - 1))
        }
        Ty::Fun(a, _, _, b) => {
            apart_var_occurs(target, a, s, pv1, pv2, families, subst, depth - 1)
                || apart_var_occurs(target, b, s, pv1, pv2, families, subst, depth - 1)
        }
        Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Thunk { inner, .. }
        | Ty::Later { inner, .. } | Ty::Lazy { inner, .. } | Ty::Ptr { pointee: inner, .. } => {
            apart_var_occurs(target, inner, s, pv1, pv2, families, subst, depth - 1)
        }
        _ => false,
    }
}

/// Non-linear first-order Robinson disunification with finite-tree occurs check:
/// returns `true` iff NO ground substitution of free type variables and pattern
/// variables can unify `lhs1` and `lhs2` (conservatively treating unreduced type
/// family applications as unconstrained unknowns).
pub fn tys_robinson_apart_spines(
    lhs1: &[Ty],
    pv1: &[String],
    lhs2: &[Ty],
    pv2: &[String],
    families: &HashMap<String, TypeFamilyRuleSet>,
) -> bool {
    if lhs1.len() != lhs2.len() {
        return true;
    }
    !tys_robinson_unifiable(lhs1, pv1, lhs2, pv2, families)
}

fn tys_robinson_unifiable(
    lhs1: &[Ty],
    pv1: &[String],
    lhs2: &[Ty],
    pv2: &[String],
    families: &HashMap<String, TypeFamilyRuleSet>,
) -> bool {
    let mut work: Vec<(u8, Ty, u8, Ty)> = lhs1
        .iter()
        .zip(lhs2.iter())
        .rev()
        .map(|(a, b)| (1u8, a.clone(), 2u8, b.clone()))
        .collect();
    let mut subst: HashMap<ApartVarKey, (u8, Ty)> = HashMap::new();
    let mut budget: u32 = 4096;
    while let Some((rs1, ra, rs2, rb)) = work.pop() {
        if budget == 0 {
            return true;
        }
        budget -= 1;
        let (s1, t1_ref, v1) = chase_apart_ty(&ra, rs1, pv1, pv2, &subst);
        let (s2, t2_ref, v2) = chase_apart_ty(&rb, rs2, pv1, pv2, &subst);
        let t1 = t1_ref.clone();
        let t2 = t2_ref.clone();
        if is_opaque_apart_ty(&t1, families) || is_opaque_apart_ty(&t2, families) {
            continue;
        }
        match (v1, v2) {
            (Some(k1), Some(k2)) => {
                if k1 != k2 {
                    subst.insert(k1, (s2, t2));
                }
            }
            (Some(k1), None) => {
                if apart_var_occurs(&k1, &t2, s2, pv1, pv2, families, &subst, 64) {
                    return false;
                }
                subst.insert(k1, (s2, t2));
            }
            (None, Some(k2)) => {
                if apart_var_occurs(&k2, &t1, s1, pv1, pv2, families, &subst, 64) {
                    return false;
                }
                subst.insert(k2, (s1, t1));
            }
            (None, None) => match (&t1, &t2) {
                (Ty::Int, Ty::Int)
                | (Ty::Nat, Ty::Nat)
                | (Ty::Bool, Ty::Bool)
                | (Ty::Unit, Ty::Unit)
                | (Ty::Bytes, Ty::Bytes)
                | (Ty::Sym, Ty::Sym) => {}
                (Ty::Prim(p1), Ty::Prim(p2)) => {
                    if p1 != p2 {
                        return false;
                    }
                }
                (Ty::Former(f1), Ty::Former(f2)) => {
                    if f1 != f2 {
                        return false;
                    }
                }
                (Ty::Idx(i1), Ty::Idx(i2)) => match (i1.normalize(), i2.normalize()) {
                    (ITerm::Num(n1), ITerm::Num(n2)) if n1 != n2 => return false,
                    _ => {}
                },
                (Ty::Adt(n1, a1), Ty::Adt(n2, a2)) => {
                    if n1 != n2 || a1.len() != a2.len() {
                        return false;
                    }
                    for (x, y) in a1.iter().zip(a2.iter()).rev() {
                        work.push((s1, x.clone(), s2, y.clone()));
                    }
                }
                (Ty::Tuple(a1), Ty::Tuple(a2)) => {
                    if a1.len() != a2.len() {
                        return false;
                    }
                    for (x, y) in a1.iter().zip(a2.iter()).rev() {
                        work.push((s1, x.clone(), s2, y.clone()));
                    }
                }
                (Ty::Fun(a1, _, _, r1), Ty::Fun(a2, _, _, r2)) => {
                    work.push((s1, (**r1).clone(), s2, (**r2).clone()));
                    work.push((s1, (**a1).clone(), s2, (**a2).clone()));
                }
                (Ty::Ref(_, i1), Ty::Ref(_, i2))
                | (Ty::Mut(_, i1), Ty::Mut(_, i2))
                | (Ty::Thunk { inner: i1, .. }, Ty::Thunk { inner: i2, .. })
                | (Ty::Later { inner: i1, .. }, Ty::Later { inner: i2, .. })
                | (Ty::Lazy { inner: i1, .. }, Ty::Lazy { inner: i2, .. }) => {
                    work.push((s1, (**i1).clone(), s2, (**i2).clone()));
                }
                (Ty::Ptr { role: r1, pointee: p1 }, Ty::Ptr { role: r2, pointee: p2 }) => {
                    if r1 != r2 {
                        return false;
                    }
                    work.push((s1, (**p1).clone(), s2, (**p2).clone()));
                }
                (Ty::App(h1, a1), Ty::App(h2, a2)) if !a1.is_empty() && !a2.is_empty() => {
                    let last1 = a1.last().unwrap().clone();
                    let pre1 = if a1.len() == 1 {
                        (**h1).clone()
                    } else {
                        Ty::App(h1.clone(), a1[..a1.len() - 1].to_vec())
                    };
                    let last2 = a2.last().unwrap().clone();
                    let pre2 = if a2.len() == 1 {
                        (**h2).clone()
                    } else {
                        Ty::App(h2.clone(), a2[..a2.len() - 1].to_vec())
                    };
                    work.push((s1, last1, s2, last2));
                    work.push((s1, pre1, s2, pre2));
                }
                (Ty::App(h1, a1), Ty::Adt(n2, a2)) if !a1.is_empty() && !a2.is_empty() => {
                    let last1 = a1.last().unwrap().clone();
                    let pre1 = if a1.len() == 1 {
                        (**h1).clone()
                    } else {
                        Ty::App(h1.clone(), a1[..a1.len() - 1].to_vec())
                    };
                    let last2 = a2.last().unwrap().clone();
                    let pre2 = Ty::Adt(n2.clone(), a2[..a2.len() - 1].to_vec());
                    work.push((s1, last1, s2, last2));
                    work.push((s1, pre1, s2, pre2));
                }
                (Ty::Adt(n1, a1), Ty::App(h2, a2)) if !a1.is_empty() && !a2.is_empty() => {
                    let last1 = a1.last().unwrap().clone();
                    let pre1 = Ty::Adt(n1.clone(), a1[..a1.len() - 1].to_vec());
                    let last2 = a2.last().unwrap().clone();
                    let pre2 = if a2.len() == 1 {
                        (**h2).clone()
                    } else {
                        Ty::App(h2.clone(), a2[..a2.len() - 1].to_vec())
                    };
                    work.push((s1, last1, s2, last2));
                    work.push((s1, pre1, s2, pre2));
                }
                (Ty::Region(_), Ty::Region(_)) => {}
                _ => return false,
            },
        }
    }
    true
}

/// Check whether two open-family LHS argument patterns can overlap (i.e. are not
/// definitely apart under Robinson disunification).
pub fn type_family_patterns_overlap(
    lhs1: &[Ty],
    pv1: &[String],
    lhs2: &[Ty],
    pv2: &[String],
    families: &HashMap<String, TypeFamilyRuleSet>,
) -> bool {
    !tys_robinson_apart_spines(lhs1, pv1, lhs2, pv2, families)
}

fn join_compatible_rows(a: &EffRow, b: &EffRow) -> Option<EffRow> {
    let a_only = a.labels.iter().any(|l| !b.labels.contains(l));
    let b_only = b.labels.iter().any(|l| !a.labels.contains(l));
    if a_only || b_only || a.tail != b.tail {
        return None;
    }
    Some(a.clone())
}

fn match_row_pat(
    pat: &EffRow,
    arg: &EffRow,
    pat_vars: &[String],
    row_env: &mut HashMap<String, EffRow>,
) -> bool {
    if pat.labels.is_empty() {
        if let RowTail::Rigid(v) = &pat.tail {
            if pat_vars.iter().any(|p| p == v.as_str()) {
                if let Some(prev) = row_env.get(v.as_str()).cloned() {
                    let Some(joined) = join_compatible_rows(&prev, arg) else {
                        return false;
                    };
                    row_env.insert(v.to_string(), joined);
                    return true;
                } else {
                    row_env.insert(v.to_string(), arg.clone());
                    return true;
                }
            }
        }
    }
    if pat.is_pure() {
        return arg.is_pure();
    }
    pat == arg
}

#[crate::grows_stack]
fn match_ty_pat(
    pat: &Ty,
    arg: &Ty,
    pat_vars: &[String],
    ty_env: &mut HashMap<String, Ty>,
    idx_env: &mut HashMap<String, ITerm>,
    row_env: &mut HashMap<String, EffRow>,
) -> bool {
    match (pat, arg) {
        (Ty::Param(v), _) if pat_vars.iter().any(|p| p == v.as_str()) => {
            if let Some(prev) = ty_env.get(v.as_str()) {
                ty_eq(prev, arg)
            } else {
                ty_env.insert(v.to_string(), arg.clone());
                if let Ty::Idx(it) = arg {
                    idx_env.insert(v.to_string(), it.normalize());
                }
                true
            }
        }
        (Ty::Idx(p), Ty::Idx(a)) => match_idx_pat(p, a, pat_vars, ty_env, idx_env, row_env),
        (Ty::Adt(n1, a1), Ty::Adt(n2, a2)) if n1 == n2 && a1.len() == a2.len() => a1
            .iter()
            .zip(a2.iter())
            .all(|(x, y)| match_ty_pat(x, y, pat_vars, ty_env, idx_env, row_env)),
        (Ty::Tuple(a1), Ty::Tuple(a2)) if a1.len() == a2.len() => a1
            .iter()
            .zip(a2.iter())
            .all(|(x, y)| match_ty_pat(x, y, pat_vars, ty_env, idx_env, row_env)),
        (Ty::Fun(a1, m1, e1, r1), Ty::Fun(a2, m2, e2, r2))
            if m1 == m2 || *m1 == Mult::Flex || *m2 == Mult::Flex =>
        {
            match_row_pat(e1, e2, pat_vars, row_env)
                && match_ty_pat(a1, a2, pat_vars, ty_env, idx_env, row_env)
                && match_ty_pat(r1, r2, pat_vars, ty_env, idx_env, row_env)
        }
        (Ty::Prim(s1), Ty::Prim(s2)) => s1 == s2,
        (Ty::Int, Ty::Int) | (Ty::Nat, Ty::Nat) | (Ty::Bool, Ty::Bool)
        | (Ty::Unit, Ty::Unit) | (Ty::Bytes, Ty::Bytes) | (Ty::Sym, Ty::Sym) => true,
        (Ty::Param(x), Ty::Param(y)) => x == y,
        _ => false,
    }
}

#[crate::grows_stack]
fn match_idx_pat(
    pat: &ITerm,
    arg: &ITerm,
    pat_vars: &[String],
    ty_env: &mut HashMap<String, Ty>,
    idx_env: &mut HashMap<String, ITerm>,
    row_env: &mut HashMap<String, EffRow>,
) -> bool {
    let p = pat.normalize();
    let a = arg.normalize();
    match (&p, &a) {
        (ITerm::Var(v), _) if pat_vars.iter().any(|pv| pv == v.as_str()) => {
            if let Some(prev) = idx_env.get(v.as_str()) {
                prev.eq(&a)
            } else {
                idx_env.insert(v.to_string(), a);
                true
            }
        }
        (ITerm::Num(n1), ITerm::Num(n2)) => n1 == n2,
        (ITerm::Bin(op1, l1, r1), ITerm::Bin(op2, l2, r2)) if op1 == op2 => {
            match_idx_pat(l1, l2, pat_vars, ty_env, idx_env, row_env)
                && match_idx_pat(r1, r2, pat_vars, ty_env, idx_env, row_env)
        }
        (ITerm::TyFamily(f1, a1), ITerm::TyFamily(f2, a2)) if f1 == f2 && a1.len() == a2.len() => a1
            .iter()
            .zip(a2.iter())
            .all(|(x, y)| match_ty_pat(x, y, pat_vars, ty_env, idx_env, row_env)),
        _ => p.eq(&a),
    }
}

fn subst_family_row(row: &EffRow, row_env: &HashMap<String, EffRow>) -> EffRow {
    if row.labels.is_empty() {
        if let RowTail::Rigid(v) = &row.tail {
            if let Some(bound) = row_env.get(v.as_str()) {
                return bound.clone();
            }
        }
    }
    row.clone()
}

#[crate::grows_stack]
fn subst_family_ty(
    ty: &Ty,
    ty_env: &HashMap<String, Ty>,
    idx_env: &HashMap<String, ITerm>,
    row_env: &HashMap<String, EffRow>,
) -> Ty {
    match ty {
        Ty::Param(v) => ty_env.get(v.as_str()).cloned().unwrap_or_else(|| ty.clone()),
        Ty::Adt(n, args) => Ty::Adt(
            n.clone(),
            args.iter().map(|a| subst_family_ty(a, ty_env, idx_env, row_env)).collect(),
        ),
        Ty::App(h, args) => Ty::apply_spine(
            subst_family_ty(h, ty_env, idx_env, row_env),
            args.iter().map(|a| subst_family_ty(a, ty_env, idx_env, row_env)).collect::<Vec<_>>(),
        ),
        Ty::Tuple(args) => Ty::Tuple(
            args.iter().map(|a| subst_family_ty(a, ty_env, idx_env, row_env)).collect(),
        ),
        Ty::Fun(a, m, e, b) => Ty::fun_mult(
            subst_family_ty(a, ty_env, idx_env, row_env),
            *m,
            subst_family_row(e, row_env),
            subst_family_ty(b, ty_env, idx_env, row_env),
        ),
        Ty::Pi { var, dom, mult, eff, cod } => {
            let mut next_idx = idx_env.clone();
            next_idx.remove(var.as_str());
            Ty::Pi {
                var: var.clone(),
                dom: Box::new(subst_family_ty(dom, ty_env, idx_env, row_env)),
                mult: *mult,
                eff: subst_family_row(eff, row_env),
                cod: Box::new(subst_family_ty(cod, ty_env, &next_idx, row_env)),
            }
        }
        Ty::Sigma { var, dom, cod } => {
            let mut next_idx = idx_env.clone();
            next_idx.remove(var.as_str());
            Ty::Sigma {
                var: var.clone(),
                dom: Box::new(subst_family_ty(dom, ty_env, idx_env, row_env)),
                cod: Box::new(subst_family_ty(cod, ty_env, &next_idx, row_env)),
            }
        }
        Ty::Idx(t) => Ty::Idx(Box::new(subst_family_idx(t, ty_env, idx_env, row_env))),
        Ty::Prp(p) => Ty::Prp(Box::new(subst_family_prop(p, ty_env, idx_env, row_env))),
        Ty::Thunk { eff, inner } => Ty::Thunk {
            eff: subst_family_row(eff, row_env),
            inner: Box::new(subst_family_ty(inner, ty_env, idx_env, row_env)),
        },
        Ty::Later { clock, inner } => Ty::Later {
            clock: *clock,
            inner: Box::new(subst_family_ty(inner, ty_env, idx_env, row_env)),
        },
        Ty::Lazy { eff, region, inner } => Ty::Lazy {
            eff: subst_family_row(eff, row_env),
            region: *region,
            inner: Box::new(subst_family_ty(inner, ty_env, idx_env, row_env)),
        },
        Ty::Row(eff) => Ty::Row(subst_family_row(eff, row_env)),
        Ty::Ref(r, inner) => Ty::Ref(*r, Box::new(subst_family_ty(inner, ty_env, idx_env, row_env))),
        Ty::Mut(r, inner) => Ty::Mut(*r, Box::new(subst_family_ty(inner, ty_env, idx_env, row_env))),
        Ty::Ptr { role, pointee } => Ty::Ptr {
            role: role.clone(),
            pointee: Box::new(subst_family_ty(pointee, ty_env, idx_env, row_env)),
        },
        _ => ty.clone(),
    }
}

#[crate::grows_stack]
fn subst_family_idx(
    term: &ITerm,
    ty_env: &HashMap<String, Ty>,
    idx_env: &HashMap<String, ITerm>,
    row_env: &HashMap<String, EffRow>,
) -> ITerm {
    match term {
        ITerm::Var(v) => idx_env.get(v.as_str()).cloned().unwrap_or_else(|| term.clone()),
        ITerm::Bin(op, a, b) => ITerm::Bin(
            *op,
            Box::new(subst_family_idx(a, ty_env, idx_env, row_env)),
            Box::new(subst_family_idx(b, ty_env, idx_env, row_env)),
        ),
        ITerm::App(f, args) => ITerm::App(
            Box::new(subst_family_idx(f, ty_env, idx_env, row_env)),
            args.iter().map(|a| subst_family_idx(a, ty_env, idx_env, row_env)).collect(),
        ),
        ITerm::Lam(x, body) => {
            let mut next_idx = idx_env.clone();
            next_idx.remove(x.as_str());
            ITerm::Lam(x.clone(), Box::new(subst_family_idx(body, ty_env, &next_idx, row_env)))
        }
        ITerm::TyFamily(name, args) => ITerm::TyFamily(
            name.clone(),
            args.iter().map(|a| subst_family_ty(a, ty_env, idx_env, row_env)).collect(),
        ),
        ITerm::Proj(base, field) => ITerm::Proj(Box::new(subst_family_idx(base, ty_env, idx_env, row_env)), field.clone()),
        ITerm::Force(inner) => ITerm::Force(Box::new(subst_family_idx(inner, ty_env, idx_env, row_env))),
        ITerm::Delay(body) => ITerm::Delay(Box::new(subst_family_idx(body, ty_env, idx_env, row_env))),
        ITerm::Codata(name, fields) => ITerm::Codata(
            name.clone(),
            fields.iter().map(|(k, v)| (k.clone(), subst_family_idx(v, ty_env, idx_env, row_env))).collect(),
        ),
        _ => term.clone(),
    }
}

#[crate::grows_stack]
fn subst_family_prop(
    prop: &PTerm,
    ty_env: &HashMap<String, Ty>,
    idx_env: &HashMap<String, ITerm>,
    row_env: &HashMap<String, EffRow>,
) -> PTerm {
    match prop {
        PTerm::Cmp(op, a, b) => PTerm::Cmp(
            *op,
            Box::new(subst_family_idx(a, ty_env, idx_env, row_env)),
            Box::new(subst_family_idx(b, ty_env, idx_env, row_env)),
        ),
        PTerm::Eq(a, b) => PTerm::Eq(
            Box::new(subst_family_idx(a, ty_env, idx_env, row_env)),
            Box::new(subst_family_idx(b, ty_env, idx_env, row_env)),
        ),
        PTerm::Bisim(ty, a, b) => PTerm::Bisim(
            Box::new(subst_family_ty(ty, ty_env, idx_env, row_env)),
            Box::new(subst_family_idx(a, ty_env, idx_env, row_env)),
            Box::new(subst_family_idx(b, ty_env, idx_env, row_env)),
        ),
        PTerm::Not(q) => PTerm::Not(Box::new(subst_family_prop(q, ty_env, idx_env, row_env))),
        PTerm::And(a, b) => PTerm::And(
            Box::new(subst_family_prop(a, ty_env, idx_env, row_env)),
            Box::new(subst_family_prop(b, ty_env, idx_env, row_env)),
        ),
        PTerm::Or(a, b) => PTerm::Or(
            Box::new(subst_family_prop(a, ty_env, idx_env, row_env)),
            Box::new(subst_family_prop(b, ty_env, idx_env, row_env)),
        ),
        PTerm::Implies(a, b) => PTerm::Implies(
            Box::new(subst_family_prop(a, ty_env, idx_env, row_env)),
            Box::new(subst_family_prop(b, ty_env, idx_env, row_env)),
        ),
        PTerm::Iff(a, b) => PTerm::Iff(
            Box::new(subst_family_prop(a, ty_env, idx_env, row_env)),
            Box::new(subst_family_prop(b, ty_env, idx_env, row_env)),
        ),
        PTerm::Forall(x, ty, body) => PTerm::Forall(
            x.clone(),
            Box::new(subst_family_ty(ty, ty_env, idx_env, row_env)),
            Box::new(subst_family_prop(body, ty_env, idx_env, row_env)),
        ),
        PTerm::Exists(x, ty, body) => PTerm::Exists(
            x.clone(),
            Box::new(subst_family_ty(ty, ty_env, idx_env, row_env)),
            Box::new(subst_family_prop(body, ty_env, idx_env, row_env)),
        ),
        PTerm::App(name, args) => PTerm::App(
            name.clone(),
            args.iter().map(|a| subst_family_idx(a, ty_env, idx_env, row_env)).collect(),
        ),
        PTerm::Pred(pf, a) => PTerm::Pred(*pf, Box::new(subst_family_idx(a, ty_env, idx_env, row_env))),
        _ => prop.clone(),
    }
}

/// Entries per `ChunkVec` chunk.
const CHUNK: usize = 64;

/// A vector stored as shared fixed-size chunks. Cloning copies one pointer
/// per chunk, not the elements; a write copies only the chunk it touches,
/// and only while another clone still shares it. Every chunk but the last
/// holds exactly `CHUNK` elements, and the last is never empty.
#[derive(Clone)]
struct ChunkVec<T> {
    chunks: Vec<std::sync::Arc<Vec<T>>>,
    len: usize,
}

impl<T> Default for ChunkVec<T> {
    #[crate::grows_stack]
    fn default() -> Self {
        Self { chunks: Vec::new(), len: 0 }
    }
}

impl<T: Clone> ChunkVec<T> {
    fn len(&self) -> usize {
        self.len
    }

    fn get(&self, index: usize) -> Option<&T> {
        if index < self.len { Some(&self.chunks[index / CHUNK][index % CHUNK]) } else { None }
    }

    #[crate::grows_stack]
    fn push(&mut self, value: T) {
        if self.len % CHUNK == 0 {
            self.chunks.push(std::sync::Arc::new(Vec::with_capacity(CHUNK)));
        }
        std::sync::Arc::make_mut(self.chunks.last_mut().expect("a chunk with room")).push(value);
        self.len += 1;
    }

    #[crate::grows_stack]
    fn pop(&mut self) -> Option<T> {
        let last = self.chunks.last_mut()?;
        let value = std::sync::Arc::make_mut(last).pop();
        self.len -= 1;
        if self.len % CHUNK == 0 {
            self.chunks.pop();
        }
        value
    }

    #[crate::grows_stack]
    fn truncate(&mut self, new_len: usize) {
        while self.len > new_len {
            let chunk_start = ((self.len - 1) / CHUNK) * CHUNK;
            if new_len <= chunk_start {
                self.chunks.pop();
                self.len = chunk_start;
            } else {
                let keep = new_len - chunk_start;
                if let Some(last) = self.chunks.last_mut() {
                    std::sync::Arc::make_mut(last).truncate(keep);
                }
                self.len = new_len;
            }
        }
    }

    #[crate::grows_stack]
    fn iter(&self) -> impl Iterator<Item = &T> {
        self.chunks.iter().flat_map(|chunk| chunk.iter())
    }
}

impl<T> std::ops::Index<usize> for ChunkVec<T> {
    type Output = T;
    fn index(&self, index: usize) -> &T {
        assert!(index < self.len, "index {index} out of bounds for length {}", self.len);
        &self.chunks[index / CHUNK][index % CHUNK]
    }
}

impl<T: Clone> std::ops::IndexMut<usize> for ChunkVec<T> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        assert!(index < self.len, "index {index} out of bounds for length {}", self.len);
        &mut std::sync::Arc::make_mut(&mut self.chunks[index / CHUNK])[index % CHUNK]
    }
}

/// The inverse of one `Unifier` mutation.
#[derive(Clone)]
enum Undo {
    /// A metavariable's level before a skolem-scope promotion.
    Promote(usize, Option<usize>),
    PromoteTypeScope(usize, Option<usize>),
    PromoteRowScope(usize, Option<usize>),
    PromoteIdxScope(usize, Option<usize>),
    PromotePropScope(usize, Option<usize>),
    PromoteFlexRegion(usize, usize),
    Provisional(bool),
    NewType,
    BindType(usize, Option<Ty>),
    NewRow,
    BindRow(usize, Option<EffRow>),
    NewIndex,
    BindIndex(usize, Option<ITerm>),
    NewProp,
    BindProp(usize, Option<PTerm>),
    PushLacks,
    ReplaceLacks(Vec<(RowMetaId, EffLabel)>),
    BindRegion(Interned, Option<Interned>),
    NewFlexRegion,
    PushFamilyEq,
    PushClosedSkolemScope,
}

/// An open speculation scope on a `Unifier`. It must be closed exactly
/// once, by `Unifier::rollback_to` or `Unifier::commit`, after every
/// snapshot taken later has been closed.
#[must_use = "a snapshot must be rolled back or committed"]
pub struct Snapshot {
    undo_len: usize,
    depth: usize,
}

impl Unifier {
    /// Open a speculation scope. Mutations from now on can be undone with
    /// `rollback_to` until the scope is closed.
    pub fn snapshot(&mut self) -> Snapshot {
        self.open_snapshots += 1;
        Snapshot { undo_len: self.undo.len(), depth: self.open_snapshots }
    }

    /// Undo every mutation made since `snapshot` and close it.
    pub fn rollback_to(&mut self, snapshot: Snapshot) {
        assert_eq!(snapshot.depth, self.open_snapshots, "unifier snapshots close in LIFO order");
        while self.undo.len() > snapshot.undo_len {
            match self.undo.pop().expect("length checked") {
                Undo::Provisional(old) => self.provisional_declarations = old,
                Undo::Promote(id, old) => match old {
                    Some(level) => { self.level_floor.insert(id, level); }
                    None => { self.level_floor.remove(&id); }
                },
                Undo::PromoteTypeScope(id, old) => match old {
                    Some(scope_id) => { self.type_scope_floor.insert(id, scope_id); }
                    None => { self.type_scope_floor.remove(&id); }
                },
                Undo::PromoteRowScope(id, old) => match old {
                    Some(scope_id) => { self.row_scope_floor.insert(id, scope_id); }
                    None => { self.row_scope_floor.remove(&id); }
                },
                Undo::PromoteIdxScope(id, old) => match old {
                    Some(scope_id) => { self.idx_scope_floor.insert(id, scope_id); }
                    None => { self.idx_scope_floor.remove(&id); }
                },
                Undo::PromotePropScope(id, old) => match old {
                    Some(scope_id) => { self.prop_scope_floor.insert(id, scope_id); }
                    None => { self.prop_scope_floor.remove(&id); }
                },
                Undo::PromoteFlexRegion(idx, old_depth) => {
                    self.flex_regions[idx].1 = old_depth;
                }
                Undo::NewType => { self.subst.pop(); }
                Undo::BindType(id, old) => { self.set_type(id, old); }
                Undo::NewRow => { self.row_subst.pop(); }
                Undo::BindRow(id, old) => self.row_subst[id] = old,
                Undo::NewIndex => { self.idx_subst.pop(); }
                Undo::BindIndex(id, old) => { self.set_index(id, old); }
                Undo::NewProp => { self.prop_subst.pop(); }
                Undo::BindProp(id, old) => { self.set_prop(id, old); }
                Undo::PushLacks => { self.lacks.pop(); }
                Undo::ReplaceLacks(old) => self.lacks = old,
                Undo::BindRegion(name, old) => match old {
                    Some(old) => { self.region_subst.insert(name, old); }
                    None => { self.region_subst.remove(&name); }
                },
                Undo::NewFlexRegion => { self.flex_regions.pop(); }
                Undo::PushFamilyEq => { self.pending_family_eqs.pop(); }
                Undo::PushClosedSkolemScope => { self.closed_skolem_scopes.pop(); }
            }
        }
        self.open_snapshots -= 1;
    }

    /// Keep every mutation made since `snapshot` and close it. An
    /// enclosing snapshot can still roll them back.
    pub fn commit(&mut self, snapshot: Snapshot) {
        assert_eq!(snapshot.depth, self.open_snapshots, "unifier snapshots close in LIFO order");
        self.open_snapshots -= 1;
        if self.open_snapshots == 0 {
            self.undo.clear();
        }
    }

    pub(crate) fn type_meta_watermark(&self) -> usize {
        self.subst.len()
    }

    /// An unresolved root must still belong to its actual creation ranges.
    /// The producer's checkpoint separately fences aliases made by older
    /// variables even when no skolem scope maintains level floors.
    pub(crate) fn type_meta_is_owned(&self, id: MetaId, owned: &[std::ops::Range<usize>]) -> bool {
        let owns = |index| owned.iter().any(|range| range.contains(&index));
        id.0 < self.subst.len() && self.subst[id.0].is_none() && owns(id.0)
            && owns(self.level_floor.get(&id.0).copied().unwrap_or(id.0))
    }

    /// Check real writes, including the producer's pre-selection aliases.
    /// Other inference namespaces and level changes never gain authority
    /// from a collection's ownership of fresh type variables.
    pub(crate) fn snapshot_changes_confined(
        &self, snapshot: &Snapshot, owned: &[std::ops::Range<usize>],
        solver_types: usize, evidence_index: Option<usize>,
    ) -> bool {
        if snapshot.depth > self.open_snapshots || solver_types > self.subst.len() { return false; }
        let Some(changes) = self.undo.get(snapshot.undo_len..) else { return false; };
        changes.iter().all(|change| match change {
            Undo::NewType => true,
            Undo::BindType(id, old) => old.is_none()
                && (*id >= solver_types || owned.iter().any(|range| range.contains(id))),
            Undo::BindIndex(id, old) => old.is_none() && evidence_index == Some(*id),
            Undo::Promote(..)
            | Undo::PromoteTypeScope(..)
            | Undo::PromoteRowScope(..)
            | Undo::PromoteIdxScope(..)
            | Undo::PromotePropScope(..)
            | Undo::PromoteFlexRegion(..)
            | Undo::Provisional(_)
            | Undo::NewRow
            | Undo::BindRow(..)
            | Undo::NewIndex | Undo::NewProp | Undo::BindProp(..) | Undo::PushLacks
            | Undo::ReplaceLacks(_) | Undo::BindRegion(..) | Undo::NewFlexRegion | Undo::PushFamilyEq
            | Undo::PushClosedSkolemScope => false,
        })
    }

    /// Record the inverse of a mutation, if any snapshot is open.
    #[inline]
    fn log(&mut self, undo: impl FnOnce() -> Undo) {
        if self.open_snapshots > 0 {
            self.undo.push(undo());
        }
    }

    /// Replace a type binding, keeping `pending_bindings` exact.
    fn set_type(&mut self, id: usize, value: Option<Ty>) -> Option<Ty> {
        let added = value.as_ref().is_some_and(Ty::has_declaration_pending);
        let old = std::mem::replace(&mut self.subst[id], value);
        let removed = old.as_ref().is_some_and(Ty::has_declaration_pending);
        self.pending_bindings = self.pending_bindings + usize::from(added) - usize::from(removed);
        old
    }

    /// Replace an index binding, keeping `pending_bindings` exact.
    fn set_index(&mut self, id: usize, value: Option<ITerm>) -> Option<ITerm> {
        let added = value.as_ref().is_some_and(ITerm::has_declaration_pending);
        let old = std::mem::replace(&mut self.idx_subst[id], value);
        let removed = old.as_ref().is_some_and(ITerm::has_declaration_pending);
        self.pending_bindings = self.pending_bindings + usize::from(added) - usize::from(removed);
        old
    }

    /// Replace a proposition binding, keeping `pending_bindings` exact.
    fn set_prop(&mut self, id: usize, value: Option<PTerm>) -> Option<PTerm> {
        let added = value.as_ref().is_some_and(PTerm::has_declaration_pending);
        let old = std::mem::replace(&mut self.prop_subst[id], value);
        let removed = old.as_ref().is_some_and(PTerm::has_declaration_pending);
        self.pending_bindings = self.pending_bindings + usize::from(added) - usize::from(removed);
        old
    }

    fn bind_type(&mut self, id: usize, ty: Ty) {
        let old = self.set_type(id, Some(ty));
        self.log(|| Undo::BindType(id, old));
    }

    pub(crate) fn provisional_declarations(&mut self, enabled: bool) {
        let old = std::mem::replace(&mut self.provisional_declarations, enabled);
        self.log(|| Undo::Provisional(old));
    }

    /// Does any binding mention provisional declaration evidence?
    pub(crate) fn has_declaration_pending(&self) -> bool {
        debug_assert_eq!(
            self.pending_bindings > 0,
            self.subst.iter().flatten().any(Ty::has_declaration_pending)
                || self.idx_subst.iter().flatten().any(ITerm::has_declaration_pending)
                || self.prop_subst.iter().flatten().any(PTerm::has_declaration_pending)
        );
        self.pending_bindings > 0
    }
    #[crate::grows_stack]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fresh(&mut self) -> Ty {
        let id = self.subst.len();
        self.subst.push(None);
        self.log(|| Undo::NewType);
        Ty::Meta(MetaId(id))
    }

    /// A fresh index-value metavariable, as a type (`?i` in index
    /// position).
    pub fn fresh_idx(&mut self) -> Ty {
        let id = self.idx_subst.len();
        self.idx_subst.push(None);
        self.log(|| Undo::NewIndex);
        Ty::Idx(Box::new(ITerm::MVar(id)))
    }

    /// A fresh proposition metavariable, as a type.
    pub fn fresh_prop(&mut self) -> Ty {
        let id = self.prop_subst.len();
        self.prop_subst.push(None);
        self.log(|| Undo::NewProp);
        Ty::Prp(Box::new(PTerm::MVar(id)))
    }

    /// A fresh index-value metavariable (the bare term form).
    pub fn fresh_idx_term(&mut self) -> ITerm {
        match self.fresh_idx() {
            Ty::Idx(i) => *i,
            other => panic!("fresh_idx returned {other}"),
        }
    }

    pub fn fresh_row(&mut self) -> EffRow {
        let id = self.row_subst.len();
        self.row_subst.push(None);
        self.log(|| Undo::NewRow);
        EffRow { labels: Vec::new(), tail: RowTail::Meta(RowMetaId(id)) }
    }

    /// Record a region name as flexible: the fresh name an instantiation
    /// gives a `forall`-bound region. Flexible names take the identity of
    /// the rigid region they are used at; rigid names never merge.
    pub fn note_flex_region(&mut self, name: impl Into<Interned>) {
        let name = name.into();
        if !self.flex_regions.iter().any(|(n, _)| *n == name) {
            self.flex_regions.push((name, self.skolem_scopes.len()));
            self.log(|| Undo::NewFlexRegion);
        }
    }

    /// Is this (resolved) region name still flexible: not yet pinned to a
    /// rigid identity?
    pub fn is_flex_region(&self, name: impl Into<Interned>) -> bool {
        let r = self.resolve_region(name.into());
        self.flex_regions.iter().any(|(n, _)| *n == r)
    }

    /// Follow the region-name substitution.
    #[crate::grows_stack]
    pub fn resolve_region(&self, r: impl Into<Interned>) -> Interned {
        let r = r.into();
        match self.region_subst.get(&r) {
            Some(next) => self.resolve_region(*next),
            None => r,
        }
    }

    fn region_skolem_escapes(&self, flex_depth: usize, rigid: Interned) -> Option<String> {
        let start = flex_depth.min(self.skolem_scopes.len());
        let target = rigid.as_str();
        for scope in &self.skolem_scopes[start..] {
            if scope.names.iter().any(|k| k == target) {
                return Some(format!(
                    "the region/clock variable `{}` would escape its `forall`",
                    skolem_spelling(target)
                ));
            }
        }
        None
    }

    /// Identify two region names. Equal names agree; a flexible name takes
    /// the other side's identity; two distinct rigid names (scope regions,
    /// memo groups, signature binders) never meet.
    pub fn unify_regions(&mut self, a: impl Into<Interned>, b: impl Into<Interned>) -> std::result::Result<(), String> {
        let ra = self.resolve_region(a);
        let rb = self.resolve_region(b);
        if ra == rb {
            return Ok(());
        }
        let a_depth = self.flex_regions.iter().find(|(n, _)| *n == ra).map(|(_, d)| *d);
        let b_depth = self.flex_regions.iter().find(|(n, _)| *n == rb).map(|(_, d)| *d);
        match (a_depth, b_depth) {
            (Some(da), Some(db)) => {
                if da <= db {
                    self.bind_region(rb, ra);
                } else {
                    self.bind_region(ra, rb);
                }
                Ok(())
            }
            (Some(da), None) => {
                if let Some(msg) = self.region_skolem_escapes(da, rb) {
                    return Err(msg);
                }
                self.bind_region(ra, rb);
                Ok(())
            }
            (None, Some(db)) => {
                if let Some(msg) = self.region_skolem_escapes(db, ra) {
                    return Err(msg);
                }
                self.bind_region(rb, ra);
                Ok(())
            }
            (None, None) => Err(format!("regions do not match: {ra} vs {rb}")),
        }
    }

    fn bind_region(&mut self, from: Interned, to: Interned) {
        if self.open_snapshots > 0 {
            let old = self.region_subst.insert(from, to);
            self.undo.push(Undo::BindRegion(from, old));
        } else {
            self.region_subst.insert(from, to);
        }
    }

    /// Register a closed or open type family rule set.
    pub fn register_type_family(&mut self, set: TypeFamilyRuleSet) {
        std::sync::Arc::make_mut(&mut self.type_families).insert(set.identity.clone(), set);
    }

    /// Add one equation to an open type family, checking for overlapping patterns.
    pub fn add_type_family_rule(
        &mut self,
        identity: &str,
        rule: TypeFamilyRule,
    ) -> std::result::Result<(), String> {
        let families = std::sync::Arc::make_mut(&mut self.type_families);
        let Some(existing_closed) = families.get(identity).map(|s| s.closed) else {
            return Err(format!("unknown type family {identity}"));
        };
        if existing_closed {
            return Err(format!(
                "cannot add `type instance` for closed type family {identity}"
            ));
        }
        // Check overlap against every existing rule for this family.
        let overlap = families
            .get(identity)
            .map(|set| {
                set.rules.iter().any(|prev| {
                    type_family_patterns_overlap(
                        &prev.lhs_args,
                        &prev.pat_vars,
                        &rule.lhs_args,
                        &rule.pat_vars,
                        families,
                    )
                })
            })
            .unwrap_or(false);
        if overlap {
            return Err(format!(
                "overlapping `type instance` for open type family {identity}"
            ));
        }
        if let Some(set) = families.get_mut(identity) {
            set.rules.push(rule);
        }
        Ok(())
    }

    /// Like a closed family equation, an earlier dictionary head only
    /// stops blocking a later one when no future substitution can match.
    pub(crate) fn class_apart(&self, head: &ClassApp, params: &[String], wanted: &ClassApp) -> bool {
        head.class != wanted.class
            || tys_robinson_apart_spines(&head.args, params, &wanted.args, &[], &self.type_families)
    }

    pub(crate) fn tys_apart(&self, a: &Ty, b: &Ty) -> bool {
        let az = self.zonk(a);
        let bz = self.zonk(b);
        tys_robinson_apart_spines(std::slice::from_ref(&az), &[], std::slice::from_ref(&bz), &[], &self.type_families)
    }

    pub fn is_type_family(&self, identity: &str) -> bool {
        self.type_families.contains_key(identity)
    }

    pub fn has_type_families(&self) -> bool {
        !self.type_families.is_empty()
    }

    pub fn defer_stuck_families(&self) -> bool {
        self.defer_stuck_families
    }

    pub fn set_defer_stuck_families(&mut self, enabled: bool) {
        self.defer_stuck_families = enabled;
    }

    pub fn family_eq_span(&self) -> Option<Span> {
        self.family_eq_span
    }

    pub fn set_family_eq_span(&mut self, span: Option<Span>) -> Option<Span> {
        std::mem::replace(&mut self.family_eq_span, span)
    }

    pub fn take_pending_family_eqs(&mut self) -> Vec<(Ty, Ty, Option<Span>)> {
        std::mem::take(&mut self.pending_family_eqs)
    }

    pub fn pending_family_eqs_empty(&self) -> bool {
        self.pending_family_eqs.is_empty()
    }

    pub fn set_pending_family_eqs(&mut self, eqs: Vec<(Ty, Ty, Option<Span>)>) {
        self.pending_family_eqs = eqs;
    }

    pub fn is_stuck_family_ty(&self, ty: &Ty) -> bool {
        let z = self.shallow_ref(ty);
        match z {
            Ty::Adt(head, args) if self.type_families.contains_key(head.as_str()) => {
                args.iter().any(|a| !self.free_metas(a).is_empty())
            }
            _ => false,
        }
    }

    pub fn type_family_rules(&self, identity: &str) -> Option<&TypeFamilyRuleSet> {
        self.type_families.get(identity)
    }

    /// Register a promoted pure function for native compile-time evaluation.
    pub fn register_promoted_fn(&mut self, func: crate::promote::PromotedFn) {
        self.promoted.register(func);
    }

    /// Remove a promoted pure function (e.g., if body checking finds uncancellable divergence).
    pub fn unregister_promoted_fn(&mut self, identity: &str) {
        self.promoted.unregister(identity);
    }

    pub fn promoted_fn(&self, identity: &str) -> Option<&crate::promote::PromotedFn> {
        self.promoted.get(identity)
    }

    pub fn promoted_env(&self) -> &crate::promote::PromotedEnv {
        &self.promoted
    }

    fn match_family_rule(&self, identity: &str, args: &[Ty]) -> Option<TypeFamilyRhs> {
        let set = self.type_families.get(identity)?;
        if args.len() != set.arity {
            return None;
        }
        for rule in &set.rules {
            let mut ty_env = HashMap::new();
            let mut idx_env = HashMap::new();
            let mut row_env = HashMap::new();
            let matched = rule
                .lhs_args
                .iter()
                .zip(args.iter())
                .all(|(p, a)| match_ty_pat(p, a, &rule.pat_vars, &mut ty_env, &mut idx_env, &mut row_env));
            if matched {
                return Some(match &rule.rhs {
                    TypeFamilyRhs::Type(t) => TypeFamilyRhs::Type(subst_family_ty(t, &ty_env, &idx_env, &row_env)),
                    TypeFamilyRhs::Idx(i) => TypeFamilyRhs::Idx(subst_family_idx(i, &ty_env, &idx_env, &row_env)),
                });
            }
            if set.closed {
                // In a closed type family, we may only fall through to later
                // equations if the current equation is definitely apart from `args`.
                let apart = tys_robinson_apart_spines(
                    &rule.lhs_args,
                    &rule.pat_vars,
                    args,
                    &[],
                    &self.type_families,
                );
                if !apart {
                    return None;
                }
            }
        }
        None
    }

    fn reduce_type_family_head(&self, mut ty: Ty) -> Ty {
        if self.type_families.is_empty() && self.promoted.is_empty() {
            return ty;
        }
        let mut fuel = TYPE_FAMILY_FUEL;
        while fuel > 0 {
            let cur = self.shallow_ref(&ty).clone();
            match cur {
                Ty::Adt(ref head, ref args) if self.type_families.contains_key(head.as_str()) => {
                    let table = FamilyTable::new();
                    let zargs = args.iter().map(|a| self.zonk_in(a, None, fuel, &table)).collect();
                    return self.zonk_family_fuel(head, zargs, None, fuel, &table);
                }
                Ty::Adt(ref head, ref args) => {
                    if let Some(fn_id) = head.as_str().strip_prefix(crate::promote::PROMOTED_FN_PREFIX) {
                        let zargs: Vec<Ty> = args.iter().map(|a| self.zonk(a)).collect();
                        let unchanged = Ty::Adt(head.clone(), zargs.clone());
                        if let Some(next) = self.promoted.eval_to_ty(fn_id, &zargs) {
                            if next != unchanged {
                                ty = next;
                                fuel -= 1;
                                continue;
                            }
                        }
                        return unchanged;
                    }
                    return cur;
                }
                other => return other,
            }
        }
        ty
    }

    /// Follow metavar bindings one level and reduce any top-level type family application.
    fn shallow(&self, ty: &Ty) -> Ty {
        let base = self.shallow_ref(ty).clone();
        self.reduce_type_family_head(base)
    }

    /// Follow metavar bindings one level without copying the result.
    fn shallow_ref<'a>(&'a self, mut ty: &'a Ty) -> &'a Ty {
        while let Ty::Meta(MetaId(m)) = ty {
            match self.subst.get(*m).and_then(|s| s.as_ref()) {
                Some(t) => ty = t,
                None => break,
            }
        }
        ty
    }

    /// Follow index metavariable bindings.
    pub fn resolve_idx(&self, t: &ITerm) -> ITerm {
        self.resolve_idx_types(t, &mut |ty| self.zonk(ty))
    }

    #[crate::grows_stack]
    fn resolve_idx_types(&self, t: &ITerm, map: &mut dyn FnMut(&Ty) -> Ty) -> ITerm {
        self.resolve_idx_types_fuel(t, map, TYPE_FAMILY_FUEL, &FamilyTable::new())
    }

    #[crate::grows_stack]
    fn resolve_idx_types_fuel(
        &self, t: &ITerm, map: &mut dyn FnMut(&Ty) -> Ty, fuel: u32, table: &FamilyTable<ITerm>,
    ) -> ITerm {
        match t {
            ITerm::Inst(call) => {
                let types = call.types.iter().map(&mut *map).collect();
                let dictionaries = call.dictionaries.iter().map(|term| self.resolve_idx_types_fuel(term, map, fuel, table)).collect();
                let arguments = call.arguments.iter().map(|argument| match argument {
                    IndexArgument::Value { value, carrier, runtime } => {
                        let carrier = map(carrier);
                        IndexArgument::Value { value: self.resolve_idx_types_fuel(value, map, fuel, table), carrier, runtime: *runtime }
                    }
                    IndexArgument::Evidence(value) => IndexArgument::Evidence(self.resolve_idx_types_fuel(value, map, fuel, table)),
                    _ => argument.map(map, &mut |term| term.clone()),
                }).collect();
                ITerm::Inst(Box::new(IndexInstantiation { head: call.head.clone(), types, dictionaries, arguments }))
            }
            ITerm::Lam(name, body) => ITerm::Lam(name.clone(), Box::new(self.resolve_idx_types_fuel(body, map, fuel, table))),
            ITerm::MVar(m) => match self.idx_subst.get(*m).and_then(|s| s.as_ref()) {
                Some(next) => self.resolve_idx_types_fuel(next, map, fuel, table),
                None => t.clone(),
            },
            ITerm::App(f, args) => {
                ITerm::App(
                    Box::new(self.resolve_idx_types_fuel(f, map, fuel, table)),
                    args.iter().map(|a| self.resolve_idx_types_fuel(a, map, fuel, table)).collect(),
                )
            }
            ITerm::Bin(op, a, b) => ITerm::Bin(
                *op,
                Box::new(self.resolve_idx_types_fuel(a, map, fuel, table)),
                Box::new(self.resolve_idx_types_fuel(b, map, fuel, table)),
            ),
            ITerm::TyFamily(name, args) => {
                let zargs: Vec<Ty> = args.iter().map(&mut *map).collect();
                table.reduce(name, &zargs, fuel, false,
                    || ITerm::TyFamily(*name, zargs.clone()),
                    || self.reduce_idx_family_fuel(name, &zargs, map, fuel, table))
            }
            ITerm::Proj(base, field) => ITerm::Proj(Box::new(self.resolve_idx_types_fuel(base, map, fuel, table)), field.clone()),
            ITerm::Force(inner) => ITerm::Force(Box::new(self.resolve_idx_types_fuel(inner, map, fuel, table))),
            ITerm::Delay(body) => ITerm::Delay(Box::new(self.resolve_idx_types_fuel(body, map, fuel, table))),
            ITerm::Codata(name, fields) => ITerm::Codata(
                name.clone(),
                fields.iter().map(|(k, v)| (k.clone(), self.resolve_idx_types_fuel(v, map, fuel, table))).collect(),
            ),
            other => other.clone(),
        }
    }

    #[crate::grows_stack]
    fn reduce_idx_family_fuel(
        &self,
        name: &Interned,
        zargs: &[Ty],
        map: &mut dyn FnMut(&Ty) -> Ty,
        fuel: u32,
        table: &FamilyTable<ITerm>,
    ) -> ITerm {
        if fuel == 0 {
            return ITerm::TyFamily(name.clone(), zargs.to_vec());
        }
        if let Some(fn_id) = name.as_str().strip_prefix(crate::promote::PROMOTED_FN_PREFIX) {
            if let Some(next) = self.promoted.eval_to_iterm(fn_id, zargs) {
                let unchanged = ITerm::TyFamily(name.clone(), zargs.to_vec());
                if next != unchanged {
                    return self.resolve_idx_types_fuel(&next, map, fuel - 1, table).normalize();
                }
            }
            return ITerm::TyFamily(name.clone(), zargs.to_vec());
        }
        if self.type_families.is_empty() {
            return ITerm::TyFamily(name.clone(), zargs.to_vec());
        }
        if let Some(TypeFamilyRhs::Idx(next)) = self.match_family_rule(name.as_str(), zargs) {
            return self.resolve_idx_types_fuel(&next, map, fuel - 1, table).normalize();
        }
        ITerm::TyFamily(name.clone(), zargs.to_vec())
    }

    /// Follow proposition metavariable bindings.
    pub fn resolve_prop(&self, p: &PTerm) -> PTerm {
        self.resolve_prop_types(p, &mut |ty| self.zonk(ty))
    }

    #[crate::grows_stack]
    fn resolve_prop_types(&self, p: &PTerm, map: &mut dyn FnMut(&Ty) -> Ty) -> PTerm {
        match p {
            PTerm::MVar(m) => match self.prop_subst.get(*m).and_then(|s| s.as_ref()) {
                Some(next) => self.resolve_prop_types(next, map),
                None => p.clone(),
            },
            PTerm::Cmp(op, a, b) => PTerm::Cmp(
                *op,
                Box::new(self.resolve_idx_types(a, map)),
                Box::new(self.resolve_idx_types(b, map)),
            ),
            PTerm::Eq(a, b) => {
                PTerm::Eq(Box::new(self.resolve_idx_types(a, map)), Box::new(self.resolve_idx_types(b, map)))
            }
            PTerm::Bisim(ty, a, b) => PTerm::Bisim(
                Box::new(map(ty)),
                Box::new(self.resolve_idx_types(a, map)),
                Box::new(self.resolve_idx_types(b, map)),
            ),
            PTerm::Not(q) => PTerm::Not(Box::new(self.resolve_prop_types(q, map))),
            PTerm::And(a, b) => PTerm::And(
                Box::new(self.resolve_prop_types(a, map)),
                Box::new(self.resolve_prop_types(b, map)),
            ),
            PTerm::Or(a, b) => PTerm::Or(
                Box::new(self.resolve_prop_types(a, map)),
                Box::new(self.resolve_prop_types(b, map)),
            ),
            PTerm::Implies(a, b) => PTerm::Implies(
                Box::new(self.resolve_prop_types(a, map)),
                Box::new(self.resolve_prop_types(b, map)),
            ),
            PTerm::Iff(a, b) => PTerm::Iff(
                Box::new(self.resolve_prop_types(a, map)),
                Box::new(self.resolve_prop_types(b, map)),
            ),
            PTerm::Forall(x, ty, body) => PTerm::Forall(
                x.clone(),
                Box::new(map(ty)),
                Box::new(self.resolve_prop_types(body, map)),
            ),
            PTerm::Exists(x, ty, body) => PTerm::Exists(
                x.clone(),
                Box::new(map(ty)),
                Box::new(self.resolve_prop_types(body, map)),
            ),
            PTerm::App(name, args) => PTerm::App(
                name.clone(),
                args.iter().map(|a| self.resolve_idx_types(a, map)).collect(),
            ),
            PTerm::Pred(pf, a) => PTerm::Pred(*pf, Box::new(self.resolve_idx_types(a, map))),
            other => other.clone(),
        }
    }

    #[crate::grows_stack]
    fn idx_occurs(&self, id: usize, t: &ITerm) -> bool {
        match self.resolve_idx(t) {
            ITerm::Inst(call) => {
                let mut metas = Vec::new();
                for ty in call.embedded_types() { ty.free_idx_metas(&mut metas); }
                metas.contains(&id) || call.terms().any(|term| self.idx_occurs(id, term))
            }
            ITerm::Lam(_, body) | ITerm::Proj(body, _) | ITerm::Force(body) | ITerm::Delay(body) => self.idx_occurs(id, &body),
            ITerm::Codata(_, fields) => fields.iter().any(|(_, v)| self.idx_occurs(id, v)),
            ITerm::MVar(m) => m == id,
            ITerm::App(f, args) => {
                self.idx_occurs(id, &f) || args.iter().any(|a| self.idx_occurs(id, a))
            }
            ITerm::Bin(_, a, b) => self.idx_occurs(id, &a) || self.idx_occurs(id, &b),
            ITerm::TyFamily(_, args) => {
                let mut metas = Vec::new();
                for ty in args {
                    ty.free_idx_metas(&mut metas);
                }
                metas.contains(&id)
            }
            _ => false,
        }
    }

    #[crate::grows_stack]
    fn prop_occurs(&self, id: usize, p: &PTerm) -> bool {
        match self.resolve_prop(p) {
            PTerm::MVar(m) => m == id,
            PTerm::Cmp(_, a, b) | PTerm::Eq(a, b) => {
                self.prop_occurs_index(id, &a) || self.prop_occurs_index(id, &b)
            }
            PTerm::Bisim(ty, a, b) => {
                self.prop_occurs_type(id, &ty) || self.prop_occurs_index(id, &a) || self.prop_occurs_index(id, &b)
            }
            PTerm::Pred(_, term) => self.prop_occurs_index(id, &term),
            PTerm::Not(q) => self.prop_occurs(id, &q),
            PTerm::And(a, b) | PTerm::Or(a, b) | PTerm::Implies(a, b) | PTerm::Iff(a, b) => {
                self.prop_occurs(id, &a) || self.prop_occurs(id, &b)
            }
            PTerm::Forall(_, ty, body) | PTerm::Exists(_, ty, body) => {
                self.prop_occurs_type(id, &ty) || self.prop_occurs(id, &body)
            }
            PTerm::App(_, args) => args.iter().any(|a| self.prop_occurs_index(id, a)),
            _ => false,
        }
    }

    #[crate::grows_stack]
    fn prop_occurs_index(&self, id: usize, term: &ITerm) -> bool {
        let mut found = false;
        self.resolve_idx(term).visit_types(&mut |ty| found |= self.prop_occurs_type(id, ty));
        found
    }

    #[crate::grows_stack]
    fn prop_occurs_type(&self, id: usize, ty: &Ty) -> bool {
        match self.shallow_ref(ty) {
            Ty::Prp(prop) => self.prop_occurs(id, &prop),
            Ty::Idx(term) => self.prop_occurs_index(id, &term),
            Ty::Adt(_, args) | Ty::Tuple(args) => args.iter().any(|ty| self.prop_occurs_type(id, ty)),
            Ty::App(head, args) => self.prop_occurs_type(id, &head) || args.iter().any(|ty| self.prop_occurs_type(id, ty)),
            Ty::Fun(dom, _, _, cod) | Ty::Pi { dom, cod, .. } | Ty::Sigma { dom, cod, .. } => self.prop_occurs_type(id, &dom) || self.prop_occurs_type(id, &cod),
            Ty::Forall(scheme) => self.prop_occurs_type(id, &scheme.ty),
            Ty::Qual(ctx, body) => ctx.iter().any(|(_, c)| c.args.iter().any(|a| self.prop_occurs_type(id, a))) || self.prop_occurs_type(id, body),
            Ty::Thunk { inner, .. } | Ty::Lazy { inner, .. } | Ty::Later { inner, .. } | Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Via(inner, _) => self.prop_occurs_type(id, &inner),
            Ty::Ptr { pointee, .. } => self.prop_occurs_type(id, &pointee),
            Ty::Handler { input, output, .. } => self.prop_occurs_type(id, &input) || self.prop_occurs_type(id, &output),
            _ => false,
        }
    }

    /// Bind an index metavariable.
    pub fn bind_idx(&mut self, id: usize, t: ITerm) -> std::result::Result<(), String> {
        let t = self.resolve_idx(&t);
        if !self.provisional_declarations && t.has_declaration_pending() {
            return Err("provisional declaration evidence cannot bind a checked index".into());
        }
        if matches!(t, ITerm::MVar(other) if other == id) { return Ok(()); }
        if self.idx_occurs(id, &t) {
            return Err(crate::diagnostic!(
                "cannot construct infinite index: ?i{} in {}", id, t
            ));
        }
        if !self.skolem_scopes.is_empty() {
            let floor = self.idx_scope_floor.get(&id).copied();
            if let Some(start_idx) = self
                .skolem_scopes
                .iter()
                .position(|scope| id < scope.idx_wm || floor.is_some_and(|f| f <= scope.id))
            {
                let z = self.zonk(&Ty::Idx(Box::new(t.clone())));
                if let Some(skolem) = self.skolem_scopes[start_idx..]
                    .iter()
                    .flat_map(|scope| &scope.names)
                    .find(|k| z.mentions_skolem(k))
                {
                    return Err(crate::diagnostic!(
                        "the polymorphic type variable `{}` would escape its `forall` (through {})",
                        skolem_spelling(skolem),
                        z
                    ));
                }
                self.promote_metas_scope(&z, start_idx, None);
            }
        }
        let old = self.set_index(id, Some(t));
        self.log(|| Undo::BindIndex(id, old));
        Ok(())
    }

    /// Bind a proposition metavariable.
    pub fn bind_prop(&mut self, id: usize, p: PTerm) -> std::result::Result<(), String> {
        let p = self.resolve_prop(&p);
        if !self.provisional_declarations && p.has_declaration_pending() {
            return Err("provisional declaration evidence cannot bind a checked proposition".into());
        }
        if matches!(p, PTerm::MVar(other) if other == id) { return Ok(()); }
        if self.prop_occurs(id, &p) {
            return Err(crate::diagnostic!(
                "cannot construct infinite proposition: ?p{} in {}", id, p
            ));
        }
        if !self.skolem_scopes.is_empty() {
            let floor = self.prop_scope_floor.get(&id).copied();
            if let Some(start_idx) = self
                .skolem_scopes
                .iter()
                .position(|scope| id < scope.prop_wm || floor.is_some_and(|f| f <= scope.id))
            {
                let z = self.zonk(&Ty::Prp(Box::new(p.clone())));
                if let Some(skolem) = self.skolem_scopes[start_idx..]
                    .iter()
                    .flat_map(|scope| &scope.names)
                    .find(|k| z.mentions_skolem(k))
                {
                    return Err(crate::diagnostic!(
                        "the polymorphic type variable `{}` would escape its `forall` (through {})",
                        skolem_spelling(skolem),
                        z
                    ));
                }
                self.promote_metas_scope(&z, start_idx, None);
            }
        }
        let old = self.set_prop(id, Some(p));
        self.log(|| Undo::BindProp(id, old));
        Ok(())
    }

    /// Unify two index terms: metavariables bind, everything else is
    /// structural with definitional-equality validation. Heuristic
    /// bindings (inverting `?k + 1` against a numeral) are guesses that
    /// the final conversion check must confirm.
    #[crate::grows_stack]
    pub fn unify_idx(&mut self, a: &ITerm, b: &ITerm) -> std::result::Result<(), String> {
        let snapshot = self.snapshot();
        if let Err(error) = self.unify_idx_raw(a, b) {
            self.rollback_to(snapshot);
            return Err(error);
        }
        let left = self.resolve_idx(a);
        let right = self.resolve_idx(b);
        if left.eq(&right) || (self.provisional_declarations && (left.has_declaration_pending() || right.has_declaration_pending())) {
            self.commit(snapshot);
            Ok(())
        } else {
            self.rollback_to(snapshot);
            Err(crate::diagnostic!(
                "index mismatch: {} vs {}",
                self.resolve_idx(a),
                self.resolve_idx(b)
            ))
        }
    }

    #[crate::grows_stack]
    fn unify_idx_raw(&mut self, a: &ITerm, b: &ITerm) -> std::result::Result<(), String> {
        let a = self.resolve_idx(a);
        let b = self.resolve_idx(b);
        if !self.provisional_declarations && (a.has_declaration_pending() || b.has_declaration_pending()) {
            return Err("provisional declaration evidence is not a checked index".into());
        }
        match (&a, &b) {
            (ITerm::MVar(m), _) => self.bind_idx(*m, b),
            (_, ITerm::MVar(m)) => self.bind_idx(*m, a),
            _ if self.provisional_declarations && (a.has_declaration_pending() || b.has_declaration_pending()) => Ok(()),
            (ITerm::Var(x), ITerm::Var(y)) if x == y => Ok(()),
            (ITerm::LocalValue(x), ITerm::LocalValue(y)) if x == y => Ok(()),
            (ITerm::Evidence(x), ITerm::Evidence(y)) if x == y => Ok(()),
            (ITerm::Num(x), ITerm::Num(y)) if x == y => Ok(()),
            (ITerm::Fn(x), ITerm::Fn(y)) if x == y => Ok(()),
            (ITerm::Inst(x), ITerm::Inst(y)) if x.head == y.head && x.types.len() == y.types.len()
                && x.dictionaries.len() == y.dictionaries.len() && x.arguments.len() == y.arguments.len() && x.arguments.iter().zip(&y.arguments).all(|(a, b)| a.kind() == b.kind()) => {
                for (a, b) in x.embedded_types().zip(y.embedded_types()) { self.unify_inner(&a, &b)?; }
                for (a, b) in x.terms().zip(y.terms()) { self.unify_idx_raw(a, b)?; }
                Ok(())
            }
            (ITerm::App(f, xs), ITerm::App(g, ys)) if xs.len() == ys.len() => {
                self.unify_idx_raw(f, g)?;
                for (x, y) in xs.iter().zip(ys) {
                    self.unify_idx_raw(x, y)?;
                }
                Ok(())
            }
            (ITerm::Bin(op, x, y), ITerm::Bin(op2, u, v)) if op == op2 => {
                self.unify_idx_raw(x, u)?;
                self.unify_idx_raw(y, v)
            }
            (ITerm::TyFamily(f1, a1), ITerm::TyFamily(f2, a2)) if f1 == f2 && a1.len() == a2.len() => {
                for (x, y) in a1.iter().zip(a2.iter()) {
                    self.unify_inner(x, y)?;
                }
                Ok(())
            }
            (ITerm::Proj(x, f1), ITerm::Proj(y, f2)) if f1 == f2 => self.unify_idx_raw(x, y),
            (ITerm::Force(x), ITerm::Force(y)) => self.unify_idx_raw(x, y),
            (ITerm::Delay(x), ITerm::Delay(y)) => self.unify_idx_raw(x, y),
            (ITerm::Codata(n1, fs1), ITerm::Codata(n2, fs2))
                if n1 == n2 && fs1.len() == fs2.len() && fs1.iter().zip(fs2.iter()).all(|((k1, _), (k2, _))| k1 == k2) =>
            {
                for ((_, v1), (_, v2)) in fs1.iter().zip(fs2.iter()) {
                    self.unify_idx_raw(v1, v2)?;
                }
                Ok(())
            }
            _ => {
                // Inversion heuristics: arithmetic with one unknown
                // reduces to the other side (validated by conversion).
                if let Some((m, rhs)) = idx_invert(&a, &b) {
                    return self.bind_idx(m, rhs);
                }
                if let Some((m, rhs)) = idx_invert(&b, &a) {
                    return self.bind_idx(m, rhs);
                }
                if a.eq(&b) {
                    Ok(())
                } else {
                    Err(crate::diagnostic!("index mismatch: {} vs {}", a, b))
                }
            }
        }
    }

    /// Unify two propositions (validated like index terms).
    #[crate::grows_stack]
    pub fn unify_prop(&mut self, a: &PTerm, b: &PTerm) -> std::result::Result<(), String> {
        let snapshot = self.snapshot();
        if let Err(error) = self.unify_prop_raw(a, b) {
            self.rollback_to(snapshot);
            return Err(error);
        }
        let left = self.resolve_prop(a);
        let right = self.resolve_prop(b);
        if left.eq(&right) || (self.provisional_declarations && (left.has_declaration_pending() || right.has_declaration_pending())) {
            self.commit(snapshot);
            Ok(())
        } else {
            self.rollback_to(snapshot);
            Err(crate::diagnostic!(
                "propositions do not match: {} vs {}",
                self.resolve_prop(a),
                self.resolve_prop(b)
            ))
        }
    }

    #[crate::grows_stack]
    fn unify_prop_raw(&mut self, a: &PTerm, b: &PTerm) -> std::result::Result<(), String> {
        let a = self.resolve_prop(a);
        let b = self.resolve_prop(b);
        if !self.provisional_declarations && (a.has_declaration_pending() || b.has_declaration_pending()) {
            return Err("provisional declaration evidence is not a checked proposition".into());
        }
        match (&a, &b) {
            (PTerm::MVar(m), _) => self.bind_prop(*m, b),
            (_, PTerm::MVar(m)) => self.bind_prop(*m, a),
            (PTerm::Var(x), PTerm::Var(y)) if x == y => Ok(()),
            (PTerm::Cmp(op, x, y), PTerm::Cmp(op2, u, v)) if op == op2 => {
                self.unify_idx(x, u)?;
                self.unify_idx(y, v)
            }
            (PTerm::Eq(x, y), PTerm::Eq(u, v))
            | (PTerm::Eq(x, y), PTerm::Cmp(IdxCmp::Eq, u, v))
            | (PTerm::Cmp(IdxCmp::Eq, x, y), PTerm::Eq(u, v)) => {
                self.unify_idx(x, u)?;
                self.unify_idx(y, v)
            }
            (PTerm::Bisim(t1, x, y), PTerm::Bisim(t2, u, v)) => {
                self.unify_inner(t1, t2)?;
                self.unify_idx(x, u)?;
                self.unify_idx(y, v)
            }
            (PTerm::Not(x), PTerm::Not(y)) => self.unify_prop(x, y),
            (PTerm::And(x, y), PTerm::And(u, v))
            | (PTerm::Or(x, y), PTerm::Or(u, v))
            | (PTerm::Implies(x, y), PTerm::Implies(u, v))
            | (PTerm::Iff(x, y), PTerm::Iff(u, v)) => {
                self.unify_prop(x, u)?;
                self.unify_prop(y, v)
            }
            (PTerm::Forall(x1, t1, b1), PTerm::Forall(x2, t2, b2))
            | (PTerm::Exists(x1, t1, b1), PTerm::Exists(x2, t2, b2)) => {
                self.unify_inner(t1, t2)?;
                let mut name = "$q".to_string();
                while b1.mentions(&name) || b2.mentions(&name) || name == *x1 || name == *x2 {
                    name.push('$');
                }
                let fresh = ITerm::Var(name.into());
                self.unify_prop(&b1.subst(x1, &fresh), &b2.subst(x2, &fresh))
            }
            (PTerm::App(f1, a1), PTerm::App(f2, a2)) if f1 == f2 && a1.len() == a2.len() => {
                for (x, y) in a1.iter().zip(a2.iter()) {
                    self.unify_idx(x, y)?;
                }
                Ok(())
            }
            (PTerm::Pred(pf, x), PTerm::Pred(pf2, y)) if pf == pf2 => self.unify_idx(x, y),
            _ => {
                if a.eq(&b) {
                    Ok(())
                } else {
                    Err(crate::diagnostic!("propositions do not match: {} vs {}", a, b))
                }
            }
        }
    }

    /// Definitional equality (conversion) on resolved types: beta (at
    /// elaboration), iota on numerals, proof irrelevance for `Prop`
    /// components, and syntactic equality elsewhere. Terminating by
    /// construction: conversion never unfolds user definitions
    /// (decision D28).
    pub fn conv_eq(&self, a: &Ty, b: &Ty) -> bool {
        ty_eq(&self.zonk(a), &self.zonk(b))
    }

    /// Resolve a row's tail through the row substitution, flattening the
    /// labels a bound tail contributes. Label region arguments follow the
    /// region-name substitution, so two labels of one head and one resolved
    /// identity collapse.
    #[crate::grows_stack]
    pub fn resolve_row(&self, row: &EffRow) -> EffRow {
        let canon = |l: &EffLabel| EffLabel {
            head: l.head.clone(),
            arg: l.arg.as_ref().map(|a| self.resolve_region(a)),
            ty_arg: l.ty_arg.as_ref().map(|t| Box::new(self.zonk(t))),
        };
        let mut labels = Vec::new();
        for l in &row.labels {
            let l = canon(l);
            if !labels.contains(&l) {
                labels.push(l);
            }
        }
        let mut tail = row.tail.clone();
        loop {
            if let RowTail::Join(parts) = &tail {
                let mut tails = Vec::new();
                for part in parts {
                    let sub = self.resolve_row(&EffRow { labels: vec![], tail: part.clone() });
                    for label in sub.labels {
                        if !labels.contains(&label) { labels.push(label); }
                    }
                    tails.push(sub.tail);
                }
                tail = RowTail::join(tails);
                break;
            }
            match tail {
                RowTail::Meta(m) => match self.row_subst.get(m.0).and_then(|s| s.as_ref()) {
                    Some(r) => {
                        for l in &r.labels {
                            let l = canon(l);
                            if !labels.contains(&l) {
                                labels.push(l);
                            }
                        }
                        tail = r.tail.clone();
                    }
                    None => break,
                },
                _ => break,
            }
        }
        labels.sort_by(|a, b| a.to_string().cmp(&b.to_string()));
        EffRow { labels, tail }
    }

    /// Whether a type uses only type/row metavariables allocated in this
    /// store. A private inference fork may export a type only after its new
    /// variables have been solved away; this also covers rows created by
    /// unification, rather than just the initially instantiated parameters.
    pub(crate) fn watermarks(&self) -> MetaWatermarks {
        MetaWatermarks {
            subst: self.subst.len(),
            row_subst: self.row_subst.len(),
            idx_subst: self.idx_subst.len(),
            prop_subst: self.prop_subst.len(),
            flex_regions: self.flex_regions.len(),
        }
    }

    /// Reclaim metavariables allocated after `wm` once no surviving type,
    /// scheme, or constraint references them.
    pub(crate) fn reclaim_to(&mut self, wm: &MetaWatermarks) {
        if self.open_snapshots > 0
            || self.pending_bindings > 0
            || !self.skolem_scopes.is_empty()
            || !self.closed_skolem_scopes.is_empty()
        {
            return;
        }
        self.subst.truncate(wm.subst);
        self.row_subst.truncate(wm.row_subst);
        self.idx_subst.truncate(wm.idx_subst);
        self.prop_subst.truncate(wm.prop_subst);
        self.lacks.retain(|(id, _)| id.0 < wm.row_subst);
        self.level_floor.retain(|&id, _| id < wm.subst);
        self.type_scope_floor.retain(|&id, _| id < wm.subst);
        self.row_scope_floor.retain(|&id, _| id < wm.row_subst);
        self.idx_scope_floor.retain(|&id, _| id < wm.idx_subst);
        self.prop_scope_floor.retain(|&id, _| id < wm.prop_subst);
        if wm.flex_regions < self.flex_regions.len() {
            for (r, _) in self.flex_regions.drain(wm.flex_regions..) {
                self.region_subst.remove(&r);
            }
        }
    }

    pub(crate) fn owns_type_metas_before(&self, ty: &Ty, wm: &MetaWatermarks) -> bool {
        let mut metas = Vec::new();
        ty.free_metas(&mut metas);
        metas.into_iter().all(|meta| match meta {
            EitherMeta::Type(id) => id.0 < wm.subst,
            EitherMeta::Row(id) => id.0 < wm.row_subst,
        })
    }

    /// An exported index telescope must not retain private inference
    /// variables in any namespace, including its dictionary type arguments.
    pub(crate) fn owns_all_metas(&self, ty: &Ty) -> bool {
        self.owns_all_metas_before(ty, &self.watermarks())
    }

    pub(crate) fn owns_all_metas_before(&self, ty: &Ty, wm: &MetaWatermarks) -> bool {
        self.owns_type_metas_before(ty, wm) && self.owns_value_metas_in_type_before(ty, wm)
    }

    #[crate::grows_stack]
    fn owns_value_metas_in_type_before(&self, ty: &Ty, wm: &MetaWatermarks) -> bool {
        match ty {
            Ty::Idx(term) => self.owns_index_metas_before(term, wm),
            Ty::Prp(prop) => self.owns_proposition_metas_before(prop, wm),
            Ty::Adt(_, args) | Ty::Tuple(args) => args.iter().all(|ty| self.owns_value_metas_in_type_before(ty, wm)),
            Ty::App(head, args) => self.owns_value_metas_in_type_before(head, wm) && args.iter().all(|ty| self.owns_value_metas_in_type_before(ty, wm)),
            Ty::Fun(dom, _, _, cod) | Ty::Pi { dom, cod, .. } | Ty::Sigma { dom, cod, .. } => self.owns_value_metas_in_type_before(dom, wm) && self.owns_value_metas_in_type_before(cod, wm),
            Ty::Forall(scheme) => self.owns_value_metas_in_type_before(&scheme.ty, wm),
            Ty::Qual(ctx, body) => ctx.iter().all(|(_, c)| c.args.iter().all(|a| self.owns_value_metas_in_type_before(a, wm))) && self.owns_value_metas_in_type_before(body, wm),
            Ty::Thunk { inner, .. } | Ty::Lazy { inner, .. } | Ty::Later { inner, .. } | Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Via(inner, _) => self.owns_value_metas_in_type_before(inner, wm),
            Ty::Ptr { pointee, .. } => self.owns_value_metas_in_type_before(pointee, wm),
            Ty::Handler { input, output, .. } => self.owns_value_metas_in_type_before(input, wm) && self.owns_value_metas_in_type_before(output, wm),
            _ => true,
        }
    }

    #[crate::grows_stack]
    fn owns_index_metas_before(&self, term: &ITerm, wm: &MetaWatermarks) -> bool {
        match term {
            ITerm::MVar(id) => *id < wm.idx_subst,
            ITerm::Inst(call) => call.embedded_types().all(|ty| self.owns_value_metas_in_type_before(&ty, wm)) && call.terms().all(|term| self.owns_index_metas_before(term, wm)),
            ITerm::App(head, args) => self.owns_index_metas_before(head, wm) && args.iter().all(|term| self.owns_index_metas_before(term, wm)),
            ITerm::Lam(_, body) | ITerm::Proj(body, _) | ITerm::Force(body) | ITerm::Delay(body) => self.owns_index_metas_before(body, wm),
            ITerm::Codata(_, fields) => fields.iter().all(|(_, v)| self.owns_index_metas_before(v, wm)),
            ITerm::Bin(_, a, b) => self.owns_index_metas_before(a, wm) && self.owns_index_metas_before(b, wm),
            ITerm::TyFamily(_, args) => args.iter().all(|ty| self.owns_value_metas_in_type_before(ty, wm)),
            _ => true,
        }
    }

    #[crate::grows_stack]
    fn owns_proposition_metas_before(&self, prop: &PTerm, wm: &MetaWatermarks) -> bool {
        match prop {
            PTerm::MVar(id) => *id < wm.prop_subst,
            PTerm::Cmp(_, a, b) | PTerm::Eq(a, b) => self.owns_index_metas_before(a, wm) && self.owns_index_metas_before(b, wm),
            PTerm::Bisim(ty, a, b) => self.owns_value_metas_in_type_before(ty, wm) && self.owns_index_metas_before(a, wm) && self.owns_index_metas_before(b, wm),
            PTerm::Pred(_, term) => self.owns_index_metas_before(term, wm),
            PTerm::Not(prop) => self.owns_proposition_metas_before(prop, wm),
            PTerm::And(a, b) | PTerm::Or(a, b) | PTerm::Implies(a, b) | PTerm::Iff(a, b) => {
                self.owns_proposition_metas_before(a, wm) && self.owns_proposition_metas_before(b, wm)
            }
            PTerm::Forall(_, ty, body) | PTerm::Exists(_, ty, body) => {
                self.owns_value_metas_in_type_before(ty, wm) && self.owns_proposition_metas_before(body, wm)
            }
            PTerm::App(_, args) => args.iter().all(|a| self.owns_index_metas_before(a, wm)),
            PTerm::Lit(_) | PTerm::Var(_) => true,
        }
    }

    /// Resolve all metavar bindings.
    #[crate::grows_stack]
    pub fn zonk(&self, ty: &Ty) -> Ty {
        self.zonk_in(ty, None, TYPE_FAMILY_FUEL, &FamilyTable::new())
    }

    /// Resolve the ordinary arrow being consumed and leave its result for
    /// the next step. Dependent arrows still resolve the whole type before
    /// substituting an index into the result.
    pub(crate) fn zonk_arrow_head(&self, ty: Ty) -> Ty {
        match ty {
            Ty::Fun(mut domain, multiplicity, effects, result) => {
                *domain = self.zonk(&domain);
                Ty::Fun(domain, multiplicity, self.resolve_row(&effects), result)
            }
            other => self.zonk(&other),
        }
    }

    /// Resolve all metavar bindings, then replace the unbound
    /// metavariables `map` names by their types (themselves resolved):
    /// one instantiation of a let-generalized local's quantified
    /// metavariables.
    pub fn subst_metas(&self, ty: &Ty, map: &HashMap<MetaId, Ty>) -> Ty {
        self.zonk_in(ty, Some(map), TYPE_FAMILY_FUEL, &FamilyTable::new())
    }

    #[crate::grows_stack]
    fn zonk_family_fuel(
        &self,
        head: &Interned,
        zargs: Vec<Ty>,
        map: Option<&HashMap<MetaId, Ty>>,
        fuel: u32,
        table: &FamilyTable<Ty>,
    ) -> Ty {
        let stuck = || Ty::Adt(*head, zargs.clone());
        table.reduce(head, &zargs, fuel, map.is_some(), stuck, || {
            match self.match_family_rule(head.as_str(), &zargs) {
                Some(TypeFamilyRhs::Type(next)) => self.zonk_in(&next, map, fuel - 1, table),
                _ => stuck(),
            }
        })
    }

    #[crate::grows_stack]
    fn zonk_in(&self, ty: &Ty, map: Option<&HashMap<MetaId, Ty>>, fuel: u32, table: &FamilyTable<Ty>) -> Ty {
        let z = |t: &Ty| self.zonk_in(t, map, fuel, table);
        match self.shallow_ref(ty) {
            Ty::Meta(m) => match map.and_then(|mp| mp.get(m)) {
                Some(t) => self.zonk_in(t, None, fuel, table),
                None => Ty::Meta(*m),
            },
            Ty::Adt(t, args) => {
                let zargs: Vec<Ty> = args.iter().map(z).collect();
                if !self.type_families.is_empty() && self.type_families.contains_key(t.as_str()) {
                    return self.zonk_family_fuel(t, zargs, map, fuel, table);
                }
                if fuel > 0 {
                    if let Some(fn_id) = t.as_str().strip_prefix(crate::promote::PROMOTED_FN_PREFIX) {
                        let unchanged = Ty::Adt(t.clone(), zargs.clone());
                        if let Some(next) = self.promoted.eval_to_ty(fn_id, &zargs) {
                            if next != unchanged {
                                return self.zonk_in(&next, map, fuel - 1, table);
                            }
                        }
                        return unchanged;
                    }
                }
                Ty::Adt(t.clone(), zargs)
            }
            Ty::App(h, args) => Ty::apply_spine(z(h), args.iter().map(z).collect::<Vec<_>>()),
            Ty::Tuple(args) => Ty::Tuple(args.iter().map(z).collect()),
            Ty::Fun(a, m, e, b) => Ty::fun_mult(z(a), *m, self.resolve_row(e), z(b)),
            Ty::Pi { var, dom, mult, eff, cod } => Ty::Pi {
                var: var.clone(),
                dom: Box::new(z(&dom)),
                mult: *mult,
                eff: self.resolve_row(&eff),
                cod: Box::new(z(&cod)),
            },
            Ty::Sigma { var, dom, cod } => Ty::Sigma {
                var: var.clone(),
                dom: Box::new(z(&dom)),
                cod: Box::new(z(&cod)),
            },
            Ty::Forall(scheme) => scheme.map_forall_body(|body| z(body)),
            Ty::Qual(ctx, body) => Ty::Qual(
                ctx.iter().map(|(n, c)| (n.clone(), ClassApp { class: c.class.clone(), args: c.args.iter().map(&z).collect() })).collect(),
                Box::new(z(body)),
            ),
            Ty::Idx(t) => Ty::Idx(Box::new(self.resolve_idx_types(&t, &mut |ty| self.zonk_in(ty, map, fuel, table)))),
            Ty::Prp(p) => Ty::Prp(Box::new(self.resolve_prop_types(&p, &mut |ty| self.zonk_in(ty, map, fuel, table)))),
            Ty::Thunk { eff, inner } => Ty::Thunk {
                eff: self.resolve_row(&eff),
                inner: Box::new(z(&inner)),
            },
            Ty::Row(eff) => Ty::Row(self.resolve_row(&eff)),
            Ty::Later { clock, inner } => Ty::Later {
                clock: clock.map(|k| self.resolve_region(k)),
                inner: Box::new(z(&inner)),
            },
            Ty::Lazy { eff, region, inner } => Ty::Lazy {
                eff: self.resolve_row(&eff),
                region: self.resolve_region(*region),
                inner: Box::new(z(&inner)),
            },
            Ty::Ref(region, inner) => Ty::Ref(self.resolve_region(*region), Box::new(z(&inner))),
            Ty::Mut(region, inner) => Ty::Mut(self.resolve_region(*region), Box::new(z(&inner))),
            Ty::Via(inner, inst) => Ty::Via(Box::new(z(&inner)), inst.clone()),
            Ty::Ptr { role, pointee } => Ty::Ptr { role: role.clone(), pointee: Box::new(z(&pointee)) },
            Ty::Region(r) => Ty::Region(self.resolve_region(*r)),
            Ty::Handler { label, input, output, eff, resumption } => Ty::Handler {
                label: Box::new(EffLabel {
                    head: label.head.clone(),
                    arg: label.arg.as_ref().map(|a| self.resolve_region(a)),
                    ty_arg: label.ty_arg.as_ref().map(|t| Box::new(z(t))),
                }),
                input: Box::new(z(&input)),
                output: Box::new(z(&output)),
                eff: Box::new(self.resolve_row(&eff)),
                resumption: *resumption,
            },
            t => t.clone(),
        }
    }

    pub fn zonk_class(&self, c: &ClassApp) -> ClassApp {
        ClassApp {
            class: c.class.clone(),
            args: c.args.iter().map(|a| self.zonk(a)).collect(),
        }
    }

    pub fn zonk_row(&self, r: &EffRow) -> EffRow {
        self.resolve_row(r)
    }

    /// The metavariables free in a type after resolution.
    #[crate::grows_stack]
    pub fn free_metas(&self, ty: &Ty) -> Vec<EitherMeta> {
        let mut out = Vec::new();
        self.zonk(ty).free_metas(&mut out);
        out.sort_by_key(|m| format!("{m:?}"));
        out.dedup();
        out
    }

    /// The metavariables free in a type after resolution, in left-to-right
    /// syntactic first-occurrence order.
    pub fn free_metas_ordered(&self, ty: &Ty) -> Vec<EitherMeta> {
        let mut raw = Vec::new();
        self.zonk(ty).free_metas(&mut raw);
        let mut out = Vec::new();
        for m in raw {
            if !out.contains(&m) {
                out.push(m);
            }
        }
        out
    }

    /// Replace free metavariables with bound variables, producing the body
    /// of a generalized scheme. Returns the quantified type, row names, and
    /// canonical `QuantParam` list in `metas` order.
    pub fn generalize_quantified(&self, ty: &Ty, metas: &[EitherMeta]) -> (Ty, Vec<String>, Vec<String>, Vec<QuantParam>) {
        let mut names: HashMap<EitherMeta, String> = HashMap::new();
        let mut ty_params = Vec::new();
        let mut row_params = Vec::new();
        let mut quantifiers = Vec::new();
        for (i, m) in metas.iter().enumerate() {
            match m {
                EitherMeta::Type(_) => {
                    let n = format!("a${i}");
                    let idx = ty_params.len();
                    names.insert(*m, n.clone());
                    ty_params.push(n.clone());
                    quantifiers.push(QuantParam {
                        name: n,
                        slot: QuantSlot::Type(idx),
                        specificity: Specificity::Specified,
                    });
                }
                EitherMeta::Row(_) => {
                    let n = format!("e${i}");
                    let idx = row_params.len();
                    names.insert(*m, n.clone());
                    row_params.push(n.clone());
                    quantifiers.push(QuantParam {
                        name: n,
                        slot: QuantSlot::Row(idx),
                        specificity: Specificity::Specified,
                    });
                }
            }
        }
        (self.gen_ty(ty, &names), ty_params, row_params, quantifiers)
    }

    /// Replace free metavariables with bound variables, producing the body
    /// of a generalized scheme. Returns the quantified type and row names.
    pub fn generalize(&self, ty: &Ty, metas: &[EitherMeta]) -> (Ty, Vec<String>, Vec<String>) {
        let (body, ty_params, row_params, _) = self.generalize_quantified(ty, metas);
        (body, ty_params, row_params)
    }

    /// Interpreter-local inference identities. The same metavariable in two
    /// quotations has one name, while unrelated metavariables never collide.
    pub(crate) fn generalize_for_code(&self, ty: &Ty) -> (Ty, Vec<String>, Vec<String>) {
        let mut names = HashMap::new();
        let mut parameters = Vec::new();
        let mut rows = Vec::new();
        for meta in self.free_metas(ty) {
            let name = match meta {
                EitherMeta::Type(MetaId(id)) => {
                    let name = format!("$code-type:{id}");
                    parameters.push(name.clone());
                    name
                }
                EitherMeta::Row(RowMetaId(id)) => {
                    let name = format!("$code-row:{id}");
                    rows.push(name.clone());
                    name
                }
            };
            names.insert(meta, name);
        }
        (self.gen_ty(ty, &names), parameters, rows)
    }

    #[crate::grows_stack]
    fn gen_ty(&self, ty: &Ty, names: &HashMap<EitherMeta, String>) -> Ty {
        match self.shallow_ref(ty) {
            Ty::Meta(m) => match names.get(&EitherMeta::Type(*m)) {
                Some(n) => Ty::Param(n.clone().into()),
                None => Ty::Meta(*m),
            },
            Ty::Adt(n, args) => {
                Ty::Adt(n.clone(), args.iter().map(|a| self.gen_ty(a, names)).collect())
            }
            Ty::App(head, args) => Ty::apply_spine(
                self.gen_ty(&head, names),
                args.iter().map(|arg| self.gen_ty(arg, names)),
            ),
            Ty::Tuple(args) => {
                Ty::Tuple(args.iter().map(|a| self.gen_ty(a, names)).collect())
            }
            Ty::Fun(a, m, e, b) => Ty::fun_mult(
                self.gen_ty(&a, names),
                *m,
                self.gen_row(&e, names),
                self.gen_ty(&b, names),
            ),
            Ty::Pi { var, dom, mult, eff, cod } => Ty::Pi {
                var: var.clone(),
                dom: Box::new(self.gen_ty(&dom, names)),
                mult: *mult,
                eff: self.gen_row(&eff, names),
                cod: Box::new(self.gen_ty(&cod, names)),
            },
            Ty::Sigma { var, dom, cod } => Ty::Sigma {
                var: var.clone(),
                dom: Box::new(self.gen_ty(&dom, names)),
                cod: Box::new(self.gen_ty(&cod, names)),
            },
            Ty::Forall(scheme) => scheme.map_forall_body(|body| self.gen_ty(body, names)),
            Ty::Qual(ctx, body) => Ty::Qual(
                ctx.iter().map(|(n, c)| (n.clone(), ClassApp { class: c.class.clone(), args: c.args.iter().map(|a| self.gen_ty(a, names)).collect() })).collect(),
                Box::new(self.gen_ty(&body, names)),
            ),
            Ty::Idx(t) => Ty::Idx(Box::new(self.resolve_idx_types(&t, &mut |ty| self.gen_ty(ty, names)))),
            Ty::Prp(p) => Ty::Prp(Box::new(self.resolve_prop_types(&p, &mut |ty| self.gen_ty(ty, names)))),
            Ty::Thunk { eff, inner } => Ty::Thunk {
                eff: self.gen_row(&eff, names),
                inner: Box::new(self.gen_ty(&inner, names)),
            },
            Ty::Row(eff) => Ty::Row(self.gen_row(&eff, names)),
            Ty::Later { clock, inner } => Ty::Later {
                clock: *clock,
                inner: Box::new(self.gen_ty(&inner, names)),
            },
            Ty::Lazy { eff, region, inner } => Ty::Lazy {
                eff: self.gen_row(&eff, names),
                region: region.clone(),
                inner: Box::new(self.gen_ty(&inner, names)),
            },
            Ty::Ref(region, inner) => {
                Ty::Ref(region.clone(), Box::new(self.gen_ty(&inner, names)))
            }
            Ty::Mut(region, inner) => {
                Ty::Mut(region.clone(), Box::new(self.gen_ty(&inner, names)))
            }
            Ty::Via(inner, inst) => {
                Ty::Via(Box::new(self.gen_ty(&inner, names)), inst.clone())
            }
            Ty::Ptr { role, pointee } => Ty::Ptr {
                role: role.clone(),
                pointee: Box::new(self.gen_ty(&pointee, names)),
            },
            Ty::Handler { label, input, output, eff, resumption } => Ty::Handler {
                label: label.clone(),
                input: Box::new(self.gen_ty(&input, names)),
                output: Box::new(self.gen_ty(&output, names)),
                eff: Box::new(self.gen_row(&eff, names)),
                resumption: *resumption,
            },
            t => t.clone(),
        }
    }

    fn gen_row(&self, row: &EffRow, names: &HashMap<EitherMeta, String>) -> EffRow {
        let r = self.resolve_row(row);
        EffRow {
            labels: r.labels,
            tail: RowTail::join(r.tail.parts().iter().cloned().map(|part| match part {
                RowTail::Meta(m) => match names.get(&EitherMeta::Row(m)) {
                    Some(n) => RowTail::Rigid(n.clone().into()),
                    None => RowTail::Meta(m),
                },
                t => t,
            })),
        }
    }

    #[crate::grows_stack]
    fn occurs(&self, id: MetaId, ty: &Ty) -> bool {
        match self.shallow_ref(ty) {
            Ty::Meta(m) => *m == id,
            Ty::Idx(term) => {
                let mut found = false;
                term.visit_types(&mut |ty| found |= self.occurs(id, ty));
                found
            }
            Ty::Prp(prop) => {
                let mut found = false;
                prop.visit_types(&mut |ty| found |= self.occurs(id, ty));
                found
            }
            Ty::Adt(_, args) | Ty::Tuple(args) => args.iter().any(|a| self.occurs(id, a)),
            Ty::Fun(a, _, _, b) => self.occurs(id, &a) || self.occurs(id, &b),
            Ty::Pi { dom, cod, .. } => self.occurs(id, &dom) || self.occurs(id, &cod),
            Ty::Sigma { dom, cod, .. } => self.occurs(id, &dom) || self.occurs(id, &cod),
            Ty::Forall(scheme) => self.occurs(id, &scheme.ty),
            Ty::Qual(ctx, body) => ctx.iter().any(|(_, c)| c.args.iter().any(|a| self.occurs(id, a))) || self.occurs(id, body),
            Ty::Thunk { inner, .. } | Ty::Later { inner, .. } => self.occurs(id, &inner),
            Ty::Lazy { inner, .. } => self.occurs(id, &inner),
            Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Via(inner, _) => self.occurs(id, &inner),
            Ty::Ptr { pointee, .. } => self.occurs(id, &pointee),
            Ty::Handler { input, output, .. } => {
                self.occurs(id, &input) || self.occurs(id, &output)
            }
            Ty::App(h, args) => {
                self.occurs(id, &h) || args.iter().any(|a| self.occurs(id, a))
            }
            _ => false,
        }
    }

    fn row_occurs(&self, id: RowMetaId, row: &EffRow) -> bool {
        let r = self.resolve_row(row);
        r.tail.parts().contains(&RowTail::Meta(id))
    }

    /// Bind a row metavariable to a row, enforcing lacks and skolem-escape constraints.
    fn bind_row(&mut self, id: RowMetaId, row: EffRow) -> std::result::Result<(), String> {
        let row = self.resolve_row(&row);
        if self.row_occurs(id, &row) {
            return Err("cannot construct infinite effect row".to_string());
        }
        if !self.skolem_scopes.is_empty() {
            let floor = self.row_scope_floor.get(&id.0).copied();
            if let Some(start_idx) = self
                .skolem_scopes
                .iter()
                .position(|scope| id.0 < scope.row_wm || floor.is_some_and(|f| f <= scope.id))
            {
                let z = self.zonk(&Ty::Row(row.clone()));
                if let Some(skolem) = self.skolem_scopes[start_idx..]
                    .iter()
                    .flat_map(|scope| &scope.names)
                    .find(|k| z.mentions_skolem(k))
                {
                    return Err(crate::diagnostic!(
                        "the polymorphic effect/region variable `{}` would escape its `forall` (through {})",
                        skolem_spelling(skolem),
                        z
                    ));
                }
                self.promote_metas_scope(&z, start_idx, None);
            }
        }
        // Pushes below append past `existing`, so only the constraints
        // present on entry are visited.
        let existing = self.lacks.len();
        for i in 0..existing {
            let m = self.lacks[i].0;
            if m == id && row.contains(&self.lacks[i].1) {
                return Err(format!(
                    "effect row must not contain {} (a memo cell cannot demand its own group)",
                    self.lacks[i].1
                ));
            }
            for part in row.tail.parts() {
                let RowTail::Meta(other) = *part else { continue };
                if m == id && other != m {
                    // Propagate the lacks constraint to the new tail.
                    let label = self.lacks[i].1.clone();
                    self.lacks.push((other, label));
                    self.log(|| Undo::PushLacks);
                }
            }
        }
        if self.lacks.iter().any(|(m, _)| *m == id) {
            if self.open_snapshots > 0 {
                self.undo.push(Undo::ReplaceLacks(self.lacks.clone()));
            }
            self.lacks.retain(|(m, _)| *m != id);
        }
        let old = std::mem::replace(&mut self.row_subst[id.0], Some(row));
        self.log(|| Undo::BindRow(id.0, old));
        Ok(())
    }

    /// Require that a row tail never gains `label`.
    pub fn require_lacks(&mut self, row: &EffRow, label: EffLabel) -> std::result::Result<(), String> {
        let r = self.resolve_row(row);
        if r.contains(&label) {
            return Err(format!(
                "effect row must not contain {label} (a memo cell cannot demand its own group)"
            ));
        }
        match r.tail {
            RowTail::Meta(m) => {
                if !self.lacks.contains(&(m, label.clone())) {
                    self.lacks.push((m, label));
                    self.log(|| Undo::PushLacks);
                }
                Ok(())
            }
            RowTail::Join(parts) => parts.into_iter().try_for_each(|tail|
                self.require_lacks(&EffRow { labels: vec![], tail }, label.clone())),
            RowTail::Rigid(_) | RowTail::Closed => Ok(()),
        }
    }

    /// Do two labels denote one effect? Heads must agree and the region
    /// identities must be unifiable; a flexible name takes the other side's
    /// identity on success (committed).
    #[crate::grows_stack]
    fn label_matches(&mut self, a: &EffLabel, b: &EffLabel) -> bool {
        if a.head != b.head {
            return false;
        }
        let snap = self.snapshot();
        let arg_ok = match (&a.arg, &b.arg) {
            (None, None) => true,
            (Some(x), Some(y)) => self.unify_regions(x, y).is_ok(),
            _ => false,
        };
        if !arg_ok {
            self.rollback_to(snap);
            return false;
        }
        let ty_ok = match (&a.ty_arg, &b.ty_arg) {
            (None, None) => true,
            (Some(x), Some(y)) => self.unify_inner(x, y).is_ok(),
            _ => false,
        };
        if ty_ok {
            self.commit(snap);
            true
        } else {
            self.rollback_to(snap);
            false
        }
    }

    /// Match definite identities first, then solve remaining flexible regions.
    /// Rows are sets: two labels may collapse after a region binding, so a
    /// previously matched label can still constrain a remaining duplicate.
    #[crate::grows_stack]
    pub fn split_rows(&mut self, ra: &EffRow, rb: &EffRow) -> (Vec<EffLabel>, Vec<EffLabel>) {
        let mut matched_a = vec![false; ra.labels.len()];
        let mut matched_b = vec![false; rb.labels.len()];
        for (i, la) in ra.labels.iter().enumerate() {
            if let Some(j) = rb.labels.iter().position(|lb| la == lb) {
                matched_a[i] = true;
                matched_b[j] = true;
            }
        }
        for (i, la) in ra.labels.iter().enumerate() {
            if matched_a[i] { continue; }
            for (j, lb) in rb.labels.iter().enumerate() {
                if !matched_b[j] && self.label_matches(la, lb) {
                    matched_a[i] = true;
                    matched_b[j] = true;
                    break;
                }
            }
        }
        for (i, la) in ra.labels.iter().enumerate() {
            if !matched_a[i] {
                for lb in &rb.labels {
                    if self.label_matches(la, lb) { break; }
                }
            }
        }
        for (j, lb) in rb.labels.iter().enumerate() {
            if !matched_b[j] {
                for la in &ra.labels {
                    if self.label_matches(la, lb) { break; }
                }
            }
        }
        let ra = self.resolve_row(ra);
        let rb = self.resolve_row(rb);
        let a_only = ra.labels.iter().filter(|label| !rb.labels.contains(label)).cloned().collect();
        let b_only = rb.labels.iter().filter(|label| !ra.labels.contains(label)).cloned().collect();
        (a_only, b_only)
    }

    /// Row unification with extension: the extra labels of each row must be
    /// absorbed by the other row's tail.
    #[crate::grows_stack]
    pub fn unify_rows(
        &mut self,
        a: &EffRow,
        b: &EffRow,
    ) -> std::result::Result<(), String> {
        let ra = self.resolve_row(a);
        let rb = self.resolve_row(b);
        let (mut a_only, mut b_only) = self.split_rows(&ra, &rb);
        let ra = self.resolve_row(&ra);
        let rb = self.resolve_row(&rb);
        a_only.sort_by(|x, y| x.to_string().cmp(&y.to_string()));
        b_only.sort_by(|x, y| x.to_string().cmp(&y.to_string()));
        match (&ra.tail, &rb.tail) {
            // Once all labels agree with a closed row, every residual
            // inference variable has the empty row as its least solution.
            // Never distribute missing labels arbitrarily among open tails.
            (RowTail::Join(parts), RowTail::Closed) | (RowTail::Closed, RowTail::Join(parts))
                if a_only.is_empty() && b_only.is_empty()
                    && parts.iter().all(|t| matches!(t, RowTail::Meta(_))) => {
                for part in parts {
                    if let RowTail::Meta(m) = part { self.bind_row(*m, EffRow::pure())?; }
                }
                Ok(())
            }
            (RowTail::Join(_), RowTail::Meta(m)) if b_only.is_empty() =>
                self.bind_row(*m, EffRow { labels: a_only, tail: ra.tail }),
            (RowTail::Meta(m), RowTail::Join(_)) if a_only.is_empty() =>
                self.bind_row(*m, EffRow { labels: b_only, tail: rb.tail }),
            (RowTail::Join(_), _) | (_, RowTail::Join(_)) => {
                if ra.tail == rb.tail && a_only.is_empty() && b_only.is_empty() { Ok(()) }
                else { Err(format!("effect rows do not match: {ra} vs {rb}")) }
            }
            (RowTail::Closed, RowTail::Closed) => {
                if a_only.is_empty() && b_only.is_empty() {
                    Ok(())
                } else {
                    Err(format!("effect rows do not match: {ra} vs {rb}"))
                }
            }
            (RowTail::Meta(m), RowTail::Closed) => {
                if !a_only.is_empty() {
                    return Err(format!("effect rows do not match: {ra} vs {rb}"));
                }
                self.bind_row(*m, EffRow::closed(b_only))
            }
            (RowTail::Closed, RowTail::Meta(m)) => {
                if !b_only.is_empty() {
                    return Err(format!("effect rows do not match: {ra} vs {rb}"));
                }
                self.bind_row(*m, EffRow::closed(a_only))
            }
            (RowTail::Meta(m), RowTail::Meta(n)) => {
                if m == n {
                    return if a_only.is_empty() && b_only.is_empty() {
                        Ok(())
                    } else {
                        Err(format!("effect rows do not match: {ra} vs {rb}"))
                    };
                }
                let shared = self.fresh_row();
                self.bind_row(*m, EffRow { labels: b_only, tail: shared.tail.clone() })?;
                self.bind_row(*n, EffRow { labels: a_only, tail: shared.tail })
            }
            (RowTail::Rigid(x), RowTail::Rigid(y)) => {
                if x == y && a_only.is_empty() && b_only.is_empty() {
                    Ok(())
                } else {
                    Err(format!("effect rows do not match: {ra} vs {rb}"))
                }
            }
            (RowTail::Rigid(x), RowTail::Closed) | (RowTail::Closed, RowTail::Rigid(x)) => {
                if a_only.is_empty() && b_only.is_empty() {
                    // A rigid row variable unifies with a closed row only
                    // when they are equal; the caller substituted the rigid
                    // name, so equal tails are handled above. A closed side
                    // against a rigid tail is a mismatch unless the rigid
                    // row was already known equal, which we do not assume.
                    Err(format!(
                        "effect rows do not match: {ra} vs {rb} (row variable {x} is rigid)"
                    ))
                } else {
                    Err(format!("effect rows do not match: {ra} vs {rb}"))
                }
            }
            (RowTail::Rigid(x), RowTail::Meta(m)) | (RowTail::Meta(m), RowTail::Rigid(x)) => {
                // The flexible tail absorbs labels from the rigid side.
                // Labels present only on the flexible side would require
                // changing the universally bound row, which is forbidden.
                let (extra, forbidden) = if matches!(ra.tail, RowTail::Rigid(_)) {
                    (a_only, b_only)
                } else { (b_only, a_only) };
                if !forbidden.is_empty() {
                    return Err(format!("effect rows do not match: {ra} vs {rb}"));
                }
                self.bind_row(
                    *m,
                    EffRow {
                        labels: extra,
                        tail: RowTail::Rigid(x.clone()),
                    },
                )
            }
        }
    }

    /// Flatten a type into its application head and arguments: `Adt`
    /// spines keep their name as an empty-suffix head, `App` spines
    /// concatenate through resolved metavariable heads, `Fun` and
    /// `Tuple` decompose onto their type formers (the arrow's
    /// multiplicity and row are re-checked by unifying the reconstructed
    /// image), and anything else is a head with no arguments.
    #[crate::grows_stack]
    fn spine(&self, ty: &Ty) -> (Ty, Vec<Ty>) {
        match self.shallow(ty) {
            Ty::Adt(n, args) => (Ty::Adt(n, Vec::new()), args),
            Ty::App(h, args) => {
                let (head, mut xs) = self.spine(&h);
                xs.extend(args);
                (head, xs)
            }
            Ty::Fun(a, _, _, b) => {
                (Ty::Former(Former::Arrow), vec![*a, *b])
            }
            Ty::Tuple(items) => (Ty::Former(Former::Tuple(items.len())), items),
            other => (other, Vec::new()),
        }
    }

    /// Unify two application spines (`f a ...` against `g b ...`): a
    /// metavariable head solves by eta-prefixing the other side, and two
    /// rigid spines unify head-to-head and argument-to-argument. The
    /// solved image is re-unified with the original side, so a former's
    /// beta image (the pure total arrow) still checks multiplicity and
    /// effect row against the observed shape.
    #[crate::grows_stack]
    fn unify_spines(
        &mut self,
        a: &Ty,
        b: &Ty,
    ) -> std::result::Result<(), String> {
        let (h1, xs) = self.spine(a);
        let (h2, ys) = self.spine(b);
        // One shared head (the same metavariable, parameter or former)
        // unifies argument to argument; the eta solves below only apply
        // to distinct heads.
        if h1 == h2 {
            if xs.len() != ys.len() {
                return Err(crate::diagnostic!(
                    "type mismatch: expected {}, got {}",
                    self.zonk(a),
                    self.zonk(b)
                ));
            }
            for (x, y) in xs.iter().zip(ys.iter()) {
                self.unify_inner(x, y)?;
            }
            return Ok(());
        }
        let eta = |h: &Ty, prefix: &[Ty], rest: &[Ty]| {
            Ty::apply_spine(h.clone(), prefix.iter().cloned().chain(rest.iter().cloned()))
        };
        if let Ty::Meta(m) = &h1 {
            if xs.len() <= ys.len() {
                let k = ys.len() - xs.len();
                let image = Ty::apply_spine(h2.clone(), ys[..k].to_vec());
                if self.occurs(*m, &image) {
                    return Err(crate::diagnostic!(
                        "cannot construct infinite type: {} in {}",
                        m_display(*m),
                        self.zonk(&image)
                    ));
                }
                self.check_predicative(*m, &image)?;
                self.bind_type(m.0, image.clone());
                let rebuilt = eta(&image, &[], &xs);
                return self.unify_inner(&rebuilt, b);
            }
        }
        if let Ty::Meta(m) = &h2 {
            if ys.len() <= xs.len() {
                let k = xs.len() - ys.len();
                let image = Ty::apply_spine(h1.clone(), xs[..k].to_vec());
                if self.occurs(*m, &image) {
                    return Err(crate::diagnostic!(
                        "cannot construct infinite type: {} in {}",
                        m_display(*m),
                        self.zonk(&image)
                    ));
                }
                self.check_predicative(*m, &image)?;
                self.bind_type(m.0, image.clone());
                let rebuilt = eta(&image, &[], &ys);
                return self.unify_inner(a, &rebuilt);
            }
        }
        if xs.len() != ys.len() {
            return Err(crate::diagnostic!(
                "type mismatch: expected {}, got {}",
                self.zonk(a),
                self.zonk(b)
            ));
        }
        self.unify_inner(&h1, &h2)?;
        for (x, y) in xs.iter().zip(ys.iter()) {
            self.unify_inner(x, y)?;
        }
        Ok(())
    }

    /// A metavariable never stands for a polytype, and never for a type
    /// that mentions a skolem of a polytype comparison now running.
    fn check_predicative(&mut self, m: MetaId, t: &Ty) -> std::result::Result<(), String> {
        // No metavariable is ever bound to a type containing a polytype
        // (this check is what keeps it so), so the unzonked type answers
        // the predicativity question without a traversal of the bindings.
        if t.contains_forall() || matches!(t, Ty::Forall(_) | Ty::Qual(_, _)) {
            return Err(crate::diagnostic!(
                "a type variable cannot stand for a polymorphic type ({}); annotate the binding with its polymorphic type",
                self.zonk(t)
            ));
        }
        // Escape needs the bindings: an inner metavariable may already
        // stand for a skolem. Only scopes opened after `m`'s level
        // constrain it, so outside every skolem scope this costs nothing.
        if self.skolem_scopes.is_empty() {
            return Ok(());
        }
        let level = self.level_floor.get(&m.0).copied().unwrap_or(m.0);
        let floor = self.type_scope_floor.get(&m.0).copied();
        let Some(start_idx) = self
            .skolem_scopes
            .iter()
            .position(|scope| {
                level < scope.subst_wm || floor.is_some_and(|f| f <= scope.id)
            })
        else {
            return Ok(());
        };
        let z = self.zonk(t);
        if let Some(skolem) = self.skolem_scopes[start_idx..]
            .iter()
            .flat_map(|scope| &scope.names)
            .find(|k| z.mentions_skolem(k))
        {
            return Err(crate::diagnostic!(
                "the polymorphic type variable `{}` would escape its `forall` (through {})",
                skolem_spelling(skolem),
                z
            ));
        }
        self.promote_metas_scope(&z, start_idx, Some(level));
        Ok(())
    }

    fn promote_metas_scope(&mut self, z: &Ty, start_idx: usize, level_opt: Option<usize>) {
        let min_scope_id = self.skolem_scopes[start_idx].id;
        let mut metas = Vec::new();
        z.free_metas(&mut metas);
        for meta in metas {
            match meta {
                EitherMeta::Type(n) => {
                    if let Some(level) = level_opt {
                        let current = self.level_floor.get(&n.0).copied().unwrap_or(n.0);
                        if current > level {
                            let old = self.level_floor.insert(n.0, level);
                            self.log(|| Undo::Promote(n.0, old));
                        }
                    }
                    let should_update = self
                        .type_scope_floor
                        .get(&n.0)
                        .is_none_or(|&cur| min_scope_id < cur);
                    if should_update {
                        let old = self.type_scope_floor.insert(n.0, min_scope_id);
                        self.log(|| Undo::PromoteTypeScope(n.0, old));
                    }
                }
                EitherMeta::Row(rm) => {
                    let should_update = self
                        .row_scope_floor
                        .get(&rm.0)
                        .is_none_or(|&cur| min_scope_id < cur);
                    if should_update {
                        let old = self.row_scope_floor.insert(rm.0, min_scope_id);
                        self.log(|| Undo::PromoteRowScope(rm.0, old));
                    }
                }
            }
        }
        let (mut idx_metas, mut prop_metas) = (Vec::new(), Vec::new());
        z.collect_idx_prop_metas(&mut idx_metas, &mut prop_metas);
        for im in idx_metas {
            let should_update = self
                .idx_scope_floor
                .get(&im)
                .is_none_or(|&cur| min_scope_id < cur);
            if should_update {
                let old = self.idx_scope_floor.insert(im, min_scope_id);
                self.log(|| Undo::PromoteIdxScope(im, old));
            }
        }
        for pm in prop_metas {
            let should_update = self
                .prop_scope_floor
                .get(&pm)
                .is_none_or(|&cur| min_scope_id < cur);
            if should_update {
                let old = self.prop_scope_floor.insert(pm, min_scope_id);
                self.log(|| Undo::PromotePropScope(pm, old));
            }
        }
        let mut regions = Vec::new();
        z.collect_regions(&mut regions);
        for r in regions {
            let r_res = self.resolve_region(r);
            if let Some(flex_idx) = self.flex_regions.iter().position(|(n, _)| *n == r_res) {
                let cur_depth = self.flex_regions[flex_idx].1;
                if cur_depth > start_idx {
                    self.flex_regions[flex_idx].1 = start_idx;
                    self.log(|| Undo::PromoteFlexRegion(flex_idx, cur_depth));
                }
            }
        }
    }

    /// Two polytypes are equal when their binders agree in number, order,
    /// specificity, and kind, and their bodies unify under one shared set of
    /// fresh skolems. Polytypes are invariant: there is no subsumption between them.
    #[crate::grows_stack]
    fn unify_foralls(&mut self, s1: &Scheme, s2: &Scheme, a: &Ty, b: &Ty) -> std::result::Result<(), String> {
        let arity = |s: &Scheme, p: &String| s.con_params.iter().find(|(n, _)| n == p).map_or(0, |(_, k)| *k);
        let use_quantifiers = !s1.quantifiers.is_empty() || !s2.quantifiers.is_empty();
        let same_shape = if use_quantifiers {
            s1.quantifiers.len() == s2.quantifiers.len()
                && s1.quantifiers.iter().zip(&s2.quantifiers).all(|(q1, q2)| {
                    if q1.specificity != q2.specificity {
                        return false;
                    }
                    match (q1.slot, q2.slot) {
                        (QuantSlot::Type(_), QuantSlot::Type(_))
                        | (QuantSlot::Row(_), QuantSlot::Row(_))
                        | (QuantSlot::Region(_), QuantSlot::Region(_))
                        | (QuantSlot::Val(_), QuantSlot::Val(_))
                        | (QuantSlot::Prop(_), QuantSlot::Prop(_)) => true,
                        (QuantSlot::Con(i1), QuantSlot::Con(i2)) => {
                            s1.con_params.get(i1).map(|(_, k)| *k) == s2.con_params.get(i2).map(|(_, k)| *k)
                        }
                        (QuantSlot::Idx(i1), QuantSlot::Idx(i2)) => matches!(
                            (s1.idx_params.get(i1), s2.idx_params.get(i2)),
                            (Some(IxParam::Val(..)), Some(IxParam::Val(..)))
                                | (Some(IxParam::Prop(_)), Some(IxParam::Prop(_)))
                        ),
                        _ => false,
                    }
                })
        } else {
            s1.params.len() == s2.params.len()
                && s1.row_params.len() == s2.row_params.len()
                && s1.region_params.len() == s2.region_params.len()
                && s1.params.iter().zip(&s2.params).all(|(x, y)| arity(s1, x) == arity(s2, y))
        };
        if !same_shape {
            return Err(crate::diagnostic!(
                "polymorphic types differ in their quantifiers: expected {}, got {}",
                self.zonk(a),
                self.zonk(b)
            ));
        }
        let base = self.forall_counter;
        self.forall_counter += 1;
        let (mut r1, mut r2) = (VarRenaming::default(), VarRenaming::default());
        let mut skolems = Vec::new();
        if use_quantifiers {
            for (i, (q1, q2)) in s1.quantifiers.iter().zip(&s2.quantifiers).enumerate() {
                match q1.slot {
                    QuantSlot::Type(_) | QuantSlot::Con(_) => {
                        let k = format!("$q{base}.{}", q1.name.split('#').next().unwrap_or(&q1.name));
                        let k = if i == 0 { k } else { format!("{k}{i}") };
                        r1.types.insert(q1.name.clone(), k.clone().into());
                        r2.types.insert(q2.name.clone(), k.clone().into());
                        skolems.push(k);
                    }
                    QuantSlot::Row(_) => {
                        let k_str = format!("$q{base}.row{i}");
                        let k: Interned = k_str.clone().into();
                        r1.rows.insert(q1.name.clone(), k.clone());
                        r2.rows.insert(q2.name.clone(), k);
                        skolems.push(k_str);
                    }
                    QuantSlot::Region(_) => {
                        let k_str = format!("$q{base}.region{i}");
                        let k: Interned = k_str.clone().into();
                        r1.regions.insert(q1.name.clone(), k.clone());
                        r2.regions.insert(q2.name.clone(), k);
                        skolems.push(k_str);
                    }
                    _ => {}
                }
            }
        } else {
            for (i, (x, y)) in s1.params.iter().zip(&s2.params).enumerate() {
                let k = format!("$q{base}.{}", x.split('#').next().unwrap_or(x));
                let k = if i == 0 { k } else { format!("{k}{i}") };
                r1.types.insert(x.clone(), k.clone().into());
                r2.types.insert(y.clone(), k.clone().into());
                skolems.push(k);
            }
            for (i, (x, y)) in s1.row_params.iter().zip(&s2.row_params).enumerate() {
                let k_str = format!("$q{base}.row{i}");
                let k: Interned = k_str.clone().into();
                r1.rows.insert(x.clone(), k.clone());
                r2.rows.insert(y.clone(), k);
                skolems.push(k_str);
            }
            for (i, (x, y)) in s1.region_params.iter().zip(&s2.region_params).enumerate() {
                let k_str = format!("$q{base}.region{i}");
                let k: Interned = k_str.clone().into();
                r1.regions.insert(x.clone(), k.clone());
                r2.regions.insert(y.clone(), k);
                skolems.push(k_str);
            }
        }
        let mark = self.enter_skolems(skolems);
        let result = self.unify_inner(&s1.ty.rename_vars(&r1), &s2.ty.rename_vars(&r2));
        self.exit_skolems(mark);
        result
    }

    /// Open a skolem scope over `names`: metavariables that exist now may
    /// not be bound to a type mentioning them until [`Self::exit_skolems`].
    pub fn enter_skolems(&mut self, names: Vec<String>) -> usize {
        let mark = self.skolem_scopes.len();
        let id = self.next_skolem_scope_id;
        self.next_skolem_scope_id += 1;
        self.skolem_scopes.push(SkolemScope {
            id,
            depth: mark,
            subst_wm: self.subst.len(),
            row_wm: self.row_subst.len(),
            idx_wm: self.idx_subst.len(),
            prop_wm: self.prop_subst.len(),
            names,
        });
        mark
    }

    pub fn exit_skolems(&mut self, mark: usize) {
        let drained: Vec<SkolemScope> = self.skolem_scopes.drain(mark..).collect();
        for scope in drained {
            self.closed_skolem_scopes.push(scope);
            self.log(|| Undo::PushClosedSkolemScope);
        }
    }

    pub(crate) fn take_closed_skolem_scopes(&mut self) -> Vec<SkolemScope> {
        std::mem::take(&mut self.closed_skolem_scopes)
    }

    pub(crate) fn restore_closed_skolem_scopes(&mut self, prev: Vec<SkolemScope>) {
        self.closed_skolem_scopes = prev;
    }

    pub(crate) fn check_closed_skolem_escapes(&mut self) -> std::result::Result<(), String> {
        let scopes = std::mem::take(&mut self.closed_skolem_scopes);
        for scope in scopes {
            for m in 0..self.subst.len() {
                if self.subst[m].is_none() {
                    continue;
                }
                let level = self.level_floor.get(&m).copied().unwrap_or(m);
                let floor = self.type_scope_floor.get(&m).copied();
                if level < scope.subst_wm || floor.is_some_and(|f| f <= scope.id) {
                    let z = self.zonk(&Ty::Meta(MetaId(m)));
                    if let Some(skolem) = scope.names.iter().find(|k| z.mentions_skolem(k)) {
                        return Err(crate::diagnostic!(
                            "the polymorphic type variable `{}` would escape its `forall` (through {})",
                            skolem_spelling(skolem),
                            z
                        ));
                    }
                }
            }
            for r in 0..self.row_subst.len() {
                if self.row_subst[r].is_none() {
                    continue;
                }
                let floor = self.row_scope_floor.get(&r).copied();
                if r < scope.row_wm || floor.is_some_and(|f| f <= scope.id) {
                    let z = self.zonk(&Ty::Row(EffRow { labels: Vec::new(), tail: RowTail::Meta(RowMetaId(r)) }));
                    if let Some(skolem) = scope.names.iter().find(|k| z.mentions_skolem(k)) {
                        return Err(crate::diagnostic!(
                            "the polymorphic effect/region variable `{}` would escape its `forall` (through {})",
                            skolem_spelling(skolem),
                            z
                        ));
                    }
                }
            }
            for i in 0..self.idx_subst.len() {
                if self.idx_subst[i].is_none() {
                    continue;
                }
                let floor = self.idx_scope_floor.get(&i).copied();
                if i < scope.idx_wm || floor.is_some_and(|f| f <= scope.id) {
                    let z = self.zonk(&Ty::Idx(Box::new(ITerm::MVar(i))));
                    if let Some(skolem) = scope.names.iter().find(|k| z.mentions_skolem(k)) {
                        return Err(crate::diagnostic!(
                            "the polymorphic type variable `{}` would escape its `forall` (through {})",
                            skolem_spelling(skolem),
                            z
                        ));
                    }
                }
            }
            for p in 0..self.prop_subst.len() {
                if self.prop_subst[p].is_none() {
                    continue;
                }
                let floor = self.prop_scope_floor.get(&p).copied();
                if p < scope.prop_wm || floor.is_some_and(|f| f <= scope.id) {
                    let z = self.zonk(&Ty::Prp(Box::new(PTerm::MVar(p))));
                    if let Some(skolem) = scope.names.iter().find(|k| z.mentions_skolem(k)) {
                        return Err(crate::diagnostic!(
                            "the polymorphic type variable `{}` would escape its `forall` (through {})",
                            skolem_spelling(skolem),
                            z
                        ));
                    }
                }
            }
            for &(r, depth) in &self.flex_regions {
                if depth <= scope.depth {
                    let resolved = self.resolve_region(r);
                    if let Some(skolem) = scope.names.iter().find(|k| k.as_str() == resolved.as_str()) {
                        return Err(format!(
                            "the region/clock variable `{}` would escape its `forall`",
                            skolem_spelling(skolem)
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    #[crate::grows_stack]
    pub fn unify(&mut self, a: &Ty, b: &Ty) -> std::result::Result<(), String> {
        match self.unify_inner(a, b) {
            Ok(()) => Ok(()),
            Err(msg) => Err(type_mismatch::enrich_type_mismatch(self, a, b, msg)),
        }
    }

    #[crate::grows_stack]
    fn unify_inner(&mut self, a: &Ty, b: &Ty) -> std::result::Result<(), String> {
        let a = self.shallow(a);
        let b = self.shallow(b);
        // An identical constraint cannot refine the unifier. Keep its
        // unfoldings intact rather than traversing both sides again; this
        // follows the controlled-unfolding design in Kovacs, WITS 2024:
        // https://andraskovacs.github.io/pdfs/wits24abstract.pdf
        if a == b {
            return Ok(());
        }
        match (&a, &b) {
            (Ty::Int, Ty::Int) | (Ty::Nat, Ty::Nat) | (Ty::Bytes, Ty::Bytes) | (Ty::Bool, Ty::Bool)
            | (Ty::Sym, Ty::Sym) | (Ty::Unit, Ty::Unit) => Ok(()),
            (Ty::Prim(a), Ty::Prim(b)) if a == b => Ok(()),
            (Ty::Param(x), Ty::Param(y)) if x == y => Ok(()),
            (Ty::Meta(m), t) | (t, Ty::Meta(m)) => {
                if !self.provisional_declarations && self.zonk(t).has_declaration_pending() {
                    return Err("provisional declaration evidence cannot bind a checked type".into());
                }
                if let Ty::Meta(m2) = t {
                    if m == m2 {
                        return Ok(());
                    }
                }
                // Two unbound variables: bind the newer to the older. A
                // variable made later joins an existing group directly, so
                // a chain of fresh variables unified one after another (a
                // long `let` chain, an operator chain) stays one link deep
                // instead of growing a link per step for every later
                // resolution to walk.
                let older;
                let (m, t) = match t {
                    Ty::Meta(m2) if m2.0 > m.0 => {
                        older = Ty::Meta(*m);
                        (*m2, &older)
                    }
                    _ => (*m, t),
                };
                self.check_predicative(m, t)?;
                if self.occurs(m, t) {
                    return Err(crate::diagnostic!(
                        "cannot construct infinite type: {} in {}",
                        m_display(m),
                        self.zonk(t)
                    ));
                }
                self.bind_type(m.0, t.clone());
                Ok(())
            }
            _ if self.defer_stuck_families && (self.is_stuck_family_ty(&a) || self.is_stuck_family_ty(&b)) => {
                if !self.conv_eq(&a, &b) {
                    self.pending_family_eqs.push((a, b, self.family_eq_span));
                    self.log(|| Undo::PushFamilyEq);
                }
                Ok(())
            }
            (Ty::Adt(t1, a1), Ty::Adt(t2, a2))
                if t1 == t2 && a1.len() == a2.len() && !self.type_families.contains_key(t1.as_str()) =>
            {
                for (x, y) in a1.iter().zip(a2) {
                    self.unify_inner(x, y)?;
                }
                Ok(())
            }
            (Ty::Forall(s1), Ty::Forall(s2)) => self.unify_foralls(s1, s2, &a, &b),
            (Ty::Qual(c1, b1), Ty::Qual(c2, b2)) if c1.len() == c2.len() => {
                for ((_, ca), (_, cb)) in c1.iter().zip(c2) {
                    if ca.class != cb.class || ca.args.len() != cb.args.len() {
                        return Err(crate::diagnostic!(
                            "type mismatch: {} vs {}",
                            self.zonk(&a),
                            self.zonk(&b)
                        ));
                    }
                    for (x, y) in ca.args.iter().zip(&cb.args) {
                        self.unify_inner(x, y)?;
                    }
                }
                self.unify_inner(b1, b2)
            }
            (Ty::Tuple(a1), Ty::Tuple(a2)) if a1.len() == a2.len() => {
                for (x, y) in a1.iter().zip(a2) {
                    self.unify_inner(x, y)?;
                }
                Ok(())
            }
            (Ty::Fun(a1, m1, e1, b1), Ty::Fun(a2, m2, e2, b2)) => {
                unify_mults(*m1, *m2)?;
                self.unify_inner(a1, a2)?;
                self.unify_rows(e1, e2)?;
                self.unify_inner(b1, b2)
            }
            (Ty::Thunk { eff: e1, inner: i1 }, Ty::Thunk { eff: e2, inner: i2 }) => {
                self.unify_rows(e1, e2)?;
                self.unify_inner(i1, i2)
            }
            (Ty::Row(e1), Ty::Row(e2)) => self.unify_rows(e1, e2),
            (Ty::Later { clock: c1, inner: i1 }, Ty::Later { clock: c2, inner: i2 }) => {
                match (c1, c2) {
                    (Some(k1), Some(k2)) => self.unify_regions(k1, k2)?,
                    (None, None) => {}
                    _ => {
                        return Err(crate::diagnostic!(
                            "clock mismatch: expected {}, got {} (a clocked `Later k a` cannot unify with an unclocked `Later a`)",
                            self.zonk(&a),
                            self.zonk(&b)
                        ));
                    }
                }
                self.unify_inner(i1, i2)
            }
            // `Later` and `Thunk` are kept apart by design (laziness and
            // reclamation specification, section 2): a `Later` is a
            // guarded observation modality, a `Thunk` an affine deferred
            // computation, and neither converts to the other.
            (Ty::Later { .. }, Ty::Thunk { .. }) | (Ty::Thunk { .. }, Ty::Later { .. }) => Err(crate::diagnostic!(
                "type mismatch: expected {}, got {} (Later and Thunk are distinct types; a Later is a guarded observation, not a deferred computation)",
                self.zonk(&a),
                self.zonk(&b)
            )),
            (
                Ty::Lazy { eff: e1, region: r1, inner: i1 },
                Ty::Lazy { eff: e2, region: r2, inner: i2 },
            ) => {
                self.unify_regions(r1, r2)?;
                self.unify_rows(e1, e2)?;
                self.unify_inner(i1, i2)
            }
            (Ty::Ref(r1, i1), Ty::Ref(r2, i2)) | (Ty::Mut(r1, i1), Ty::Mut(r2, i2)) => {
                self.unify_regions(r1, r2)?;
                self.unify_inner(i1, i2)
            }
            (Ty::Via(t1, r1), Ty::Via(t2, r2)) => {
                self.unify_inner(t1, t2)?;
                if r1 != r2 {
                    return Err(crate::diagnostic!(
                        "representation mismatch: {} via {} vs {} via {} (convert explicitly across representations)",
                        self.zonk(t1),
                        r1,
                        self.zonk(t2),
                        r2
                    ));
                }
                Ok(())
            }
            (Ty::Via(inner, r), other) | (other, Ty::Via(inner, r)) => {
                let other_z = self.zonk(other);
                if other_z.has_meta() {
                    self.unify_inner(inner, &other_z)
                } else {
                    let key = repr_type_key(&other_z);
                    if self.active_reprs.get(&key).map(|s| s.as_str()) == Some(r.as_str()) {
                        self.unify_inner(inner, &other_z)
                    } else {
                        Err(crate::diagnostic!(
                            "representation mismatch: expected {}, got {} via {} (use `with ({} via {}) in ...` or convert explicitly)",
                            other_z,
                            self.zonk(inner),
                            r,
                            self.zonk(inner),
                            r
                        ))
                    }
                }
            }
            // Boundary pointers unify only under the same ownership role;
            // `Owned` identities name the allocator, so an allocation from
            // one allocator never unifies with another's (foreign function
            // interface specification section 4: a foreign allocation is
            // released by its matching deallocator).
            (Ty::Ptr { role: r1, pointee: p1 }, Ty::Ptr { role: r2, pointee: p2 }) => {
                if r1 != r2 {
                    return Err(crate::diagnostic!(
                        "pointer role mismatch: expected {}, got {} (a boundary pointer carries exactly one role; raw, borrow, owned, out and nullable roles never convert into each other)",
                        self.zonk(&a),
                        self.zonk(&b)
                    ));
                }
                self.unify_inner(p1, p2)
            }
            (Ty::Region(r1), Ty::Region(r2)) => self.unify_regions(r1, r2),
            (
                Ty::Handler {
                    label: l1,
                    input: i1,
                    output: o1,
                    eff: e1,
                    resumption: m1,
                },
                Ty::Handler {
                    label: l2,
                    input: i2,
                    output: o2,
                    eff: e2,
                    resumption: m2,
                },
            ) => {
                if l1.head != l2.head {
                    return Err(crate::diagnostic!(
                        "type mismatch: expected {}, got {}",
                        self.zonk(&a),
                        self.zonk(&b)
                    ));
                }
                match (&l1.arg, &l2.arg) {
                    (Some(x), Some(y)) => self.unify_regions(x, y)?,
                    (None, None) => {}
                    _ => {
                        return Err(crate::diagnostic!(
                            "type mismatch: expected {}, got {}",
                            self.zonk(&a),
                            self.zonk(&b)
                        ))
                    }
                }
                match (&l1.ty_arg, &l2.ty_arg) {
                    (Some(x), Some(y)) => self.unify_inner(x, y)?,
                    (None, None) => {}
                    _ => {
                        return Err(crate::diagnostic!(
                            "type mismatch: expected {}, got {}",
                            self.zonk(&a),
                            self.zonk(&b)
                        ))
                    }
                }
                unify_mults(*m1, *m2)?;
                self.unify_rows(e1, e2)?;
                self.unify_inner(i1, i2)?;
                self.unify_inner(o1, o2)
            }
            (Ty::Sort(s1), Ty::Sort(s2)) if s1 == s2 => Ok(()),
            (Ty::Idx(x), Ty::Idx(y)) => self.unify_idx(x, y),
            (Ty::Prp(x), Ty::Prp(y)) => self.unify_prop(x, y),
            (
                Ty::Fun(a1, m1, e1, b1),
                Ty::Pi { var, dom, mult, eff, cod },
            )
            | (
                Ty::Pi { var, dom, mult, eff, cod },
                Ty::Fun(a1, m1, e1, b1),
            ) => self.unify_fun_shapes(
                "$", a1, *m1, e1, b1, var, dom, *mult, eff, cod,
            ),
            (
                Ty::Pi { var: v1, dom: d1, mult: m1, eff: e1, cod: c1 },
                Ty::Pi { var: v2, dom: d2, mult: m2, eff: e2, cod: c2 },
            ) => self.unify_fun_shapes(v1, d1, *m1, e1, c1, v2, d2, *m2, e2, c2),
            (
                Ty::Sigma { var: v1, dom: d1, cod: c1 },
                Ty::Sigma { var: v2, dom: d2, cod: c2 },
            ) => {
                self.unify_inner(d1, d2)?;
                let mut fresh = format!("$sigma{}", self.subst.len());
                while self.zonk(c1).mentions_idx(&fresh) || self.zonk(c2).mentions_idx(&fresh) || fresh == *v1 || fresh == *v2 { fresh.push('$'); }
                self.unify_inner(&c1.subst_idx(v1, &ITerm::Var(fresh.clone().into())), &c2.subst_idx(v2, &ITerm::Var(fresh.into())))
            }
            // A boundary pointer role is never constructed from an
            // integer or any other non-pointer (foreign function
            // interface specification section 3: safe callers MUST NOT
            // construct these roles by casting integers).
            (Ty::Ptr { .. }, other) | (other, Ty::Ptr { .. })
                if !matches!(other, Ty::Ptr { .. } | Ty::Meta(_)) =>
            {
                Err(crate::diagnostic!(
                    "type mismatch: expected {}, got {} (a boundary pointer role is never constructed from an integer or another non-pointer; foreign function interface specification section 3)",
                    self.zonk(&a),
                    self.zonk(&b)
                ))
            }
            _ => {
                if matches!(a, Ty::App(..)) || matches!(b, Ty::App(..)) {
                    return self.unify_spines(&a, &b);
                }
                if self.conv_eq(&a, &b) {
                    Ok(())
                } else {
                    Err(crate::diagnostic!("type mismatch: expected {}, got {}", self.zonk(&a), self.zonk(&b)))
                }
            }
        }
    }

    /// Unify two function shapes (plain arrows and dependent Pis) up to
    /// the binder name: the codomains are compared under one fresh
    /// binder.
    #[crate::grows_stack]
    fn unify_fun_shapes(
        &mut self,
        v1: &str,
        d1: &Ty,
        m1: Mult,
        e1: &EffRow,
        c1: &Ty,
        v2: &str,
        d2: &Ty,
        m2: Mult,
        e2: &EffRow,
        c2: &Ty,
    ) -> std::result::Result<(), String> {
        unify_mults(m1, m2)?;
        // A mismatched domain decides this constraint before row matching can
        // commit label-argument metas.  Keep seed and Stage 3 in the same
        // order; see Kovacs, "Efficient Evaluation with Controlled Definition
        // Unfolding" (WITS 2024).
        self.unify_inner(d1, d2)?;
        self.unify_rows(e1, e2)?;
        let mut fresh = format!("$pi{}", self.subst.len());
        while self.zonk(c1).mentions_idx(&fresh) || self.zonk(c2).mentions_idx(&fresh) || fresh == v1 || fresh == v2 { fresh.push('$'); }
        self.unify_inner(
            &c1.subst_idx(v1, &ITerm::Var(fresh.clone().into())),
            &c2.subst_idx(v2, &ITerm::Var(fresh.into())),
        )
    }

    /// Row union: the accumulation operation for performed effects. The
    /// result contains both rows' labels; tails are joined through the row
    /// substitution. Only labels already sharing a resolved region identity
    /// merge: accumulating effects must not invent region equalities before
    /// an application's arguments or result determine its instantiation.
    pub fn union_rows(&mut self, a: &EffRow, b: &EffRow) -> std::result::Result<EffRow, String> {
        let ra = self.resolve_row(a);
        let rb = self.resolve_row(b);
        let mut labels = ra.labels.clone();
        for label in &rb.labels {
            if !labels.contains(label) {
                labels.push(label.clone());
            }
        }
        labels.sort_by(|x, y| x.to_string().cmp(&y.to_string()));
        let tail = match (&ra.tail, &rb.tail) {
            (RowTail::Closed, RowTail::Closed) => RowTail::Closed,
            (t @ RowTail::Rigid(_), RowTail::Closed)
            | (RowTail::Closed, t @ RowTail::Rigid(_)) => t.clone(),
            (RowTail::Rigid(_), RowTail::Rigid(_)) | (RowTail::Join(_), _) | (_, RowTail::Join(_)) =>
                RowTail::join([ra.tail, rb.tail]),
            (RowTail::Meta(m), RowTail::Closed) | (RowTail::Closed, RowTail::Meta(m)) => {
                RowTail::Meta(*m)
            }
            (RowTail::Meta(m), RowTail::Meta(n)) => {
                if m == n {
                    RowTail::Meta(*m)
                } else {
                    let other = RowTail::Meta(*n);
                    self.bind_row(*m, EffRow { labels: Vec::new(), tail: other.clone() })?;
                    other
                }
            }
            (RowTail::Meta(m), _) => {
                let other = rb.tail.clone();
                self.bind_row(*m, EffRow { labels: Vec::new(), tail: other.clone() })?;
                other
            }
            (RowTail::Rigid(_), RowTail::Meta(m)) => {
                let other = ra.tail.clone();
                self.bind_row(*m, EffRow { labels: Vec::new(), tail: other.clone() })?;
                other
            }
        };
        Ok(EffRow { labels, tail })
    }

    /// Is `label` definitely absent from this row?
    pub fn lacks_label(&self, row: &EffRow, label: &EffLabel) -> bool {
        let r = self.resolve_row(row);
        if r.contains(label) {
            return false;
        }
        match r.tail {
            RowTail::Closed => true,
            RowTail::Join(parts) => parts.into_iter().all(|tail|
                self.lacks_label(&EffRow { labels: vec![], tail }, label)),
            RowTail::Rigid(_) => false,
            RowTail::Meta(m) => self.lacks.contains(&(m, label.clone())),
        }
    }
}

/// Invert a stuck index equation `lhs =?= rhs` when `lhs` is arithmetic
/// with one metavariable and `rhs` is a numeral: `?k + c = n` solves
/// `?k := n - c`. Solutions are guesses; the unifier validates them with
/// conversion before committing.
fn idx_invert(lhs: &ITerm, rhs: &ITerm) -> Option<(usize, ITerm)> {
    let (ITerm::Num(n), ITerm::Bin(op, x, y)) = (rhs.normalize(), lhs.normalize()) else {
        return None;
    };
    let n: i128 = n.parse().ok()?;
    let (m, c, left) = match (&*x, &*y) {
        (ITerm::MVar(m), ITerm::Num(c)) => (*m, c.parse::<i128>().ok()?, false),
        (ITerm::Num(c), ITerm::MVar(m)) => (*m, c.parse::<i128>().ok()?, true),
        _ => return None,
    };
    let v = match (op, left) {
        (IdxOp::Add, _) => n.checked_sub(c),
        (IdxOp::Sub, false) => n.checked_add(c),
        (IdxOp::Sub, true) => c.checked_sub(n),
        (IdxOp::Mul, _) if c != 0 && n % c == 0 => n.checked_div(c),
        (IdxOp::Mul, _) => return None,
    }?;
    Some((m, ITerm::num(v)))
}

fn m_display(MetaId(m): MetaId) -> String {
    format!("?m{m}")
}

/// Definitional equality (conversion) on resolved types: dependent
/// function and pair types compare up to binder names (beta happens at
/// elaboration), index values and propositions compare with numeral
/// reduction (iota), and everything else is structural. This procedure is
/// total by construction: it never unfolds a user definition (decision
/// D28), so it cannot loop.
#[crate::grows_stack]
pub fn ty_eq(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::Idx(x), Ty::Idx(y)) => x.eq(y),
        (Ty::Prp(x), Ty::Prp(y)) => x.eq(y),
        (Ty::Sort(s), Ty::Sort(t)) => s == t,
        (Ty::Adt(n, xs), Ty::Adt(m, ys)) => {
            n == m && xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| ty_eq(x, y))
        }
        (Ty::Tuple(xs), Ty::Tuple(ys)) => {
            xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| ty_eq(x, y))
        }
        (Ty::App(h1, xs), Ty::App(h2, ys)) => {
            ty_eq(h1, h2) && xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| ty_eq(x, y))
        }
        (Ty::Former(f), Ty::Former(g)) => f == g,
        (
            Ty::Fun(..) | Ty::Pi { .. },
            Ty::Fun(..) | Ty::Pi { .. },
        ) => {
            let (v1, d1, m1, e1, c1) = a.as_pi();
            let (v2, d2, m2, e2, c2) = b.as_pi();
            if m1 != m2 && m1 != Mult::Flex && m2 != Mult::Flex {
                return false;
            }
            if e1 != e2 {
                return false;
            }
            if !ty_eq(d1, d2) {
                return false;
            }
            let mut fresh = "$conv".to_string();
            while c1.mentions_idx(&fresh) || c2.mentions_idx(&fresh) || fresh == v1 || fresh == v2 { fresh.push('$'); }
            ty_eq(&c1.subst_idx(&v1, &ITerm::Var(fresh.clone().into())), &c2.subst_idx(&v2, &ITerm::Var(fresh.into())))
        }
        (Ty::Forall(s1), Ty::Forall(s2)) => {
            let use_quantifiers = !s1.quantifiers.is_empty() || !s2.quantifiers.is_empty();
            if use_quantifiers {
                let shape_ok = s1.quantifiers.len() == s2.quantifiers.len()
                    && s1.quantifiers.iter().zip(&s2.quantifiers).all(|(q1, q2)| {
                        q1.specificity == q2.specificity
                            && match (q1.slot, q2.slot) {
                                (QuantSlot::Type(_), QuantSlot::Type(_))
                                | (QuantSlot::Row(_), QuantSlot::Row(_))
                                | (QuantSlot::Region(_), QuantSlot::Region(_))
                                | (QuantSlot::Val(_), QuantSlot::Val(_))
                                | (QuantSlot::Prop(_), QuantSlot::Prop(_)) => true,
                                (QuantSlot::Con(i1), QuantSlot::Con(i2)) => {
                                    s1.con_params.get(i1).map(|(_, k)| *k)
                                        == s2.con_params.get(i2).map(|(_, k)| *k)
                                }
                                (QuantSlot::Idx(i1), QuantSlot::Idx(i2)) => matches!(
                                    (s1.idx_params.get(i1), s2.idx_params.get(i2)),
                                    (Some(IxParam::Val(..)), Some(IxParam::Val(..)))
                                        | (Some(IxParam::Prop(_)), Some(IxParam::Prop(_)))
                                ),
                                _ => false,
                            }
                    });
                if !shape_ok {
                    return false;
                }
            } else if s1.params.len() != s2.params.len() || s1.row_params.len() != s2.row_params.len()
                || s1.region_params.len() != s2.region_params.len() || s1.con_params.len() != s2.con_params.len() {
                return false;
            }
            // One fresh name family per comparison: a nested comparison's
            // names never capture an enclosing one's.
            static COMPARISONS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let n = COMPARISONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let (mut r1, mut r2) = (VarRenaming::default(), VarRenaming::default());
            if use_quantifiers {
                for (i, (q1, q2)) in s1.quantifiers.iter().zip(&s2.quantifiers).enumerate() {
                    match q1.slot {
                        QuantSlot::Type(_) | QuantSlot::Con(_) => {
                            r1.types.insert(q1.name.clone(), format!("$conv{n}.{i}").into());
                            r2.types.insert(q2.name.clone(), format!("$conv{n}.{i}").into());
                        }
                        QuantSlot::Row(_) => {
                            r1.rows.insert(q1.name.clone(), format!("$conv{n}.row{i}").into());
                            r2.rows.insert(q2.name.clone(), format!("$conv{n}.row{i}").into());
                        }
                        QuantSlot::Region(_) => {
                            r1.regions.insert(q1.name.clone(), format!("$conv{n}.region{i}").into());
                            r2.regions.insert(q2.name.clone(), format!("$conv{n}.region{i}").into());
                        }
                        _ => {}
                    }
                }
            } else {
                for (i, (x, y)) in s1.params.iter().zip(&s2.params).enumerate() {
                    r1.types.insert(x.clone(), format!("$conv{n}.{i}").into());
                    r2.types.insert(y.clone(), format!("$conv{n}.{i}").into());
                }
                for (i, (x, y)) in s1.row_params.iter().zip(&s2.row_params).enumerate() {
                    r1.rows.insert(x.clone(), format!("$conv{n}.row{i}").into());
                    r2.rows.insert(y.clone(), format!("$conv{n}.row{i}").into());
                }
                for (i, (x, y)) in s1.region_params.iter().zip(&s2.region_params).enumerate() {
                    r1.regions.insert(x.clone(), format!("$conv{n}.region{i}").into());
                    r2.regions.insert(y.clone(), format!("$conv{n}.region{i}").into());
                }
            }
            ty_eq(&s1.ty.rename_vars(&r1), &s2.ty.rename_vars(&r2))
        }
        (Ty::Qual(c1, b1), Ty::Qual(c2, b2)) => {
            c1.len() == c2.len()
                && c1.iter().zip(c2).all(|((_, ca), (_, cb))| {
                    ca.class == cb.class
                        && ca.args.len() == cb.args.len()
                        && ca.args.iter().zip(&cb.args).all(|(x, y)| ty_eq(x, y))
                })
                && ty_eq(b1, b2)
        }
        (Ty::Sigma { var: v1, dom: d1, cod: c1 }, Ty::Sigma { var: v2, dom: d2, cod: c2 }) => {
            if !ty_eq(d1, d2) {
                return false;
            }
            let mut fresh = "$conv".to_string();
            while c1.mentions_idx(&fresh) || c2.mentions_idx(&fresh) || fresh == *v1 || fresh == *v2 { fresh.push('$'); }
            ty_eq(&c1.subst_idx(v1, &ITerm::Var(fresh.clone().into())), &c2.subst_idx(v2, &ITerm::Var(fresh.into())))
        }
        (
            Ty::Thunk { eff: e1, inner: i1 },
            Ty::Thunk { eff: e2, inner: i2 },
        ) => e1 == e2 && ty_eq(i1, i2),
        (Ty::Row(e1), Ty::Row(e2)) => e1 == e2,
        (Ty::Later { clock: c1, inner: i1 }, Ty::Later { clock: c2, inner: i2 }) => {
            c1 == c2 && ty_eq(i1, i2)
        }
        (
            Ty::Lazy { eff: e1, region: r1, inner: i1 },
            Ty::Lazy { eff: e2, region: r2, inner: i2 },
        ) => e1 == e2 && r1 == r2 && ty_eq(i1, i2),
        (Ty::Ref(r1, i1), Ty::Ref(r2, i2)) | (Ty::Mut(r1, i1), Ty::Mut(r2, i2)) => {
            r1 == r2 && ty_eq(i1, i2)
        }
        (Ty::Via(i1, r1), Ty::Via(i2, r2)) => r1 == r2 && ty_eq(i1, i2),
        (
            Ty::Handler { label: l1, input: i1, output: o1, eff: e1, resumption: r1 },
            Ty::Handler { label: l2, input: i2, output: o2, eff: e2, resumption: r2 },
        ) => l1 == l2 && r1 == r2 && e1 == e2 && ty_eq(i1, i2) && ty_eq(o1, o2),
        _ => a == b,
    }
}

/// Canonical nominal key of a concrete type for `Represent` instance lookup
/// (strips any outer `Ty::Via` wrapper so `List Bool` and `List Bool via Dense`
/// share the same target-type key).
pub fn repr_type_key(ty: &Ty) -> String {
    match ty.strip_via() {
        Ty::Int => "Int".into(),
        Ty::Nat => "Nat".into(),
        Ty::Bool => "Bool".into(),
        Ty::Unit => "Unit".into(),
        Ty::Bytes => "Bytes".into(),
        Ty::Sym => "Symbol".into(),
        Ty::Prim(s) => s.name().into(),
        Ty::Param(p) => format!("#{p}"),
        Ty::Adt(name, args) => {
            if args.is_empty() {
                name.to_string()
            } else {
                let parts: Vec<String> = args.iter().map(repr_type_key).collect();
                format!("({name} {})", parts.join(" "))
            }
        }
        Ty::Tuple(args) => {
            let parts: Vec<String> = args.iter().map(repr_type_key).collect();
            format!("({})", parts.join(", "))
        }
        other => format!("{other}"),
    }
}

#[cfg(test)]
mod scalar_tests {
    use super::*;

    /// Machine scalar bounds and width relationships (primitive types
    /// specification, section 2).
    #[test]
    fn scalar_bounds_and_widths() {
        assert_eq!(Scalar::U8.min_bound_word(), 0);
        assert_eq!(Scalar::U8.max_bound_word(), 255);
        assert_eq!(Scalar::I8.min_bound_word(), -128);
        assert_eq!(Scalar::I8.max_bound_word(), 127);
        // `maxBoundU64` is the all-ones canonical word.
        assert_eq!(Scalar::U64.max_bound_word(), -1);
        assert_eq!(Scalar::Char.max_bound_word(), 0x10FFFF);
        assert_eq!(Scalar::Usize.width(), 64);
        assert_eq!(Scalar::Isize.width(), 64);
        assert!(Scalar::Char.width() >= 32);
    }

    #[test]
    fn scalar_value_preservation() {
        // `fits` models section 7's total conversions.
        assert!(Scalar::U8.fits(Scalar::U16));
        assert!(Scalar::U8.fits(Scalar::I16));
        assert!(Scalar::U16.fits(Scalar::I32));
        assert!(!Scalar::U16.fits(Scalar::I16));
        assert!(!Scalar::I8.fits(Scalar::U8));
        assert!(Scalar::I8.fits(Scalar::I8));
        assert!(Scalar::U32.fits(Scalar::Usize));
        assert!(!Scalar::U64.fits(Scalar::I64));
        assert!(Scalar::I64.fits(Scalar::Isize));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn io() -> EffRow {
        EffRow::closed(vec![EffLabel::plain("IO")])
    }

    #[test]
    fn unify_basics() {
        let mut u = Unifier::new();
        let m = u.fresh();
        u.unify(&m, &Ty::Int).unwrap();
        assert_eq!(u.zonk(&m), Ty::Int);
        u.unify(&Ty::Int, &Ty::Bool).unwrap_err();
    }

    #[test]
    fn unify_functions_and_adts() {
        let mut u = Unifier::new();
        let m = u.fresh();
        let f1 = Ty::fun(m.clone(), Ty::Int);
        let f2 = Ty::fun(Ty::Bool, Ty::Int);
        u.unify(&f1, &f2).unwrap();
        assert_eq!(u.zonk(&m), Ty::Bool);

        let mut u = Unifier::new();
        let m = u.fresh();
        u.unify(&Ty::Adt("List".into(), vec![m.clone()]), &Ty::Adt("List".into(), vec![Ty::Int]))
            .unwrap();
        assert_eq!(u.zonk(&m), Ty::Int);
    }

    #[test]
    fn failed_function_domain_does_not_constrain_effect_label_types() {
        let mut u = Unifier::new();
        let label_ty = u.fresh();
        let left = Ty::fun_eff(
            Ty::Bool,
            EffRow::closed(vec![EffLabel::with_ty("Throw", label_ty.clone())]),
            Ty::Unit,
        );
        let right = Ty::fun_eff(
            Ty::Int,
            EffRow::closed(vec![EffLabel::with_ty("Throw", Ty::Int)]),
            Ty::Unit,
        );

        assert!(u.unify(&left, &right).is_err());
        assert_eq!(u.zonk(&label_ty), label_ty);
    }

    #[test]
    fn tuples_unify_componentwise() {
        let mut u = Unifier::new();
        let a = u.fresh();
        let b = u.fresh();
        let t1 = Ty::Tuple(vec![a.clone(), Ty::Int, b.clone()]);
        let t2 = Ty::Tuple(vec![Ty::Bool, Ty::Int, Ty::Unit]);
        u.unify(&t1, &t2).unwrap();
        assert_eq!(u.zonk(&a), Ty::Bool);
        assert_eq!(u.zonk(&b), Ty::Unit);

        // Arity mismatches and component mismatches both fail.
        let mut u = Unifier::new();
        u.unify(&Ty::Tuple(vec![Ty::Int]), &Ty::Tuple(vec![Ty::Int, Ty::Int]))
            .unwrap_err();
        let mut u = Unifier::new();
        u.unify(&Ty::Tuple(vec![Ty::Int, Ty::Bool]), &Ty::Tuple(vec![Ty::Int, Ty::Unit]))
            .unwrap_err();

        // The occurs check runs through tuple components.
        let mut u = Unifier::new();
        let m = u.fresh();
        u.unify(&m, &Ty::Tuple(vec![Ty::Int, m.clone()])).unwrap_err();
    }

    #[test]
    fn identical_nested_type_does_not_constrain_its_metas() {
        let mut u = Unifier::new();
        let m = u.fresh();
        let ty = Ty::fun(
            Ty::Adt("Tree".into(), vec![m.clone()]),
            Ty::Tuple(vec![m.clone(), Ty::Int]),
        );
        u.unify(&ty, &ty).unwrap();
        // The fast path must not accidentally bind the repeated flexible
        // variable while checking a reflexive constraint.
        assert_eq!(u.zonk(&m), m);
    }

    #[test]
    fn occurs_check() {
        let mut u = Unifier::new();
        let m = u.fresh();
        let f = Ty::fun(m.clone(), Ty::Int);
        assert!(u.unify(&m, &f).is_err());
    }

    #[test]
    fn rigid_params_only_unify_with_themselves() {
        let mut u = Unifier::new();
        u.unify(&Ty::Param("a".into()), &Ty::Param("a".into())).unwrap();
        assert!(u.unify(&Ty::Param("a".into()), &Ty::Param("b".into())).is_err());
    }

    /// Effect accumulation preserves flexible identities until actual type constraints solve them.
    #[test]
    fn row_union_does_not_identify_flexible_regions() {
        for reverse in [false, true] {
            let mut uni = Unifier::new();
            uni.note_flex_region("fresh");
            let rigid = EffRow::closed(vec![EffLabel::with_arg("Mut", "r")]);
            let flexible = EffRow::closed(vec![EffLabel::with_arg("Mut", "fresh")]);
            let joined = if reverse { uni.union_rows(&flexible, &rigid) }
                else { uni.union_rows(&rigid, &flexible) }.unwrap();
            assert_eq!(uni.resolve_region("fresh").to_string(), "fresh");
            assert_eq!(joined.labels.len(), 2);
            uni.unify_regions("fresh", "s").unwrap();
            assert_eq!(uni.resolve_row(&joined).labels,
                vec![EffLabel::with_arg("Mut", "r"), EffLabel::with_arg("Mut", "s")]);
            assert!(uni.unify_regions("r", "s").is_err());
        }
    }

    /// Independently inferred calls can later select distinct regions of the same effect.
    #[test]
    fn row_union_keeps_two_flexible_region_choices_independent() {
        let mut uni = Unifier::new();
        uni.note_flex_region("first");
        uni.note_flex_region("second");
        let first = EffRow::closed(vec![EffLabel::with_arg("IO", "first")]);
        let second = EffRow::closed(vec![EffLabel::with_arg("IO", "second")]);
        let joined = uni.union_rows(&first, &second).unwrap();
        uni.unify_regions("first", "r").unwrap();
        uni.unify_regions("second", "s").unwrap();
        assert_eq!(uni.resolve_row(&joined).labels,
            vec![EffLabel::with_arg("IO", "r"), EffLabel::with_arg("IO", "s")]);
    }

    /// Later equality constraints still deduplicate a union when the identities truly coincide.
    #[test]
    fn row_union_coalesces_regions_only_after_they_are_solved_equal() {
        let mut uni = Unifier::new();
        uni.note_flex_region("fresh");
        let first = EffRow::closed(vec![EffLabel::with_arg("Mut", "r")]);
        let second = EffRow::closed(vec![EffLabel::with_arg("Mut", "fresh")]);
        let joined = uni.union_rows(&first, &second).unwrap();
        uni.unify_regions("fresh", "r").unwrap();
        assert_eq!(uni.resolve_row(&joined), first);
    }

    /// Region constraints can make two occurrences of an effect become the same set member.
    #[test]
    fn row_unification_coalesces_flexible_duplicates() {
        for reverse in [false, true] {
            let mut uni = Unifier::new();
            uni.note_flex_region("fresh");
            let single = EffRow::closed(vec![EffLabel::with_arg("Mut", "r")]);
            let duplicate = EffRow::closed(vec![EffLabel::with_arg("Mut", "r"),
                EffLabel::with_arg("Mut", "fresh")]);
            if reverse { uni.unify_rows(&single, &duplicate) }
                else { uni.unify_rows(&duplicate, &single) }.unwrap();
            assert_eq!(uni.resolve_row(&duplicate), single);
        }
    }

    /// A known identity keeps its exact partner before other flexible labels are solved.
    #[test]
    fn row_unification_prefers_exact_region_partners() {
        for reverse in [false, true] {
            let mut uni = Unifier::new();
            uni.note_flex_region("fresh");
            let known = EffRow::closed(vec![EffLabel::with_arg("Mut", "r"),
                EffLabel::with_arg("Mut", "s")]);
            let inferred = EffRow::closed(vec![EffLabel::with_arg("Mut", "fresh"),
                EffLabel::with_arg("Mut", "r")]);
            if reverse { uni.unify_rows(&known, &inferred) }
                else { uni.unify_rows(&inferred, &known) }.unwrap();
            assert_eq!(uni.resolve_region("fresh").to_string(), "s");
            assert_eq!(uni.resolve_row(&inferred), known);
        }
    }

    /// Set normalization never identifies two distinct rigid storage owners.
    #[test]
    fn row_unification_preserves_distinct_rigid_regions() {
        for reverse in [false, true] {
            let mut uni = Unifier::new();
            let both = EffRow::closed(vec![EffLabel::with_arg("Mut", "r"),
                EffLabel::with_arg("Mut", "s")]);
            let one = EffRow::closed(vec![EffLabel::with_arg("Mut", "r")]);
            assert!(if reverse { uni.unify_rows(&one, &both) }
                else { uni.unify_rows(&both, &one) }.is_err());
            assert!(uni.unify_regions("r", "s").is_err());
        }
    }

    #[test]
    fn joined_row_tails_remain_independent_until_instantiated() {
        let mut u = Unifier::new();
        let left = u.fresh_row();
        let right = u.fresh_row();
        let both = EffRow { labels: vec![], tail: RowTail::join([left.tail.clone(), right.tail.clone()]) };
        let read = EffRow::closed(vec![EffLabel::with_arg("Read", "r")]);
        u.unify_rows(&left, &read).unwrap();
        assert_eq!(u.resolve_row(&right), right);
        u.unify_rows(&right, &io()).unwrap();
        assert_eq!(u.resolve_row(&both), u.union_rows(&read, &io()).unwrap());
        assert!(u.unify_rows(&both, &read).is_err());
    }

    #[test]
    fn joined_rows_close_only_inferred_tails() {
        let mut u = Unifier::new();
        let left = u.fresh_row();
        let right = u.fresh_row();
        let both = EffRow { labels: vec![], tail: RowTail::join([left.tail.clone(), right.tail.clone()]) };
        assert!(u.unify_rows(&left, &both).is_err());
        u.unify_rows(&both, &EffRow::pure()).unwrap();
        assert!(u.resolve_row(&left).is_pure() && u.resolve_row(&right).is_pure());
        let rigid = |t: &str| EffRow { labels: vec![], tail: RowTail::Rigid(t.into()) };
        let joined = u.union_rows(&rigid("e"), &rigid("clean")).unwrap();
        assert_eq!(joined, u.union_rows(&rigid("clean"), &rigid("e")).unwrap());
        assert!(u.unify_rows(&joined, &rigid("e")).is_err());
        assert!(u.unify_rows(&joined, &EffRow::pure()).is_err());
    }

    #[test]
    fn row_unification_extends_through_tails() {
        let mut u = Unifier::new();
        let pure = EffRow::pure();
        let open = u.fresh_row();
        // A pure row unifies with an open row by binding the tail closed.
        u.unify_rows(&pure, &open.clone()).unwrap();
        assert!(u.resolve_row(&open).is_pure());

        // `{IO}` unifies with `{|e}` by giving `e` the label.
        let mut u = Unifier::new();
        let open = u.fresh_row();
        u.unify_rows(&io(), &open.clone()).unwrap();
        assert_eq!(u.resolve_row(&open).labels, vec![EffLabel::plain("IO")]);

        // `{IO}` and `{IO, Eval r}` do not unify when both are closed.
        let eval_r = EffRow::closed(vec![EffLabel::plain("IO"), EffLabel::with_arg("Eval", "r")]);
        let mut u = Unifier::new();
        assert!(u.unify_rows(&io(), &eval_r).is_err());

        // ... but an open tail absorbs the difference.
        let mut u = Unifier::new();
        let open = u.fresh_row();
        u.unify_rows(&open.clone(), &eval_r).unwrap();
        assert_eq!(u.resolve_row(&open).labels.len(), 2);
    }

    #[test]
    fn rigid_row_unification_preserves_labels_without_inventing_effects() {
        let rigid = EffRow { labels: vec![], tail: RowTail::Rigid("e".into()) };
        let read = EffLabel::with_arg("Read", "r");
        let labelled = EffRow { labels: vec![read.clone()], tail: rigid.tail.clone() };
        for reverse in [false, true] {
            let mut uni = Unifier::new();
            let flexible = uni.fresh_row();
            let result = if reverse { uni.unify_rows(&labelled, &flexible) }
                else { uni.unify_rows(&flexible, &labelled) };
            result.unwrap();
            assert_eq!(uni.resolve_row(&flexible), labelled);

            let mut uni = Unifier::new();
            let flexible = uni.fresh_row();
            let extra = EffRow { labels: vec![read.clone()], tail: flexible.tail };
            let result = if reverse { uni.unify_rows(&rigid, &extra) }
                else { uni.unify_rows(&extra, &rigid) };
            assert!(result.is_err(), "a rigid e cannot acquire Read r");
        }
    }

    #[test]
    fn lacks_constraints_catch_forbidden_labels() {
        let mut u = Unifier::new();
        let mut row = u.fresh_row();
        let label = EffLabel::with_arg("Eval", "r#1");
        u.require_lacks(&row, label.clone()).unwrap();
        // Binding the tail to a row with the label fails.
        assert!(u
            .unify_rows(&row.clone(), &EffRow::closed(vec![label.clone()]))
            .is_err());
        let mut u = Unifier::new();
        row = u.fresh_row();
        u.require_lacks(&row, label.clone()).unwrap();
        u.unify_rows(&row.clone(), &EffRow::closed(vec![EffLabel::plain("IO")]))
            .unwrap();
        assert!(!u.lacks_label(&row, &EffLabel::plain("IO")));
        assert!(u.lacks_label(&row, &label));
    }

    #[test]
    fn snapshots_roll_back_every_store_and_nest() {
        let mut u = Unifier::new();
        let a = u.fresh();
        let row = u.fresh_row();
        let label = EffLabel::with_arg("Eval", "r#1");
        u.require_lacks(&row, label.clone()).unwrap();
        u.note_flex_region("r#2");
        let outer = u.snapshot();
        u.unify(&a, &Ty::Int).unwrap();
        let inner = u.snapshot();
        let b = u.fresh();
        let tail = u.fresh_row();
        u.unify_rows(&row, &EffRow { labels: vec![EffLabel::plain("IO")], tail: tail.tail.clone() }).unwrap();
        u.unify_regions("r#2", "rigid").unwrap();
        u.note_flex_region("r#3");
        let i = u.fresh_idx_term();
        u.unify_idx(&i, &ITerm::num(3)).unwrap();
        assert!(u.lacks_label(&tail, &label), "the constraint moved to the new tail");
        u.rollback_to(inner);
        assert_eq!(u.zonk(&a), Ty::Int, "the outer scope's binding survives the inner rollback");
        assert_eq!(u.fresh(), b, "the inner scope's variables are gone");
        assert_eq!(u.resolve_row(&row), row);
        assert!(u.lacks_label(&row, &label));
        assert_eq!(u.resolve_region("r#2"), "r#2");
        assert!(!u.is_flex_region("r#3"));
        assert!(u.fresh_idx_term().eq(&i));
        u.rollback_to(outer);
        assert_eq!(u.zonk(&a), a);
        let kept = u.snapshot();
        u.unify(&a, &Ty::Bool).unwrap();
        u.commit(kept);
        assert_eq!(u.zonk(&a), Ty::Bool);
        assert!(u.undo.is_empty() && u.open_snapshots == 0);
    }

    #[test]
    fn thunk_and_lazy_unify() {
        let mut u = Unifier::new();
        let e = io();
        let t1 = Ty::Thunk { eff: e.clone(), inner: Box::new(Ty::Int) };
        let t2 = Ty::Thunk { eff: e.clone(), inner: Box::new(Ty::Bool) };
        assert!(u.unify(&t1, &t2).is_err());
        let l1 = Ty::Lazy { eff: e.clone(), region: "r".into(), inner: Box::new(Ty::Int) };
        let l2 = Ty::Lazy { eff: e, region: "s".into(), inner: Box::new(Ty::Int) };
        assert!(u.unify(&l1, &l2).is_err());
    }
}

#[cfg(test)]
mod guarded_equality_tests {
    use super::*;
    #[test]
    fn multi_term_equality_keeps_its_negated_goal_and_supporting_facts() {
        let v = |name: &str| ITerm::Var(name.into());
        let cmp = |a, b| PTerm::Cmp(IdxCmp::Eq, Box::new(a), Box::new(b));
        let facts = [cmp(v("result"), ITerm::Bin(IdxOp::Sub, Box::new(v("total")), Box::new(v("extra"))))];
        let sum = ITerm::Bin(IdxOp::Add, Box::new(v("result")), Box::new(v("extra")));
        let goal = cmp(sum.clone(), v("total"));
        let sorts = Sorts { vars: vec![("total".into(), IntSort::Nat), ("extra".into(), IntSort::Nat), ("result".into(), IntSort::Nat)], fns: vec![], values: vec![] };
        let proofs = linear_entails(&facts, &goal, &sorts).expect("the actual equation entails the rearranged equality");
        assert!(proofs.iter().all(|proof| check_linear_proof(&facts, proof, &sorts)));
        assert!(linear_entails(&[], &goal, &sorts).is_none());
        let wrong = cmp(sum, ITerm::Bin(IdxOp::Add, Box::new(v("total")), Box::new(ITerm::num(1))));
        assert!(linear_entails(&facts, &wrong, &sorts).is_none());
    }
}

#[cfg(test)]
mod index_instantiation_tests {
    use super::*;

    #[test]
    fn declaration_placeholders_are_confined_to_provisional_unification() {
        let pending = ITerm::Inst(Box::new(IndexInstantiation {
            head: IndexHead::DeclarationPending(0), types: vec![], dictionaries: vec![], arguments: vec![],
        }));
        let mut strict = Unifier::new();
        assert!(strict.unify_idx(&pending, &pending).is_err());
        let ty = strict.fresh();
        assert!(strict.unify(&ty, &Ty::Idx(Box::new(pending.clone()))).is_err());
        let mut provisional = Unifier::new();
        provisional.provisional_declarations(true);
        let witness = provisional.fresh_idx_term();
        provisional.unify_idx(&witness, &pending).unwrap();
        assert!(provisional.has_declaration_pending());
        assert!(provisional.resolve_idx(&witness).has_declaration_pending());
        let other = ITerm::Inst(Box::new(IndexInstantiation {
            head: IndexHead::DeclarationPending(1), types: vec![], dictionaries: vec![], arguments: vec![],
        }));
        provisional.unify_idx(&pending, &other).unwrap();
        let left = PTerm::Eq(Box::new(pending), Box::new(ITerm::num(0)));
        let right = PTerm::Eq(Box::new(other), Box::new(ITerm::num(0)));
        provisional.unify_prop(&left, &right).unwrap();
        provisional.provisional_declarations(false);
        assert!(provisional.unify_idx(&witness, &witness).is_err());
        assert!(provisional.unify_prop(&left, &right).is_err());
    }

    #[test]
    fn freshened_index_witnesses_do_not_cascade_or_capture_values() {
        let original = Ty::Tuple(vec![Ty::Idx(Box::new(ITerm::MVar(0))), Ty::Idx(Box::new(ITerm::MVar(1)))]);
        let renamed = original.subst_index_metas(&HashMap::from([(0, ITerm::MVar(1)), (1, ITerm::MVar(2))]));
        assert_eq!(renamed, Ty::Tuple(vec![Ty::Idx(Box::new(ITerm::MVar(1))), Ty::Idx(Box::new(ITerm::MVar(2)))]));
        let lambda = Ty::Idx(Box::new(ITerm::Lam("x".into(), Box::new(ITerm::MVar(0)))));
        let Ty::Idx(mapped) = lambda.subst_index_metas(&HashMap::from([(0, ITerm::Var("x".into()))])) else { panic!("lost index") };
        let ITerm::Lam(binder, body) = *mapped else { panic!("lost lambda") };
        assert_ne!(binder, "x");
        assert_eq!(*body, ITerm::Var("x".into()));
    }

    #[test]
    fn dictionary_identity_is_not_a_value_name() {
        let identity = IndexEvidence::Local(7);
        let evidence = ITerm::Evidence(identity.clone());
        let spelling = ITerm::Var("$dictionary-local:7".into());
        let parameter = ITerm::Evidence(IndexEvidence::Parameter("$dictionary-local:7".into()));
        assert!(!evidence.eq(&spelling));
        assert!(!evidence.eq(&parameter));
        assert_eq!(evidence.subst("$dictionary-local:7", &ITerm::num(0)), evidence);
        let bindings = HashMap::from([(identity, ITerm::num(42))]);
        assert_eq!(spelling.subst_evidence(&bindings), spelling);
        assert_eq!(evidence.subst_evidence(&bindings), ITerm::num(42));
        assert!(Unifier::new().unify_idx(&evidence, &spelling).is_err());
    }

    #[test]
    fn evidence_renaming_is_simultaneous_and_preserves_value_binders() {
        let identity = |local| ITerm::Evidence(IndexEvidence::Local(local));
        let term = ITerm::Lam("provider".into(), Box::new(ITerm::App(Box::new(identity(0)), vec![identity(1), ITerm::Var("provider".into())])));
        let mapped = term.subst_evidence(&HashMap::from([
            (IndexEvidence::Local(0), identity(1)), (IndexEvidence::Local(1), identity(2)),
        ]));
        assert_eq!(mapped, ITerm::Lam("provider".into(), Box::new(ITerm::App(Box::new(identity(1)), vec![identity(2), ITerm::Var("provider".into())]))));
    }

    #[test]
    fn evidence_substitution_cannot_capture_a_free_value() {
        let binding = IndexEvidence::Parameter("provider".into());
        let term = ITerm::Lam("x".into(), Box::new(ITerm::Evidence(binding.clone())));
        let ITerm::Lam(name, body) = term.subst_evidence(&HashMap::from([(binding, ITerm::Var("x".into()))])) else { panic!("lost lambda") };
        assert_ne!(name, "x");
        assert_eq!(*body, ITerm::Var("x".into()));
    }

    #[test]
    fn quantified_index_metadata_checks_every_namespace_and_argument_kind() {
        let mut uni = Unifier::new();
        let value = uni.fresh_idx_term();
        let Ty::Prp(prop) = uni.fresh_prop() else { panic!("proposition expected") };
        let row = uni.fresh_row();
        let call = |runtime, region: &str| ITerm::Inst(Box::new(IndexInstantiation {
            head: IndexHead::Function("Scopes.measure".into()), types: vec![], dictionaries: vec![],
            arguments: vec![
                IndexArgument::Value { value: value.clone(), carrier: Ty::Nat, runtime },
                IndexArgument::Proposition((*prop).clone()), IndexArgument::Row(row.clone()),
                IndexArgument::Region(region.into()),
            ],
        }));
        let original = call(false, "outer");
        assert!(!original.eq(&call(true, "outer")));
        assert!(!original.eq(&call(false, "inner")));
        let ty = Ty::Idx(Box::new(original.clone()));
        assert!(!Unifier::new().owns_all_metas(&ty));
        let mut ids = Vec::new(); original.free_mvars(&mut ids);
        assert_eq!(ids, vec![0], "proposition and index IDs remain separate namespaces");
        uni.unify_idx(&value, &ITerm::num(7)).unwrap();
        uni.unify_prop(&prop, &PTerm::Eq(Box::new(ITerm::num(7)), Box::new(ITerm::num(7)))).unwrap();
        uni.unify_rows(&row, &EffRow::pure()).unwrap();
        let resolved = uni.zonk(&ty);
        assert!(Unifier::new().owns_all_metas(&resolved));
        assert!(uni.resolve_idx(&original).eq(&uni.resolve_idx(&original)));
        let before = uni.clone();
        assert!(uni.unify_idx(&original, &call(false, "inner")).is_err());
        assert_eq!(uni.resolve_idx(&original), before.resolve_idx(&original));
    }

    fn call(types: Vec<Ty>, dictionary: ITerm, values: Vec<ITerm>) -> ITerm {
        ITerm::Inst(Box::new(IndexInstantiation {
            head: IndexHead::Function("Measures.measure".into()), types,
            dictionaries: vec![dictionary], arguments: values.into_iter().map(|value| IndexArgument::Value { value, carrier: Ty::Nat, runtime: true }).collect(),
        }))
    }

    #[test]
    fn reflexive_index_and_proposition_metas_are_not_infinite_types() {
        let mut uni = Unifier::new();
        let index = uni.fresh_idx_term();
        uni.unify_idx(&index, &index).unwrap();
        assert_eq!(uni.resolve_idx(&index), index);
        let Ty::Prp(prop) = uni.fresh_prop() else { panic!("proposition expected") };
        uni.unify_prop(&prop, &prop).unwrap();
        assert_eq!(uni.resolve_prop(&prop), *prop);
        let ITerm::MVar(id) = index else { panic!("index meta expected") };
        assert!(uni.bind_idx(id, ITerm::app_fn("loop", vec![ITerm::MVar(id)])).is_err());
        let PTerm::MVar(id) = *prop else { panic!("proposition meta expected") };
        assert!(uni.bind_prop(id, PTerm::Not(Box::new(PTerm::MVar(id)))).is_err());
    }

    #[test]
    fn provider_and_type_instantiations_are_part_of_index_identity() {
        let first = call(vec![Ty::Int], ITerm::Var("provider#1".into()), vec![]);
        assert!(first.eq(&first.clone()));
        assert!(!first.eq(&call(vec![Ty::Int], ITerm::Var("provider#2".into()), vec![])));
        assert!(!first.eq(&call(vec![Ty::Bool], ITerm::Var("provider#1".into()), vec![])));
        assert!(!first.eq(&ITerm::Fn("Measures.measure".into())));
        let factory = |ty| ITerm::Inst(Box::new(IndexInstantiation {
            head: IndexHead::Dictionary("Instances.factory".into()), types: vec![ty],
            dictionaries: vec![ITerm::Var("parent".into())], arguments: vec![],
        }));
        assert!(!call(vec![], factory(Ty::Int), vec![]).eq(&call(vec![], factory(Ty::Bool), vec![])));
    }

    #[test]
    fn substitution_reaches_types_evidence_and_implicit_values_without_capture() {
        let index_type = |name: &str| Ty::Adt("Sized".into(), vec![Ty::Idx(Box::new(ITerm::Var(name.into())))]);
        let term = call(vec![index_type("size")], ITerm::Var("provider".into()), vec![ITerm::Var("size".into())]);
        let substituted = term.subst("size", &ITerm::num(7)).subst("provider", &ITerm::Var("actual-provider".into()));
        let mut free = Vec::new(); substituted.free_vars(&mut free);
        assert_eq!(free, vec!["actual-provider"]);
        assert!(substituted.eq(&call(vec![Ty::Adt("Sized".into(), vec![Ty::Idx(Box::new(ITerm::num(7)))])], ITerm::Var("actual-provider".into()), vec![ITerm::num(7)])));
        let bound = ITerm::Lam("size".into(), Box::new(term));
        let moved = bound.subst("provider", &ITerm::Var("size".into()));
        let mut free = Vec::new(); moved.free_vars(&mut free);
        assert_eq!(free, vec!["size"]);
        let ITerm::Lam(binder, _) = moved else { panic!("lambda lost") };
        assert_ne!(binder, "size");
    }

    #[test]
    fn unification_checks_evidence_and_rolls_back_failed_type_inference() {
        let mut uni = Unifier::new(); let generic = uni.fresh();
        let a = call(vec![generic.clone()], ITerm::Var("provider#1".into()), vec![]);
        let bad = call(vec![Ty::Int], ITerm::Var("provider#2".into()), vec![]);
        assert!(uni.unify_idx(&a, &bad).is_err());
        assert_eq!(uni.zonk(&generic), generic);
        let good = call(vec![Ty::Bool], ITerm::Var("provider#1".into()), vec![]);
        uni.unify_idx(&a, &good).unwrap();
        assert_eq!(uni.zonk(&generic), Ty::Bool);
        assert!(uni.resolve_idx(&a).eq(&good));
    }

    #[test]
    fn hidden_types_participate_in_occurs_checks_and_generalization() {
        let enclosing = Unifier::new();
        let mut private = enclosing.clone();
        let index = private.fresh_idx(); let proposition = private.fresh_prop();
        assert!(private.owns_all_metas(&index)); assert!(private.owns_all_metas(&proposition));
        assert!(!enclosing.owns_all_metas(&index)); assert!(!enclosing.owns_all_metas(&proposition));
        let hidden = Ty::Idx(Box::new(call(vec![proposition], ITerm::num(0), vec![])));
        assert!(!enclosing.owns_all_metas(&hidden));
        let mut uni = Unifier::new(); let parameter = uni.fresh(); let row = uni.fresh_row();
        let term = call(vec![Ty::fun_eff(parameter.clone(), row, Ty::Unit)], ITerm::Var("dict".into()), vec![]);
        let ty = Ty::Idx(Box::new(term));
        assert!(uni.unify(&parameter, &ty).is_err());
        let metas = uni.free_metas(&ty); assert_eq!(metas.len(), 2);
        let (generalized, types, rows) = uni.generalize(&ty, &metas);
        assert_eq!(types.len(), 1); assert_eq!(rows.len(), 1);
        assert!(uni.free_metas(&generalized).is_empty());
        let fresh = uni.fresh_idx_term();
        let cyclic = call(vec![Ty::Idx(Box::new(fresh.clone()))], ITerm::Var("dict".into()), vec![]);
        assert!(uni.unify_idx(&fresh, &cyclic).is_err());
    }

    #[test]
    fn proposition_occurs_checks_follow_hidden_types_without_confusing_index_ids() {
        let mut uni = Unifier::new();
        let Ty::Prp(prop) = uni.fresh_prop() else { panic!("prop meta expected") };
        let PTerm::MVar(id) = *prop else { panic!("prop meta expected") };
        let index = uni.fresh_idx_term();
        uni.bind_prop(id, PTerm::Eq(Box::new(index), Box::new(ITerm::num(0)))).unwrap();
        let Ty::Prp(prop) = uni.fresh_prop() else { panic!("prop meta expected") };
        let PTerm::MVar(id) = *prop else { panic!("prop meta expected") };
        let hidden = call(vec![Ty::Prp(Box::new(PTerm::MVar(id)))], ITerm::Var("dict".into()), vec![]);
        assert!(uni.bind_prop(id, PTerm::Eq(Box::new(hidden), Box::new(ITerm::num(0)))).is_err());
        let mut uni = Unifier::new();
        let index = uni.fresh_idx_term();
        let proposition = uni.fresh_prop();
        let independent = call(vec![proposition], ITerm::Var("dict".into()), vec![]);
        uni.unify_idx(&index, &independent).unwrap();
    }

    #[test]
    fn source_arity_excludes_dictionaries_and_implicit_values() {
        let head = call(vec![Ty::Int], ITerm::Var("dict".into()), vec![ITerm::num(4), ITerm::num(5)]);
        let term = ITerm::App(Box::new(head), vec![ITerm::num(7)]);
        let sorts = Sorts { vars: vec![], fns: vec![("Measures.measure".into(), 1, IntSort::Nat)], values: vec![] };
        assert_eq!(sorts.term(&term), Some(IntSort::Nat));
        assert!(term.normalize().eq(&term));
    }

    #[test]
    fn alpha_conversion_preserves_free_dictionary_names_and_dependent_type_scope() {
        let bound = ITerm::Lam("dict".into(), Box::new(call(vec![], ITerm::Var("dict".into()), vec![])));
        let free = ITerm::Lam("other".into(), Box::new(call(vec![], ITerm::Var("$alpha".into()), vec![])));
        assert!(!bound.eq(&free));
        let pi = |binder: &str, provider: &str| Ty::pi(binder, Ty::Unit, Mult::Many, EffRow::pure(), Ty::Idx(Box::new(call(vec![], ITerm::Var(provider.into()), vec![]))));
        assert!(!ty_eq(&pi("dict", "dict"), &pi("other", "$conv")));
        assert!(Unifier::new().unify(&pi("dict", "dict"), &pi("other", "$pi0")).is_err());
        let ty = Ty::pi("n", Ty::Nat, Mult::Many, EffRow::pure(), Ty::Idx(Box::new(ITerm::Var("n".into()))));
        assert!(!ty.mentions_idx("n"));
        assert_eq!(ty.subst_idx("n", &ITerm::num(9)), ty);
        let with_outer = Ty::pi("n", Ty::Nat, Mult::Many, EffRow::pure(), Ty::Tuple(vec![Ty::Idx(Box::new(ITerm::Var("n".into()))), Ty::Idx(Box::new(ITerm::Var("outer".into())))]));
        let result = with_outer.subst_idx("outer", &ITerm::Var("n".into()));
        let mut names = Vec::new(); result.free_index_vars(&mut names);
        assert_eq!(names, vec!["n"]);
    }
}

#[cfg(test)]
mod local_value_identity_tests {
    use super::*;
    use crate::core::LocalId;

    #[test]
    fn local_values_cannot_be_selected_by_a_spelling_or_dictionary_identity() {
        let value = ITerm::LocalValue(LocalId(7));
        let spelling = value.to_string();
        assert_eq!(value.subst(&spelling, &ITerm::num(42)), value);
        assert_eq!(value.subst_evidence(&HashMap::from([
            (IndexEvidence::Local(7), ITerm::num(42)),
        ])), value);
        let mut uni = Unifier::new();
        assert!(uni.unify_idx(&value, &ITerm::Var(spelling.as_str().into())).is_err());
        assert!(uni.unify_idx(&value, &ITerm::Evidence(IndexEvidence::Local(7))).is_err());
        assert!(uni.unify_idx(&value, &ITerm::LocalValue(LocalId(8))).is_err());
        uni.unify_idx(&value, &value).unwrap();
    }

    #[test]
    fn local_value_substitution_crosses_instantiation_types_without_capturing_names() {
        let local = ITerm::LocalValue(LocalId(7));
        let ty = Ty::pi("subject", Ty::Nat, Mult::Many, EffRow::pure(), Ty::Idx(Box::new(local.clone())));
        let call = ITerm::Inst(Box::new(IndexInstantiation {
            head: IndexHead::Function("Library.checked".into()),
            types: vec![ty],
            dictionaries: vec![ITerm::Evidence(IndexEvidence::Local(7))],
            arguments: vec![IndexArgument::Value {
                value: local, carrier: Ty::Prp(Box::new(PTerm::Eq(
                    Box::new(ITerm::LocalValue(LocalId(7))), Box::new(ITerm::LocalValue(LocalId(7))),
                ))), runtime: true,
            }],
        }));
        let mapped = call.subst_local_values(&HashMap::from([(LocalId(7), ITerm::Var("subject".into()))]));
        let mut values = Vec::new(); mapped.local_values(&mut values);
        assert!(values.is_empty());
        let mut names = Vec::new(); mapped.free_vars(&mut names);
        assert_eq!(names, vec!["subject"]);
        let ITerm::Inst(call) = mapped else { unreachable!() };
        assert_eq!(call.dictionaries, vec![ITerm::Evidence(IndexEvidence::Local(7))]);
        let Ty::Pi { var, cod, .. } = &call.types[0] else { unreachable!() };
        assert_ne!(var, "subject");
        assert_eq!(**cod, Ty::Idx(Box::new(ITerm::Var("subject".into()))));
    }

    #[test]
    fn logical_literals_keep_identity_under_unification_and_substitution() {
        let mut uni = Unifier::new();
        assert!(PTerm::Lit(true).eq(&PTerm::Lit(true)));
        assert!(!PTerm::Lit(true).eq(&PTerm::Lit(false)));
        assert!(uni.unify_prop(&PTerm::Lit(true), &PTerm::Lit(false)).is_err());
        let Ty::Prp(meta) = uni.fresh_prop() else { unreachable!() };
        uni.unify_prop(&meta, &PTerm::Lit(false)).unwrap();
        assert_eq!(uni.resolve_prop(&meta), PTerm::Lit(false));
        assert_eq!(PTerm::Lit(false).subst("False", &ITerm::num(1)), PTerm::Lit(false));
        assert!(!pred_entails(&PTerm::Lit(true), &PTerm::Lit(false)));
        assert!(pred_entails(&PTerm::Lit(false), &PTerm::Var("p".into())));
        assert!(pred_entails(&PTerm::Var("p".into()), &PTerm::Lit(true)));
        assert!(!uni.conv_eq(&Ty::Prp(Box::new(PTerm::Lit(true))), &Ty::Bool));
        assert_eq!(PTerm::Lit(true).to_string(), "True");
        assert_eq!(PTerm::Lit(false).to_string(), "False");
    }

}

#[cfg(test)]
mod fourier_motzkin_tests {
    use super::*;
    use std::time::Instant;

    fn var(name: &str) -> ITerm {
        ITerm::Var(name.into())
    }

    fn add(a: ITerm, b: ITerm) -> ITerm {
        ITerm::Bin(IdxOp::Add, Box::new(a), Box::new(b))
    }

    fn sub(a: ITerm, b: ITerm) -> ITerm {
        ITerm::Bin(IdxOp::Sub, Box::new(a), Box::new(b))
    }

    fn mul_c(k: i128, a: ITerm) -> ITerm {
        ITerm::Bin(IdxOp::Mul, Box::new(ITerm::num(k)), Box::new(a))
    }

    fn cmp(op: IdxCmp, a: ITerm, b: ITerm) -> PTerm {
        PTerm::Cmp(op, Box::new(a), Box::new(b))
    }

    fn int_sorts(names: &[&str]) -> Sorts {
        Sorts {
            vars: names.iter().map(|n| ((*n).into(), IntSort::Int)).collect(),
            fns: vec![],
            values: vec![],
        }
    }

    fn raw_step(terms: Vec<(&str, i128)>, c: i128, hyp: usize) -> LinStep {
        LinStep {
            le: LinLe {
                terms: terms.into_iter().map(|(n, k)| (var(n), k)).collect(),
                c,
            },
            why: DiffWhy::Hyp { hyp, conj: 0 },
        }
    }

    fn check_raw_farkas(rows: &[LinStep], cert: &[(usize, i128)]) -> bool {
        if cert.is_empty() {
            return false;
        }
        let mut sum: i128 = 0;
        let mut net: Vec<(ITerm, i128)> = Vec::new();
        for &(idx, mult) in cert {
            if mult <= 0 {
                return false;
            }
            let Some(step) = rows.get(idx) else { return false };
            for (t, a) in &step.le.terms {
                let Some(v) = a.checked_mul(mult) else { return false };
                match net.iter_mut().find(|(j, _)| j == t) {
                    Some((_, b)) => match b.checked_add(v) {
                        Some(x) => *b = x,
                        None => return false,
                    },
                    None => net.push((t.clone(), v)),
                }
            }
            match step.le.c.checked_mul(mult).and_then(|v| sum.checked_add(v)) {
                Some(v) => sum = v,
                None => return false,
            }
        }
        sum < 0 && net.iter().all(|(_, n)| *n == 0)
    }

    #[test]
    fn redundant_bounds_and_pure_vars_discharge_under_cap() {
        // Multi-term chain with many redundant/repeated bounds and pure-variable noise
        // that blows past LIN_ROWS = 256 without subsumption/pure-var elimination.
        let mut names = vec!["a", "b", "c", "d", "e", "f", "cap"];
        let mut facts = vec![
            cmp(IdxCmp::Le, add(var("a"), var("b")), var("d")),
            cmp(IdxCmp::Le, add(var("d"), var("c")), var("e")),
            cmp(IdxCmp::Le, add(var("e"), var("f")), var("cap")),
            cmp(IdxCmp::Le, ITerm::num(0), var("a")),
            cmp(IdxCmp::Le, ITerm::num(0), var("b")),
            cmp(IdxCmp::Le, ITerm::num(0), var("c")),
            cmp(IdxCmp::Le, ITerm::num(0), var("f")),
        ];
        // Add redundant looser bounds on the intermediate variables (each induces pos*neg blowup if unpruned).
        for k in 1..=8 {
            facts.push(cmp(IdxCmp::Le, add(var("a"), var("b")), add(var("d"), ITerm::num(k))));
            facts.push(cmp(IdxCmp::Le, add(var("d"), var("c")), add(var("e"), ITerm::num(k))));
            facts.push(cmp(IdxCmp::Le, add(var("e"), var("f")), add(var("cap"), ITerm::num(k))));
            facts.push(cmp(IdxCmp::Le, sub(var("d"), ITerm::num(k)), var("e")));
            facts.push(cmp(IdxCmp::Le, sub(var("e"), ITerm::num(k)), var("cap")));
        }
        // Add upper/lower noise coupling pure variables to `d` and `e`.
        let noise_names: Vec<String> = (0..12).map(|i| format!("noise_{i}")).collect();
        for (i, n) in noise_names.iter().enumerate() {
            names.push(n.as_str());
            facts.push(cmp(IdxCmp::Le, add(var("d"), var(n)), ITerm::num(1000 + i as i128)));
            facts.push(cmp(IdxCmp::Le, add(var("e"), var(n)), ITerm::num(2000 + i as i128)));
        }
        let goal = cmp(IdxCmp::Le, add(var("a"), var("c")), var("cap"));
        let sorts = int_sorts(&names);
        let t0 = Instant::now();
        let cert = lin_prove(&facts, std::slice::from_ref(&goal), &sorts);
        let elapsed = t0.elapsed();
        eprintln!("[stress_redundant_chain] proved={} elapsed={:?}", cert.is_some(), elapsed);
        let cert = cert.expect("redundant multi-term chain should discharge cleanly");
        assert!(check_lin_cert(&facts, std::slice::from_ref(&goal), &cert, &sorts));
        // Also verify full linear_entails + check_linear_proof.
        let proofs = linear_entails(&facts, &goal, &sorts).expect("linear_entails should succeed");
        assert!(proofs.iter().all(|p| check_linear_proof(&facts, p, &sorts)));
    }

    #[test]
    fn large_shared_coefficients_avoid_i128_overflow_via_gcd_pairing() {
        // Chain of 6 variables with shared large coefficient M = 10^20 per column,
        // while each row has gcd = 1 across its own terms so lin_le cannot divide it out.
        // Without GCD-scaled pairing (ap/g, an/g), M * M = 10^40 > i128::MAX overflows on step 1.
        let m: i128 = 100_000_000_000_000_000_000;
        let names = ["x0", "x1", "x2", "x3", "x4", "x5", "eps"];
        let facts = vec![
            // M*x0 - M*x1 + eps <= 0
            cmp(IdxCmp::Le, add(sub(mul_c(m, var("x0")), mul_c(m, var("x1"))), var("eps")), ITerm::num(0)),
            // M*x1 - M*x2 + eps <= 0
            cmp(IdxCmp::Le, add(sub(mul_c(m, var("x1")), mul_c(m, var("x2"))), var("eps")), ITerm::num(0)),
            // M*x2 - M*x3 + eps <= 0
            cmp(IdxCmp::Le, add(sub(mul_c(m, var("x2")), mul_c(m, var("x3"))), var("eps")), ITerm::num(0)),
            // M*x3 - M*x4 + eps <= 0
            cmp(IdxCmp::Le, add(sub(mul_c(m, var("x3")), mul_c(m, var("x4"))), var("eps")), ITerm::num(0)),
            // M*x4 - M*x5 + eps <= 0
            cmp(IdxCmp::Le, add(sub(mul_c(m, var("x4")), mul_c(m, var("x5"))), var("eps")), ITerm::num(0)),
            // 0 <= eps
            cmp(IdxCmp::Le, ITerm::num(0), var("eps")),
            // x5 <= x0 - 1  (contradicts M*x0 <= M*x5 since eps >= 0)
            cmp(IdxCmp::Lt, var("x5"), var("x0")),
        ];
        // Goal: False (prove contradiction directly via x0 <= x5 -> negated is x5 < x0, so use goal x0 <= x5).
        let hyps = &facts[..6];
        let goal = cmp(IdxCmp::Le, var("x0"), var("x5"));
        let sorts = int_sorts(&names);
        let t0 = Instant::now();
        let cert = lin_prove(hyps, std::slice::from_ref(&goal), &sorts);
        let elapsed = t0.elapsed();
        eprintln!("[stress_large_gcd_chain] proved={} elapsed={:?}", cert.is_some(), elapsed);
        let cert = cert.expect("GCD-scaled pairing must prevent i128 overflow");
        assert!(check_lin_cert(hyps, std::slice::from_ref(&goal), &cert, &sorts));
    }

    #[test]
    fn proportional_subsumption_and_soundness_over_rationals() {
        // 1. Proportional row subsumption: 2x + 2y <= 4 subsumes x + y <= 5, and
        //    contradicts -3x - 3y <= -7 over Q (sum: 3*(2x+2y<=4) + 2*(-3x-3y<=-7) => 0 <= -2).
        let rows = vec![
            raw_step(vec![("x", 1), ("y", 1)], 5, 0),
            raw_step(vec![("x", 2), ("y", 2)], 4, 1),
            raw_step(vec![("x", 3), ("y", 3)], 12, 2),
            raw_step(vec![("x", -3), ("y", -3)], -7, 3),
        ];
        let cert = fourier_motzkin(&rows).expect("proportional contradiction should be found");
        assert!(check_raw_farkas(&rows, &cert), "certificate must be a valid Farkas combination");

        // 2. Integer-only unsatisfiable system (rationally feasible at x = 1/2):
        //    2x <= 1 and -2x <= -1 MUST remain refused over Q!
        let rational_sat = vec![
            raw_step(vec![("x", 2)], 1, 0),
            raw_step(vec![("x", -2)], -1, 1),
        ];
        assert!(
            fourier_motzkin(&rational_sat).is_none(),
            "2x <= 1 && -2x <= -1 is satisfiable over Q and must not be refuted"
        );

        // 3. Full lin_prove on a 2-variable integer-only UNSAT system whose individual
        //    constraints each have gcd = 1 (rational solution x = 1/4, y = 1/2):
        //    2x + y <= 1, 2x - y <= 0, -2x + y <= 0, -2x - y <= -1.
        let sorts = int_sorts(&["x", "y"]);
        let hyps = vec![
            cmp(IdxCmp::Le, add(mul_c(2, var("x")), var("y")), ITerm::num(1)),
            cmp(IdxCmp::Le, sub(mul_c(2, var("x")), var("y")), ITerm::num(0)),
            cmp(IdxCmp::Le, sub(var("y"), mul_c(2, var("x"))), ITerm::num(0)),
            cmp(IdxCmp::Le, sub(ITerm::num(1), add(mul_c(2, var("x")), var("y"))), ITerm::num(0)),
        ];
        // Asking to prove `0 <= -1` (i.e. hypotheses are inconsistent) must be refused over Q.
        let impossible = cmp(IdxCmp::Le, ITerm::num(0), ITerm::num(-1));
        assert!(
            lin_prove(&hyps, std::slice::from_ref(&impossible), &sorts).is_none(),
            "rationally satisfiable 2-var integer-unsat system must remain refused"
        );
        // Same via direct negated goal: `2x + y <= 1, 2x - y <= 0, -2x + y <= 0 |= 2x + y <= 0`
        // (negated goal is `-2x - y <= -1`, same system) must be refused!
        let goal = cmp(IdxCmp::Le, add(mul_c(2, var("x")), var("y")), ITerm::num(0));
        assert!(
            lin_prove(&hyps[..3], std::slice::from_ref(&goal), &sorts).is_none(),
            "must not infer integer tightening across eliminated variables"
        );

        // 4. Plain satisfiable multi-term system must remain refused.
        let sat_hyps = vec![
            cmp(IdxCmp::Le, add(var("x"), var("y")), ITerm::num(10)),
            cmp(IdxCmp::Le, ITerm::num(0), var("x")),
            cmp(IdxCmp::Le, ITerm::num(0), var("y")),
        ];
        let unprovable = cmp(IdxCmp::Le, var("x"), ITerm::num(9));
        assert!(lin_prove(&sat_hyps, std::slice::from_ref(&unprovable), &sorts).is_none());
    }

    #[test]
    fn benchmark_medium_redundant_system() {
        // A 22-constraint system with moderate redundancy (solvable both before and after)
        // to measure wall-clock speedup and verify certificate soundness.
        let names = ["x", "y", "z", "w", "cap"];
        let mut facts = vec![
            cmp(IdxCmp::Le, add(var("x"), var("y")), var("w")),
            cmp(IdxCmp::Le, add(var("w"), var("z")), var("cap")),
            cmp(IdxCmp::Le, ITerm::num(0), var("x")),
            cmp(IdxCmp::Le, ITerm::num(0), var("y")),
            cmp(IdxCmp::Le, ITerm::num(0), var("z")),
        ];
        for k in 1..=5 {
            facts.push(cmp(IdxCmp::Le, add(var("x"), var("y")), add(var("w"), ITerm::num(k))));
            facts.push(cmp(IdxCmp::Le, add(var("w"), var("z")), add(var("cap"), ITerm::num(k))));
            facts.push(cmp(IdxCmp::Le, sub(ITerm::num(-k), var("y")), ITerm::num(0)));
        }
        let goal = cmp(IdxCmp::Le, add(var("x"), var("z")), var("cap"));
        let sorts = int_sorts(&names);
        let iters = 200;
        let t0 = Instant::now();
        let mut last = None;
        for _ in 0..iters {
            last = lin_prove(&facts, std::slice::from_ref(&goal), &sorts);
        }
        let elapsed = t0.elapsed();
        eprintln!(
            "[bench_medium_20x] proved={} total={:?} per_call={:?}",
            last.is_some(),
            elapsed,
            elapsed / iters
        );
        let cert = last.expect("medium redundant system should prove");
        assert!(check_lin_cert(&facts, std::slice::from_ref(&goal), &cert, &sorts));
    }

    #[test]
    fn spell_fun_with_unbound_positional_arg_terminates() {
        let pred = PTerm::Cmp(
            IdxCmp::Lt,
            Box::new(ITerm::Var("$it".into())),
            Box::new(ITerm::Var("$a1".into())),
        );
        let refined = Ty::Adt("refined".into(), vec![Ty::Prp(Box::new(pred)), Ty::Nat]);
        let one_arrow = Ty::fun(Ty::Nat, refined.clone());
        let formatted_one = format!("{one_arrow}");
        assert!(formatted_one.contains("$a1"));

        let two_arrows = Ty::fun(Ty::Nat, refined);
        let two_arrows = Ty::fun(Ty::Nat, two_arrows);
        let formatted_two = format!("{two_arrows}");
        assert!(formatted_two.contains("a1: Nat"));
    }

    #[test]
    fn ambient_io_regions_coalesce_without_merging_mut_regions() {
        let mut u = Unifier::new();

        // 1. Saturated labels that resolve to the exact same type collapse (including after
        //    type-family reduction `F Int = Bool`).
        u.register_type_family(TypeFamilyRuleSet {
            identity: "TestFam".to_string(),
            arity: 1,
            closed: true,
            returns_idx: false,
            rules: vec![TypeFamilyRule {
                pat_vars: Vec::new(),
                lhs_args: vec![Ty::Int],
                rhs: TypeFamilyRhs::Type(Ty::Bool),
            }],
        });
        let fam_row = EffRow::closed(vec![EffLabel::with_ty(
            "State",
            Ty::Adt("TestFam".into(), vec![Ty::Int]),
        )]);
        let concrete_row = EffRow::closed(vec![EffLabel::with_ty("State", Ty::Bool)]);
        let merged_state = u.union_rows(&fam_row, &concrete_row).expect("union_rows State");
        assert_eq!(
            merged_state.labels,
            vec![EffLabel::with_ty("State", Ty::Bool)],
            "saturated effects resolving to the same type must coalesce"
        );

        // 2. Distinct flexible region metas (`IO r#2347` vs `IO r#2348`) do NOT merge in `union_rows`
        //    without a real unifying constraint.
        u.note_flex_region("r#2347");
        u.note_flex_region("r#2348");
        let row_sleep = EffRow::closed(vec![
            EffLabel::with_arg("IO", "r#2347"),
            EffLabel::with_arg("Cancel", "r#2347"),
        ]);
        let row_write = EffRow::closed(vec![EffLabel::with_arg("IO", "r#2348")]);
        let merged = u.union_rows(&row_sleep, &row_write).expect("union_rows");
        let resolved = u.resolve_row(&merged);
        let io_count = resolved.labels.iter().filter(|l| l.head == "IO").count();
        assert_eq!(io_count, 2, "distinct flexible IO metas must remain distinct until constrained: {resolved}");
        assert_ne!(u.resolve_region("r#2347"), u.resolve_region("r#2348"));

        // 3. Once a real constraint unifies them (e.g. checking against declared `[IO r#2346]`),
        //    both metas bind to `r#2346` and the saturated `IO r#2346` labels coalesce to one.
        let declared = EffRow::closed(vec![EffLabel::with_arg("IO", "r#2346")]);
        let err = u.unify_rows(&declared, &merged).expect_err("missing Cancel r#2346");
        assert_eq!(u.resolve_region("r#2347"), Interned::from("r#2346"));
        assert_eq!(u.resolve_region("r#2348"), Interned::from("r#2346"));
        assert_eq!(err, "effect rows do not match: [IO r#2346] vs [Cancel r#2346, IO r#2346]");

        // 4. Distinct local heap regions `[Mut m#1, Mut m#2]` also remain independent.
        u.note_flex_region("m#1");
        u.note_flex_region("m#2");
        let mut1 = EffRow::closed(vec![EffLabel::with_arg("Mut", "m#1")]);
        let mut2 = EffRow::closed(vec![EffLabel::with_arg("Mut", "m#2")]);
        let merged_mut = u.union_rows(&mut1, &mut2).expect("union_rows Mut");
        let resolved_mut = u.resolve_row(&merged_mut);
        assert_eq!(resolved_mut.labels.len(), 2, "Mut regions must remain independent: {resolved_mut}");
        assert_ne!(u.resolve_region("m#1"), u.resolve_region("m#2"));
    }

    #[test]
    fn type_mismatch_reports_path_arity_swap_and_preserves_flat_mismatches() {
        // 1. Flat scalar mismatch must stay clean (no redundant `while unifying` / `at` lines).
        let mut u = Unifier::new();
        let flat = u.unify(&Ty::Int, &Ty::Bool).unwrap_err();
        assert_eq!(flat, "type mismatch: expected Int, got Bool");

        // 2. Nested ADT path localization.
        let string_ty = Ty::Adt("String".into(), Vec::new());
        let left_nested = Ty::Adt(
            "List".into(),
            vec![Ty::Adt(
                "Either".into(),
                vec![Ty::Int, Ty::Adt("Option".into(), vec![Ty::Bool])],
            )],
        );
        let right_nested = Ty::Adt(
            "List".into(),
            vec![Ty::Adt(
                "Either".into(),
                vec![Ty::Int, Ty::Adt("Option".into(), vec![string_ty.clone()])],
            )],
        );
        let nested_err = u.unify(&left_nested, &right_nested).unwrap_err();
        assert!(
            nested_err.starts_with("type mismatch: expected Bool, got String"),
            "got: {nested_err}"
        );
        assert!(
            nested_err.contains("at type argument 1 of `List` -> type argument 2 of `Either` -> type argument 1 of `Option`"),
            "got: {nested_err}"
        );

        // 3. Function arity mismatch note.
        let fun_left = Ty::Fun(
            Box::new(Ty::Int),
            Mult::Many,
            EffRow::pure(),
            Box::new(Ty::Fun(
                Box::new(Ty::Bool),
                Mult::Many,
                EffRow::pure(),
                Box::new(string_ty.clone()),
            )),
        );
        let fun_right = Ty::Fun(
            Box::new(Ty::Int),
            Mult::Many,
            EffRow::pure(),
            Box::new(string_ty.clone()),
        );
        let arity_err = u.unify(&fun_left, &fun_right).unwrap_err();
        assert!(
            arity_err.contains("note: function arity differs (2-argument function vs 1-argument function)"),
            "got: {arity_err}"
        );

        // 4. Swapped parameter detection on equal-arity non-dependent functions.
        let swap_left = Ty::Fun(
            Box::new(Ty::Int),
            Mult::Many,
            EffRow::pure(),
            Box::new(Ty::Fun(
                Box::new(string_ty.clone()),
                Mult::Many,
                EffRow::pure(),
                Box::new(Ty::Bool),
            )),
        );
        let swap_right = Ty::Fun(
            Box::new(string_ty.clone()),
            Mult::Many,
            EffRow::pure(),
            Box::new(Ty::Fun(
                Box::new(Ty::Int),
                Mult::Many,
                EffRow::pure(),
                Box::new(Ty::Bool),
            )),
        );
        let swap_err = u.unify(&swap_left, &swap_right).unwrap_err();
        assert!(
            swap_err.contains("at argument 1 of function"),
            "got: {swap_err}"
        );
        assert!(
            swap_err.contains("note: argument 1 and argument 2 types appear swapped"),
            "got: {swap_err}"
        );

        // 5. Tuple length mismatch note.
        let tup_left = Ty::Tuple(vec![Ty::Int, Ty::Bool, string_ty]);
        let tup_right = Ty::Tuple(vec![Ty::Int, Ty::Bool]);
        let tup_err = u.unify(&tup_left, &tup_right).unwrap_err();
        assert!(
            tup_err.contains("note: tuple length differs (3 elements vs 2 elements)"),
            "got: {tup_err}"
        );
    }
}
