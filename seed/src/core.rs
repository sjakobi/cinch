//! Core intermediate representation consumed by the code generator.
//!
//! The checker elaborates surface programs into [`Core`]: curried
//! applications with explicit spines, hoisted lambdas, explicit dictionary
//! construction and projection, and primitive operations.
//!
//! # Runtime representation
//!
//! Every value is one 64-bit machine word:
//!
//! - `Int`: the `i64` itself.
//! - `Bool`: 0 or 1.
//! - `Unit`: 0.
//! - ADT values: `ptrtoint` of a constructor block `{ i64 field0; ... }`
//!   whose header's layout id carries the tag, the constructor index in
//!   declaration order (`runtime/src/block_kinds.rs`).
//! - Function values: `ptrtoint` of a closure record (below).
//! - Dictionaries: `ptrtoint` of a record `{ i64 nmeth; i64 meth0; ... }`
//!   where each `methN` is a function value.
//!
//! # Closure and application ABI
//!
//! A closure record is `{ i64 code; i64 arity; i64 nfilled; i64 saved[0..] }`.
//! `code` points to the function's apply stub with signature
//! `i64 (ptr %self, i64 %argc, ptr %argv)`. The stub merges `saved` with
//! `argv`; when the merged argument count reaches `arity` it calls the
//! underlying function, when it is lower it allocates a bigger closure, and
//! when it is higher it calls the underlying function and applies the rest
//! of the arguments to the result via `__apply`. `__apply` itself is an
//! indirect call of `code`, so every call site can pass an argument vector
//! of any length without allocating intermediate closures.

pub use crate::repr::Class;
use crate::types::{Scalar, Ty};
use crate::{Error, Result};
use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::Hash;

/// Lock-free-read 4-byte interned string handle.
///
/// Strings are stored in an append-only 2-level slab table (up to 1,048,576
/// unique entries) so `as_str()` / `Deref<Target = str>` is two array loads
/// with zero locking and zero `unsafe`. `Ord` and `Hash` delegate to `str` so
/// `BTreeMap`/`HashMap` ordering and `Borrow<str>` lookups behave identically
/// to `String`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct InternedStr(u32);

impl InternedStr {
    const SLAB_SHIFT: u32 = 10;
    const SLAB_LEN: usize = 1 << Self::SLAB_SHIFT;
    const SLAB_MASK: usize = Self::SLAB_LEN - 1;
    const MAX_SLABS: usize = 1024;

    fn slabs() -> &'static [std::sync::OnceLock<Box<[std::sync::OnceLock<&'static str>; Self::SLAB_LEN]>>; Self::MAX_SLABS] {
        static SLABS: [std::sync::OnceLock<Box<[std::sync::OnceLock<&'static str>; 1024]>>; 1024] =
            [const { std::sync::OnceLock::new() }; 1024];
        &SLABS
    }

    #[crate::grows_stack]
    pub fn intern(s: &str) -> Self {
        struct Table {
            map: HashMap<&'static str, u32>,
            next: u32,
        }
        static TABLE: std::sync::OnceLock<std::sync::Mutex<Table>> = std::sync::OnceLock::new();
        let mutex = TABLE.get_or_init(|| {
            std::sync::Mutex::new(Table {
                map: HashMap::with_capacity(4096),
                next: 0,
            })
        });
        let mut guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(&id) = guard.map.get(s) {
            return Self(id);
        }
        let id = guard.next;
        let slab_idx = (id >> Self::SLAB_SHIFT) as usize;
        let slot_idx = (id as usize) & Self::SLAB_MASK;
        assert!(slab_idx < Self::MAX_SLABS, "InternedStr table exhausted (>1M unique symbols)");
        let leaked: &'static str = Box::leak(s.to_owned().into_boxed_str());
        let slab = Self::slabs()[slab_idx].get_or_init(|| {
            let mut v = Vec::with_capacity(Self::SLAB_LEN);
            for _ in 0..Self::SLAB_LEN {
                v.push(std::sync::OnceLock::new());
            }
            v.into_boxed_slice().try_into().ok().unwrap()
        });
        let _ = slab[slot_idx].set(leaked);
        guard.map.insert(leaked, id);
        guard.next = id + 1;
        Self(id)
    }

    #[inline]
    pub fn as_str(self) -> &'static str {
        let slab_idx = (self.0 >> Self::SLAB_SHIFT) as usize;
        let slot_idx = (self.0 as usize) & Self::SLAB_MASK;
        Self::slabs()[slab_idx]
            .get()
            .expect("valid InternedStr slab")
            [slot_idx]
            .get()
            .expect("valid InternedStr slot")
    }
}

impl Default for InternedStr {
    fn default() -> Self {
        Self::intern("")
    }
}

impl std::ops::Deref for InternedStr {
    type Target = str;
    #[inline]
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for InternedStr {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Borrow<str> for InternedStr {
    #[inline]
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl Hash for InternedStr {
    #[inline]
    #[crate::grows_stack]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl PartialOrd for InternedStr {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for InternedStr {
    #[inline]
    #[crate::grows_stack]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.0 == other.0 {
            std::cmp::Ordering::Equal
        } else {
            self.as_str().cmp(other.as_str())
        }
    }
}

impl fmt::Display for InternedStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Debug for InternedStr {
    #[crate::grows_stack]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl From<&str> for InternedStr {
    #[inline]
    fn from(s: &str) -> Self {
        Self::intern(s)
    }
}

impl From<String> for InternedStr {
    #[inline]
    fn from(s: String) -> Self {
        Self::intern(&s)
    }
}

impl From<&String> for InternedStr {
    #[inline]
    fn from(s: &String) -> Self {
        Self::intern(s)
    }
}

impl PartialEq<str> for InternedStr {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for InternedStr {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<String> for InternedStr {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<InternedStr> for String {
    #[inline]
    fn eq(&self, other: &InternedStr) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<InternedStr> for &str {
    #[inline]
    fn eq(&self, other: &InternedStr) -> bool {
        *self == other.as_str()
    }
}

impl From<InternedStr> for String {
    #[inline]
    fn from(s: InternedStr) -> Self {
        s.as_str().to_owned()
    }
}

impl serde::Serialize for InternedStr {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// A resolved code generation unit name, e.g. `"Prelude.natAdd"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GlobalId { symbol: InternedStr }

/// Borrowed view of a definition-site name. Modules can contain separators,
/// so only the final dot separates the member. Builtins and entry points
/// without a module have no qualified view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QualifiedName<'a> {
    pub module: &'a str,
    pub member: &'a str,
}

impl<'a> QualifiedName<'a> {
    pub fn parse(symbol: &'a str) -> Option<Self> {
        let (module, member) = symbol.rsplit_once('.')?;
        (!module.is_empty() && !member.is_empty()).then_some(Self { module, member })
    }
}

impl GlobalId {
    #[inline]
    pub const fn from_interned(symbol: InternedStr) -> Self {
        Self { symbol }
    }

    #[inline]
    pub const fn symbol(self) -> InternedStr {
        self.symbol
    }

    #[inline]
    pub fn as_str(self) -> &'static str {
        self.symbol.as_str()
    }

    pub fn from_parts(module: &str, member: &str) -> Self {
        Self::new(format!("{module}.{member}"))
    }

    #[inline]
    pub fn qualified(self) -> Option<QualifiedName<'static>> {
        QualifiedName::parse(self.symbol.as_str())
    }

    #[inline]
    pub fn parts(self) -> Option<(&'static str, &'static str)> {
        self.qualified().map(|name| (name.module, name.member))
    }

    #[inline]
    #[crate::grows_stack]
    pub fn new(s: impl AsRef<str>) -> Self {
        Self::from_interned(InternedStr::intern(s.as_ref()))
    }
}

impl From<String> for GlobalId {
    #[inline]
    fn from(s: String) -> Self {
        Self::from_interned(InternedStr::intern(&s))
    }
}

impl From<&str> for GlobalId {
    #[inline]
    fn from(s: &str) -> Self {
        Self::from_interned(InternedStr::intern(s))
    }
}

impl fmt::Display for GlobalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol)
    }
}

/// Match a proper module prefix of a symbol at a dot boundary.
pub(crate) fn symbol_has_module_prefix<S: Borrow<str> + Eq + Hash>(
    symbol: &str,
    modules: &HashSet<S>,
) -> bool {
    !modules.is_empty() && symbol.match_indices('.').any(|(i, _)| modules.contains(&symbol[..i]))
}

/// The symbol can also name the module itself (for example an entry unit).
pub(crate) fn symbol_in_modules<S: Borrow<str> + Eq + Hash>(
    symbol: &str,
    modules: &HashSet<S>,
) -> bool {
    modules.contains(symbol) || symbol_has_module_prefix(symbol, modules)
}

/// A local binder identity, unique within a function body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LocalId(pub usize);

/// Compact 8-byte vector wrapper (`Option<Box<Vec<T>>>`) used in large `Core`
/// variants so `sizeof(Core)` stays small while empty vectors allocate nothing.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CompactVec<T>(Option<Box<Vec<T>>>);

impl<T> Default for CompactVec<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> CompactVec<T> {
    #[crate::grows_stack]
    pub fn new() -> Self {
        Self(None)
    }

    #[crate::grows_stack]
    pub fn push(&mut self, value: T) {
        self.0.get_or_insert_with(|| Box::new(Vec::new())).push(value);
    }

    #[crate::grows_stack]
    pub fn pop(&mut self) -> Option<T> {
        self.0.as_mut().and_then(|v| v.pop())
    }

    pub fn clear(&mut self) {
        self.0 = None;
    }

    pub fn retain<F: FnMut(&T) -> bool>(&mut self, f: F) {
        if let Some(v) = self.0.as_mut() {
            v.retain(f);
            if v.is_empty() {
                self.0 = None;
            }
        }
    }

    pub fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let mut iter = iter.into_iter();
        if let Some(first) = iter.next() {
            let v = self.0.get_or_insert_with(|| Box::new(Vec::new()));
            v.push(first);
            v.extend(iter);
        }
    }

    pub fn as_slice(&self) -> &[T] {
        self.0.as_deref().map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self.0.as_deref_mut().map(Vec::as_mut_slice).unwrap_or(&mut [])
    }

    pub fn into_vec(self) -> Vec<T> {
        self.0.map(|b| *b).unwrap_or_default()
    }

    #[crate::grows_stack]
    pub fn shrink_to_fit(&mut self) {
        if let Some(v) = self.0.as_mut() {
            if v.is_empty() {
                self.0 = None;
            } else {
                v.shrink_to_fit();
            }
        }
    }

    #[crate::grows_stack]
    pub fn reserve(&mut self, additional: usize) {
        if additional > 0 {
            self.0.get_or_insert_with(|| Box::new(Vec::new())).reserve(additional);
        }
    }
}

impl<T> From<Vec<T>> for CompactVec<T> {
    fn from(v: Vec<T>) -> Self {
        if v.is_empty() {
            Self(None)
        } else {
            Self(Some(Box::new(v)))
        }
    }
}

impl<T> FromIterator<T> for CompactVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let v: Vec<T> = iter.into_iter().collect();
        Self::from(v)
    }
}

impl<T> std::ops::Deref for CompactVec<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T> std::ops::DerefMut for CompactVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T> IntoIterator for CompactVec<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    #[crate::grows_stack]
    fn into_iter(self) -> Self::IntoIter {
        self.into_vec().into_iter()
    }
}

impl<'a, T> IntoIterator for &'a CompactVec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl<'a, T> IntoIterator for &'a mut CompactVec<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_mut_slice().iter_mut()
    }
}

/// A join point identity, unique within a function body and disjoint from
/// the local ids (a join is not a value and cannot be passed, stored or
/// captured).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct JoinId(pub usize);

impl fmt::Display for JoinId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "j{}", self.0)
    }
}

// ------------------------------------------------------------ primitive operations
//
// Primitive operations come in two shapes: the bootstrap `Int`/`Bool`
// intrinsics, and the machine scalar families of the primitive types
// specification (sections 4, 5, 6 and 7). Names follow decision D6: an
// operation is a prelude-level name of the form `<op><Type>`
// (`wrappingAddU32`) or `<src>To<dst>` for conversions, bound directly from
// `foreign import ccall "cinch.prim.*"`.

/// Integer arithmetic operations (primitive types specification, section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArithOp {
    Add,
    Sub,
    Mul,
}

impl ArithOp {
    fn name(self) -> &'static str {
        match self {
            ArithOp::Add => "Add",
            ArithOp::Sub => "Sub",
            ArithOp::Mul => "Mul",
        }
    }
}

/// The overflow families of integer arithmetic (section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArithMode {
    Checked,
    Wrapping,
    Saturating,
}

impl ArithMode {
    fn name(self) -> &'static str {
        match self {
            ArithMode::Checked => "checked",
            ArithMode::Wrapping => "wrapping",
            ArithMode::Saturating => "saturating",
        }
    }
}

/// Shift operations (section 4): `checked*` return `None` on counts at or
/// above the width, `wrapping*` reduce the count modulo the width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ShiftOp {
    Shl,
    Shr,
}

impl ShiftOp {
    fn name(self) -> &'static str {
        match self {
            ShiftOp::Shl => "Shl",
            ShiftOp::Shr => "Shr",
        }
    }
}

/// Bitwise binary operations (section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BitOp {
    And,
    Or,
    Xor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WordOp {
    /// `(w & mask) -> Raw` — borrows `arg0` without RC traffic (tag extraction).
    TestMask,
    /// `(w | tag)` — owns `arg0` (`Obj`), returns tagged pointer (`TObj`).
    TagOr,
    /// `(w & mask)` — owns `arg0` (`TObj`), returns untagged pointer (`Obj`).
    Untag,
    /// `(w & mask)` — raw 64-bit bitwise AND (`Raw -> Raw -> Raw`, for bit-packing).
    And,
    /// `(w | mask)` — raw 64-bit bitwise OR (`Raw -> Raw -> Raw`, for bit-packing).
    Or,
    /// `(w << shift)` — raw word left shift.
    Shl,
    /// `(w >> shift)` — raw word arithmetic right shift (signed).
    Shr,
    /// `(w >>> shift)` — raw word logical right shift (unsigned).
    Ushr,
    /// `(w + k)` — raw word wrapping add.
    Add,
    /// `(w - k)` — raw word wrapping sub.
    Sub,
    /// Canonicalize any IEEE-754 `F64` NaN to quiet canonical NaN `0x7FF8_0000_0000_0000`.
    NanCanon,
}

impl WordOp {
    pub fn name(self) -> &'static str {
        match self {
            WordOp::TestMask => "TestMask",
            WordOp::TagOr => "TagOr",
            WordOp::Untag => "Untag",
            WordOp::And => "And",
            WordOp::Or => "Or",
            WordOp::Shl => "Shl",
            WordOp::Shr => "Shr",
            WordOp::Ushr => "Ushr",
            WordOp::Add => "Add",
            WordOp::Sub => "Sub",
            WordOp::NanCanon => "NanCanon",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "TestMask" => WordOp::TestMask,
            "TagOr" => WordOp::TagOr,
            "Untag" => WordOp::Untag,
            "And" => WordOp::And,
            "Or" => WordOp::Or,
            "Shl" => WordOp::Shl,
            "Shr" => WordOp::Shr,
            "Ushr" => WordOp::Ushr,
            "Add" => WordOp::Add,
            "Sub" => WordOp::Sub,
            "NanCanon" => WordOp::NanCanon,
            _ => return None,
        })
    }
}

impl BitOp {
    fn name(self) -> &'static str {
        match self {
            BitOp::And => "bitAnd",
            BitOp::Or => "bitOr",
            BitOp::Xor => "bitXor",
        }
    }
}

/// Bit inspection operations (section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BitScanOp {
    CountOnes,
    LeadingZeros,
    TrailingZeros,
    ReverseBits,
    SwapBytes,
}

impl BitScanOp {
    fn name(self) -> &'static str {
        match self {
            BitScanOp::CountOnes => "countOnes",
            BitScanOp::LeadingZeros => "leadingZeros",
            BitScanOp::TrailingZeros => "trailingZeros",
            BitScanOp::ReverseBits => "reverseBits",
            BitScanOp::SwapBytes => "swapBytes",
        }
    }

    /// `countOnes`, `leadingZeros` and `trailingZeros` return `U32` counts;
    /// `reverseBits` and `swapBytes` map the type to itself (`swapBytes` is
    /// the identity on one-byte types).
    fn returns_self(self) -> bool {
        matches!(self, BitScanOp::ReverseBits | BitScanOp::SwapBytes)
    }
}

/// Comparisons: integer and `Char` ordering (sections 6 and 8) and the
/// quiet IEEE comparisons (section 5, spelled `feq` and friends).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl CmpOp {
    fn name(self) -> &'static str {
        match self {
            CmpOp::Eq => "eq",
            CmpOp::Ne => "ne",
            CmpOp::Lt => "lt",
            CmpOp::Le => "le",
            CmpOp::Gt => "gt",
            CmpOp::Ge => "ge",
        }
    }

    fn parse(s: &str) -> Option<CmpOp> {
        match s {
            "eq" => Some(CmpOp::Eq),
            "ne" => Some(CmpOp::Ne),
            "lt" => Some(CmpOp::Lt),
            "le" => Some(CmpOp::Le),
            "gt" => Some(CmpOp::Gt),
            "ge" => Some(CmpOp::Ge),
            _ => None,
        }
    }
}

/// Conversion families (section 7). `Total` is `sToT` (value-preserving
/// integer conversions, integer-to-float and float-to-float with IEEE
/// rounding), `Checked` returns `Option T`, `Saturating` clamps (`NaN` maps
/// to zero) and `Wrapping` truncates two's complement (integer-to-integer
/// only).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ConvMode {
    Total,
    Checked,
    Saturating,
    Wrapping,
}

impl ConvMode {
    fn name(self) -> &'static str {
        match self {
            ConvMode::Total => "",
            ConvMode::Checked => "checked",
            ConvMode::Saturating => "saturating",
            ConvMode::Wrapping => "wrapping",
        }
    }
}

/// Mathematical `Nat` operations (`cinch.runtime.nat*`). Words are
/// runtime-owned and opaque (small immediates or bignum blocks, runtime
/// ABI); `Div`/`Rem` fault on a zero divisor
/// and `Sub` faults when the result would be negative (the inductive `Nat`
/// subtraction is truncated to exactness: it faults, it does not clamp).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NatOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    /// `natCmp a b` is the raw immediate -1, 0 or 1 (`Nat -> Nat -> I64`).
    Cmp,
    /// `natFromI64`: a machine integer as a `Nat` word; the caller proves
    /// it non-negative (a negative one is a compiler-bug trap).
    FromI64,
    /// `natToI64`: value as a machine integer; the caller proves it fits.
    ToI64,
    /// `natFromU128`: a `U128` as a `Nat` word (design/wide-scalars.md).
    FromU128,
    /// `natToU128`: value as a `U128`; the caller proves it fits.
    ToU128,
    /// Number of 64-bit magnitude words, with the sign of the value.
    WordCount,
    /// Zero-extended absolute magnitude in little-endian word order.
    WordAt,
}

impl NatOp {
    fn name(self) -> &'static str {
        match self {
            NatOp::Add => "Add",
            NatOp::Sub => "Sub",
            NatOp::Mul => "Mul",
            NatOp::Div => "Div",
            NatOp::Rem => "Rem",
            NatOp::Cmp => "Cmp",
            NatOp::FromI64 => "FromI64",
            NatOp::ToI64 => "ToI64",
            NatOp::FromU128 => "FromU128",
            NatOp::ToU128 => "ToU128",
            NatOp::WordCount => "WordCount",
            NatOp::WordAt => "WordAt",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            NatOp::Add => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::NatAdd.descriptor().runtime.descriptor().symbol,
            NatOp::Sub => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::NatSub.descriptor().runtime.descriptor().symbol,
            NatOp::Mul => "cinch_nat_mul",
            NatOp::Div => "cinch_nat_div",
            NatOp::Rem => "cinch_nat_rem",
            NatOp::Cmp => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::NatCmp.descriptor().runtime.descriptor().symbol,
            NatOp::FromI64 => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::NatFromI64.descriptor().runtime.descriptor().symbol,
            NatOp::ToI64 => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::NatToI64.descriptor().runtime.descriptor().symbol,
            NatOp::FromU128 => "cinch_nat_from_u128",
            NatOp::ToU128 => "cinch_nat_to_u128",
            NatOp::WordCount => "cinch_nat_word_count",
            NatOp::WordAt => "cinch_nat_word_at",
        }
    }
}

/// Mathematical `Int` operations (`cinch.runtime.int*`). Words are
/// runtime-owned and opaque (small immediates or sign-magnitude bignum
/// blocks, runtime ABI); `Div`/`Rem` truncate toward zero and fault on a
/// zero divisor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum IntOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Neg,
    /// `intCmp a b` is the raw immediate -1, 0 or 1 (`Int -> Int -> I64`).
    Cmp,
    /// `intFromI64`: a machine integer as an `Int` word.
    FromI64,
    /// `intToI64`: value as a machine integer; the caller proves it fits.
    ToI64,
    /// `intFromNat`: a `Nat` as the `Int` of the same value (total).
    FromNat,
    /// `intToNat`: a non-negative `Int` as the `Nat` of the same value
    /// (the caller proves `0 <= x`; a negative one is a compiler-bug
    /// trap).
    ToNat,
    /// `intFromI128`: an `I128` as an `Int` word (design/wide-scalars.md).
    FromI128,
    /// `intToI128`: value as an `I128`; the caller proves it fits.
    ToI128,
    /// Number of 64-bit magnitude words, with the sign of the value.
    WordCount,
    /// Zero-extended absolute magnitude in little-endian word order.
    WordAt,
}

impl IntOp {
    fn name(self) -> &'static str {
        match self {
            IntOp::Add => "Add",
            IntOp::Sub => "Sub",
            IntOp::Mul => "Mul",
            IntOp::Div => "Div",
            IntOp::Rem => "Rem",
            IntOp::Neg => "Neg",
            IntOp::Cmp => "Cmp",
            IntOp::FromI64 => "FromI64",
            IntOp::ToI64 => "ToI64",
            IntOp::FromNat => "FromNat",
            IntOp::ToNat => "ToNat",
            IntOp::FromI128 => "FromI128",
            IntOp::ToI128 => "ToI128",
            IntOp::WordCount => "WordCount",
            IntOp::WordAt => "WordAt",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            IntOp::Add => "cinch_int_add",
            IntOp::Sub => "cinch_int_sub",
            IntOp::Mul => "cinch_int_mul",
            IntOp::Div => "cinch_int_div",
            IntOp::Rem => "cinch_int_rem",
            IntOp::Neg => "cinch_int_neg",
            IntOp::Cmp => "cinch_int_cmp",
            IntOp::FromI64 => "cinch_int_from_i64",
            IntOp::ToI64 => "cinch_int_to_i64",
            IntOp::FromNat => "cinch_int_from_nat",
            IntOp::ToNat => "cinch_int_to_nat",
            IntOp::FromI128 => "cinch_int_from_i128",
            IntOp::ToI128 => "cinch_int_to_i128",
            IntOp::WordCount => "cinch_int_word_count",
            IntOp::WordAt => "cinch_int_word_at",
        }
    }
}

/// `Bytes` operations (`cinch.runtime.bytes*`). The runtime externs
/// take and return machine `i64` counts, indices and byte values; the
/// intrinsic units convert through `cinch_nat_to_i64`/`cinch_nat_from_i64` (a
/// `Nat` outside `i64` range faults, exit 71), and out-of-bounds indices
/// and values outside `0..=255` fault (exit 71).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BytesOp {
    /// `bytesNew :: Nat -> Bytes`: a zeroed buffer of the given length.
    New,
    /// `bytesLen :: Bytes -> Nat`.
    Len,
    /// `bytesGet :: Bytes -> Nat -> Nat`: the byte value at an index.
    Get,
    /// `bytesSet :: Bytes -> Nat -> Nat -> Unit`.
    Set,
    /// `bytesData :: Bytes -> I64`: the address of the buffer's payload
    /// as a machine word. This is the seam that lets a `prim` body or a
    /// `foreign import ccall` hand a buffer to the operating system: the
    /// address is the payload itself, which never moves, and it stays
    /// valid while the handle is live. It is deliberately a word rather
    /// than a typed pointer, so the only way to use it is to hand it to
    /// something that knows what it points at.
    Data,
    /// `bytesCopy :: Bytes -> Bytes -> Nat -> Nat -> Nat -> Unit`: copy
    /// `n` bytes from `src` at `si` into `dst` at `di` in one runtime
    /// `memmove` (overlap-safe; either range out of bounds faults, exit
    /// 71). Cinch-level copy loops box a `Nat` per index step, so every
    /// bulk copy goes through this.
    Copy,
    /// `bytesCompare :: Bytes -> Bytes -> I64`: the lexicographic order
    /// of the two buffers' contents as -1/0/1, read in place.
    Compare,
    /// `bytesEq :: Bytes -> Bytes -> Bool`: fast-path byte-buffer
    /// equality checking pointer identity and length first, read in place.
    Eq,
    /// `bytesLenI64 :: Bytes -> I64`: buffer length as an unboxed `I64`.
    LenI64,
    /// `bytesGetU8 :: Bytes -> Nat -> U8`: unboxed byte read at `Nat` index.
    GetU8,
    /// `bytesSetU8 :: Bytes -> Nat -> U8 -> Unit`: unboxed byte write at `Nat` index.
    SetU8,
    /// `bytesGetU8At :: Bytes -> I64 -> U8`: unboxed byte read at `I64` index.
    GetU8At,
    /// `bytesSetU8At :: Bytes -> I64 -> U8 -> Unit`: unboxed byte write at `I64` index.
    SetU8At,
    /// `bytesLoadLe32 :: Bytes -> Nat -> U32`: unaligned little-endian 32-bit read at `Nat` index.
    LoadLe32,
    /// `bytesStoreLe32 :: Bytes -> Nat -> U32 -> Unit`: unaligned little-endian 32-bit write at `Nat` index.
    StoreLe32,
    /// `bytesLoadLe32At :: Bytes -> I64 -> U32`: unaligned little-endian 32-bit read at `I64` index.
    LoadLe32At,
    /// `bytesStoreLe32At :: Bytes -> I64 -> U32 -> Unit`: unaligned little-endian 32-bit write at `I64` index.
    StoreLe32At,
    /// `bytesLoadLe64 :: Bytes -> Nat -> U64`: unaligned little-endian 64-bit read at `Nat` index.
    LoadLe64,
    /// `bytesStoreLe64 :: Bytes -> Nat -> U64 -> Unit`: unaligned little-endian 64-bit write at `Nat` index.
    StoreLe64,
    /// `bytesLoadLe64At :: Bytes -> I64 -> U64`: unaligned little-endian 64-bit read at `I64` index.
    LoadLe64At,
    /// `bytesStoreLe64At :: Bytes -> I64 -> U64 -> Unit`: unaligned little-endian 64-bit write at `I64` index.
    StoreLe64At,
    /// `bytesLoadU128 :: Bytes -> Nat -> U128`: unaligned little-endian 128-bit read at `Nat` index.
    LoadU128,
    /// `bytesStoreU128 :: Bytes -> Nat -> U128 -> Unit`: unaligned little-endian 128-bit write at `Nat` index.
    StoreU128,
    /// `bytesLoadU128At :: Bytes -> I64 -> U128`: unaligned little-endian 128-bit read at `I64` index.
    LoadU128At,
    /// `bytesStoreU128At :: Bytes -> I64 -> U128 -> Unit`: unaligned little-endian 128-bit write at `I64` index.
    StoreU128At,
    /// `bytesGrow :: Bytes -> Usize -> Usize -> Bytes`: consumes `old_bytes`, inherits birth
    /// heap owner, tip-resizes in place when unique and `shift == 0`, else shifts bytes to `shift`.
    Grow,
    /// `bytesNewAligned :: Usize -> Usize -> Bytes`: payload aligned to `align.max(8)` with tail padded to `align`.
    NewAligned,
    /// `bytesTryNew :: Usize -> Option Bytes`: fallible allocation returning `None` on OOM.
    TryNew,
    /// `bytesTryNewAligned :: Usize -> Usize -> Option Bytes`: fallible aligned allocation returning `None` on OOM.
    TryNewAligned,
}

impl BytesOp {
    fn name(self) -> &'static str {
        match self {
            BytesOp::New => "New",
            BytesOp::Len => "Len",
            BytesOp::Get => "Get",
            BytesOp::Set => "Set",
            BytesOp::Data => "Data",
            BytesOp::Copy => "Copy",
            BytesOp::Compare => "Compare",
            BytesOp::Eq => "Eq",
            BytesOp::LenI64 => "LenI64",
            BytesOp::GetU8 => "GetU8",
            BytesOp::SetU8 => "SetU8",
            BytesOp::GetU8At => "GetU8At",
            BytesOp::SetU8At => "SetU8At",
            BytesOp::LoadLe32 => "LoadLe32",
            BytesOp::StoreLe32 => "StoreLe32",
            BytesOp::LoadLe32At => "LoadLe32At",
            BytesOp::StoreLe32At => "StoreLe32At",
            BytesOp::LoadLe64 => "LoadLe64",
            BytesOp::StoreLe64 => "StoreLe64",
            BytesOp::LoadLe64At => "LoadLe64At",
            BytesOp::StoreLe64At => "StoreLe64At",
            BytesOp::LoadU128 => "LoadU128",
            BytesOp::StoreU128 => "StoreU128",
            BytesOp::LoadU128At => "LoadU128At",
            BytesOp::StoreU128At => "StoreU128At",
            BytesOp::Grow => "Grow",
            BytesOp::NewAligned => "NewAligned",
            BytesOp::TryNew => "TryNew",
            BytesOp::TryNewAligned => "TryNewAligned",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            BytesOp::New => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::BytesNew.descriptor().runtime.descriptor().symbol,
            BytesOp::Len => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::BytesLen.descriptor().runtime.descriptor().symbol,
            BytesOp::LenI64 => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::BytesLenI64.descriptor().runtime.descriptor().symbol,
            BytesOp::Get => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::BytesGet.descriptor().runtime.descriptor().symbol,
            BytesOp::Set => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::BytesSet.descriptor().runtime.descriptor().symbol,
            BytesOp::GetU8At => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::BytesGetU8At.descriptor().runtime.descriptor().symbol,
            BytesOp::SetU8At => crate::runtime_abi::source_manifest::RuntimeBuiltinOperation::BytesSetU8At.descriptor().runtime.descriptor().symbol,
            BytesOp::GetU8
            | BytesOp::LoadLe32
            | BytesOp::LoadLe32At
            | BytesOp::LoadLe64
            | BytesOp::LoadLe64At
            | BytesOp::LoadU128
            | BytesOp::LoadU128At => "cinch_bytes_get",
            BytesOp::SetU8
            | BytesOp::StoreLe32
            | BytesOp::StoreLe32At
            | BytesOp::StoreLe64
            | BytesOp::StoreLe64At
            | BytesOp::StoreU128
            | BytesOp::StoreU128At => "cinch_bytes_set",
            BytesOp::Data => "cinch_bytes_data",
            BytesOp::Copy => "cinch_bytes_copy",
            BytesOp::Compare => "cinch_bytes_compare",
            BytesOp::Eq => "cinch_bytes_eq",
            BytesOp::Grow => "cinch_bytes_grow",
            BytesOp::NewAligned => "cinch_bytes_new_aligned",
            BytesOp::TryNew => "cinch_bytes_try_new",
            BytesOp::TryNewAligned => "cinch_bytes_try_new_aligned",
        }
    }
}

/// Interned symbol operations (`cinch.runtime.sym*`; runtime ABI,
/// `cinch_sym_*` over `seed/runtime/src/sym.rs`). `Symbol` is a one-word
/// handle to a process-wide interned name cell (primitive types
/// specification section 9): `Eq` is the identity pointer test and
/// `Cmp` orders by the name's bytes (never by cell address), so the
/// order is deterministic across runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SymOp {
    /// `symIntern :: Bytes -> Symbol`: the cell for the buffer's name.
    Intern,
    /// `symName :: Symbol -> Bytes`: a fresh buffer holding the name.
    Name,
    /// `symEq :: Symbol -> Symbol -> Bool`: identity (the same cell).
    Eq,
    /// `symCmp :: Symbol -> Symbol -> I64`: the raw -1, 0 or 1 of the
    /// lexicographic name order (`natCmp`'s convention).
    Cmp,
}

impl SymOp {
    fn name(self) -> &'static str {
        match self {
            SymOp::Intern => "Intern",
            SymOp::Name => "Name",
            SymOp::Eq => "Eq",
            SymOp::Cmp => "Cmp",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            SymOp::Intern => "cinch_sym_intern",
            SymOp::Name => "cinch_sym_name",
            SymOp::Eq => "cinch_sym_eq",
            SymOp::Cmp => "cinch_sym_cmp",
        }
    }
}

/// Text conversion and content identity (`cinch.runtime.text*`; runtime
/// ABI, `cinch_text_*` over `seed/runtime/src/text.rs`). The P31
/// canonical form's primitives: a SHA-256-strength deterministic hash
/// and the fixed decimal formatting and parsing of `F64` (a language
/// with no float formatting cannot round-trip `JFloat` without them).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TextOp {
    /// `textSha256 :: Bytes -> Bytes`: the SHA-256 digest of a buffer
    /// as a fresh 32-byte buffer (content identity).
    Sha256,
    /// `textF64ToDecimal :: F64 -> Bytes`: one float's shortest
    /// round-trip decimal text (the canonical number formatting).
    F64ToDecimal,
    /// `textF64FromDecimal :: Bytes -> F64`: the float one decimal
    /// spelling stands for (correctly rounded).
    F64FromDecimal,
}

impl TextOp {
    fn name(self) -> &'static str {
        match self {
            TextOp::Sha256 => "Sha256",
            TextOp::F64ToDecimal => "F64ToDecimal",
            TextOp::F64FromDecimal => "F64FromDecimal",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            TextOp::Sha256 => "cinch_text_sha256",
            TextOp::F64ToDecimal => "cinch_text_f64_to_decimal",
            TextOp::F64FromDecimal => "cinch_text_f64_from_decimal",
        }
    }
}

/// The platform externs beyond the clock/fs-read/process homes
/// (`cinch.runtime.*`; runtime ABI, `cinch_fs_*`/`cinch_random_bytes`/
/// `cinch_signal_send` over `seed/runtime/src/platform.rs`): the
/// mutating filesystem operations, OS entropy and signal delivery the
/// standard library's `Dir`/`FileUtils`/`SecureRandom`/`Process` round
/// needs. Every op that reports a failure returns the raw word (0 or a
/// negated error code, or -1 from `kill`), which the prelude maps to its
/// named vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlatformOp {
    /// `randomBytes :: Nat -> Bytes`: `n` bytes from the OS entropy
    /// source as a fresh buffer.
    RandomBytes,
    /// `fsMkdir :: Bytes -> Bool -> I64`: create a directory, or the
    /// whole chain when the flag is true (`mkdir -p`).
    FsMkdir,
    /// `fsRemove :: Bytes -> Bool -> I64`: remove a file, a directory,
    /// or a subtree when the flag is true.
    FsRemove,
    /// `fsTempDir :: Unit -> Bytes`: the platform temp directory as a
    /// `Bytes` path.
    FsTempDir,
    /// `envGet :: Bytes -> Result I64 Bytes`: look up an environment variable.
    EnvGet,
    /// `envSet :: Bytes -> Bytes -> Result I64 Unit`: set an environment variable.
    EnvSet,
    /// `envUnset :: Bytes -> Result I64 Unit`: unset an environment variable.
    EnvUnset,
    /// `envList :: Unit -> Result I64 Bytes`: sorted NUL-separated `KEY=VALUE` entries.
    EnvList,
    /// `fsOpen :: Bytes -> I64 -> I64 -> Result I64 I64`: open a streaming file handle.
    FsOpen,
    /// `fsFileRead :: I64 -> Nat -> Result I64 Bytes`: read up to `max` bytes from a file handle.
    FsFileRead,
    /// `fsFileWrite :: I64 -> Bytes -> Result I64 Nat`: write bytes to a file handle.
    FsFileWrite,
    /// `fsFileSeek :: I64 -> I64 -> I64 -> Result I64 I64`: seek a file handle.
    FsFileSeek,
    /// `fsFileReadAt :: I64 -> I64 -> Nat -> Result I64 Bytes`: positional read without advancing cursor.
    FsFileReadAt,
    /// `fsFileFlush :: I64 -> Result I64 Unit`: sync file handle data to storage.
    FsFileFlush,
    /// `fsFileTruncate :: I64 -> I64 -> Result I64 Unit`: truncate/extend an open file handle.
    FsFileTruncate,
    /// `fsFileClose :: I64 -> Result I64 Unit`: close a live file handle.
    FsFileClose,
    /// `fsStatExt :: Bytes -> Bool -> Result I64 Bytes`: 32-byte LE extended stat/lstat record.
    FsStatExt,
    /// `fsSymlink :: Bytes -> Bytes -> Result I64 Unit`: create a symbolic link.
    FsSymlink,
    /// `fsReadlink :: Bytes -> Result I64 Bytes`: read a symbolic link target.
    FsReadlink,
    /// `fsChmod :: Bytes -> I64 -> Result I64 Unit`: change POSIX permission bits.
    FsChmod,
    /// `fsGetwd :: Unit -> Result I64 Bytes`: query current working directory.
    FsGetwd,
    /// `fsChdir :: Bytes -> Result I64 Unit`: change current working directory.
    FsChdir,
    /// `fsCanonicalize :: Bytes -> Result I64 Bytes`: resolve symlinks to canonical absolute path.
    FsCanonicalize,
    /// Map a stable package file as an owned read-only byte buffer.
    MapPackageBytes,
    /// Validate text and retain an immutable package string span.
    PackageText,
    /// Unbox a bounded packed-package offset without constructing an Option.
    PackageOffset,
    /// Query solver failed to reach closure before its resource limit.
    QueryExhausted,
    /// `signalSend :: I64 -> I64 -> I64`: POSIX `kill`; the raw result.
    SignalSend,
    /// `arenaNew :: I64 -> I64`: enter a bump arena whose first chunk is
    /// at least that many bytes and return its handle
    /// (`seed/runtime/src/arena.rs`). The handle is a machine word,
    /// never a block, and 0 when `CINCH_ARENA=0` makes the scope a no-op.
    ArenaNew,
    /// `arenaLeave :: I64 -> I64`: free every chunk of the arena the
    /// handle names, restore the arena entered before it, and answer 0.
    ArenaLeave,
    /// `arenaEnterPhase :: I64 -> I64`: always-on phase arena for batch
    /// compiler phases (disabled only with `CINCH_ARENA=0`).
    ArenaEnterPhase,
    /// `arenaExitPhase :: I64 -> I64`: leave and free a phase arena.
    ArenaExitPhase,
    /// `arenaEscapeRun :: forall e a r. I64 -> (I64 -> a) -> (a -> r) -> (e -> r) -> (Unit -> r) -> r`
    ArenaEscapeRun,
    /// `arenaEscapeAbort :: forall e a. I64 -> e -> a`
    ArenaEscapeAbort,
    /// `bytesEnsureUnique :: Bytes -> Bytes` (consumes input; zero-copy when unique `KIND_BYTES`)
    BytesEnsureUnique,
}

impl PlatformOp {
    fn name(self) -> &'static str {
        match self {
            PlatformOp::RandomBytes => "randomBytes",
            PlatformOp::FsMkdir => "fsMkdir",
            PlatformOp::FsRemove => "fsRemove",
            PlatformOp::FsTempDir => "fsTempDir",
            PlatformOp::EnvGet => "envGet",
            PlatformOp::EnvSet => "envSet",
            PlatformOp::EnvUnset => "envUnset",
            PlatformOp::EnvList => "envList",
            PlatformOp::FsOpen => "fsOpen",
            PlatformOp::FsFileRead => "fsFileRead",
            PlatformOp::FsFileWrite => "fsFileWrite",
            PlatformOp::FsFileSeek => "fsFileSeek",
            PlatformOp::FsFileReadAt => "fsFileReadAt",
            PlatformOp::FsFileFlush => "fsFileFlush",
            PlatformOp::FsFileTruncate => "fsFileTruncate",
            PlatformOp::FsFileClose => "fsFileClose",
            PlatformOp::FsStatExt => "fsStatExt",
            PlatformOp::FsSymlink => "fsSymlink",
            PlatformOp::FsReadlink => "fsReadlink",
            PlatformOp::FsChmod => "fsChmod",
            PlatformOp::FsGetwd => "fsGetwd",
            PlatformOp::FsChdir => "fsChdir",
            PlatformOp::FsCanonicalize => "fsCanonicalize",
            PlatformOp::MapPackageBytes => "mapPackageBytes",
            PlatformOp::PackageText => "packageText",
            PlatformOp::PackageOffset => "packageOffset",
            PlatformOp::QueryExhausted => "queryExhausted",
            PlatformOp::SignalSend => "signalSend",
            PlatformOp::ArenaNew => "arenaNew",
            PlatformOp::ArenaLeave => "arenaLeave",
            PlatformOp::ArenaEnterPhase => "arenaEnterPhase",
            PlatformOp::ArenaExitPhase => "arenaExitPhase",
            PlatformOp::ArenaEscapeRun => "arenaEscapeRun",
            PlatformOp::ArenaEscapeAbort => "arenaEscapeAbort",
            PlatformOp::BytesEnsureUnique => "bytesEnsureUnique",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            PlatformOp::RandomBytes => "cinch_random_bytes",
            PlatformOp::FsMkdir => "cinch_fs_mkdir",
            PlatformOp::FsRemove => "cinch_fs_remove",
            PlatformOp::FsTempDir => "cinch_fs_temp_dir",
            PlatformOp::EnvGet => "cinch_env_get",
            PlatformOp::EnvSet => "cinch_env_set",
            PlatformOp::EnvUnset => "cinch_env_unset",
            PlatformOp::EnvList => "cinch_env_list",
            PlatformOp::FsOpen => "cinch_fs_open",
            PlatformOp::FsFileRead => "cinch_fs_file_read",
            PlatformOp::FsFileWrite => "cinch_fs_file_write",
            PlatformOp::FsFileSeek => "cinch_fs_file_seek",
            PlatformOp::FsFileReadAt => "cinch_fs_file_read_at",
            PlatformOp::FsFileFlush => "cinch_fs_file_flush",
            PlatformOp::FsFileTruncate => "cinch_fs_file_truncate",
            PlatformOp::FsFileClose => "cinch_fs_file_close",
            PlatformOp::FsStatExt => "cinch_fs_stat_ext",
            PlatformOp::FsSymlink => "cinch_fs_symlink",
            PlatformOp::FsReadlink => "cinch_fs_readlink",
            PlatformOp::FsChmod => "cinch_fs_chmod",
            PlatformOp::FsGetwd => "cinch_fs_getwd",
            PlatformOp::FsChdir => "cinch_fs_chdir",
            PlatformOp::FsCanonicalize => "cinch_fs_canonicalize",
            PlatformOp::MapPackageBytes => {
                crate::runtime_abi::source_manifest::RuntimeCAbiOperation::MapPackageBytes
                    .descriptor()
                    .symbol
            }
            PlatformOp::PackageText => "cinch_package_text",
            PlatformOp::PackageOffset => "cinch_nat_to_i64",
            PlatformOp::QueryExhausted => "cinch_query_exhausted",
            PlatformOp::SignalSend => "cinch_signal_send",
            PlatformOp::ArenaNew => "cinch_arena_new",
            PlatformOp::ArenaLeave => "cinch_arena_leave",
            PlatformOp::ArenaEnterPhase => "cinch_arena_enter_phase",
            PlatformOp::ArenaExitPhase => "cinch_arena_exit_phase",
            PlatformOp::ArenaEscapeRun => "cinch_arena_escape_run",
            PlatformOp::ArenaEscapeAbort => "cinch_arena_escape_abort",
            PlatformOp::BytesEnsureUnique => "cinch_bytes_ensure_unique",
        }
    }
}

/// Scoped explicit heap allocator intrinsics (`mem/heap`;
/// `cinch.runtime.heap*` / `cinch.runtime.slab*` over `seed/runtime/src/allocator.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HeapOp {
    CacheLineBytes,
    GlobalHandle,
    SlabFromStatic,
    SlabFromRange,
    SlabFromRangeUncached,
    SlabCapacity,
    SlabLoadUsize,
    SlabStoreUsize,
    SpecDefault,
    SpecSystem,
    SpecBumpOver,
    SpecFixed,
    SpecFixedOn,
    SpecPool,
    SpecPoolOn,
    SpecLimit,
    SpecSynchronized,
    SpecZeroOnFree,
    SpecFromSlab,
    SpecFromSlabOn,
    SpecFromRaw,
    With,
    TryWith,
    Measure,
    Open,
    Create,
    Use,
    In,
    Loop,
}

impl HeapOp {
    pub const ALL: [Self; 29] = [
        Self::CacheLineBytes,
        Self::GlobalHandle,
        Self::SlabFromStatic,
        Self::SlabFromRange,
        Self::SlabFromRangeUncached,
        Self::SlabCapacity,
        Self::SlabLoadUsize,
        Self::SlabStoreUsize,
        Self::SpecDefault,
        Self::SpecSystem,
        Self::SpecBumpOver,
        Self::SpecFixed,
        Self::SpecFixedOn,
        Self::SpecPool,
        Self::SpecPoolOn,
        Self::SpecLimit,
        Self::SpecSynchronized,
        Self::SpecZeroOnFree,
        Self::SpecFromSlab,
        Self::SpecFromSlabOn,
        Self::SpecFromRaw,
        Self::With,
        Self::TryWith,
        Self::Measure,
        Self::Open,
        Self::Create,
        Self::Use,
        Self::In,
        Self::Loop,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::CacheLineBytes => "heapCacheLineBytes",
            Self::GlobalHandle => "heapGlobalHandle",
            Self::SlabFromStatic => "slabFromStatic",
            Self::SlabFromRange => "slabFromRange",
            Self::SlabFromRangeUncached => "slabFromRangeUncached",
            Self::SlabCapacity => "slabCapacity",
            Self::SlabLoadUsize => "slabLoadUsize",
            Self::SlabStoreUsize => "slabStoreUsize",
            Self::SpecDefault => "heapSpecDefault",
            Self::SpecSystem => "heapSpecSystem",
            Self::SpecBumpOver => "heapSpecBumpOver",
            Self::SpecFixed => "heapSpecFixed",
            Self::SpecFixedOn => "heapSpecFixedOn",
            Self::SpecPool => "heapSpecPool",
            Self::SpecPoolOn => "heapSpecPoolOn",
            Self::SpecLimit => "heapSpecLimit",
            Self::SpecSynchronized => "heapSpecSynchronized",
            Self::SpecZeroOnFree => "heapSpecZeroOnFree",
            Self::SpecFromSlab => "heapSpecFromSlab",
            Self::SpecFromSlabOn => "heapSpecFromSlabOn",
            Self::SpecFromRaw => "heapSpecFromRaw",
            Self::With => "heapWith",
            Self::TryWith => "heapTryWith",
            Self::Measure => "heapMeasure",
            Self::Open => "heapOpen",
            Self::Create => "heapCreate",
            Self::Use => "heapUse",
            Self::In => "heapIn",
            Self::Loop => "heapLoop",
        }
    }

    pub fn extern_name(self) -> &'static str {
        match self {
            Self::CacheLineBytes => "cinch_heap_cache_line_bytes",
            Self::GlobalHandle => "cinch_heap_global_handle",
            Self::SlabFromStatic => "cinch_slab_from_static",
            Self::SlabFromRange => "cinch_slab_from_range",
            Self::SlabFromRangeUncached => "cinch_slab_from_range_uncached",
            Self::SlabCapacity => "cinch_slab_capacity",
            Self::SlabLoadUsize => "cinch_slab_load_usize",
            Self::SlabStoreUsize => "cinch_slab_store_usize",
            Self::SpecDefault => "cinch_heap_spec_default",
            Self::SpecSystem => "cinch_heap_spec_system",
            Self::SpecBumpOver => "cinch_heap_spec_bump_over",
            Self::SpecFixed => "cinch_heap_spec_fixed",
            Self::SpecFixedOn => "cinch_heap_spec_fixed_on",
            Self::SpecPool => "cinch_heap_spec_pool",
            Self::SpecPoolOn => "cinch_heap_spec_pool_on",
            Self::SpecLimit => "cinch_heap_spec_limit",
            Self::SpecSynchronized => "cinch_heap_spec_synchronized",
            Self::SpecZeroOnFree => "cinch_heap_spec_zero_on_free",
            Self::SpecFromSlab => "cinch_heap_spec_from_slab",
            Self::SpecFromSlabOn => "cinch_heap_spec_from_slab_on",
            Self::SpecFromRaw => "cinch_heap_spec_from_raw",
            Self::With => "cinch_heap_with",
            Self::TryWith => "cinch_heap_try_with",
            Self::Measure => "cinch_heap_measure",
            Self::Open => "cinch_heap_open",
            Self::Create => "cinch_heap_create",
            Self::Use => "cinch_heap_use",
            Self::In => "cinch_heap_in",
            Self::Loop => "cinch_heap_loop",
        }
    }

    pub fn params(self) -> Vec<String> {
        match self {
            Self::SpecFromSlab | Self::SpecFromSlabOn => vec!["s".into()],
            Self::With | Self::In => vec!["a".into()],
            Self::TryWith | Self::Measure => vec!["a".into(), "r".into()],
            Self::Open | Self::Use => vec!["a".into(), "h".into()],
            Self::Loop => vec!["s".into(), "a".into()],
            _ => vec![],
        }
    }

    pub fn region_params(self) -> Vec<String> {
        match self {
            Self::In => vec!["r".into()],
            _ => vec![],
        }
    }

    pub fn row_params(self) -> Vec<String> {
        match self {
            Self::With | Self::Measure | Self::Open | Self::Use | Self::In | Self::Loop => {
                vec!["e".into()]
            }
            _ => vec![],
        }
    }

    pub fn sig(self) -> (Vec<Ty>, Ty) {
        use crate::types::{EffRow, PtrRole, RowTail};
        let us = Ty::Prim(Scalar::Usize);
        let heap = Ty::Adt("mem/heap.Heap".into(), vec![]);
        let slab = Ty::Adt("mem/heap.Slab".into(), vec![]);
        let inst = Ty::Adt("mem/heap.Instance".into(), vec![]);
        let raw_u8 = Ty::Ptr {
            role: PtrRole::Raw,
            pointee: Box::new(Ty::Prim(Scalar::U8)),
        };
        let maybe_null_raw_u8 = Ty::Ptr {
            role: PtrRole::MaybeNull,
            pointee: Box::new(raw_u8.clone()),
        };
        let opt = |t: Ty| Ty::Adt(crate::known::OPTION.into(), vec![t]);
        let ta = Ty::Param("a".into());
        let tr = Ty::Param("r".into());
        let th = Ty::Param("h".into());
        let ts = Ty::Param("s".into());
        let open_e = EffRow {
            labels: Vec::new(),
            tail: RowTail::Rigid("e".into()),
        };
        let thunk_e = |t: Ty| Ty::fun_eff(Ty::Unit, open_e.clone(), t);
        let pure_thunk = |t: Ty| Ty::fun(Ty::Unit, t);
        let step_sa = Ty::Adt("mem/heap.Step".into(), vec![ts.clone(), ta.clone()]);
        let in_ra = Ty::in_region("r", ta.clone());
        let slab_alloc_fn = || {
            Ty::funs(
                &[ts.clone(), slab.clone(), us.clone(), us.clone()],
                Ty::Tuple(vec![ts.clone(), opt(us.clone())]),
            )
        };
        let slab_free_fn = || {
            Ty::funs(
                &[ts.clone(), slab.clone(), us.clone(), us.clone(), us.clone()],
                ts.clone(),
            )
        };
        let slab_resize_fn = || {
            opt(Ty::funs(
                &[ts.clone(), slab.clone(), us.clone(), us.clone(), us.clone(), us.clone()],
                Ty::Tuple(vec![ts.clone(), Ty::Bool]),
            ))
        };
        match self {
            Self::CacheLineBytes | Self::GlobalHandle => (vec![Ty::Unit], us),
            Self::SlabFromStatic | Self::SlabFromRange | Self::SlabFromRangeUncached => {
                (vec![raw_u8, us], slab)
            }
            Self::SlabCapacity => (vec![slab], us),
            Self::SlabLoadUsize => (vec![slab, us.clone()], us),
            Self::SlabStoreUsize => (vec![slab, us.clone(), us], Ty::Unit),
            Self::SpecDefault | Self::SpecSystem => (vec![Ty::Unit], heap),
            Self::SpecBumpOver | Self::SpecSynchronized | Self::SpecZeroOnFree => {
                (vec![heap.clone()], heap)
            }
            Self::SpecFixed | Self::SpecPool => (vec![us], heap),
            Self::SpecFixedOn | Self::SpecPoolOn => (vec![slab], heap),
            Self::SpecLimit => (vec![us, heap.clone()], heap),
            Self::SpecFromSlab => (
                vec![us.clone(), ts.clone(), slab_alloc_fn(), slab_free_fn(), slab_resize_fn()],
                heap,
            ),
            Self::SpecFromSlabOn => (
                vec![slab.clone(), ts.clone(), slab_alloc_fn(), slab_free_fn(), slab_resize_fn()],
                heap,
            ),
            Self::SpecFromRaw => (
                vec![
                    Ty::funs(&[us.clone(), us.clone()], maybe_null_raw_u8.clone()),
                    Ty::funs(&[raw_u8.clone(), us.clone(), us.clone()], Ty::Unit),
                    opt(Ty::funs(
                        &[raw_u8.clone(), us.clone(), us.clone(), us.clone()],
                        Ty::Bool,
                    )),
                    opt(Ty::funs(
                        &[raw_u8, us.clone(), us.clone(), us],
                        maybe_null_raw_u8,
                    )),
                ],
                heap,
            ),
            Self::With => (vec![heap, thunk_e(ta.clone())], ta),
            Self::TryWith => (
                vec![
                    heap,
                    pure_thunk(ta.clone()),
                    Ty::fun(ta, tr.clone()),
                    Ty::fun(Ty::Unit, tr.clone()),
                ],
                tr,
            ),
            Self::Measure => (
                vec![
                    heap,
                    thunk_e(ta.clone()),
                    Ty::funs(&[ta, us.clone(), us.clone(), us.clone(), us], tr.clone()),
                ],
                tr,
            ),
            Self::Open => (
                vec![heap, Ty::fun(us, th.clone()), Ty::fun_eff(th, open_e, ta.clone())],
                ta,
            ),
            Self::Create => (vec![heap], inst),
            Self::Use => (
                vec![inst, Ty::fun(us, th.clone()), Ty::fun_eff(th, open_e, ta.clone())],
                ta,
            ),
            Self::In => (vec![us, thunk_e(ta)], in_ra),
            Self::Loop => (vec![heap, ts.clone(), Ty::fun_eff(ts, open_e, step_sa)], ta),
        }
    }

    /// The exact full checked function type (preserving `%1` thunk multiplicities
    /// and effect rows `[..e]` / `[IO]`) for `check_decls.rs` `prim_scheme`.
    pub fn scheme_ty(self) -> Ty {
        use crate::types::{EffLabel, EffRow, Mult, RowTail};
        let (args, res) = self.sig();
        let open_e = EffRow {
            labels: Vec::new(),
            tail: RowTail::Rigid("e".into()),
        };
        match self {
            Self::With | Self::In => {
                let mut it = args.into_iter();
                let a0 = it.next().expect("arg0");
                let thunk = it.next().expect("thunk");
                Ty::fun(a0, Ty::fun_mult(thunk, Mult::One, open_e, res))
            }
            Self::Measure => {
                let mut it = args.into_iter();
                let spec = it.next().expect("spec");
                let thunk = it.next().expect("thunk");
                let on_res = it.next().expect("on_res");
                Ty::fun(
                    spec,
                    Ty::fun_mult(
                        thunk,
                        Mult::One,
                        EffRow::pure(),
                        Ty::fun_eff(on_res, open_e, res),
                    ),
                )
            }
            Self::Open | Self::Use => {
                let mut it = args.into_iter();
                let a0 = it.next().expect("spec/inst");
                let wrap = it.next().expect("wrap");
                let body = it.next().expect("body");
                Ty::fun(a0, Ty::fun(wrap, Ty::fun_mult(body, Mult::One, open_e, res)))
            }
            Self::Create => {
                let spec = args.into_iter().next().expect("spec");
                let io = EffRow::closed(vec![EffLabel::plain("IO")]);
                Ty::fun_eff(spec, io, res)
            }
            Self::Loop => {
                let mut it = args.into_iter();
                let spec = it.next().expect("spec");
                let init = it.next().expect("init");
                let step = it.next().expect("step");
                Ty::fun(spec, Ty::fun(init, Ty::fun_eff(step, open_e, res)))
            }
            _ => Ty::funs(&args, res),
        }
    }
}

/// The networking externs (`cinch.runtime.net*`; runtime ABI,
/// `cinch_net_*` over `seed/runtime/src/net.rs`): TCP sockets and
/// name resolution, the `Socket`/`Resolv` round of the standard
/// library's networking family. A socket is a live handle word, its
/// payloads are `Bytes` words, and every result is the prelude `Result`
/// over the boundary's raw word: a NEGATIVE word is the negated code of
/// the platform layer's shared vocabulary (the `Err` payload is the
/// POSITIVE code the prelude maps to its named constructors) and a
/// non-negative one is the success word. The units present that
/// `Result` because a socket read's success value is a fresh `Bytes`
/// buffer, which a single raw word could not distinguish from a
/// failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NetOp {
    /// `netTcpConnect :: Bytes -> I64 -> Result I64 I64`: connect to
    /// UTF-8 host text at a port; the payload is the socket handle.
    TcpConnect,
    /// Numeric IPv4/IPv6 connect with an absolute monotonic nanosecond
    /// deadline and explicit cancellation policy:
    /// `Bytes -> I64 -> I64 -> I64 -> Result I64 I64`.
    TcpConnectUntil,
    /// `netTcpConnectTimeout :: Bytes -> I64 -> I64 -> Result I64 I64`: TCP connect with ms timeout.
    TcpConnectTimeout,
    /// `netSetReadTimeout :: I64 -> I64 -> Result I64 Unit`: set socket read timeout in ms (`0` clears).
    SetReadTimeout,
    /// `netSetWriteTimeout :: I64 -> I64 -> Result I64 Unit`: set socket write timeout in ms (`0` clears).
    SetWriteTimeout,
    /// `netRead :: I64 -> Nat -> Result I64 Bytes`: up to `max` bytes of
    /// the socket (empty at the end of the stream).
    Read,
    /// Read with an absolute deadline and cancellation-policy word:
    /// `I64 -> Nat -> I64 -> I64 -> Result I64 Bytes`.
    ReadUntil,
    /// `netWrite :: I64 -> Bytes -> Result I64 Nat`: the byte count
    /// written.
    Write,
    /// Whole-buffer write with an absolute deadline and cancellation policy:
    /// `I64 -> Bytes -> I64 -> I64 -> Result I64 Nat`.
    WriteUntil,
    /// `netClose :: I64 -> Result I64 Unit`: close the socket (the
    /// handle is gone afterwards).
    Close,
    /// `netResolve :: Bytes -> I64 -> Result I64 Bytes`: UTF-8 host text
    /// at a port as one `<ip>:<port>` line per resolved address.
    Resolve,
    /// `netTcpListen :: Bytes -> I64 -> Result I64 I64`: bind a TCP
    /// listener on UTF-8 host text and port; payload is listener handle.
    TcpListen,
    /// `netTcpAccept :: I64 -> Result I64 I64`: accept one incoming TCP
    /// connection on a listener handle; payload is socket handle.
    TcpAccept,
    /// `netListenerAddr :: I64 -> Result I64 Bytes`: bound `<ip>:<port>`
    /// local address of a listener handle.
    ListenerAddr,
    /// `netListenerClose :: I64 -> Result I64 Unit`: close a listener handle.
    ListenerClose,
    /// `netUdpSend :: Bytes -> I64 -> Bytes -> Result I64 Nat`: send one
    /// UDP datagram to `(host, port)`.
    UdpSend,
    /// `netUdpBind :: Bytes -> I64 -> Result I64 I64`: bind a UDP socket.
    UdpBind,
    /// `netUdpRecvFrom :: I64 -> Nat -> Result I64 Bytes`: receive `<peer>\n<payload>`.
    UdpRecvFrom,
    /// `netUdpSendTo :: I64 -> Bytes -> I64 -> Bytes -> Result I64 Nat`: send datagram from bound UDP socket.
    UdpSendTo,
    /// `netUdpAddr :: I64 -> Result I64 Bytes`: bound local address of UDP socket.
    UdpAddr,
    /// `netUdpClose :: I64 -> Result I64 Unit`: close bound UDP socket.
    UdpClose,
    /// `netUnixConnect :: Bytes -> Result I64 I64`: connect to Unix domain stream socket.
    UnixConnect,
    /// `netUnixListen :: Bytes -> Result I64 I64`: bind Unix domain stream listener.
    UnixListen,
    /// `netUnixDgramSend :: Bytes -> Bytes -> Result I64 Nat`: send Unix domain datagram.
    UnixDgramSend,
}

impl NetOp {
    fn name(self) -> &'static str {
        match self {
            NetOp::TcpConnect => "TcpConnect",
            NetOp::TcpConnectUntil => "TcpConnectUntil",
            NetOp::TcpConnectTimeout => "TcpConnectTimeout",
            NetOp::SetReadTimeout => "SetReadTimeout",
            NetOp::SetWriteTimeout => "SetWriteTimeout",
            NetOp::Read => "Read",
            NetOp::ReadUntil => "ReadUntil",
            NetOp::Write => "Write",
            NetOp::WriteUntil => "WriteUntil",
            NetOp::Close => "Close",
            NetOp::Resolve => "Resolve",
            NetOp::TcpListen => "TcpListen",
            NetOp::TcpAccept => "TcpAccept",
            NetOp::ListenerAddr => "ListenerAddr",
            NetOp::ListenerClose => "ListenerClose",
            NetOp::UdpSend => "UdpSend",
            NetOp::UdpBind => "UdpBind",
            NetOp::UdpRecvFrom => "UdpRecvFrom",
            NetOp::UdpSendTo => "UdpSendTo",
            NetOp::UdpAddr => "UdpAddr",
            NetOp::UdpClose => "UdpClose",
            NetOp::UnixConnect => "UnixConnect",
            NetOp::UnixListen => "UnixListen",
            NetOp::UnixDgramSend => "UnixDgramSend",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            NetOp::TcpConnect => "cinch_net_tcp_connect",
            NetOp::TcpConnectUntil => "cinch_net_tcp_connect_until",
            NetOp::TcpConnectTimeout => "cinch_net_tcp_connect_timeout",
            NetOp::SetReadTimeout => "cinch_net_set_read_timeout",
            NetOp::SetWriteTimeout => "cinch_net_set_write_timeout",
            NetOp::Read => "cinch_net_read",
            NetOp::ReadUntil => "cinch_net_read_until",
            NetOp::Write => "cinch_net_write",
            NetOp::WriteUntil => "cinch_net_write_until",
            NetOp::Close => "cinch_net_close",
            NetOp::Resolve => "cinch_net_resolve",
            NetOp::TcpListen => "cinch_net_tcp_listen",
            NetOp::TcpAccept => "cinch_net_tcp_accept",
            NetOp::ListenerAddr => "cinch_net_listener_addr",
            NetOp::ListenerClose => "cinch_net_listener_close",
            NetOp::UdpSend => "cinch_net_udp_send",
            NetOp::UdpBind => "cinch_net_udp_bind",
            NetOp::UdpRecvFrom => "cinch_net_udp_recv_from",
            NetOp::UdpSendTo => "cinch_net_udp_send_to",
            NetOp::UdpAddr => "cinch_net_udp_addr",
            NetOp::UdpClose => "cinch_net_udp_close",
            NetOp::UnixConnect => "cinch_net_unix_connect",
            NetOp::UnixListen => "cinch_net_unix_listen",
            NetOp::UnixDgramSend => "cinch_net_unix_dgram_send",
        }
    }
}

/// The process externs (`cinch.runtime.process*`; runtime ABI, the
/// `cinch_process_*` piped-child set and the `cinch_argv_*` command-line
/// capture of `seed/runtime/src/platform.rs`). Two halves:
/// this process's OWN command line (`ArgCount`/`Arg`), which the
/// generated entry glue captures before any program code runs, and a
/// LIVE child with separately readable stdout and stderr and writable
/// stdin, which the one-shot `cinch_proc_*` set cannot express
/// (`Effect.Process`'s header names that gap as a refusal this ABI
/// lifts). The child half's result convention is [`NetOp`]'s: the
/// boundary's raw word, negative as the negated code of the shared
/// vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProcOp {
    /// `processArgCount :: Unit -> Nat`: how many words this process's
    /// own command line has, word 0 (the program name) included. 0 when
    /// the runtime captured none (a `main` a C caller supplied never
    /// captures).
    ArgCount,
    /// `processArg :: Nat -> Bytes`: the `i`-th word of this process's
    /// own command line as fresh bytes, word 0 being the program name.
    /// An index outside `0..processArgCount` takes the defined
    /// out-of-bounds fault.
    Arg,
    /// `processSpawn :: Bytes -> Bytes -> Bytes -> Bytes -> Result I64
    /// I64`: the program, its NUL-separated arguments, the working
    /// directory (empty inherits) and the NUL-separated `KEY=VALUE`
    /// environment additions (empty inherits); the payload is the child
    /// handle.
    Spawn,
    /// `processWriteStdin :: I64 -> Bytes -> Result I64 Nat`: the byte
    /// count written to the child's stdin.
    WriteStdin,
    /// `processCloseStdin :: I64 -> Result I64 Unit`: the child's end of
    /// input.
    CloseStdin,
    /// `processRead :: I64 -> I64 -> Nat -> Result I64 Bytes`: up to
    /// `max` bytes of one output pipe (0 stdout, 1 stderr; empty at that
    /// pipe's end).
    Read,
    /// `processWait :: I64 -> Result I64 Nat`: the child's exit code
    /// (128 + the signal number for a signal death, the shell
    /// convention).
    Wait,
    /// `processClose :: I64 -> Result I64 Unit`: the handle is gone
    /// afterwards, and a child no wait reaped is killed and reaped.
    Close,
    /// `processPid :: I64 -> Result I64 I64`: OS process ID of a live child.
    Pid,
    /// `processKill :: I64 -> I64 -> Result I64 Unit`: send POSIX signal to live child.
    Kill,
}

impl ProcOp {
    fn name(self) -> &'static str {
        match self {
            ProcOp::ArgCount => "ArgCount",
            ProcOp::Arg => "Arg",
            ProcOp::Spawn => "Spawn",
            ProcOp::WriteStdin => "WriteStdin",
            ProcOp::CloseStdin => "CloseStdin",
            ProcOp::Read => "Read",
            ProcOp::Wait => "Wait",
            ProcOp::Close => "Close",
            ProcOp::Pid => "Pid",
            ProcOp::Kill => "Kill",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            // The command-line capture. Its externs are named for the
            // entry's `argv` rather than the `process*` family (the
            // runtime's `cinch_argv_*` capture), because they read this
            // process's own command line, not a child's.
            ProcOp::ArgCount => "cinch_argv_count",
            ProcOp::Arg => "cinch_argv_get",
            ProcOp::Spawn => "cinch_process_spawn",
            ProcOp::WriteStdin => "cinch_process_write_stdin",
            ProcOp::CloseStdin => "cinch_process_close_stdin",
            ProcOp::Read => "cinch_process_read",
            ProcOp::Wait => "cinch_process_wait",
            ProcOp::Close => "cinch_process_close",
            ProcOp::Pid => "cinch_process_pid",
            ProcOp::Kill => "cinch_process_kill",
        }
    }
}

/// The pseudo-terminal externs (`cinch.runtime.pty*`; runtime ABI,
/// `cinch_pty_*` over `seed/runtime/src/pty.rs`): a child on a
/// terminal, the `Open3`/`PTY` shape that the piped-child ABI left as
/// the refusal D367 (`Effect.Pty`'s header names it). The terminal is
/// allocated by the POSIX calls (`posix_openpt`, `grantpt`,
/// `unlockpt`; no extra library on either platform), the child is an
/// ordinary `Command` whose stdin, stdout and stderr are the slave
/// end, and a handle owns the master, the slave until the child has
/// it, and the child itself. The
/// result convention is [`NetOp`]'s: the boundary's raw word, negative
/// as the negated code of the shared vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PtyOp {
    /// `ptyOpen :: Unit -> Result I64 I64`: allocate a pseudo-terminal
    /// pair; the payload is the terminal handle.
    Open,
    /// `ptySpawn :: I64 -> Bytes -> Bytes -> Bytes -> Bytes -> Result I64
    /// I64`: the handle, the program, its NUL-separated arguments, the
    /// working directory (empty inherits) and the NUL-separated
    /// `KEY=VALUE` environment additions (empty inherits); the payload
    /// is the same handle once the child holds the slave.
    Spawn,
    /// `ptyRead :: I64 -> Nat -> Result I64 Bytes`: up to `max` bytes of
    /// the terminal master.
    Read,
    /// `ptyWrite :: I64 -> Bytes -> Result I64 Nat`: the byte count
    /// written.
    Write,
    /// `ptyWait :: I64 -> Result I64 Nat`: the child's exit code
    /// (128 + the signal number for a signal death, the shell
    /// convention).
    Wait,
    /// `ptyClose :: I64 -> Result I64 Unit`: the handle is gone
    /// afterwards, and a child no wait reaped is killed and reaped.
    Close,
    /// `ptyResize :: I64 -> Nat -> Nat -> Result I64 Unit`: set the
    /// terminal window to `cols` columns by `rows` rows.
    Resize,
}

impl PtyOp {
    fn name(self) -> &'static str {
        match self {
            PtyOp::Open => "Open",
            PtyOp::Spawn => "Spawn",
            PtyOp::Read => "Read",
            PtyOp::Write => "Write",
            PtyOp::Wait => "Wait",
            PtyOp::Close => "Close",
            PtyOp::Resize => "Resize",
        }
    }

    /// The runtime extern this operation is emitted against.
    pub fn extern_name(self) -> &'static str {
        match self {
            PtyOp::Open => "cinch_pty_open",
            PtyOp::Spawn => "cinch_pty_spawn",
            PtyOp::Read => "cinch_pty_read",
            PtyOp::Write => "cinch_pty_write",
            PtyOp::Wait => "cinch_pty_wait",
            PtyOp::Close => "cinch_pty_close",
            PtyOp::Resize => "cinch_pty_resize",
        }
    }
}

/// The structured-concurrency and runtime I/O operations (concurrency
/// specification sections 2, 3, 4 and 9). These are builtin values with
/// compiler-known polymorphic schemes (`Checker::install_concurrency_api`),
/// not prelude foreign imports: their types mention `Scope`/`Task` region
/// indices and effect rows. The units wrap the `cinch_*` externs of the
/// runtime crate (`seed/runtime/src/task.rs`); a task body is invoked
/// through the closure apply-stub ABI documented in this module's header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ConcOp {
    /// `withScope body`: run `body` with a fresh structured scope, then
    /// cancel and join every remaining child before returning (section
    /// 2). Arguments: the scope body closure.
    WithScope,
    /// `spawn scope body`: start the body on a task thread of `scope`.
    /// Arguments: the scope, the body closure.
    Spawn,
    /// `joinAllOrCancel scope h1 .. hn`: the documented failure policy
    /// (section 2). The width is the unit's arity minus one.
    JoinN(usize),
    /// `ioWrite bytes`: write to the runtime's output sink.
    IoWrite,
    /// `ioRead n`: read up to `n` bytes from the runtime's input source
    /// (`0` for end of input at the runtime boundary).
    IoRead,
    /// `ioSleep millis`: a suspension point that observes cancellation
    /// (section 4) and returns early once it is requested.
    IoSleep,
    /// `pollCancel` / `poll-cancel`: the cancellation observation point of section 4.
    PollCancel,
    /// `with-background bg fg`: run `bg` concurrently with `fg` and cancel `bg` on exit.
    WithBackground,
    /// `timeout millis body`: run `body` with cancellation on timeout, returning `Option a`.
    Timeout,
    /// `race left right`: race two computations, cancelling the loser.
    Race,
    /// `sleep-or-cancel millis`: sleep up to `millis`, returning `True` if cancelled.
    SleepOrCancel,
    /// `recv-or-cancel ()`: receive or observe cancellation, returning `Option a`.
    RecvOrCancel,
    /// `run-blocking body`: offload `[Blocking, ..e] a` to blocking pool, discharging `Blocking`.
    RunBlocking,
    /// `run-blocking-with-cancel cancel-hook body`: cancellable blocking pool offload.
    RunBlockingWithCancel,
    /// `run-blocking-or-abandon body`: abandon-on-cancel blocking pool offload returning `Option a`.
    RunBlockingOrAbandon,
}

impl ConcOp {
    /// The unit name this operation is emitted under (`cinch.runtime.*`).
    /// `joinAllOrCancel` units are per-width so each gets its own arity.
    pub fn symbol(self) -> String {
        use ConcOp::*;
        match self {
            WithScope => "cinch.runtime.withScope".to_string(),
            Spawn => "cinch.runtime.spawn".to_string(),
            JoinN(n) => format!("cinch.runtime.joinAllOrCancel{n}"),
            IoWrite => "cinch.runtime.ioWrite".to_string(),
            IoRead => "cinch.runtime.ioRead".to_string(),
            IoSleep => "cinch.runtime.ioSleep".to_string(),
            PollCancel => "cinch.runtime.pollCancel".to_string(),
            WithBackground => "cinch.runtime.withBackground".to_string(),
            Timeout => "cinch.runtime.timeout".to_string(),
            Race => "cinch.runtime.race".to_string(),
            SleepOrCancel => "cinch.runtime.sleepOrCancel".to_string(),
            RecvOrCancel => "cinch.runtime.recvOrCancel".to_string(),
            RunBlocking => "cinch.runtime.runBlocking".to_string(),
            RunBlockingWithCancel => "cinch.runtime.runBlockingWithCancel".to_string(),
            RunBlockingOrAbandon => "cinch.runtime.runBlockingOrAbandon".to_string(),
        }
    }

    fn from_runtime_name(name: &str) -> Option<Self> {
        use ConcOp::*;
        if let Some(rest) = name.strip_prefix("joinAllOrCancel") {
            return rest.parse::<usize>().ok().map(JoinN);
        }
        Some(match name {
            "withScope" => WithScope,
            "spawn" => Spawn,
            "ioWrite" => IoWrite,
            "ioRead" => IoRead,
            "ioSleep" => IoSleep,
            "pollCancel" => PollCancel,
            "withBackground" => WithBackground,
            "timeout" => Timeout,
            "race" => Race,
            "sleepOrCancel" => SleepOrCancel,
            "recvOrCancel" => RecvOrCancel,
            "runBlocking" => RunBlocking,
            "runBlockingWithCancel" => RunBlockingWithCancel,
            "runBlockingOrAbandon" => RunBlockingOrAbandon,
            _ => return None,
        })
    }

    /// The same word ABI used by native codegen and artifact-bound task
    /// selection. Representation classes do not prove source callback types.
    pub(crate) fn parameter_class(self, index: usize) -> Class {
        debug_assert!(index < self.arity());
        match self {
            Self::WithScope | Self::IoWrite | Self::RecvOrCancel if index == 0 => Class::Obj,
            Self::IoRead | Self::IoSleep | Self::SleepOrCancel if index == 0 => Class::TObj,
            Self::Spawn if index == 1 => Class::Obj,
            Self::WithBackground | Self::Race | Self::RunBlockingWithCancel => Class::Obj,
            Self::Timeout => if index == 0 { Class::TObj } else { Class::Obj },
            Self::RunBlocking | Self::RunBlockingOrAbandon => Class::Obj,
            _ => Class::Raw,
        }
    }

    /// Existing primitive-unit ownership: these runtimes consume the
    /// closure parameter through the actual apply stub, not a borrowed call.
    pub(crate) fn consumes(self, index: usize) -> bool {
        match self {
            Self::WithScope | Self::RunBlocking | Self::RunBlockingOrAbandon => index == 0,
            Self::Spawn | Self::Timeout => index == 1,
            Self::WithBackground | Self::Race | Self::RunBlockingWithCancel => {
                index == 0 || index == 1
            }
            _ => false,
        }
    }

    /// The unit's argument count.
    pub fn arity(self) -> usize {
        use ConcOp::*;
        match self {
            WithScope | IoWrite | IoRead | IoSleep | PollCancel | SleepOrCancel
            | RecvOrCancel | RunBlocking | RunBlockingOrAbandon => 1,
            Spawn | WithBackground | Timeout | Race | RunBlockingWithCancel => 2,
            JoinN(n) => n + 1,
        }
    }
}

/// The deterministic pure-parallelism builtins (`design/parallel-evaluation.md`
/// sections 2 and 4.2). Their meaning is their sequential defining equation,
/// so no result depends on the participant count or the schedule:
///
/// ```text
/// parBoth f g     = (f (), g ())
/// parTabulate n f = array-tabulate n f      -- the sequential reading
/// parMap f xs     = map f xs
/// ```
///
/// The callbacks are borrowed: the caller keeps them alive across the call
/// and drops them afterwards, and the runtime duplicates one reference per
/// invocation. The checker installs the callback forms as compiler-known values with
/// their capture and effect obligations (`install_parallel_api`), because
/// their callbacks are read literally at the call site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ParOp {
    /// `parWorkers n`: set the runtime participant budget without changing results.
    Workers,
    /// `parBoth f g`: both branches, joined into the pair.
    Both,
    /// `parTabulate n f`: index `i` is one unit of work.
    Tabulate,
    /// `parMapArray f arr`: `f` over each element of an array. `parMap`
    /// lowers to this between the prelude's `array-from-list` and
    /// `array-to-list`.
    MapArray,
}

impl ParOp {
    /// The unit name's operation part (`cinch.runtime.<name>`).
    pub fn name(self) -> &'static str {
        match self {
            ParOp::Both => "parBoth",
            ParOp::Tabulate => "parTabulate",
            ParOp::MapArray => "parMapArray",
            ParOp::Workers => "parWorkers",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "parBoth" => ParOp::Both,
            "parTabulate" => ParOp::Tabulate,
            "parMapArray" => ParOp::MapArray,
            "parWorkers" => ParOp::Workers,
            _ => return None,
        })
    }

    /// How many element classes the unit is parameterized by: the pair's
    /// two component classes for `parBoth`, and the result array's element
    /// class for the array forms. Participant configuration has no payload class.
    pub fn class_count(self) -> usize {
        match self {
            ParOp::Both => 2,
            ParOp::Tabulate | ParOp::MapArray => 1,
            ParOp::Workers => 0,
        }
    }
}

/// Automatic differentiation primitives (lowered to pure Core by `crate::ad`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AdOp {
    /// Forward-mode JVP returning `(primal, tangent)`: `(a -> b) -> a -> a -> (b, b)`.
    Jvp2,
    /// Reverse-mode VJP returning `(primal, cotangent)`: `(a -> b) -> a -> b -> (b, a)`.
    Vjp2,
}

impl AdOp {
    pub fn name(self) -> &'static str {
        match self {
            AdOp::Jvp2 => "jvp2",
            AdOp::Vjp2 => "vjp2",
        }
    }

    pub fn params(self) -> Vec<String> {
        vec!["a".into(), "b".into()]
    }

    pub fn sig(self) -> (Vec<Ty>, Ty) {
        let a = Ty::Param("a".into());
        let b = Ty::Param("b".into());
        match self {
            AdOp::Jvp2 => (vec![Ty::fun(a.clone(), b.clone()), a.clone(), a], Ty::Tuple(vec![b.clone(), b])),
            AdOp::Vjp2 => (vec![Ty::fun(a.clone(), b.clone()), a.clone(), b.clone()], Ty::Tuple(vec![b, a])),
        }
    }
}

/// Layout of a POD unboxed value type (`#[repr(value)]` record, `FixedArray n a`,
/// or a POD scalar/pointer leaf used inside `withLocal` or field/element access).
#[derive(crate::StackClone, Debug, PartialEq, Eq, Hash)]
pub struct ValueLayout {
    pub size: u64,
    pub align: u64,
    pub kind: ValueLayoutKind,
}

#[derive(crate::StackClone, Debug, PartialEq, Eq, Hash)]
pub enum ValueLayoutKind {
    /// A POD scalar, `Bool`, `Unit`, or native `Ptr` leaf.
    Scalar { signed: bool, is_ptr: bool, is_float: bool },
    /// A `#[repr(value)]` record with runtime (non-erased) fields at recorded byte offsets.
    Struct { fields: Vec<ValueField> },
    /// A `FixedArray n T` with `len` elements at `stride` bytes each.
    Array { len: u64, stride: u64, elem: Box<ValueLayout> },
}

#[derive(crate::StackClone, Debug, PartialEq, Eq, Hash)]
pub struct ValueField {
    pub name: String,
    pub offset: u64,
    pub layout: ValueLayout,
}

/// Definition of a zero-initialized POD static or thread-local storage global.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StaticDef {
    pub symbol: String,
    pub size: u64,
    pub align: u64,
    pub thread_local: bool,
}

/// Inline operations over unboxed POD value types, `FixedArray`, and stack places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ValOp {
    /// Construct a `#[repr(value)]` struct of `layout` from `arity` runtime field values.
    Construct { layout: u32, arity: u16 },
    /// Project a field at `offset` (having `field_layout`) from a value of `layout`.
    Proj { layout: u32, field_layout: u32, offset: u64 },
    /// Construct a `FixedArray n T` (`layout`) by repeating `elem`.
    FixedArrayRepeat { layout: u32 },
    /// Read element `i` (proved `i < n`) from a `FixedArray n T` value.
    FixedArrayGet { layout: u32, elem_layout: u32, stride: u64 },
    /// Stack-allocate a `withLocal` cell of `layout` initialized with `init`, yielding a native `ptr`.
    /// When `immortal_header` is true (scalar `withLocal`), reserves an 8-byte zeroed immortal header
    /// before the payload so the pointer is also compatible with existing `Class::Obj` `Mut` callees.
    StackAlloc { layout: u32, immortal_header: bool },
    /// Load a value (`layout`) from a native place `ptr` at byte `offset`.
    PlaceLoad { layout: u32, offset: u64 },
    /// Store a value (`layout`) into a native place `ptr` at byte `offset`, yielding `Unit`.
    PlaceStore { layout: u32, offset: u64 },
    /// Compute an interior place pointer `gep i8, ptr %base, i64 offset`.
    PlaceGep { offset: u64 },
    /// Compute an interior element pointer `gep i8, ptr %base, i64 (idx * stride)`.
    PlaceIndex { stride: u64 },
    /// Extract a native LLVM `ptr` (`Borrowed a` / `RawPtr a`) from a place-backed `Ref`/`Mut`.
    RefAsPtr,
    /// Borrow the stack buffer pointer of an owned `#[repr(value)]` / `FixedArray` local (`layout`).
    ValBorrowPtr { layout: u32, is_mut: bool },
    /// Stack-allocate a 16-byte `[0 | payload_word]` cell for a call-scoped `Mut` auto-borrow.
    StackBorrowMut,
    /// Heap-allocate a 1-word raw `KIND_CTOR` cell `[header(mask=0) | payload_word]` for an escaping `Mut` auto-borrow.
    RawCellBorrowMut,
    /// Zero-instruction Perceus keep-alive touch of a borrowed local after a `StackBorrowMut` call.
    Touch,
    /// Address of a zero-initialized POD static or thread-local global (`Program::statics[id]`).
    StaticAddr { id: u32 },
}

impl ValOp {
    pub fn arity(self) -> usize {
        match self {
            ValOp::Construct { arity, .. } => arity as usize,
            ValOp::Proj { .. }
            | ValOp::FixedArrayRepeat { .. }
            | ValOp::StackAlloc { .. }
            | ValOp::PlaceLoad { .. }
            | ValOp::PlaceGep { .. }
            | ValOp::RefAsPtr
            | ValOp::ValBorrowPtr { .. }
            | ValOp::StackBorrowMut
            | ValOp::RawCellBorrowMut
            | ValOp::Touch
            | ValOp::StaticAddr { .. } => 1,
            ValOp::FixedArrayGet { .. }
            | ValOp::PlaceStore { .. }
            | ValOp::PlaceIndex { .. } => 2,
        }
    }

    pub fn is_effectful(self) -> bool {
        matches!(
            self,
            ValOp::StackAlloc { .. }
                | ValOp::StackBorrowMut
                | ValOp::RawCellBorrowMut
                | ValOp::Touch
                | ValOp::PlaceLoad { .. }
                | ValOp::PlaceStore { .. }
                | ValOp::StaticAddr { .. }
        )
    }

    pub fn symbol(self) -> String {
        match self {
            ValOp::Construct { layout, .. } => format!("cinch.val.construct.{layout}"),
            ValOp::Proj { layout, offset, .. } => format!("cinch.val.proj.{layout}.{offset}"),
            ValOp::FixedArrayRepeat { layout } => format!("cinch.val.repeat.{layout}"),
            ValOp::FixedArrayGet { layout, .. } => format!("cinch.val.aget.{layout}"),
            ValOp::StackAlloc { layout, .. } => format!("cinch.val.alloca.{layout}"),
            ValOp::PlaceLoad { layout, offset } => format!("cinch.val.pload.{layout}.{offset}"),
            ValOp::PlaceStore { layout, offset } => format!("cinch.val.pstore.{layout}.{offset}"),
            ValOp::PlaceGep { offset } => format!("cinch.val.gep.{offset}"),
            ValOp::PlaceIndex { stride } => format!("cinch.val.idx.{stride}"),
            ValOp::RefAsPtr => "cinch.val.refAsPtr".to_string(),
            ValOp::ValBorrowPtr { layout, is_mut } => {
                format!("cinch.val.borrowPtr.{layout}.{}", u8::from(is_mut))
            }
            ValOp::StackBorrowMut => "cinch.val.stackBorrowMut".to_string(),
            ValOp::RawCellBorrowMut => "cinch.val.rawCellBorrowMut".to_string(),
            ValOp::Touch => "cinch.val.touch".to_string(),
            ValOp::StaticAddr { id } => format!("cinch.val.static.{id}"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PrimOp {
    /// Inline unboxed POD value, `FixedArray`, and stack-place operations.
    Value(ValOp),
    /// Automatic differentiation (`jvp2`/`vjp2`), lowered to pure Core before array IR & RC.
    Ad { op: AdOp, classes: [Class; 2] },
    /// Immutable typed arrays, specialized by element representation.
    Array { op: crate::arrays::ArrayOp, classes: [Class; 2], packed: Option<Scalar> },
    /// Data-parallel packed array compute & device operations preserved through Typed Array IR.
    ArrayCompute { op: crate::arrays::ArrayComputeOp, classes: [Class; 2] },
    /// Transactional variable cells (`cinch.runtime.stm*`; runtime ABI,
    /// `cinch_stm_cell_new`), specialized by the value's representation
    /// (`crate::stm`).
    Stm { op: crate::stm::StmOp, classes: [Class; 2] },
    /// Native single-place variables, specialized by stored value class.
    MVar { op: crate::mvar::MVarOp, classes: [Class; 2] },
    /// Lock-free 64-bit hardware atomic cells (`Effect.Concurrent.Atomic`).
    Atomic(crate::sync_prim::AtomicOp),
    /// Native reader-writer lock boxes (`Effect.Concurrent.RwLock`), specialized by stored value class.
    RwLock { op: crate::sync_prim::RwLockOp, classes: [Class; 2] },
    /// Native bounded channel boxes (`Effect.Channel`), specialized by payload value class.
    Channel { op: crate::sync_prim::ChannelOp, classes: [Class; 2] },
    /// Multi-channel atomic select operations (`Effect.Channel`).
    Select(crate::sync_prim::SelectOp),
    /// Mutable slot arrays (`cinch.runtime.slots*`; runtime ABI,
    /// `cinch_slots_*`), specialized by the element's representation
    /// (`crate::slots`).
    Slots { op: crate::slots::SlotOp, classes: [Class; 2] },
    /// Finalized-resource primitives (`cinch.runtime.managed*`/`owned*`;
    /// `KIND_FINALIZED` blocks, `seed/runtime/src/finalized.rs`),
    /// specialized by payload/result representation (`crate::managed`).
    Managed { op: crate::managed::ManagedOp, classes: [Class; 2] },
    /// Scoped explicit heap allocator intrinsics (`mem/heap`).
    Heap { op: HeapOp, classes: [Class; 2] },
    /// Mathematical `Nat` operations on opaque runtime words
    /// (`cinch.runtime.nat*`; runtime ABI, `cinch_nat_*`).
    Nat(NatOp),
    /// Mathematical `Int` operations on opaque runtime words
    /// (`cinch.runtime.int*`; runtime ABI, `cinch_int_*`).
    Int(IntOp),
    /// `Bytes` operations on boxed byte buffers
    /// (`cinch.runtime.bytes*`; runtime ABI, `cinch_bytes_*`).
    Bytes(BytesOp),
    /// Interned symbol operations on name-cell handles
    /// (`cinch.runtime.sym*`; runtime ABI, `cinch_sym_*`).
    Sym(SymOp),
    /// Text conversion and content identity on buffers and floats
    /// (`cinch.runtime.text*`; runtime ABI, `cinch_text_*`).
    Text(TextOp),
    /// Platform operations beyond the clock/fs-read/process homes
    /// (`cinch.runtime.*`; runtime ABI, `cinch_fs_*` and friends).
    Platform(PlatformOp),
    /// TCP sockets and name resolution (`cinch.runtime.net*`; runtime
    /// ABI, `cinch_net_*`).
    Net(NetOp),
    /// The live piped child (`cinch.runtime.process*`; runtime ABI,
    /// `cinch_process_*`).
    Proc(ProcOp),
    /// The pseudo-terminal child (`cinch.runtime.pty*`; runtime ABI,
    /// `cinch_pty_*`).
    Pty(PtyOp),
    EqBool,
    NeBool,
    NotBool,
    AndBool,
    OrBool,
    /// `delay f` = `f` itself (a thunk is a closure over Unit).
    Delay,
    /// `force t`: apply the thunk closure to Unit.
    Force,
    /// Apply a closure at a computational %0 argument boundary with zero words.
    ApplyErased,
    /// `demand d`: run the memo cell state machine.
    /// `minBound`/`maxBound` (section 4), nullary values.
    Bound { ty: Scalar, max: bool },
    /// `checkedAdd`/`wrappingAdd`/`saturatingAdd`, `Sub`, `Mul` (section 4).
    Arith { ty: Scalar, op: ArithOp, mode: ArithMode },
    /// `checkedNeg`/`wrappingNeg`/`saturatingNeg` (section 4).
    Neg { ty: Scalar, mode: ArithMode },
    /// `checkedDiv`/`checkedRem`: `None` on a zero divisor and on
    /// `minBound / -1` for signed types (section 4).
    CheckedDiv { ty: Scalar },
    CheckedRem { ty: Scalar },
    /// Proof-bearing unsigned division/remainder (`using (b /= 0)`):
    /// traps on zero in unchecked Core, single `udiv`/`urem` in valid code.
    Div { ty: Scalar },
    Rem { ty: Scalar },
    /// `checkedShl`/`checkedShr`/`wrappingShl`/`wrappingShr` (section 4).
    Shift { ty: Scalar, op: ShiftOp, checked: bool },
    /// `rotateLeft`/`rotateRight`: total, count modulo the width (section 4).
    Rotate { ty: Scalar, right: bool },
    /// `bitAnd`/`bitOr`/`bitXor` (section 4).
    Bit { ty: Scalar, op: BitOp },
    /// `bitNot` (section 4).
    BitNot { ty: Scalar },
    /// `countOnes`/`leadingZeros`/`trailingZeros`/`reverseBits`/
    /// `swapBytes` (section 4).
    BitScan { ty: Scalar, op: BitScanOp },
    /// `eq`/`ne`/`lt`/`le`/`gt`/`ge` for integer types, `Usize`, `Isize`
    /// and `Char` (sections 6 and 8).
    Cmp { ty: Scalar, op: CmpOp },
    /// Raw 64-bit word comparison for `#[repr(niche)]` tag/range dispatch.
    /// Borrows its first operand without reference-count traffic so it works
    /// uniformly on `Raw`, `Obj`, and `TObj` carriers.
    WordCmp { op: CmpOp, unsigned: bool },
    /// Raw 64-bit word operations for pointer-tagged sums, refinement bit-packing,
    /// and NaN-sentinel boxing (Tiers 1–3).
    WordOp { op: WordOp },
    /// `charToU32 :: Char -> U32` (section 6), total.
    CharToU32,
    /// `u32ToChar :: U32 -> Option Char` (sections 6 and 7): rejects
    /// surrogates and values above `0x10FFFF`.
    U32ToChar,
    /// `u8ToI32`, `checkedU64ToI32`, `saturatingF64ToI32`, `wrappingU32ToU8`
    /// and friends (section 7).
    Conv { from: Scalar, to: Scalar, mode: ConvMode },
    /// Structured concurrency and runtime I/O (concurrency specification
    /// sections 2, 4 and 9): builtin values, never foreign imports.
    Conc(ConcOp),
    /// Deterministic pure parallelism (`design/parallel-evaluation.md`
    /// sections 2 and 4.2): builtin values, never foreign imports. The
    /// classes are the result blocks' exact pointer maps: the pair's two
    /// component classes, or the result array's element class. They are
    /// part of the unit's identity, because each is baked into the unit's
    /// body (`cinch.runtime.parBoth@RO`), exactly as a specialized unit's
    /// name carries its class vector.
    Par { op: ParOp, classes: [Class; 2] },
    /// Evidence-passing algebraic effect runtime operations (`seed/runtime/src/effects.rs`).
    Ev { op: EvOp, class: Class },
    /// `eval q`: evaluate a typed quotation at runtime (supercompilation
    /// and JIT specification section 7). The quote is typed by its
    /// `Code a` type when constructed; `eval` carries no capability or
    /// effect of its own and is never evidence.
    Eval,
    /// Allocate a 3-word `KIND_CTOR` lazy 1-step view proxy block (`tag = 254`,
    /// payload `[carrier, 0, step_fn_ptr]`, counted mask `(carrier_counted ? 1 : 0) | 2`).
    /// Arguments: `(carrier, step_fn_global)`.
    ViewProxyNew { carrier_class: Class },
    /// Check whether a value is a lazy view proxy (`tag = 254`) with the given
    /// `step_fn_global` pointer. Arguments: `(scrut, step_fn_global)` -> `Bool`.
    ViewProxyIs,
    /// Extract (and retain if counted) the carrier word from a verified lazy
    /// view proxy block. Argument: `(scrut)` -> `carrier_class`.
    ViewProxyCarrier { carrier_class: Class },
    /// Directed heap constructor allocation:
    /// `App(Prim(HeapCtorIn { arity }), [handle, Core::Ctor(id, classes), f0, ..., f_{arity-1}])`.
    /// Keeps `handle` explicit so GVN/CSE/LICM never merge or hoist constructors across heaps.
    HeapCtorIn { arity: usize },
    /// Directed heap value promotion:
    /// `App(Prim(HeapPromoteIn { class }), [handle, val])`.
    /// Zero instructions for scalars; calls `@cinch_heap_promote_in(handle, val, scan_code(class))`
    /// (consuming `val`) for counted values.
    HeapPromoteIn { class: Class },
}

/// Low-level runtime operations for Koka-style evidence-passing algebraic
/// effect handlers (`seed/runtime/src/effects.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvOp {
    Push,
    PushEx,
    Pop,
    Lookup,
    VtableSlot,
    EntryMarker,
    EntrySlotAborts,
    EntrySlotMode,
    Abort,
    TraceSite,
    TraceTail,
    CleanupSite,
    TakeTrace,
    RestoreTrace,
    TracePrompt,
    BeginAttachment,
    EndCleanup,
    Attach,
    EnterCause,
    LeaveCause,
    Capture,
    IsYielding,
    IsCaught,
    YieldSlot,
    TakeYieldArg,
    YieldExtend,
    YieldRehandle,
    TakeYieldCont,
    IdClosure,
}

impl EvOp {
    pub fn name(self) -> &'static str {
        match self {
            EvOp::Push => "evPush",
            EvOp::PushEx => "evPushEx",
            EvOp::Pop => "evPop",
            EvOp::Lookup => "evLookup",
            EvOp::VtableSlot => "evVtableSlot",
            EvOp::EntryMarker => "evEntryMarker",
            EvOp::EntrySlotAborts => "evEntrySlotAborts",
            EvOp::EntrySlotMode => "evEntrySlotMode",
            EvOp::Abort => "evAbort",
            EvOp::TraceSite => "evTraceSite",
            EvOp::TraceTail => "evTraceTail",
            EvOp::CleanupSite => "evCleanupSite",
            EvOp::TakeTrace => "evTakeTrace",
            EvOp::RestoreTrace => "evRestoreTrace",
            EvOp::TracePrompt => "evTracePrompt",
            EvOp::BeginAttachment => "evBeginAttachment",
            EvOp::EndCleanup => "evEndCleanup",
            EvOp::Attach => "evAttach",
            EvOp::EnterCause => "evEnterCause",
            EvOp::LeaveCause => "evLeaveCause",
            EvOp::Capture => "evCapture",
            EvOp::IsYielding => "evIsYielding",
            EvOp::IsCaught => "evIsCaught",
            EvOp::YieldSlot => "evYieldSlot",
            EvOp::TakeYieldArg => "evTakeYieldArg",
            EvOp::YieldExtend => "evYieldExtend",
            EvOp::YieldRehandle => "evYieldRehandle",
            EvOp::TakeYieldCont => "evTakeYieldCont",
            EvOp::IdClosure => "evIdClosure",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "evPush" => EvOp::Push,
            "evPushEx" => EvOp::PushEx,
            "evPop" => EvOp::Pop,
            "evLookup" => EvOp::Lookup,
            "evVtableSlot" => EvOp::VtableSlot,
            "evEntryMarker" => EvOp::EntryMarker,
            "evEntrySlotAborts" => EvOp::EntrySlotAborts,
            "evEntrySlotMode" => EvOp::EntrySlotMode,
            "evAbort" => EvOp::Abort,
            "evTraceSite" => EvOp::TraceSite,
            "evTraceTail" => EvOp::TraceTail,
            "evCleanupSite" => EvOp::CleanupSite,
            "evTakeTrace" => EvOp::TakeTrace,
            "evRestoreTrace" => EvOp::RestoreTrace,
            "evTracePrompt" => EvOp::TracePrompt,
            "evBeginAttachment" => EvOp::BeginAttachment,
            "evEndCleanup" => EvOp::EndCleanup,
            "evAttach" => EvOp::Attach,
            "evEnterCause" => EvOp::EnterCause,
            "evLeaveCause" => EvOp::LeaveCause,
            "evCapture" => EvOp::Capture,
            "evIsYielding" => EvOp::IsYielding,
            "evIsCaught" => EvOp::IsCaught,
            "evYieldSlot" => EvOp::YieldSlot,
            "evTakeYieldArg" => EvOp::TakeYieldArg,
            "evYieldExtend" => EvOp::YieldExtend,
            "evYieldRehandle" => EvOp::YieldRehandle,
            "evTakeYieldCont" => EvOp::TakeYieldCont,
            "evIdClosure" => EvOp::IdClosure,
            _ => return None,
        })
    }

    pub fn extern_name(self) -> &'static str {
        match self {
            EvOp::Push => "cinch_ev_push",
            EvOp::PushEx => "cinch_ev_push_ex",
            EvOp::Pop => "cinch_ev_pop",
            EvOp::Lookup => "cinch_ev_lookup",
            EvOp::VtableSlot => "cinch_ev_vtable_slot",
            EvOp::EntryMarker => "cinch_ev_entry_marker",
            EvOp::EntrySlotAborts => "cinch_ev_entry_slot_aborts",
            EvOp::EntrySlotMode => "cinch_ev_entry_slot_mode",
            EvOp::Abort => "cinch_ev_abort",
            EvOp::TraceSite => "cinch_ev_trace_index",
            EvOp::TraceTail => "cinch_ev_trace_tail",
            EvOp::CleanupSite => "cinch_ev_cleanup_index",
            EvOp::TakeTrace => "cinch_ev_take_trace",
            EvOp::RestoreTrace => "cinch_ev_restore_trace",
            EvOp::TracePrompt => "cinch_ev_trace_prompt",
            EvOp::BeginAttachment => "cinch_ev_begin_attachment",
            EvOp::EndCleanup => "cinch_ev_end_cleanup",
            EvOp::Attach => "cinch_ev_attach",
            EvOp::EnterCause => "cinch_ev_enter_cause",
            EvOp::LeaveCause => "cinch_ev_leave_cause",
            EvOp::Capture => "cinch_ev_capture",
            EvOp::IsYielding => "cinch_ev_is_yielding",
            EvOp::IsCaught => "cinch_ev_is_caught",
            EvOp::YieldSlot => "cinch_ev_yield_slot",
            EvOp::TakeYieldArg => "cinch_ev_take_yield_arg",
            EvOp::YieldExtend => "cinch_ev_yield_extend",
            EvOp::YieldRehandle => "cinch_ev_yield_rehandle",
            EvOp::TakeYieldCont => "cinch_ev_take_yield_cont",
            EvOp::IdClosure => "cinch_ev_id_closure",
        }
    }

    pub fn arity(self) -> usize {
        match self {
            EvOp::PushEx | EvOp::YieldRehandle | EvOp::TakeYieldCont => 5,
            EvOp::Push => 4,
            EvOp::TraceSite | EvOp::TraceTail | EvOp::CleanupSite | EvOp::Abort | EvOp::Capture => 3,
            EvOp::TakeTrace | EvOp::RestoreTrace | EvOp::TracePrompt | EvOp::BeginAttachment | EvOp::EndCleanup | EvOp::Attach | EvOp::EnterCause | EvOp::LeaveCause => 1,
            EvOp::VtableSlot | EvOp::EntrySlotAborts | EvOp::EntrySlotMode => 2,
            EvOp::Pop | EvOp::Lookup | EvOp::EntryMarker | EvOp::IsCaught | EvOp::YieldExtend => 1,
            // Zero-arg runtime queries take a dummy Unit/0 arg in Core::App so
            // they are never treated as unapplied zero-arg values.
            EvOp::IsYielding | EvOp::YieldSlot | EvOp::TakeYieldArg | EvOp::IdClosure => 1,
        }
    }

    pub fn uses_class(self) -> bool {
        matches!(self, EvOp::Abort | EvOp::Capture | EvOp::TakeYieldArg)
    }
}

impl PrimOp {
    /// Resolve `Usize`/`Isize` to the target's concrete word scalar
    /// (primitive types specification section 2: cross-compilation uses
    /// the target's width, never the build host's). Unit names and
    /// semantics then follow the resolved scalar.
    pub fn resolve_widths(self, usize_bits: u32) -> PrimOp {
        use PrimOp::*;
        let s = |t: Scalar| match t {
            Scalar::Usize => {
                if usize_bits == 32 {
                    Scalar::U32
                } else {
                    Scalar::U64
                }
            }
            Scalar::Isize => {
                if usize_bits == 32 {
                    Scalar::I32
                } else {
                    Scalar::I64
                }
            }
            other => other,
        };
        match self {
            Array { op, classes, packed } => Array { op, classes, packed: packed.map(s) },
            Bound { ty, max } => Bound { ty: s(ty), max },
            Arith { ty, op, mode } => Arith { ty: s(ty), op, mode },
            Neg { ty, mode } => Neg { ty: s(ty), mode },
            CheckedDiv { ty } => CheckedDiv { ty: s(ty) },
            CheckedRem { ty } => CheckedRem { ty: s(ty) },
            Div { ty } => Div { ty: s(ty) },
            Rem { ty } => Rem { ty: s(ty) },
            Shift { ty, op, checked } => Shift { ty: s(ty), op, checked },
            Rotate { ty, right } => Rotate { ty: s(ty), right },
            Bit { ty, op } => Bit { ty: s(ty), op },
            BitNot { ty } => BitNot { ty: s(ty) },
            BitScan { ty, op } => BitScan { ty: s(ty), op },
            Cmp { ty, op } => Cmp { ty: s(ty), op },
            Conv { from, to, mode } => Conv { from: s(from), to: s(to), mode },
            other => other,
        }
    }

    /// The intrinsic symbol names recognised on `foreign import ccall`.
    pub fn from_symbol(sym: &str) -> Option<PrimOp> {
        if let Some(name) = sym.strip_prefix("cinch.val.") {
            if name == "stackBorrowMut" {
                return Some(Self::Value(ValOp::StackBorrowMut));
            }
            if name == "rawCellBorrowMut" {
                return Some(Self::Value(ValOp::RawCellBorrowMut));
            }
            if name == "touch" {
                return Some(Self::Value(ValOp::Touch));
            }
            if let Some(rest) = name.strip_prefix("repeat.") {
                if let Ok(layout) = rest.parse::<u32>() {
                    return Some(Self::Value(ValOp::FixedArrayRepeat { layout }));
                }
            }
            if let Some(rest) = name.strip_prefix("borrowPtr.") {
                if let Some((layout, is_mut)) = rest.split_once('.') {
                    if let (Ok(layout), Ok(is_mut)) =
                        (layout.parse::<u32>(), is_mut.parse::<u8>())
                    {
                        return Some(Self::Value(ValOp::ValBorrowPtr {
                            layout,
                            is_mut: is_mut != 0,
                        }));
                    }
                }
            }
            if let Some(rest) = name.strip_prefix("pload.") {
                if let Some((layout, offset)) = rest.split_once('.') {
                    if let (Ok(layout), Ok(offset)) =
                        (layout.parse::<u32>(), offset.parse::<u64>())
                    {
                        return Some(Self::Value(ValOp::PlaceLoad { layout, offset }));
                    }
                }
            }
            if let Some(rest) = name.strip_prefix("pstore.") {
                if let Some((layout, offset)) = rest.split_once('.') {
                    if let (Ok(layout), Ok(offset)) =
                        (layout.parse::<u32>(), offset.parse::<u64>())
                    {
                        return Some(Self::Value(ValOp::PlaceStore { layout, offset }));
                    }
                }
            }
            if let Some(rest) = name.strip_prefix("gep.") {
                if let Ok(offset) = rest.parse::<u64>() {
                    return Some(Self::Value(ValOp::PlaceGep { offset }));
                }
            }
            if let Some(rest) = name.strip_prefix("idx.") {
                if let Ok(stride) = rest.parse::<u64>() {
                    return Some(Self::Value(ValOp::PlaceIndex { stride }));
                }
            }
            if let Some(rest) = name.strip_prefix("static.") {
                if let Ok(id) = rest.parse::<u32>() {
                    return Some(Self::Value(ValOp::StaticAddr { id }));
                }
            }
        }
        if sym == "cinch.val.refAsPtr" {
            return Some(Self::Value(ValOp::RefAsPtr));
        }
        if let Some(name) = sym.strip_prefix("cinch.ad.") {
            return match name {
                "jvp2" => Some(Self::Ad { op: AdOp::Jvp2, classes: [Class::Param(0), Class::Param(1)] }),
                "vjp2" => Some(Self::Ad { op: AdOp::Vjp2, classes: [Class::Param(0), Class::Param(1)] }),
                _ => None,
            };
        }
        if let Some(name) = sym.strip_prefix("cinch.runtime.") {
            if let Some(descriptor) = crate::runtime_abi::source_manifest::builtin_descriptor(sym) {
                return Some(Self::from_runtime_builtin(descriptor.operation));
            }
            for op in crate::arrays::ArrayOp::ALL {
                if name == op.name() {
                    return Some(Self::Array { op, classes: [Class::Param(0), Class::Param(1)], packed: None });
                }
            }
            for op in crate::arrays::ArrayComputeOp::ALL {
                if name == op.name() {
                    return Some(Self::ArrayCompute { op, classes: [Class::Param(0), Class::Param(1)] });
                }
            }
            for scalar in Scalar::ALL {
                if name == format!("arrayFromList{}", scalar.name()) {
                    return Some(Self::Array { op: crate::arrays::ArrayOp::FromList, classes: [Class::Raw; 2], packed: Some(scalar) });
                }
            }
        }
        if let Some(name) = sym.strip_prefix("cinch.runtime.") {
            for op in crate::mvar::MVarOp::ALL {
                if name == op.name() {
                    return Some(Self::MVar { op, classes: [Class::Param(0), Class::Param(1)] });
                }
            }
            for op in crate::sync_prim::AtomicOp::ALL {
                if name == op.name() {
                    return Some(Self::Atomic(op));
                }
            }
            for op in crate::sync_prim::RwLockOp::ALL {
                if name == op.name() {
                    return Some(Self::RwLock { op, classes: [Class::Param(0), Class::Param(1)] });
                }
            }
            for op in crate::sync_prim::ChannelOp::ALL {
                if name == op.name() {
                    return Some(Self::Channel { op, classes: [Class::Param(0), Class::Param(1)] });
                }
            }
            for op in crate::sync_prim::SelectOp::ALL {
                if name == op.name() {
                    return Some(Self::Select(op));
                }
            }
            for op in crate::stm::StmOp::ALL {
                if name == op.name() {
                    return Some(Self::Stm { op, classes: [Class::Param(0), Class::Param(1)] });
                }
            }
            for op in crate::slots::SlotOp::ALL {
                if name == op.name() {
                    return Some(Self::Slots { op, classes: [Class::Param(0), Class::Param(1)] });
                }
            }
            for op in crate::managed::ManagedOp::ALL {
                if name == op.name() {
                    return Some(Self::Managed { op, classes: [Class::Param(0), Class::Param(1)] });
                }
            }
            for op in HeapOp::ALL {
                if name == op.name() {
                    return Some(Self::Heap { op, classes: [Class::Param(0), Class::Param(1)] });
                }
            }
        }
        if let Some(name) = sym.strip_prefix("cinch.runtime.") {
            if let Some(op) = ConcOp::from_runtime_name(name) {
                return Some(Self::Conc(op));
            }
            if let Some((head, cls)) = name.split_once('@') {
                if let Some(op) = ParOp::from_name(head) {
                    let parsed = crate::repr::parse_classes(cls, true)?;
                    if parsed.len() == op.class_count() {
                        let classes = [
                            parsed.first().copied().unwrap_or(Class::Raw),
                            parsed.get(1).copied().unwrap_or(Class::Raw),
                        ];
                        return Some(Self::Par { op, classes });
                    }
                    return None;
                }
                if let Some(op) = EvOp::from_name(head) {
                    if op.uses_class() {
                        let parsed = crate::repr::parse_classes(cls, true)?;
                        if let [class] = parsed.as_slice() {
                            return Some(Self::Ev { op, class: *class });
                        }
                    }
                    return None;
                }
            } else if let Some(op) = EvOp::from_name(name) {
                if !op.uses_class() {
                    return Some(Self::Ev { op, class: Class::Raw });
                }
            }
            if let Some(cls) = name.strip_prefix("viewProxyNew@") {
                if let Some(cs) = crate::repr::parse_classes(cls, true) {
                    if let [c] = cs.as_slice() {
                        return Some(Self::ViewProxyNew { carrier_class: *c });
                    }
                }
            }
            if name == "viewProxyIs" {
                return Some(Self::ViewProxyIs);
            }
            if let Some(cls) = name.strip_prefix("viewProxyCarrier@") {
                if let Some(cs) = crate::repr::parse_classes(cls, true) {
                    if let [c] = cs.as_slice() {
                        return Some(Self::ViewProxyCarrier { carrier_class: *c });
                    }
                }
            }
            if let Some(arity_str) = name.strip_prefix("heapCtorIn@") {
                if let Ok(arity) = arity_str.parse::<usize>() {
                    return Some(Self::HeapCtorIn { arity });
                }
            }
            if let Some(cls) = name.strip_prefix("heapPromoteIn@") {
                if let Some(cs) = crate::repr::parse_classes(cls, true) {
                    if let [c] = cs.as_slice() {
                        return Some(Self::HeapPromoteIn { class: *c });
                    }
                }
            }
            return Some(match name {
                "natMul" => Nat(NatOp::Mul),
                "natDiv" => Nat(NatOp::Div),
                "natRem" => Nat(NatOp::Rem),
                "natFromU128" => Nat(NatOp::FromU128),
                "natToU128" => Nat(NatOp::ToU128),
                "natWordCount" => Nat(NatOp::WordCount),
                "natWordAt" => Nat(NatOp::WordAt),
                "intAdd" => Int(IntOp::Add),
                "intSub" => Int(IntOp::Sub),
                "intMul" => Int(IntOp::Mul),
                "intDiv" => Int(IntOp::Div),
                "intRem" => Int(IntOp::Rem),
                "intNeg" => Int(IntOp::Neg),
                "intCmp" => Int(IntOp::Cmp),
                "intFromI64" => Int(IntOp::FromI64),
                "intToI64" => Int(IntOp::ToI64),
                "intFromI128" => Int(IntOp::FromI128),
                "intToI128" => Int(IntOp::ToI128),
                "intWordCount" => Int(IntOp::WordCount),
                "intWordAt" => Int(IntOp::WordAt),
                "intFromNat" => Int(IntOp::FromNat),
                "intToNat" => Int(IntOp::ToNat),
                "bytesData" => Bytes(BytesOp::Data),
                "bytesCopy" => Bytes(BytesOp::Copy),
                "bytesCompare" => Bytes(BytesOp::Compare),
                "bytesEq" => Bytes(BytesOp::Eq),
                "bytesGetU8" => Bytes(BytesOp::GetU8),
                "bytesSetU8" => Bytes(BytesOp::SetU8),
                "bytesLoadLe32" => Bytes(BytesOp::LoadLe32),
                "bytesStoreLe32" => Bytes(BytesOp::StoreLe32),
                "bytesLoadLe32At" => Bytes(BytesOp::LoadLe32At),
                "bytesStoreLe32At" => Bytes(BytesOp::StoreLe32At),
                "bytesLoadLe64" => Bytes(BytesOp::LoadLe64),
                "bytesStoreLe64" => Bytes(BytesOp::StoreLe64),
                "bytesLoadLe64At" => Bytes(BytesOp::LoadLe64At),
                "bytesStoreLe64At" => Bytes(BytesOp::StoreLe64At),
                "bytesLoadU128" => Bytes(BytesOp::LoadU128),
                "bytesStoreU128" => Bytes(BytesOp::StoreU128),
                "bytesLoadU128At" => Bytes(BytesOp::LoadU128At),
                "bytesStoreU128At" => Bytes(BytesOp::StoreU128At),
                "bytesGrow" => Bytes(BytesOp::Grow),
                "bytesNewAligned" => Bytes(BytesOp::NewAligned),
                "bytesTryNew" => Bytes(BytesOp::TryNew),
                "bytesTryNewAligned" => Bytes(BytesOp::TryNewAligned),
                "symIntern" => Sym(SymOp::Intern),
                "symName" => Sym(SymOp::Name),
                "symEq" => Sym(SymOp::Eq),
                "symCmp" => Sym(SymOp::Cmp),
                "textSha256" => Text(TextOp::Sha256),
                "textF64ToDecimal" => Text(TextOp::F64ToDecimal),
                "textF64FromDecimal" => Text(TextOp::F64FromDecimal),
                "randomBytes" => Platform(PlatformOp::RandomBytes),
                "fsMkdir" => Platform(PlatformOp::FsMkdir),
                "fsRemove" => Platform(PlatformOp::FsRemove),
                "fsTempDir" => Platform(PlatformOp::FsTempDir),
                "envGet" => Platform(PlatformOp::EnvGet),
                "envSet" => Platform(PlatformOp::EnvSet),
                "envUnset" => Platform(PlatformOp::EnvUnset),
                "envList" => Platform(PlatformOp::EnvList),
                "fsOpen" => Platform(PlatformOp::FsOpen),
                "fsFileRead" => Platform(PlatformOp::FsFileRead),
                "fsFileWrite" => Platform(PlatformOp::FsFileWrite),
                "fsFileSeek" => Platform(PlatformOp::FsFileSeek),
                "fsFileReadAt" => Platform(PlatformOp::FsFileReadAt),
                "fsFileFlush" => Platform(PlatformOp::FsFileFlush),
                "fsFileTruncate" => Platform(PlatformOp::FsFileTruncate),
                "fsFileClose" => Platform(PlatformOp::FsFileClose),
                "fsStatExt" => Platform(PlatformOp::FsStatExt),
                "fsSymlink" => Platform(PlatformOp::FsSymlink),
                "fsReadlink" => Platform(PlatformOp::FsReadlink),
                "fsChmod" => Platform(PlatformOp::FsChmod),
                "fsGetwd" => Platform(PlatformOp::FsGetwd),
                "fsChdir" => Platform(PlatformOp::FsChdir),
                "fsCanonicalize" => Platform(PlatformOp::FsCanonicalize),
                "mapPackageBytes" => Platform(PlatformOp::MapPackageBytes),
                "packageText" => Platform(PlatformOp::PackageText),
                "packageOffset" => Platform(PlatformOp::PackageOffset),
                "queryExhausted" => Platform(PlatformOp::QueryExhausted),
                "signalSend" => Platform(PlatformOp::SignalSend),
                "arenaNew" => Platform(PlatformOp::ArenaNew),
                "arenaLeave" => Platform(PlatformOp::ArenaLeave),
                "arenaEnterPhase" => Platform(PlatformOp::ArenaEnterPhase),
                "arenaExitPhase" => Platform(PlatformOp::ArenaExitPhase),
                "arenaEscapeRun" => Platform(PlatformOp::ArenaEscapeRun),
                "arenaEscapeAbort" => Platform(PlatformOp::ArenaEscapeAbort),
                "bytesEnsureUnique" => Platform(PlatformOp::BytesEnsureUnique),
                "netTcpConnect" => Net(NetOp::TcpConnect),
                "netTcpConnectUntil" => Net(NetOp::TcpConnectUntil),
                "netTcpConnectTimeout" => Net(NetOp::TcpConnectTimeout),
                "netSetReadTimeout" => Net(NetOp::SetReadTimeout),
                "netSetWriteTimeout" => Net(NetOp::SetWriteTimeout),
                "netTcpListen" => Net(NetOp::TcpListen),
                "netTcpAccept" => Net(NetOp::TcpAccept),
                "netListenerAddr" => Net(NetOp::ListenerAddr),
                "netListenerClose" => Net(NetOp::ListenerClose),
                "netUdpSend" => Net(NetOp::UdpSend),
                "netUdpBind" => Net(NetOp::UdpBind),
                "netUdpRecvFrom" => Net(NetOp::UdpRecvFrom),
                "netUdpSendTo" => Net(NetOp::UdpSendTo),
                "netUdpAddr" => Net(NetOp::UdpAddr),
                "netUdpClose" => Net(NetOp::UdpClose),
                "netUnixConnect" => Net(NetOp::UnixConnect),
                "netUnixListen" => Net(NetOp::UnixListen),
                "netUnixDgramSend" => Net(NetOp::UnixDgramSend),
                "netRead" => Net(NetOp::Read),
                "netReadUntil" => Net(NetOp::ReadUntil),
                "netWrite" => Net(NetOp::Write),
                "netWriteUntil" => Net(NetOp::WriteUntil),
                "netClose" => Net(NetOp::Close),
                "netResolve" => Net(NetOp::Resolve),
                "processArgCount" => Proc(ProcOp::ArgCount),
                "processArg" => Proc(ProcOp::Arg),
                "processSpawn" => Proc(ProcOp::Spawn),
                "processWriteStdin" => Proc(ProcOp::WriteStdin),
                "processCloseStdin" => Proc(ProcOp::CloseStdin),
                "processRead" => Proc(ProcOp::Read),
                "processWait" => Proc(ProcOp::Wait),
                "processClose" => Proc(ProcOp::Close),
                "processPid" => Proc(ProcOp::Pid),
                "processKill" => Proc(ProcOp::Kill),
                "ptyOpen" => Pty(PtyOp::Open),
                "ptySpawn" => Pty(PtyOp::Spawn),
                "ptyRead" => Pty(PtyOp::Read),
                "ptyWrite" => Pty(PtyOp::Write),
                "ptyWait" => Pty(PtyOp::Wait),
                "ptyClose" => Pty(PtyOp::Close),
                "ptyResize" => Pty(PtyOp::Resize),
                _ => return None,
            });
        }
        use PrimOp::*;
        let name = sym.strip_prefix("cinch.prim.")?;
        Some(match name {
            "eqBool" => EqBool,
            "neBool" => NeBool,
            "notBool" => NotBool,
            "andBool" => AndBool,
            "orBool" => OrBool,
            "delay" => Delay,
            "force" => Force,
            "applyErased" => ApplyErased,
            "eval" => Eval,
            "charToU32" => CharToU32,
            "u32ToChar" => U32ToChar,
            _ => {
                if let Some(rest) = name.strip_prefix("wordCmp") {
                    let (mid, unsigned) = if let Some(m) = rest.strip_suffix('U') {
                        (m, true)
                    } else if let Some(m) = rest.strip_suffix('S') {
                        (m, false)
                    } else {
                        return None;
                    };
                    WordCmp { op: CmpOp::parse(mid)?, unsigned }
                } else if let Some(rest) = name.strip_prefix("wordOp") {
                    WordOp { op: self::WordOp::from_name(rest)? }
                } else if let Some(op) = parse_conv(name) {
                    op
                } else {
                    parse_typed_op(name)?
                }
            }
        })
    }

    /// The unit name this operation is emitted under (and the
    /// `cinch.prim.*`/`cinch.runtime.*` foreign symbol it is bound
    /// by).
    fn from_runtime_builtin(operation: crate::runtime_abi::source_manifest::RuntimeBuiltinOperation) -> Self {
        use crate::runtime_abi::source_manifest::RuntimeBuiltinOperation as B;
        match operation {
            B::NatAdd => Self::Nat(NatOp::Add), B::NatSub => Self::Nat(NatOp::Sub),
            B::NatCmp => Self::Nat(NatOp::Cmp), B::NatFromI64 => Self::Nat(NatOp::FromI64),
            B::NatToI64 => Self::Nat(NatOp::ToI64), B::BytesLen => Self::Bytes(BytesOp::Len),
            B::BytesLenI64 => Self::Bytes(BytesOp::LenI64), B::BytesGet => Self::Bytes(BytesOp::Get),
            B::BytesSet => Self::Bytes(BytesOp::Set), B::BytesGetU8At => Self::Bytes(BytesOp::GetU8At),
            B::BytesSetU8At => Self::Bytes(BytesOp::SetU8At),
            B::BytesNew => Self::Bytes(BytesOp::New),
        }
    }

    pub fn runtime_builtin_descriptor(self) -> Option<&'static crate::runtime_abi::source_manifest::RuntimeBuiltinDescriptor> {
        use crate::runtime_abi::source_manifest::RuntimeBuiltinOperation as B;
        let operation = match self {
            Self::Bytes(BytesOp::New) => B::BytesNew,
            Self::Nat(NatOp::Add) => B::NatAdd, Self::Nat(NatOp::Sub) => B::NatSub,
            Self::Nat(NatOp::Cmp) => B::NatCmp, Self::Nat(NatOp::FromI64) => B::NatFromI64,
            Self::Nat(NatOp::ToI64) => B::NatToI64, Self::Bytes(BytesOp::Len) => B::BytesLen,
            Self::Bytes(BytesOp::LenI64) => B::BytesLenI64, Self::Bytes(BytesOp::Get) => B::BytesGet,
            Self::Bytes(BytesOp::Set) => B::BytesSet, Self::Bytes(BytesOp::GetU8At) => B::BytesGetU8At,
            Self::Bytes(BytesOp::SetU8At) => B::BytesSetU8At, _ => return None,
        };
        Some(operation.descriptor())
    }

    fn runtime_builtin_signature(self) -> (Vec<Ty>, Ty) {
        use crate::runtime_abi::source_manifest::RuntimeBuiltinType as T;
        let convert = |ty| match ty {
            T::Nat => Ty::Nat, T::I64 => Ty::Prim(Scalar::I64), T::Bytes => Ty::Bytes,
            T::U8 => Ty::Prim(Scalar::U8), T::Unit => Ty::Unit,
        };
        let descriptor = self.runtime_builtin_descriptor().expect("registered canonical operation");
        (descriptor.parameters.iter().copied().map(convert).collect(), convert(descriptor.result))
    }

    #[crate::grows_stack]
    pub fn symbol(self) -> String {
        if let Some(descriptor) = self.runtime_builtin_descriptor() { return descriptor.symbol.into(); }

        use PrimOp::*;
        let n = match self {
            Value(op) => return op.symbol(),
            Ad { op, .. } => return format!("cinch.ad.{}", op.name()),
            Array { op, packed, .. } => return format!("cinch.runtime.{}{}", op.name(), packed.map(|s| s.name()).unwrap_or("")),
            ArrayCompute { op, .. } => return format!("cinch.runtime.{}", op.name()),
            Stm { op, .. } => return format!("cinch.runtime.{}", op.name()),
            MVar { op, .. } => return format!("cinch.runtime.{}", op.name()),
            Atomic(op) => return format!("cinch.runtime.{}", op.name()),
            RwLock { op, .. } => return format!("cinch.runtime.{}", op.name()),
            Channel { op, .. } => return format!("cinch.runtime.{}", op.name()),
            Select(op) => return format!("cinch.runtime.{}", op.name()),
            Slots { op, .. } => return format!("cinch.runtime.{}", op.name()),
            Managed { op, .. } => return format!("cinch.runtime.{}", op.name()),
            Heap { op, .. } => return format!("cinch.runtime.{}", op.name()),
            Nat(op) => return format!("cinch.runtime.nat{}", op.name()),
            Int(op) => return format!("cinch.runtime.int{}", op.name()),
            Bytes(op) => return format!("cinch.runtime.bytes{}", op.name()),
            Sym(op) => return format!("cinch.runtime.sym{}", op.name()),
            Text(op) => return format!("cinch.runtime.text{}", op.name()),
            Platform(op) => return format!("cinch.runtime.{}", op.name()),
            Net(op) => return format!("cinch.runtime.net{}", op.name()),
            Proc(op) => return format!("cinch.runtime.process{}", op.name()),
            Pty(op) => return format!("cinch.runtime.pty{}", op.name()),
            EqBool => return "cinch.prim.eqBool".to_string(),
            NeBool => return "cinch.prim.neBool".to_string(),
            NotBool => return "cinch.prim.notBool".to_string(),
            AndBool => return "cinch.prim.andBool".to_string(),
            OrBool => return "cinch.prim.orBool".to_string(),
            Delay => return "cinch.prim.delay".to_string(),
            Force => return "cinch.prim.force".to_string(),
            ApplyErased => return "cinch.prim.applyErased".to_string(),
            CharToU32 => return "cinch.prim.charToU32".to_string(),
            U32ToChar => return "cinch.prim.u32ToChar".to_string(),
            Eval => return "cinch.prim.eval".to_string(),
            Conc(k) => return k.symbol(),
            Par { op, classes } => {
                // The class vector is part of the name (each class is an
                // immediate in the unit's body): `cinch.runtime.parBoth@RO`.
                let used = &classes[..op.class_count()];
                return format!("cinch.runtime.{}@{}", op.name(), crate::repr::letters(used));
            }
            Ev { op, class } => {
                if op.uses_class() {
                    return format!("cinch.runtime.{}@{}", op.name(), crate::repr::letters(&[class]));
                }
                return format!("cinch.runtime.{}", op.name());
            }
            ViewProxyNew { carrier_class } => {
                return format!("cinch.runtime.viewProxyNew@{}", crate::repr::letters(&[carrier_class]));
            }
            ViewProxyIs => return "cinch.runtime.viewProxyIs".into(),
            ViewProxyCarrier { carrier_class } => {
                return format!("cinch.runtime.viewProxyCarrier@{}", crate::repr::letters(&[carrier_class]));
            }
            HeapCtorIn { arity } => return format!("cinch.runtime.heapCtorIn@{arity}"),
            HeapPromoteIn { class } => {
                return format!("cinch.runtime.heapPromoteIn@{}", crate::repr::letters(&[class]));
            }
            Bound { ty, max } => {
                format!("{}Bound{}", if max { "max" } else { "min" }, ty.name())
            }
            Arith { ty, op, mode } => {
                format!("{}{}{}", mode.name(), op.name(), ty.name())
            }
            Neg { ty, mode } => format!("{}Neg{}", mode.name(), ty.name()),
            CheckedDiv { ty } => format!("checkedDiv{}", ty.name()),
            CheckedRem { ty } => format!("checkedRem{}", ty.name()),
            Div { ty } => format!("div{}", ty.name()),
            Rem { ty } => format!("rem{}", ty.name()),
            Shift { ty, op, checked } => format!(
                "{}{}{}",
                if checked { "checked" } else { "wrapping" },
                op.name(),
                ty.name()
            ),
            Rotate { ty, right } => {
                format!("rotate{}{}", if right { "Right" } else { "Left" }, ty.name())
            }
            Bit { ty, op } => format!("{}{}", op.name(), ty.name()),
            BitNot { ty } => format!("bitNot{}", ty.name()),
            BitScan { ty, op } => format!("{}{}", op.name(), ty.name()),
            Cmp { ty, op } => format!("{}{}", op.name(), ty.name()),
            WordCmp { op, unsigned } => format!(
                "wordCmp{}{}",
                op.name(),
                if unsigned { "U" } else { "S" }
            ),
            WordOp { op } => format!("wordOp{}", op.name()),
            Conv { from, to, mode } => conv_name(from, to, mode),
        };
        format!("cinch.prim.{n}")
    }

    /// A deterministic function of its integer arguments alone: the
    /// `Nat`/`Int` operations and the machine integer operations and
    /// conversions. Two applications to the same arguments denote the
    /// same value, so such an application may be the subject of a fact
    /// (every other intrinsic reads a buffer, the platform or the
    /// clock, or is a float operation whose comparisons give no facts).
    pub fn is_pure_arith(self) -> bool {
        use PrimOp::*;
        match self {
            Nat(_) | Int(_) | CharToU32 | Bound { .. } | Arith { .. } | Neg { .. }
            | Div { .. } | Rem { .. } | Shift { .. } | Rotate { .. } | Bit { .. }
            | BitNot { .. } | BitScan { .. } | Cmp { .. } | WordCmp { .. } | WordOp { .. } => true,
            Conv { from, to, .. } => !from.is_float() && !to.is_float(),
            _ => false,
        }
    }

    /// Whether this primitive is total, non-allocating, non-faulting,
    /// memory-free, and safe to evaluate speculatively in an LLVM `select`.
    pub fn is_trivial_pure(self) -> bool {
        use PrimOp::*;
        match self {
            AndBool | OrBool | NotBool | EqBool | NeBool | CharToU32 | Bound { .. }
            | Arith { mode: ArithMode::Wrapping | ArithMode::Saturating, .. }
            | Neg { mode: ArithMode::Wrapping | ArithMode::Saturating, .. }
            | Shift { checked: false, .. }
            | Rotate { .. }
            | Bit { .. }
            | BitNot { .. }
            | BitScan { .. }
            | Cmp { .. }
            | WordCmp { .. }
            | WordOp { .. }
            | Conv { mode: ConvMode::Total | ConvMode::Wrapping | ConvMode::Saturating, .. } => true,
            _ => false,
        }
    }

    #[crate::grows_stack]
    pub fn arity(self) -> usize {
        use PrimOp::*;
        match self {
            Value(op) => op.arity(),
            Ad { op, .. } => op.sig().0.len(),
            Array { op, packed, .. } => op.sig(packed).0.len(),
            ArrayCompute { op, .. } => op.sig().0.len(),
            Stm { op, .. } => op.sig().0.len(),
            MVar { op, .. } => op.sig().0.len(),
            Atomic(op) => op.sig().0.len(),
            RwLock { op, .. } => op.sig().0.len(),
            Channel { op, .. } => op.sig().0.len(),
            Select(op) => op.sig().0.len(),
            Slots { op, .. } => op.sig().0.len(),
            Managed { op, .. } => op.sig().0.len(),
            Heap { op, .. } => op.sig().0.len(),
            Bound { .. } => 0,
            Nat(NatOp::FromI64 | NatOp::ToI64 | NatOp::FromU128 | NatOp::ToU128)
            | Nat(NatOp::WordCount) | Int(IntOp::WordCount)
            | Int(IntOp::FromI64 | IntOp::ToI64 | IntOp::Neg | IntOp::FromNat | IntOp::ToNat | IntOp::FromI128 | IntOp::ToI128)
            | Bytes(BytesOp::New | BytesOp::Len | BytesOp::LenI64 | BytesOp::Data | BytesOp::TryNew)
            | Text(TextOp::Sha256 | TextOp::F64ToDecimal | TextOp::F64FromDecimal)
            | Platform(PlatformOp::RandomBytes | PlatformOp::FsTempDir)
            | Platform(
                PlatformOp::ArenaNew
                    | PlatformOp::ArenaLeave
                    | PlatformOp::ArenaEnterPhase
                    | PlatformOp::ArenaExitPhase
                    | PlatformOp::PackageOffset,
            ) => 1,
            Net(_) | Proc(_) | Pty(_) | Platform(_) => self.sig().0.len(),
            Bytes(
                BytesOp::Set
                | BytesOp::SetU8
                | BytesOp::SetU8At
                | BytesOp::StoreLe32
                | BytesOp::StoreLe32At
                | BytesOp::StoreLe64
                | BytesOp::StoreLe64At
                | BytesOp::StoreU128
                | BytesOp::StoreU128At
                | BytesOp::Grow,
            ) => 3,
            Bytes(BytesOp::Copy) => 5,
            Sym(SymOp::Intern | SymOp::Name) => 1,
            Neg { .. } | BitNot { .. } | BitScan { .. }
            | WordOp { op: crate::core::WordOp::NanCanon }
            | CharToU32 | U32ToChar | Conv { .. } | Delay | Force | ApplyErased | NotBool | Eval => 1,
            Conc(k) => k.arity(),
            // The participant hint takes one count; callback forms take two
            // runtime words each (`n` and the callback, two callbacks,
            // or the callback and the input array). The element classes are
            // immediates in the body, not parameters.
            Par { op: ParOp::Workers, .. } => 1,
            Par { .. } => 2,
            Ev { op, .. } => op.arity(),
            ViewProxyNew { .. } | ViewProxyIs | HeapPromoteIn { .. } => 2,
            ViewProxyCarrier { .. } => 1,
            HeapCtorIn { arity } => arity + 2,
            _ => 2,
        }
    }

    /// Does the operation return `Option t` (so its unit needs a `None`
    /// block and boxes `Some`)?
    #[crate::grows_stack]
    pub fn returns_option(self) -> bool {
        use PrimOp::*;
        match self {
            Array { op, .. } => op.returns_option(),
            MVar { op, .. } => op.returns_option(),
            RwLock { op, .. } => op.returns_option(),
            Channel { op, .. } => op.returns_option(),
            Slots { op: crate::slots::SlotOp::TryGrow, .. } => true,
            Bytes(BytesOp::TryNew | BytesOp::TryNewAligned) => true,
            CheckedDiv { .. } | CheckedRem { .. } | U32ToChar => true,
            Arith { mode: ArithMode::Checked, .. } => true,
            Neg { mode: ArithMode::Checked, .. } => true,
            Shift { checked: true, .. } => true,
            Conv { mode: ConvMode::Checked, .. } => true,
            Conc(ConcOp::IoRead)
            | Conc(ConcOp::Timeout)
            | Conc(ConcOp::RecvOrCancel)
            | Conc(ConcOp::RunBlockingOrAbandon) => true,
            _ => false,
        }
    }

    /// Does the operation return the prelude `Ordering`?
    pub fn returns_ordering(self) -> bool {
        false
    }

    /// The argument types and result type of the primitive (the prelude
    /// `foreign import` declaration must match this exactly).
    #[crate::grows_stack]
    pub fn sig(self) -> (Vec<Ty>, Ty) {
        use PrimOp::*;
        let prim = |s: Scalar| Ty::Prim(s);
        let opt = |t: Ty| Ty::Adt(crate::known::OPTION.into(), vec![t]);
        let u8t = prim(Scalar::U8);
        let u32t = prim(Scalar::U32);
        let u64t = prim(Scalar::U64);
        let i64t = prim(Scalar::I64);
        // The net and piped-child units present their boundary word as
        // the prelude `Result`: `Err` (tag 0) over the POSITIVE named
        // error code when that word is negative, `Ok` (tag 1) over the
        // success payload otherwise.
        let res = |t: Ty| Ty::Adt(crate::known::RESULT.into(), vec![i64t.clone(), t]);
        match self {
            Ad { op, .. } => op.sig(),
            Array { op, packed, .. } => op.sig(packed),
            ArrayCompute { op, .. } => op.sig(),
            Stm { op, .. } => op.sig(),
            MVar { op, .. } => op.sig(),
            Atomic(op) => op.sig(),
            RwLock { op, .. } => op.sig(),
            Channel { op, .. } => op.sig(),
            Select(op) => op.sig(),
            Slots { op, .. } => op.sig(),
            Managed { op, .. } => op.sig(),
            Heap { op, .. } => op.sig(),
            Value(_) => (Vec::new(), Ty::Unit),
            Nat(NatOp::Add | NatOp::Sub | NatOp::Cmp | NatOp::FromI64 | NatOp::ToI64)
            | Bytes(BytesOp::New | BytesOp::Len | BytesOp::LenI64 | BytesOp::Get | BytesOp::Set | BytesOp::GetU8At | BytesOp::SetU8At) => self.runtime_builtin_signature(),
            Nat(NatOp::Mul | NatOp::Div | NatOp::Rem) => {
                (vec![Ty::Nat, Ty::Nat], Ty::Nat)
            }
            Nat(NatOp::FromU128) => (vec![prim(Scalar::U128)], Ty::Nat),
            Nat(NatOp::ToU128) => (vec![Ty::Nat], prim(Scalar::U128)),
            Nat(NatOp::WordCount) => (vec![Ty::Nat], i64t),
            Nat(NatOp::WordAt) => (vec![Ty::Nat, i64t], prim(Scalar::U64)),
            Int(IntOp::Add | IntOp::Sub | IntOp::Mul | IntOp::Div | IntOp::Rem) => {
                (vec![Ty::Int, Ty::Int], Ty::Int)
            }
            Int(IntOp::Neg) => (vec![Ty::Int], Ty::Int),
            Int(IntOp::Cmp) => (vec![Ty::Int, Ty::Int], i64t),
            Int(IntOp::FromI64) => (vec![i64t], Ty::Int),
            Int(IntOp::ToI64) => (vec![Ty::Int], i64t),
            Int(IntOp::FromNat) => (vec![Ty::Nat], Ty::Int),
            Int(IntOp::ToNat) => (vec![Ty::Int], Ty::Nat),
            Int(IntOp::FromI128) => (vec![prim(Scalar::I128)], Ty::Int),
            Int(IntOp::ToI128) => (vec![Ty::Int], prim(Scalar::I128)),
            Int(IntOp::WordCount) => (vec![Ty::Int], i64t),
            Int(IntOp::WordAt) => (vec![Ty::Int, i64t], prim(Scalar::U64)),
            Bytes(BytesOp::GetU8) => (vec![Ty::Bytes, Ty::Nat], u8t),
            Bytes(BytesOp::SetU8) => (vec![Ty::Bytes, Ty::Nat, u8t], Ty::Unit),
            Bytes(BytesOp::LoadLe32) => (vec![Ty::Bytes, Ty::Nat], u32t),
            Bytes(BytesOp::StoreLe32) => (vec![Ty::Bytes, Ty::Nat, u32t], Ty::Unit),
            Bytes(BytesOp::LoadLe32At) => (vec![Ty::Bytes, i64t], u32t),
            Bytes(BytesOp::StoreLe32At) => (vec![Ty::Bytes, i64t, u32t], Ty::Unit),
            Bytes(BytesOp::LoadLe64) => (vec![Ty::Bytes, Ty::Nat], u64t),
            Bytes(BytesOp::StoreLe64) => (vec![Ty::Bytes, Ty::Nat, u64t], Ty::Unit),
            Bytes(BytesOp::LoadLe64At) => (vec![Ty::Bytes, i64t], u64t),
            Bytes(BytesOp::StoreLe64At) => (vec![Ty::Bytes, i64t, u64t], Ty::Unit),
            Bytes(BytesOp::LoadU128) => (vec![Ty::Bytes, Ty::Nat], prim(Scalar::U128)),
            Bytes(BytesOp::StoreU128) => (vec![Ty::Bytes, Ty::Nat, prim(Scalar::U128)], Ty::Unit),
            Bytes(BytesOp::LoadU128At) => (vec![Ty::Bytes, i64t], prim(Scalar::U128)),
            Bytes(BytesOp::StoreU128At) => (vec![Ty::Bytes, i64t, prim(Scalar::U128)], Ty::Unit),
            Bytes(BytesOp::Copy) => {
                (vec![Ty::Bytes, Ty::Bytes, Ty::Nat, Ty::Nat, Ty::Nat], Ty::Unit)
            }
            Bytes(BytesOp::Data) => (vec![Ty::Bytes], i64t),
            Bytes(BytesOp::Compare) => (vec![Ty::Bytes, Ty::Bytes], i64t),
            Bytes(BytesOp::Eq) => (vec![Ty::Bytes, Ty::Bytes], Ty::Bool),
            Bytes(BytesOp::Grow) => {
                let us = prim(Scalar::Usize);
                (vec![Ty::Bytes, us.clone(), us], Ty::Bytes)
            }
            Bytes(BytesOp::NewAligned) => {
                let us = prim(Scalar::Usize);
                (vec![us.clone(), us], Ty::Bytes)
            }
            Bytes(BytesOp::TryNew) => (vec![prim(Scalar::Usize)], opt(Ty::Bytes)),
            Bytes(BytesOp::TryNewAligned) => {
                let us = prim(Scalar::Usize);
                (vec![us.clone(), us], opt(Ty::Bytes))
            }
            Sym(SymOp::Intern) => (vec![Ty::Bytes], Ty::Sym),
            Sym(SymOp::Name) => (vec![Ty::Sym], Ty::Bytes),
            Sym(SymOp::Eq) => (vec![Ty::Sym, Ty::Sym], Ty::Bool),
            Sym(SymOp::Cmp) => (vec![Ty::Sym, Ty::Sym], i64t),
            Text(TextOp::Sha256) => (vec![Ty::Bytes], Ty::Bytes),
            Text(TextOp::F64ToDecimal) => (vec![prim(Scalar::F64)], Ty::Bytes),
            Text(TextOp::F64FromDecimal) => (vec![Ty::Bytes], prim(Scalar::F64)),
            Platform(PlatformOp::RandomBytes) => (vec![Ty::Nat], Ty::Bytes),
            Platform(PlatformOp::FsMkdir | PlatformOp::FsRemove) => {
                (vec![Ty::Bytes, Ty::Bool], i64t)
            }
            Platform(PlatformOp::FsTempDir) => (vec![Ty::Unit], Ty::Bytes),
            Platform(PlatformOp::EnvGet | PlatformOp::FsReadlink | PlatformOp::FsCanonicalize) => {
                (vec![Ty::Bytes], res(Ty::Bytes))
            }
            Platform(PlatformOp::EnvSet | PlatformOp::FsSymlink) => {
                (vec![Ty::Bytes, Ty::Bytes], res(Ty::Unit))
            }
            Platform(PlatformOp::EnvUnset | PlatformOp::FsChdir) => {
                (vec![Ty::Bytes], res(Ty::Unit))
            }
            Platform(PlatformOp::EnvList | PlatformOp::FsGetwd) => {
                (vec![Ty::Unit], res(Ty::Bytes))
            }
            Platform(PlatformOp::FsOpen) => {
                (vec![Ty::Bytes, i64t.clone(), i64t.clone()], res(i64t.clone()))
            }
            Platform(PlatformOp::FsFileRead) => (vec![i64t.clone(), Ty::Nat], res(Ty::Bytes)),
            Platform(PlatformOp::FsFileWrite) => (vec![i64t.clone(), Ty::Bytes], res(Ty::Nat)),
            Platform(PlatformOp::FsFileSeek) => {
                (vec![i64t.clone(), i64t.clone(), i64t.clone()], res(i64t.clone()))
            }
            Platform(PlatformOp::FsFileReadAt) => {
                (vec![i64t.clone(), i64t.clone(), Ty::Nat], res(Ty::Bytes))
            }
            Platform(PlatformOp::FsFileFlush | PlatformOp::FsFileClose) => {
                (vec![i64t.clone()], res(Ty::Unit))
            }
            Platform(PlatformOp::FsFileTruncate) => {
                (vec![i64t.clone(), i64t.clone()], res(Ty::Unit))
            }
            Platform(PlatformOp::FsStatExt) => (vec![Ty::Bytes, Ty::Bool], res(Ty::Bytes)),
            Platform(PlatformOp::FsChmod) => (vec![Ty::Bytes, i64t.clone()], res(Ty::Unit)),
            Platform(PlatformOp::MapPackageBytes) => (vec![i64t.clone(), i64t.clone()], res(Ty::Bytes)),
            Platform(PlatformOp::PackageText) => (
                vec![Ty::Bytes, i64t.clone(), i64t.clone()],
                res(Ty::Adt(crate::known::STRING.into(), vec![])),
            ),
            Platform(PlatformOp::PackageOffset) => (vec![Ty::Nat], i64t),
            Platform(PlatformOp::QueryExhausted) => (
                vec![Ty::Unit],
                Ty::Adt(crate::known::LIST.into(), vec![Ty::Param("a".into())]),
            ),
            Platform(PlatformOp::SignalSend) => (vec![i64t.clone(), i64t.clone()], i64t),
            Platform(
                PlatformOp::ArenaNew
                    | PlatformOp::ArenaLeave
                    | PlatformOp::ArenaEnterPhase
                    | PlatformOp::ArenaExitPhase,
            ) => (vec![i64t.clone()], i64t),
            Platform(PlatformOp::ArenaEscapeRun) => {
                let e = Ty::Param("e".into());
                let a = Ty::Param("a".into());
                let r = Ty::Param("r".into());
                (
                    vec![
                        i64t.clone(),
                        Ty::fun(i64t, a.clone()),
                        Ty::fun(a, r.clone()),
                        Ty::fun(e, r.clone()),
                        Ty::fun(Ty::Unit, r.clone()),
                    ],
                    r,
                )
            }
            Platform(PlatformOp::ArenaEscapeAbort) => {
                let e = Ty::Param("e".into());
                let a = Ty::Param("a".into());
                (vec![i64t, e], a)
            }
            Platform(PlatformOp::BytesEnsureUnique) => (vec![Ty::Bytes], Ty::Bytes),
            Net(NetOp::TcpConnect | NetOp::TcpListen | NetOp::UdpBind) => {
                (vec![Ty::Bytes, i64t.clone()], res(i64t.clone()))
            }
            Net(NetOp::TcpConnectUntil) => {
                (vec![Ty::Bytes, i64t.clone(), i64t.clone(), i64t.clone()], res(i64t.clone()))
            }
            Net(NetOp::TcpConnectTimeout) => {
                (vec![Ty::Bytes, i64t.clone(), i64t.clone()], res(i64t.clone()))
            }
            Net(NetOp::SetReadTimeout | NetOp::SetWriteTimeout) => {
                (vec![i64t.clone(), i64t.clone()], res(Ty::Unit))
            }
            Net(NetOp::TcpAccept) => (vec![i64t.clone()], res(i64t.clone())),
            Net(NetOp::ListenerAddr | NetOp::UdpAddr) => (vec![i64t.clone()], res(Ty::Bytes)),
            Net(NetOp::ListenerClose | NetOp::Close | NetOp::UdpClose) => {
                (vec![i64t.clone()], res(Ty::Unit))
            }
            Net(NetOp::UdpSend) => (vec![Ty::Bytes, i64t.clone(), Ty::Bytes], res(Ty::Nat)),
            Net(NetOp::UdpRecvFrom | NetOp::Read) => (vec![i64t.clone(), Ty::Nat], res(Ty::Bytes)),
            Net(NetOp::ReadUntil) => {
                (vec![i64t.clone(), Ty::Nat, i64t.clone(), i64t.clone()], res(Ty::Bytes))
            }
            Net(NetOp::UdpSendTo) => (
                vec![i64t.clone(), Ty::Bytes, i64t.clone(), Ty::Bytes],
                res(Ty::Nat),
            ),
            Net(NetOp::UnixConnect | NetOp::UnixListen) => (vec![Ty::Bytes], res(i64t.clone())),
            Net(NetOp::UnixDgramSend) => (vec![Ty::Bytes, Ty::Bytes], res(Ty::Nat)),
            Net(NetOp::Write) => (vec![i64t.clone(), Ty::Bytes], res(Ty::Nat)),
            Net(NetOp::WriteUntil) => (vec![i64t.clone(), Ty::Bytes, i64t.clone(), i64t.clone()], res(Ty::Nat)),
            Net(NetOp::Resolve) => (vec![Ty::Bytes, i64t.clone()], res(Ty::Bytes)),
            Proc(ProcOp::ArgCount) => (vec![Ty::Unit], Ty::Nat),
            Proc(ProcOp::Arg) => (vec![Ty::Nat], Ty::Bytes),
            Proc(ProcOp::Spawn) => (
                vec![Ty::Bytes, Ty::Bytes, Ty::Bytes, Ty::Bytes],
                res(i64t.clone()),
            ),
            Proc(ProcOp::WriteStdin) => (vec![i64t.clone(), Ty::Bytes], res(Ty::Nat)),
            Proc(ProcOp::CloseStdin) => (vec![i64t.clone()], res(Ty::Unit)),
            Proc(ProcOp::Read) => (vec![i64t.clone(), i64t.clone(), Ty::Nat], res(Ty::Bytes)),
            Proc(ProcOp::Wait) => (vec![i64t.clone()], res(Ty::Nat)),
            Proc(ProcOp::Close) => (vec![i64t.clone()], res(Ty::Unit)),
            Proc(ProcOp::Pid) => (vec![i64t.clone()], res(i64t.clone())),
            Proc(ProcOp::Kill) => (vec![i64t.clone(), i64t.clone()], res(Ty::Unit)),
            // The pseudo-terminal units follow the same boundary
            // convention: `Result` over the raw word. The open takes a
            // `Unit` argument so its declared arity matches the prelude's
            // `Unit -> Result ...` spelling (as `fsTempDir` does).
            Pty(PtyOp::Open) => (vec![Ty::Unit], res(i64t.clone())),
            Pty(PtyOp::Spawn) => (
                vec![i64t.clone(), Ty::Bytes, Ty::Bytes, Ty::Bytes, Ty::Bytes],
                res(i64t.clone()),
            ),
            Pty(PtyOp::Read) => (vec![i64t.clone(), Ty::Nat], res(Ty::Bytes)),
            Pty(PtyOp::Write) => (vec![i64t.clone(), Ty::Bytes], res(Ty::Nat)),
            Pty(PtyOp::Wait) => (vec![i64t.clone()], res(Ty::Nat)),
            Pty(PtyOp::Close) => (vec![i64t.clone()], res(Ty::Unit)),
            Pty(PtyOp::Resize) => (vec![i64t.clone(), Ty::Nat, Ty::Nat], res(Ty::Unit)),
            EqBool | NeBool | AndBool | OrBool => (vec![Ty::Bool, Ty::Bool], Ty::Bool),
            NotBool => (vec![Ty::Bool], Ty::Bool),
            Delay | Force | ApplyErased | Eval => {
                unreachable!("deferral and code-generation forms are builtin, not foreign imports")
            }
            Bound { ty, .. } => (vec![], prim(ty)),
            Arith { ty, mode, .. } => {
                let res = if mode == ArithMode::Checked { opt(prim(ty)) } else { prim(ty) };
                (vec![prim(ty), prim(ty)], res)
            }
            Neg { ty, mode } => {
                let res = if mode == ArithMode::Checked { opt(prim(ty)) } else { prim(ty) };
                (vec![prim(ty)], res)
            }
            CheckedDiv { ty } | CheckedRem { ty } => {
                (vec![prim(ty), prim(ty)], opt(prim(ty)))
            }
            Div { ty } | Rem { ty } => (vec![prim(ty), prim(ty)], prim(ty)),
            Shift { ty, checked, .. } => {
                let res = if checked { opt(prim(ty)) } else { prim(ty) };
                (vec![prim(ty), u32t], res)
            }
            Rotate { ty, .. } => (vec![prim(ty), u32t], prim(ty)),
            Bit { ty, .. } => (vec![prim(ty), prim(ty)], prim(ty)),
            BitNot { ty } => (vec![prim(ty)], prim(ty)),
            BitScan { ty, op } => {
                let res = if op.returns_self() { prim(ty) } else { u32t };
                (vec![prim(ty)], res)
            }
            Cmp { ty, .. } => (vec![prim(ty), prim(ty)], Ty::Bool),
            WordCmp { .. } => (vec![prim(Scalar::I64), prim(Scalar::I64)], Ty::Bool),
            WordOp { op: crate::core::WordOp::NanCanon } => (vec![prim(Scalar::I64)], prim(Scalar::I64)),
            WordOp { .. } => (vec![prim(Scalar::I64), prim(Scalar::I64)], prim(Scalar::I64)),
            CharToU32 => (vec![prim(Scalar::Char)], u32t),
            U32ToChar => (vec![u32t], opt(prim(Scalar::Char))),
            Conc(_) => unreachable!("concurrency and runtime I/O builtins are not foreign imports"),
            Par { op: ParOp::Workers, .. } => (vec![Ty::Nat], Ty::Unit),
            Par { .. } => unreachable!("the parallel callback builtins are not foreign imports"),
            Ev { .. } => unreachable!("evidence-passing effect primitives are not foreign imports"),
            ViewProxyNew { .. } | ViewProxyIs | ViewProxyCarrier { .. } => {
                unreachable!("view proxy primitives are not foreign imports")
            }
            HeapCtorIn { .. } | HeapPromoteIn { .. } => {
                unreachable!("heap placement primitives are not foreign imports")
            }
            Conv { from, to, mode } => {
                let res = if mode == ConvMode::Checked { opt(prim(to)) } else { prim(to) };
                (vec![prim(from)], res)
            }
        }
    }
}

/// The conversion name for one ordered pair: `u8ToI32` in the total family,
/// `checkedU8ToI32`, `saturatingU8ToI32` and `wrappingU8ToI32` otherwise.
fn conv_name(from: Scalar, to: Scalar, mode: ConvMode) -> String {
    if mode == ConvMode::Total {
        format!("{}To{}", from.lower_name(), to.name())
    } else {
        format!("{}{}To{}", mode.name(), from.name(), to.name())
    }
}

/// Is this conversion family defined for the pair (section 7)?
fn conv_valid(from: Scalar, to: Scalar, mode: ConvMode) -> bool {
    if from == Scalar::Char || to == Scalar::Char {
        // `charToU32` and `u32ToChar` are their own names.
        return false;
    }
    match mode {
        ConvMode::Total => {
            if from.is_float() || to.is_float() {
                // Integer-to-float and float-to-float are total with IEEE
                // rounding; float-to-integer is never total.
                !(from.is_float() && to.is_int_like())
            } else {
                from.fits(to)
            }
        }
        ConvMode::Checked | ConvMode::Saturating => {
            // Float-to-int and int-to-int only; int-to-float is total.
            (from.is_int_like() && to.is_int_like()) || (from.is_float() && to.is_int_like())
        }
        ConvMode::Wrapping => from.is_int_like() && to.is_int_like(),
    }
}

/// `u8ToI32`, `checkedU64ToI32`, ... (checked and saturating spell the
/// source capitalized, the total family lowercase).
fn parse_conv(name: &str) -> Option<PrimOp> {
    let (mode, rest) = match name.strip_prefix("checked") {
        Some(r) => (ConvMode::Checked, r),
        None => match name.strip_prefix("saturating") {
            Some(r) => (ConvMode::Saturating, r),
            None => match name.strip_prefix("wrapping") {
                Some(r) => (ConvMode::Wrapping, r),
                None => (ConvMode::Total, name),
            },
        },
    };
    // Split at each `To`; both sides must name types. The source is
    // capitalized in the prefixed families and lowercase in the total one.
    for (i, _) in rest.match_indices("To") {
        let src = &rest[..i];
        let dst = &rest[i + 2..];
        let from = if mode == ConvMode::Total {
            Scalar::ALL.iter().copied().find(|s| s.lower_name() == src)?
        } else {
            Scalar::parse(src)?
        };
        let to = Scalar::parse(dst)?;
        if !conv_valid(from, to, mode) {
            return None;
        }
        return Some(PrimOp::Conv { from, to, mode });
    }
    None
}

/// `<op><Type>` names: `wrappingAddU32`, `checkedShlI64`, `feqF64`, ...
fn parse_typed_op(name: &str) -> Option<PrimOp> {
    // Longest type suffix wins so `checkedShlU16` splits `Shl`/`U16`.
    let mut suffixes: Vec<(&str, Scalar)> =
        Scalar::ALL.iter().map(|s| (s.name(), *s)).collect();
    suffixes.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    for (suffix, ty) in suffixes {
        let Some(head) = name.strip_suffix(suffix) else {
            continue;
        };
        if let Some(op) = typed_op_from_head(head, ty) {
            return Some(op);
        }
    }
    None
}

fn typed_op_from_head(head: &str, ty: Scalar) -> Option<PrimOp> {
    use PrimOp::*;
    // Integer arithmetic families (section 4).
    for mode in [ArithMode::Checked, ArithMode::Wrapping, ArithMode::Saturating] {
        for op in [ArithOp::Add, ArithOp::Sub, ArithOp::Mul] {
            if head == format!("{}{}", mode.name(), op.name()) {
                if !ty.is_int_like() {
                    return None;
                }
                return Some(Arith { ty, op, mode });
            }
        }
        if head == format!("{}Neg", mode.name()) {
            if !ty.is_int_like() {
                return None;
            }
            return Some(Neg { ty, mode });
        }
    }
    if head == "checkedDiv" && ty.is_int_like() {
        return Some(CheckedDiv { ty });
    }
    if head == "checkedRem" && ty.is_int_like() {
        return Some(CheckedRem { ty });
    }
    if head == "div" && ty.is_int_like() && !ty.is_signed() {
        return Some(Div { ty });
    }
    if head == "rem" && ty.is_int_like() && !ty.is_signed() {
        return Some(Rem { ty });
    }
    for (h, op, checked) in [
        ("checkedShl", ShiftOp::Shl, true),
        ("checkedShr", ShiftOp::Shr, true),
        ("wrappingShl", ShiftOp::Shl, false),
        ("wrappingShr", ShiftOp::Shr, false),
    ] {
        if head == h && ty.is_int_like() {
            return Some(Shift { ty, op, checked });
        }
    }
    if head == "rotateLeft" && ty.is_int_like() {
        return Some(Rotate { ty, right: false });
    }
    if head == "rotateRight" && ty.is_int_like() {
        return Some(Rotate { ty, right: true });
    }
    for (h, op) in [("bitAnd", BitOp::And), ("bitOr", BitOp::Or), ("bitXor", BitOp::Xor)] {
        if head == h && ty.is_int_like() {
            return Some(Bit { ty, op });
        }
    }
    if head == "bitNot" && ty.is_int_like() {
        return Some(BitNot { ty });
    }
    for (h, op) in [
        ("countOnes", BitScanOp::CountOnes),
        ("leadingZeros", BitScanOp::LeadingZeros),
        ("trailingZeros", BitScanOp::TrailingZeros),
        ("reverseBits", BitScanOp::ReverseBits),
        ("swapBytes", BitScanOp::SwapBytes),
    ] {
        if head == h && ty.is_int_like() {
            return Some(BitScan { ty, op });
        }
    }
    if head == "minBound" && ty.is_int_like() {
        return Some(Bound { ty, max: false });
    }
    if head == "maxBound" && ty.is_int_like() {
        return Some(Bound { ty, max: true });
    }
    // Integer and Char comparisons (sections 6 and 8).
    if let Some(op) = CmpOp::parse(head) {
        if ty.is_int_like() || ty == Scalar::Char {
            return Some(Cmp { ty, op });
        }
    }
    None
}

#[derive(Clone, Debug)]
pub enum CPat {
    /// Bind the scrutinee word.
    Var(LocalId, Class),
    Wild,
    /// Zero-arity constructor; `tag` selects the branch. `classes` is
    /// parallel to `fields` (each field binder's class, resolved against
    /// the scrutinee's type); it is empty only before lowering.
    Con { tag: usize, fields: CompactVec<LocalId>, classes: CompactVec<Class> },
}

impl CPat {
    /// A constructor pattern whose field classes lowering fills in.
    pub fn con(tag: usize, fields: Vec<LocalId>) -> CPat {
        CPat::Con { tag, fields: fields.into(), classes: CompactVec::new() }
    }
}

/// One branch of a two-way decision point (`if`, a guard test, a
/// compiled comparison) with its optional weight beside it (attribute
/// annotations specification section 2.1: a weight is a property of the
/// alternative itself, never a parallel list on the decision node).
/// Inner storage of [`CBranch`], boxed so `CBranch<B>` is 8 bytes and
/// `Core::If` stays within the 32-byte payload budget (`sizeof(Core) == 40`).
#[derive(Clone, Debug)]
pub struct CBranchInner<B> {
    pub weight: Option<u32>,
    pub body: Box<B>,
}

#[derive(Clone, Debug)]
pub struct CBranch<B>(pub Box<CBranchInner<B>>);

impl<B> std::ops::Deref for CBranch<B> {
    type Target = CBranchInner<B>;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<B> std::ops::DerefMut for CBranch<B> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Boxed payload for [`Core::Release`] so `sizeof(Core)` stays at 40 bytes.
#[derive(crate::StackClone, Debug)]
pub struct CoreRelease {
    pub block: LocalId,
    pub moved: CompactVec<(LocalId, Class)>,
    pub rest: CompactVec<(LocalId, Class)>,
    pub token: Option<LocalId>,
    pub body: Box<Core>,
}

/// One alternative of a `case` decision point, weight beside it (same
/// rule as [`CBranch`]).
#[derive(Clone, Debug)]
pub struct CAlt<B> {
    pub pat: CPat,
    pub weight: Option<u32>,
    pub body: Box<B>,
}

impl<B> CBranch<B> {
    /// An unweighted branch.
    #[crate::grows_stack]
    pub fn new(body: B) -> Self {
        CBranch(Box::new(CBranchInner { weight: None, body: Box::new(body) }))
    }

    /// A weighted branch (weight is `Some` exactly when the decision
    /// point is fully annotated).
    pub fn weighted(weight: Option<u32>, body: B) -> Self {
        CBranch(Box::new(CBranchInner { weight, body: Box::new(body) }))
    }
}

impl<B> CAlt<B> {
    /// An unweighted alternative.
    #[crate::grows_stack]
    pub fn new(pat: CPat, body: B) -> Self {
        CAlt { pat, weight: None, body: Box::new(body) }
    }

    /// A weighted alternative (weight is `Some` exactly when the
    /// decision point is fully annotated).
    pub fn weighted(pat: CPat, weight: Option<u32>, body: B) -> Self {
        CAlt { pat, weight, body: Box::new(body) }
    }
}

#[derive(crate::StackClone, Debug)]
pub enum Core {
    /// Raw `i64` word constant (machine scalar values and words).
    Int(i64),
    /// A wide scalar constant (`I128`/`U128`, `design/wide-scalars.md`):
    /// the value's 128-bit two's complement bit pattern. Its class is
    /// `Wide`; code generation emits it as an `i128` operand.
    Wide(Box<u128>),
    /// Mathematical `Nat`/`Int` constant, carried as a decimal digit
    /// string with an optional leading `-` (`nat` selects the `Nat`
    /// runtime). Code generation folds a value in the runtime's immediate
    /// range to its constant word. Larger native literals share a
    /// runtime-owned immutable box per site.
    ConstBig { nat: bool, digits: String },
    /// Constant `Bytes` (the compile-time fold of a collection literal
    /// and the file converters' `txt`/`bytes` payloads). Code generation
    /// emits the contents as a private constant and materialises a fresh
    /// buffer through `cinch_bytes_from_data` (the P14 constant-emission
    /// path).
    ConstBytes(Vec<u8>),
    /// The runtime `String` constant (a string literal's value): a
    /// shared read-only data-section object over the D89
    /// representation, `ctor`'s block wrapping a constant buffer.
    /// `String` is immutable, so the shared object is
    /// semantics-transparent: code generation emits one private
    /// constant (the block header and the bytes) that every evaluation
    /// references directly (no construction, no allocation). `ctor` is
    /// the representation constructor's unit (`Data.String`'s
    /// `StrBuf`).
    ConstString { ctor: GlobalId, bytes: Vec<u8> },
    /// Constant `Symbol`: the interned name of a tick literal (primitive
    /// types specification section 9). Code generation emits the name as
    /// a private constant and materialises the cell through
    /// `cinch_sym_intern` (the P14 constant-emission path); the runtime
    /// table is keyed by name, so `intern` of an equal name resolves to
    /// this same cell.
    ConstSym(String),
    Bool(bool),
    Unit,
    /// Local binder (value or dictionary binder).
    Var(LocalId),
    /// A splice-hole position inside a quotation's retained body: the
    /// value is the quote block captured at hole `idx`, evaluated where
    /// the position expects the spliced code's value (supercompilation
    /// and JIT specification section 7).
    SpliceVal(usize),
    /// Top-level function used as a value (behaves as its closure), with
    /// the class vector of its instantiation (empty for a monomorphic
    /// unit; in the enclosing unit's parameter space before the
    /// collector, concrete after it).
    Global(GlobalId, Vec<Class>),
    /// Constructor function used as a value, with the class vector of its
    /// data type's parameters at this use (field classes follow from the
    /// constructor unit's [`UnitRepr::fields`]).
    Ctor(GlobalId, Vec<Class>),
    /// Primitive function used as a value.
    Prim(PrimOp),
    /// A real foreign import used as a value: the synthesized wrapper
    /// unit's name (foreign function interface specification section 2).
    /// Like `Prim`, it is opaque to the optimizer.
    Foreign(String),
    /// Method selection from a dictionary value. The site names the class
    /// and the method's own type parameters' classes; the collector maps
    /// the index to the dictionary slot of that vector and clears it.
    /// The last field is the selected method value's class: the
    /// selection hands out an owned reference, counted by it.
    DictProj(Box<Core>, usize, Option<Box<MethodSite>>, Class),
    /// Record field projection: load the field from the record block
    /// (uniform-word slot, or the recorded offset for boundary layouts).
    Proj(Box<Core>, Box<ProjField>),
    /// Borrowed identity test on a `KIND_CLOSURE` block: returns `Bool` (`Raw`
    /// `0`/`1`) true iff word 0 equals `ptrtoint(ptr @"<fn_id>.app")` and word 2
    /// (`filled_words`) equals `env_len`. Used by lambda-set devirtualization
    /// (`crate::lambda_set`) to dispatch a closed set of closures stored in data
    /// structures without indirect `@__apply`.
    ClosureIs {
        closure: Box<Core>,
        fn_id: GlobalId,
        env_len: usize,
        check_env_len: bool,
    },
    /// Borrowed projection of captured word `index` (block word `3 + index`)
    /// from a `KIND_CLOSURE` block, duplicating it by `class` to return an owned
    /// value unless `borrowed` is set (when passed directly to a borrowed
    /// callee parameter while the closure stays live). Same ownership contract
    /// as `DictProj` and `Proj`.
    ClosureEnv {
        closure: Box<Core>,
        index: usize,
        class: Class,
        borrowed: bool,
    },
    /// Instance dictionary construction: call the instance's `mk` unit,
    /// with the class vector of the instance's own type parameters.
    InstDict(GlobalId, CompactVec<Core>, CompactVec<Class>),
    /// Curried application spine with at least one argument.
    App(Box<Core>, Vec<Core>),
    /// Hoisted lambda: create a closure over `env` for function `fn_id`,
    /// whose parameters are `env` followed by the lambda's own parameter(s).
    /// `classes` is the hoisted unit's instantiation vector: the
    /// enclosing definition's identity vector at lowering, substituted
    /// when unfolding copies the closure into another unit.
    Lam { fn_id: GlobalId, env: CompactVec<Core>, classes: CompactVec<Class> },
    /// `let`, with the binder's class.
    Let(LocalId, Class, Box<Core>, Box<Core>),
    /// A join point: `body` is the join's code, reached only by a `Jump` of
    /// the same `id` from inside `rest`, and `rest` is the continuation the
    /// join is in scope for. This is GHC's
    /// `let join j = \params -> body in rest`, in one node.
    ///
    /// Invariants, checked by the Core text verifier:
    ///
    /// - `id` is unique within the unit, and a `Jump` targets exactly one
    ///   enclosing `Join` of its id. A join is lexically scoped: an
    ///   enclosing `Join` of the same id is the only target, so a jump
    ///   outside every such `Join` has no meaning and is a bug.
    /// - A jump sits in tail position of the target join's body: nothing
    ///   runs after it on its path, and its argument values are the jump's
    ///   result. `Let`, `Dup`, `Drop`, `Release`, an `If` branch, a `Case`
    ///   alternative body and a `Join` body preserve tail position; an
    ///   argument, a scrutinee, a stored value and an application's head
    ///   are not tail positions.
    /// - A jump never crosses a lambda or a quotation's retained body: both
    ///   are separate code units, so their frames are gone by the time the
    ///   jump would run. `rest` and `body` of a `Join` are in the same code
    ///   unit, so a jump from a nested join's body to an outer join is
    ///   legal when it is in tail position.
    /// - `params` are owned exactly as function parameters are: every
    ///   `Jump` hands over one owned reference per parameter, and the join's
    ///   body consumes each parameter exactly once on every path (or drops
    ///   it). `crate::rc` inserts those operations; the jump's arguments are
    ///   owned uses.
    ///
    /// Code generation turns a join into a basic block and a jump into a
    /// branch to it: no closure, no frame, no call.
    Join {
        id: JoinId,
        params: CompactVec<(LocalId, Class)>,
        body: Box<Core>,
        rest: Box<Core>,
    },
    /// Leave the enclosing join `id` with `args`, one per parameter. Only in
    /// tail position of that join's body (see [`Core::Join`]); the values
    /// are the join's result.
    Jump { id: JoinId, args: Vec<Core> },
    /// A two-way decision point: the condition and its two weighted
    /// branches (attribute annotations specification section 2.1).
    If(Box<Core>, CBranch<Core>, CBranch<Core>),
    /// Case on a boxed ADT value; the alternatives carry their weights
    /// beside them (attribute annotations specification section 2.1).
    /// `default` is the fall-through for the single wildcard or variable
    /// alternative, if any.
    Case {
        scrut: Box<Core>,
        alts: Vec<CAlt<Core>>,
    },
    /// Demand a memo cell: run its state machine (lazy allocation is
    /// `LazyAlloc` + `LazyInit`; see the laziness and reclamation
    /// specification). The class is the cached value's: the cell keeps
    /// its own reference and the demand hands out another.
    Demand(Box<Core>, Class),
    /// Allocate an empty memo cell: `{ state; thunk; value }`.
    LazyAlloc,
    /// Store a thunk closure into a memo cell.
    LazyInit(LocalId, Box<Core>),
    /// Allocate an empty one-word fixpoint box: the knot for a recursive
    /// `letrec` value whose uses sit under thunks (surface grammar local
    /// amendments section 9). It starts empty: reading it before the
    /// value is stored faults through the black-hole rule.
    BoxAlloc,
    /// Evaluate `value`, store it into the box bound to `box_l`, and
    /// return it. The class is the value's: the box keeps one reference
    /// and the result is another.
    BoxInit(LocalId, Box<Core>, Class),
    /// Read a fixpoint box at use time, handing out an owned reference
    /// to its value (of the class given).
    BoxGet(Box<Core>, Class),
    /// Clear a scoped knot and drop its payload using this class.
    BoxClear(Box<Core>, Class),
    /// Write through a `Mut` borrow: evaluate `val`, store it into the
    /// mutable cell the exclusive borrow `local` names, and yield `Unit`.
    /// The binder carries the shared cell word. The payload class controls
    /// releasing its old contents, independently of the cell's ownership.
    RefSet(LocalId, Box<Core>, Class),
    /// The runtime fault path: exit 70 through `__cinch_blackhole`,
    /// reached when a match falls through with pattern coverage unprovable.
    Fault,
    /// Stack-allocate a 6-word (48-byte) `EvEntry` slot for an evidence-passing
    /// effect handler and return its address as a raw `i64`.
    EvAllocEntry,
    /// Cooperative abort return: drop all owned locals (inserted by `rc.rs`)
    /// and return a zero sentinel of the enclosing function's LLVM return type.
    Bubble,
    /// Zero sentinel word of the given class (used for early-exit inside an
    /// evidence-passing `handle` body).
    Zero(Class),
    /// Reference counting (design/reclamation.md section 4, inserted by
    /// `crate::rc` after specialization): add one reference to the
    /// binder's word (counted by its class), then evaluate the body.
    Dup(LocalId, Class, Box<Core>),
    /// Release one reference to the binder's word (counted by its
    /// class), then evaluate the body. The binder is not used again on
    /// this path unless a `Dup` of it preceded.
    Drop(LocalId, Class, Box<Core>),
    /// Drop specialisation of a `case` alternative (inserted by `crate::rc`,
    /// design/reclamation.md section 4): the alternative keeps the pattern
    /// fields `moved` and no longer needs its scrutinee `block`. Afterwards
    /// each moved field owns one reference and `block` has given up its
    /// own, then the body runs. When this was the block's only reference
    /// (a thread-local count of one), the moved fields take over the
    /// block's references, the other counted fields (`rest`) are dropped
    /// and the block is freed without visiting its fields; otherwise each
    /// moved field is dupped and the block dropped, which is exactly
    /// `Dup` of every moved field followed by `Drop` of the block.
    ///
    /// `token` makes the same node Lean's `reset`: the local it names (a
    /// `Raw` word, so no count operation sees it) is bound to the block's
    /// own word on the unique path, where the block is kept instead of
    /// freed, and to 0 otherwise. The body then holds one `Reuse` of that
    /// token, which writes a new constructor into the cell.
    Release(Box<CoreRelease>),
    /// Reuse a dying constructor's cell for a new constructor (Lean 4's
    /// `reuse`, `src/Lean/Compiler/IR/ResetReuse.lean`; the same construct
    /// as Idris 2's RefC drop-and-reuse): allocate `ctor` from `args`, in
    /// the cell `token` names when it is one, and in a fresh block when it
    /// is 0 (the `Release` that bound the token found the block shared).
    ///
    /// The cell is kept alive by the `Release` that bound the token, so
    /// only that pairing is legal: the token is never counted, never
    /// stored, and is read exactly once by the `Reuse` the same `Release`
    /// guards. Every payload word of the cell is written, which is why the
    /// reused constructor has exactly the dying block's payload word
    /// count; the block's header keeps its count of one and its kind and
    /// takes the new constructor's layout, so a later drop sees the
    /// constructor that is actually there.
    ///
    /// `already_set` lists the payload words the kept cell already holds:
    /// the index `i` is present when `args[i]` is payload word `i` of the
    /// dying block (a pattern binder of the arm, or a projection of the
    /// block at slot `i`). On the reused path those stores are skipped,
    /// because the cell holds exactly that word; a fresh block writes
    /// every word. This is Lean's `partitionSelfSets`
    /// (`src/Lean/Compiler/LCNF/ExpandResetReuse.lean`), and the list is
    /// sorted and deduplicated.
    Reuse { token: LocalId, ctor: GlobalId, args: CompactVec<Core>, already_set: CompactVec<u32> },
    /// A typed quotation template under construction (staging): the
    /// template carrying `SpliceHole` placeholders plus the elaborated
    /// splice expressions, evaluated when the quote is constructed
    /// (modules specification section 7). `body` is the retained
    /// elaboration of the template in closed runtime-side scope: the
    /// reified program `eval` runs (supercompilation and JIT
    /// specification section 7); it is `None` for quotes consumed at
    /// compile time only.
    Quote {
        template: Box<crate::ast::Term>,
        holes: CompactVec<Core>,
        body: Option<Box<Core>>,
    },
    /// A `quoteDecls` template under construction (modules specification
    /// section 8: generated declarations are checked under ordinary
    /// rules). `name_holes` marks the holes that fill declaration name
    /// slots (D46 name splices).
    DeclsQuote {
        template: CompactVec<crate::ast::Decl>,
        holes: CompactVec<Core>,
        name_holes: CompactVec<usize>,
    },
    /// A macro argument's raw token tree: a `Syntax` value.
    SyntaxLit(Vec<crate::lexer::Token>, crate::syntax::SyntaxScope),
    /// A compile-time string constant (`String` values).
    StrLit(String),
}

/// The builtin compile-time capability API (modules specification section
/// 10): values of these operations live only at compile time, and the
/// interpreter performs their I/O under explicit capability arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageOp {
    /// `Stage.snapshot name k`: supply the root capability for a named
    /// input snapshot and record the reads performed under it.
    Snapshot,
    /// `Stage.withReadFiles io k`: refine `io` to a file-read capability.
    WithReadFiles,
    /// `Stage.withWriteFiles io k`: refine `io` to a file-write capability.
    WithWriteFiles,
    /// `Stage.withProcess io k`: refine `io` to a subprocess capability.
    WithProcess,
    /// `Stage.readFile cap path`.
    ReadFile,
    /// `Stage.writeFile cap path contents`.
    WriteFile,
    /// `Stage.run cap tool args`: run a subprocess, capturing stdout.
    Run,
    /// `Stage.secret name`: a credential reference; its value never enters
    /// generated source, logs, or snapshots.
    Secret,
    /// `Stage.withDatabase io cfg op k`: run the schema introspection
    /// tool over the subprocess capability (modules specification
    /// section 10's delegation, decision D45) and hand the raw
    /// introspection result to the continuation (section 11).
    WithDatabase,
    /// `ReadSchema`: the schema-read operation token.
    ReadSchema,
    /// `introspectConsistently db`: interpret and consistency-check a raw
    /// introspection result into a schema snapshot (section 11).
    Introspect,
    /// `CodecGenerator.derive snapshot`: generate codec declarations
    /// from a schema snapshot (section 11).
    CodecDerive,
    /// `Stage.emit decls`: append declarations to the generator's output.
    Emit,
    /// `Stage.quoteNat n`: approved constant transport (modules
    /// specification section 9): a `Nat` becomes generated code.
    QuoteNat,
    /// `Stage.quoteInt n`: approved constant transport.
    QuoteInt,
    /// `Stage.quoteBool b`: approved constant transport.
    QuoteBool,
    /// `Stage.quoteString s`: approved constant transport; the string
    /// becomes a string literal.
    QuoteString,
    /// `Stage.quoteRef s`: code referring to the declaration the qualified
    /// symbol `s` names, resolved by identity.
    QuoteRef,
    /// `Stage.strNat s`: parse decimal digits into a `Nat`.
    StrNat,
    /// `Stage.natStr n`: render a `Nat` as decimal digits.
    NatStr,
    /// `Stage.strAppend a b`.
    StrAppend,
    /// `Stage.strLen s`.
    StrLen,
    /// `name-to-sym nm`: reify a `Name` as the interned `Symbol` of its
    /// spelling (the `Name`/`Symbol` correspondence, D123).
    NameToSym,
    /// `sym-to-name s`: reify a `Symbol` as the `Name` of its spelling.
    SymToName,
    /// Native scoped syntax construction. Bindings are opaque compile-time
    /// handles; these operations never substitute identifier strings.
    SyntaxNewBinding,
    SyntaxCapture,
    SyntaxCaptureUnder,
    SyntaxReference,
    SyntaxLetIn,
    SyntaxLambda,
    SyntaxApply,
    NameAppend,
    NamePrefix,
    SyntaxDefinition,
    SyntaxRecord,
    SyntaxRecordDeclaration,
    SyntaxRenameDeclarations,
    SyntaxEmptyDeclarations,
    SyntaxAppendDeclarations,
    SyntaxLinkDeclarations,
    SyntaxSpecializeDeclarationType,
    SyntaxItems,
    SyntaxName,
    SyntaxError,
    SyntaxReifyType,
}

impl StageOp {
    pub fn from_name(name: &str) -> Option<StageOp> {
        use StageOp::*;
        Some(match name {
            "snapshot" => Snapshot,
            "withReadFiles" => WithReadFiles,
            "withWriteFiles" => WithWriteFiles,
            "withProcess" => WithProcess,
            "readFile" => ReadFile,
            "writeFile" => WriteFile,
            "run" => Run,
            "secret" => Secret,
            "withDatabase" => WithDatabase,
            "readSchema" => ReadSchema,
            "introspectConsistently" => Introspect,
            "codecDerive" => CodecDerive,
            "emit" => Emit,
            "quoteNat" => QuoteNat,
            "quoteInt" => QuoteInt,
            "quoteBool" => QuoteBool,
            "quoteString" => QuoteString,
            "quoteRef" => QuoteRef,
            "strNat" => StrNat,
            "natStr" => NatStr,
            "strAppend" => StrAppend,
            "strLen" => StrLen,
            "name-to-sym" => NameToSym,
            "sym-to-name" => SymToName,
            "syntax-new-binding" => SyntaxNewBinding,
            "syntax-capture" => SyntaxCapture,
            "syntax-capture-under" => SyntaxCaptureUnder,
            "syntax-reference" => SyntaxReference,
            "syntax-let-in" => SyntaxLetIn,
            "syntax-lambda" => SyntaxLambda,
            "syntax-apply" => SyntaxApply,
            "name-append" => NameAppend,
            "name-prefix" => NamePrefix,
            "syntax-definition" => SyntaxDefinition,
            "syntax-record" => SyntaxRecord,
            "syntax-record-declaration" => SyntaxRecordDeclaration,
            "syntax-rename-declarations" => SyntaxRenameDeclarations,
            "syntax-error" => SyntaxError,
            "syntax-name" => SyntaxName,
            "syntax-items" => SyntaxItems,
            "syntax-link-declarations" => SyntaxLinkDeclarations,
            "syntax-specialize-declaration-type" => SyntaxSpecializeDeclarationType,
            "syntax-append-declarations" => SyntaxAppendDeclarations,
            "syntax-empty-declarations" => SyntaxEmptyDeclarations,
            "syntax-reify-type" => SyntaxReifyType,

            _ => return None,
        })
    }

    pub fn global_id(self) -> GlobalId {
        use StageOp::*;
        let n = match self {
            Snapshot => "snapshot",
            WithReadFiles => "withReadFiles",
            WithWriteFiles => "withWriteFiles",
            WithProcess => "withProcess",
            ReadFile => "readFile",
            WriteFile => "writeFile",
            Run => "run",
            Secret => "secret",
            WithDatabase => "withDatabase",
            ReadSchema => "readSchema",
            Introspect => "introspectConsistently",
            CodecDerive => "codecDerive",
            Emit => "emit",
            QuoteNat => "quoteNat",
            QuoteInt => "quoteInt",
            QuoteBool => "quoteBool",
            QuoteString => "quoteString",
            QuoteRef => "quoteRef",
            StrNat => "strNat",
            NatStr => "natStr",
            StrAppend => "strAppend",
            StrLen => "strLen",
            NameToSym => "name-to-sym",
            SymToName => "sym-to-name",
            SyntaxNewBinding => "syntax-new-binding",
            SyntaxCapture => "syntax-capture",
            SyntaxCaptureUnder => "syntax-capture-under",
            SyntaxReference => "syntax-reference",
            SyntaxLetIn => "syntax-let-in",
            SyntaxLambda => "syntax-lambda",
            SyntaxApply => "syntax-apply",
            NameAppend => "name-append",
            NamePrefix => "name-prefix",
            SyntaxDefinition => "syntax-definition",
            SyntaxRecord => "syntax-record",
            SyntaxRecordDeclaration => "syntax-record-declaration",
            SyntaxRenameDeclarations => "syntax-rename-declarations",
            SyntaxError => "syntax-error",
            SyntaxName => "syntax-name",
            SyntaxItems => "syntax-items",
            SyntaxLinkDeclarations => "syntax-link-declarations",
            SyntaxSpecializeDeclarationType => "syntax-specialize-declaration-type",
            SyntaxAppendDeclarations => "syntax-append-declarations",
            SyntaxEmptyDeclarations => "syntax-empty-declarations",
            SyntaxReifyType => "syntax-reify-type",

        };
        GlobalId::new(format!("<builtin>.Stage.{n}"))
    }
}

/// Compile-time capability tokens (modules specification section 10):
/// opaque values threaded through the `Stage` API. Capabilities determine
/// permitted targets; effects record that I/O occurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    /// The root capability a `Stage.snapshot` callback receives.
    Root,
    /// File access; `write` distinguishes the write refinement (a reader
    /// receives no write authority by default).
    File { write: bool },
    /// Subprocess execution.
    Proc,
}

/// An interpreted, consistency-checked database schema snapshot
/// (modules specification section 11): the recorded schema plus the
/// dialect, collation and snapshot assumptions the binding semantics
/// needs. Generated binding proofs are relative to this capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaData {
    /// The provider's SQL dialect where the tool reports one.
    pub dialect: String,
    /// The recorded collation assumption.
    pub collation: String,
    /// The provider's consistent-snapshot identity where supported
    /// (empty records the assumption that no such identity exists).
    pub snapshot: String,
    /// The recorded extension assumptions.
    pub extensions: Vec<String>,
    pub tables: Vec<SchemaTable>,
    /// The captured document's content hash (a build identity input).
    pub hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaTable {
    pub name: String,
    pub columns: Vec<SchemaColumn>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaColumn {
    pub name: String,
    /// `INTEGER`, `REAL`, `BOOLEAN`, or `TEXT`.
    pub ty: String,
    pub nullable: bool,
}

/// A compile-time value (staging evaluation): the value domain of the
/// interpreter that runs `stage` definitions, macros and `generate` blocks
/// during compilation. Compile-time-only types (`Code`, `Syntax`,
/// `Declarations`, `Name`, `String`, `Secret`, capabilities) never reach
/// target code.
#[derive(crate::StackClone, Debug)]
pub enum Value {
    /// Machine scalar and `Char` words.
    Word(i64),
    /// Mathematical `Nat`/`Int`, canonical decimal digits with an optional
    /// leading `-` (same form as [`Core::ConstBig`]).
    Big { nat: bool, digits: String },
    /// A `Bytes` buffer (the compile-time fold of a `Bytes` collection
    /// literal and the file converters' `txt`/`bytes` payloads;
    /// [`Core::ConstBytes`] is its target form). The buffer is shared
    /// and mutated in place, like the runtime's `Bytes` words.
    Bytes(std::rc::Rc<std::cell::RefCell<Vec<u8>>>),
    /// A shared mutable place in the compile-time evaluator.
    MutCell(std::rc::Rc<std::cell::RefCell<Value>>),
    /// An interned symbol: the name stands for the process-wide interned
    /// cell (compile-time identity is name identity: the interpreter
    /// never exposes a cell address as data).
    Sym(String),
    /// A reified name (the `Name` signature member): the spelling of a
    /// declaration, value or type name as compile-time data (a name
    /// quote, or the `sym-to-name` reification of a `Symbol`).
    Name(String),
    Bool(bool),
    Unit,
    /// Boxed ADT or record: tag plus runtime fields. `ctor` is the
    /// constructor's code generation unit (constant reification names
    /// the constructor back); the stage API's synthesized structural
    /// values leave it empty, meaning "not reifiable as a constant".
    Adt {
        ctor: String,
        tag: usize,
        fields: Vec<Value>,
    },
    /// An instance dictionary: its methods as (possibly partial) closures.
    Dict { methods: Vec<Value> },
    /// Closure over a function unit: captured environment and applied
    /// arguments so far (`arity` is the unit's parameter count).
    Clos {
        fn_id: GlobalId,
        env: Vec<Value>,
        args: Vec<Value>,
        arity: usize,
    },
    /// Constructor function value (apply to its runtime fields). `unit`
    /// is the constructor's code generation unit (constant reification
    /// names the constructed [`Value::Adt`] back).
    CtorFn {
        unit: String,
        tag: usize,
        arity: usize,
        args: Vec<Value>,
    },
    /// Primitive function value (apply to its arguments).
    PrimFn { op: PrimOp, args: Vec<Value> },
    /// A typed code value: the hygienically prepared template.
    Code(crate::ast::Term),
    /// An opaque compile-time lexical binding. Its spelling grants no source
    /// authority; references carry the native quotation binding identity.
    SyntaxBinding(crate::syntax::ScopedValue),
    /// A declaration-group value.
    Decls(Vec<crate::ast::Decl>),
    /// A token-tree value; `origin` names the module the tokens were
    /// written in (spliced syntax parses with its fixities).
    Syntax {
        tokens: Vec<crate::lexer::Token>,
        origin: String,
        scope: crate::syntax::SyntaxScope,
    },
    /// A compile-time string.
    Str(String),
    /// A secret reference; the value never leaves the interpreter. `name`
    /// is the environment variable the credential lives in (it records
    /// into the build identity; the value does not).
    Secret { name: String, value: String },
    /// A raw database introspection result (the schema tool's output).
    Db(String),
    /// A checked schema snapshot (modules specification section 11).
    Schema(SchemaData),
    /// A capability token (opaque to source code).
    Cap(Cap),
    /// A `Stage` builtin partially applied.
    StageFn { op: StageOp, args: Vec<Value> },
}

/// Arbitrary-precision integers for compile-time `Nat`/`Int` arithmetic:
/// sign plus base-1e9 limbs, little-endian (`mag` empty is zero).
pub mod big {
    /// Base-1e9 limbs; one limb renders as exactly nine decimal digits.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Big {
        pub neg: bool,
        pub mag: Vec<u32>,
    }

    const BASE: u64 = 1_000_000_000;

    fn trim(mag: &mut Vec<u32>) {
        while mag.last() == Some(&0) {
            mag.pop();
        }
    }

    impl Big {
        pub fn zero() -> Big {
            Big { neg: false, mag: Vec::new() }
        }

        pub fn is_zero(&self) -> bool {
            self.mag.is_empty()
        }

        /// The stage evaluator stores decimal limbs. Convert to binary for
        /// the two magnitude observations, independently of target width.
        pub(crate) fn magnitude_word(&self, index: Option<i64>) -> i64 {
            let mut words = Vec::<u64>::new();
            for &digit in self.mag.iter().rev() {
                let mut carry = u128::from(digit);
                for word in &mut words {
                    carry += u128::from(*word) * u128::from(BASE);
                    *word = carry as u64;
                    carry >>= 64;
                }
                if carry != 0 {
                    words.push(carry as u64);
                }
            }
            match index {
                Some(i) => usize::try_from(i).ok().and_then(|i| words.get(i)).copied().unwrap_or(0) as i64,
                None if self.neg => -(words.len() as i64),
                None => words.len() as i64,
            }
        }

        pub fn from_i64(v: i64) -> Big {
            if v == 0 {
                return Big::zero();
            }
            let neg = v < 0;
            let mut n = (v as i128).unsigned_abs();
            let mut mag = Vec::new();
            while n > 0 {
                mag.push((n % BASE as u128) as u32);
                n /= BASE as u128;
            }
            Big { neg, mag }
        }

        pub fn to_i64(&self) -> Option<i64> {
            let mut v: u64 = 0;
            for l in self.mag.iter().rev() {
                v = v.checked_mul(BASE)?.checked_add(*l as u64)?;
            }
            if self.neg {
                i64::try_from(v as i128 * -1).ok()
            } else {
                i64::try_from(v).ok()
            }
        }

        /// Canonical decimal digits with a leading `-` for negatives.
        pub fn to_dec(&self) -> String {
            if self.is_zero() {
                return "0".to_string();
            }
            let mut out = String::new();
            if self.neg {
                out.push('-');
            }
            for (i, l) in self.mag.iter().rev().enumerate() {
                if i == 0 {
                    out.push_str(&l.to_string());
                } else {
                    out.push_str(&format!("{l:09}"));
                }
            }
            out
        }

        /// Parse decimal digits with an optional leading `-`; `None` on
        /// malformed input.
        pub fn from_dec(s: &str) -> Option<Big> {
            let (neg, digits) = match s.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, s),
            };
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let mut mag = Vec::new();
            let bytes = digits.as_bytes();
            let mut i = bytes.len();
            while i > 0 {
                let start = i.saturating_sub(9);
                let chunk = std::str::from_utf8(&bytes[start..i]).ok()?;
                mag.push(chunk.parse::<u32>().ok()?);
                i = start;
            }
            trim(&mut mag);
            if mag.is_empty() {
                return Some(Big::zero());
            }
            Some(Big { neg, mag })
        }

        #[crate::grows_stack]
        fn cmp_abs(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
            use std::cmp::Ordering;
            if a.len() != b.len() {
                return a.len().cmp(&b.len());
            }
            for (x, y) in a.iter().rev().zip(b.iter().rev()) {
                match x.cmp(y) {
                    Ordering::Equal => {}
                    other => return other,
                }
            }
            Ordering::Equal
        }

        #[crate::grows_stack]
        pub fn cmp(&self, other: &Big) -> std::cmp::Ordering {
            use std::cmp::Ordering;
            match (self.is_zero(), other.is_zero()) {
                (true, true) => return Ordering::Equal,
                (true, false) => {
                    return if other.neg { Ordering::Greater } else { Ordering::Less }
                }
                (false, true) => {
                    return if self.neg { Ordering::Less } else { Ordering::Greater }
                }
                _ => {}
            }
            match (self.neg, other.neg) {
                (false, true) => Ordering::Greater,
                (true, false) => Ordering::Less,
                (false, false) => Self::cmp_abs(&self.mag, &other.mag),
                (true, true) => Self::cmp_abs(&other.mag, &self.mag),
            }
        }

        fn add_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
            let mut out = Vec::with_capacity(a.len().max(b.len()) + 1);
            let mut carry = 0u64;
            for i in 0..a.len().max(b.len()) {
                let x = *a.get(i).unwrap_or(&0) as u64 + *b.get(i).unwrap_or(&0) as u64 + carry;
                out.push((x % BASE) as u32);
                carry = x / BASE;
            }
            if carry > 0 {
                out.push(carry as u32);
            }
            trim(&mut out);
            out
        }

        /// `a >= b` in magnitude.
        fn sub_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
            let mut out = Vec::with_capacity(a.len());
            let mut borrow = 0i64;
            for i in 0..a.len() {
                let x = a[i] as i64 - *b.get(i).unwrap_or(&0) as i64 - borrow;
                if x < 0 {
                    out.push((x + BASE as i64) as u32);
                    borrow = 1;
                } else {
                    out.push(x as u32);
                    borrow = 0;
                }
            }
            trim(&mut out);
            out
        }

        pub fn add(&self, other: &Big) -> Big {
            match (self.neg, other.neg) {
                (false, false) => Big { neg: false, mag: Self::add_abs(&self.mag, &other.mag) },
                (true, true) => Big { neg: true, mag: Self::add_abs(&self.mag, &other.mag) },
                (false, true) => self.sub_mag(&other.mag),
                (true, false) => other.sub_mag(&self.mag),
            }
        }

        /// `self - |m2|` where `self` is non-negative.
        fn sub_mag(&self, m2: &[u32]) -> Big {
            match Self::cmp_abs(&self.mag, m2) {
                std::cmp::Ordering::Less => Big {
                    neg: true,
                    mag: Self::sub_abs(m2, &self.mag),
                },
                _ => Big { neg: false, mag: Self::sub_abs(&self.mag, m2) },
            }
        }

        pub fn sub(&self, other: &Big) -> Big {
            self.add(&other.negate())
        }

        pub fn negate(&self) -> Big {
            Big { neg: !self.neg && !self.is_zero(), mag: self.mag.clone() }
        }

        pub fn mul(&self, other: &Big) -> Big {
            if self.is_zero() || other.is_zero() {
                return Big::zero();
            }
            let mut acc = vec![0u64; self.mag.len() + other.mag.len()];
            for (i, x) in self.mag.iter().enumerate() {
                let mut carry = 0u64;
                for (j, y) in other.mag.iter().enumerate() {
                    let cur = acc[i + j] + *x as u64 * *y as u64 + carry;
                    acc[i + j] = cur % BASE;
                    carry = cur / BASE;
                }
                let mut j = i + other.mag.len();
                while carry > 0 {
                    let cur = acc[j] + carry;
                    acc[j] = cur % BASE;
                    carry = cur / BASE;
                    j += 1;
                }
            }
            let mag = acc.into_iter().map(|x| x as u32).collect::<Vec<_>>();
            let mut mag = mag;
            trim(&mut mag);
            Big { neg: self.neg != other.neg, mag }
        }

        /// Truncating division and remainder (the `Nat`/`Int` runtime
        /// operations divide toward zero); division by zero is `None`.
        pub fn divmod(&self, other: &Big) -> Option<(Big, Big)> {
            if other.is_zero() {
                return None;
            }
            if self.is_zero() {
                return Some((Big::zero(), Big::zero()));
            }
            // Long division on base-1e9 limbs.
            let mut rem: Vec<u32> = Vec::new();
            let mut quot = vec![0u32; self.mag.len()];
            for (i, l) in self.mag.iter().enumerate().rev() {
                rem.insert(0, *l);
                trim(&mut rem);
                // Find the largest q with |other| * q <= rem by per-limb
                // estimation refined against the base.
                let mut q = 0u32;
                let mut lo = 0u64;
                let mut hi = BASE - 1;
                while lo <= hi {
                    let mid = (lo + hi) / 2;
                    let prod = Self::mul_abs(&other.mag, mid);
                    match Self::cmp_abs(&rem, &prod) {
                        std::cmp::Ordering::Less => {
                            if mid == 0 {
                                break;
                            }
                            hi = mid - 1;
                        }
                        _ => {
                            q = mid as u32;
                            lo = mid + 1;
                        }
                    }
                }
                if q > 0 {
                    let prod = Self::mul_abs(&other.mag, q as u64);
                    rem = Self::sub_abs(&rem, &prod);
                }
                quot[i] = q;
            }
            trim(&mut quot);
            trim(&mut rem);
            let qneg = !quot.is_empty() && self.neg != other.neg;
            let rneg = !rem.is_empty() && self.neg;
            Some((Big { neg: qneg, mag: quot }, Big { neg: rneg, mag: rem }))
        }

        fn mul_abs(a: &[u32], k: u64) -> Vec<u32> {
            if k == 0 {
                return Vec::new();
            }
            let mut out = Vec::with_capacity(a.len() + 1);
            let mut carry = 0u64;
            for x in a {
                let cur = *x as u64 * k + carry;
                out.push((cur % BASE) as u32);
                carry = cur / BASE;
            }
            while carry > 0 {
                out.push((carry % BASE) as u32);
                carry /= BASE;
            }
            trim(&mut out);
            out
        }
    }
}

/// An inline hint (attribute annotations specification section 5): a
/// hint attribute on a function declaration, erasable and never part of
/// the contract projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum InlineHint {
    /// `#[inline]`: inlining is desirable at the optimizer's discretion
    /// (LLVM `inlinehint`).
    Inline,
    /// `#[inline(always)]`: inlining is required unless impossible
    /// (LLVM `alwaysinline`).
    Always,
    /// `#[inline(never)]`: the function must not be inlined (LLVM
    /// `noinline`).
    Never,
}

/// A loop unrolling hint (attribute annotations specification section 5):
/// `#[unroll(N)]` or `#[unroll disable]` on a function declaration. It is
/// advisory in the strongest sense: it lowers to LLVM loop metadata on the
/// loop the function's self tail recursion becomes, and LLVM is free to
/// ignore it. It never unrolls at the core level, never changes a
/// program's meaning, and is never an error when the function has no loop
/// (the metadata has no terminator to attach to and none is emitted).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum UnrollHint {
    /// `#[unroll(N)]` with `N >= 1`: `!llvm.loop.unroll.count` with `N`.
    /// The parser maps `0` to [`UnrollHint::Disable`], so `Count` is never
    /// zero.
    Count(u32),
    /// `#[unroll disable]` (and its spelling `#[unroll(0)]`):
    /// `!llvm.loop.unroll.disable`.
    Disable,
}

/// The hint attributes recorded on one function (attribute annotations
/// specification sections 3 and 5). Hints may only affect performance,
/// never observable behavior: they are erased before the contract
/// projection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FnHints {
    pub inline: Option<InlineHint>,
    /// `#[cold]` on a function declaration: the function is unlikely to
    /// be called (LLVM `cold`).
    pub cold: bool,
    /// `#[unroll(N)]` / `#[unroll disable]` on a function declaration:
    /// loop metadata on the loop the definition's self tail recursion
    /// lowers to ([`crate::loopmeta`]).
    pub unroll: Option<UnrollHint>,
    /// `#[multiversion]` on a function declaration: clone-then-inline ISA
    /// specialization boundary (`crate::multiversion`).
    pub multiversion: bool,
    /// `#[specialize]` / `#[specialize(k)]` (default 2, range 1..=4): opt-in
    /// k-CFA polyvariant specialization depth for multi-level HOF pipelines.
    pub specialize: Option<u8>,
    /// Bitmask of CPU ISA extensions (`crate::isa`) required to execute this
    /// function safely. Non-zero values emit LLVM `"target-features"` and
    /// forbid inlining into callers lacking those bits (SIGILL guard).
    pub required_isa: u64,
}

/// Per-function metadata the optimizer's preservation discipline needs
/// (supercompilation and JIT specification sections 3-4). Everything here
/// is also re-derivable from the checked program; it is recorded on the
/// [`FnDef`] so the optimizer can consult it on residual programs.
#[derive(Clone, Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FnMeta {
    /// Parameters with a `%1` or `%aff` usage multiplicity (`(index,
    /// mult)`); every unlisted parameter behaves as `%many`. Driving
    /// never duplicates or drops these (section 3, linear values).
    pub linear: Vec<(usize, crate::types::Mult)>,
    /// Parameters whose source type is non-`Copy` with `%1`/`%aff` usage.
    /// Lowering can retain temporary aliases, so branchless release also
    /// requires the post-RC call-site proof in `rc::prove_uniqueness`.
    pub unique_params: Vec<usize>,
    /// Parameters whose type is a closed uniform nullary-only `data` enum
    /// (every inhabitant is an immortal static block, so dup/drop are no-ops).
    pub immortal_params: Vec<usize>,
    /// Parameters whose function type's effect rows are empty (an honest
    /// pure callback may be reordered or fused; an effectful one may not:
    /// modules and compilation specification section 5).
    pub pure_arrows: Vec<usize>,
    /// Dictionary and capability parameters as `(index, class)` pairs,
    /// for target-rewrite application inside a capability's validity
    /// scope (platform proofs and SIMD specification section 2).
    pub dicts: Vec<(usize, String)>,
    /// Whether the definition's own effect rows are all empty.
    pub pure: bool,
    /// The unit is a `prim` declaration's synthesized unit (primitive
    /// operations and inline target IR specification section 2): its
    /// content is inline target code (the fragment in [`Program`'s prim
    /// table]), never core, so unfolding treats the unit as a leaf like
    /// a foreign import (section 7).
    pub prim_body: bool,
    /// Whether `hints.inline = Some(InlineHint::Never)` was synthesized by
    /// effect-evidence lowering (rather than a user `#[inline(never)]` hint),
    /// so simplification may clear it once all evidence ops are eliminated.
    pub ev_noinline: bool,
    /// Local evidence lowering outlined this unit as the continuation of
    /// a possibly suspending call. Imported units stay conservative.
    #[serde(skip)]
    pub ev_continuation: bool,
    /// The checked performed row is closed and contains only effects
    /// that cannot suspend through the evidence-passing ABI. Unlike
    /// purity this includes ordinary IO. Unknown metadata stays conservative.
    #[serde(default)]
    pub no_evidence_yield: bool,
    /// The LLVM contract surface's facts about the definition (the
    /// effect-derived function attributes, the usage-derived parameter
    /// attributes, and the P20 assertions code generation re-states).
    pub contract: FnContract,
    /// Refinement predicates attached to parameters `{ x: T | P }`, `(param_idx, pred_str)`.
    pub param_refinements: Vec<(usize, String)>,
}

impl Default for FnMeta {
    #[crate::grows_stack]
    fn default() -> Self {
        // Units the checker does not annotate (builtins and synthesized
        // helpers) are pure unless their body says otherwise; the
        // optimizer's purity scan backstops this.
        FnMeta {
            linear: Vec::new(),
            unique_params: Vec::new(),
            immortal_params: Vec::new(),
            pure_arrows: Vec::new(),
            dicts: Vec::new(),
            pure: true,
            prim_body: false,
            ev_noinline: false,
            ev_continuation: false,
            no_evidence_yield: false,
            contract: FnContract::default(),
            param_refinements: Vec::new(),
        }
    }
}

/// One parameter's contract facts for the LLVM contract surface (the
/// `noundef`, `nonnull`, `align` and `dereferenceable` parameter
/// attributes and operand bundles). The facts describe the parameter's
/// value word and, for pointer-shaped parameters, the pointee the role
/// asserts.
#[derive(Clone, Debug, Default)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct ParamContract {
    /// The parameter's type is a machine scalar, `Bool` or `Char`: the
    /// word is never undef or poison (`noundef`).
    pub noundef: bool,
    /// The parameter's pointer role is non-null (only `MaybeNull` may be
    /// null; foreign function interface specification decision D70).
    pub nonnull: bool,
    /// The alignment the pointer role asserts of its pointee (`align`;
    /// 0 asserts none, as for `RawPtr`).
    pub pointee_align: u64,
    /// The size the pointer role asserts of its pointee
    /// (`dereferenceable`; 0 asserts none).
    pub pointee_size: u64,
    /// The width this parameter crosses at when the analysis proved one
    /// (design/narrow-value-representation.md section 4).
    ///
    /// `None` is the uniform word: a type variable's instantiation, a
    /// dictionary, or any position whose width the compiler cannot state.
    /// Narrowing is proved, never guessed, so an unproved position keeps
    /// the word form.
    pub narrow: Option<Crossing>,
}

/// The width a proved position crosses a call boundary at.
///
/// The uniform word is the 8-byte slot every value is stored in, because a
/// polymorphic position may hold a 64-bit scalar. A position whose type
/// says more crosses narrower, and the body below the boundary is
/// unchanged: the callee widens on entry and narrows on return, and the
/// caller mirrors it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Crossing {
    /// A machine scalar of this many bits (`U8`/`I16`/`F32` and their
    /// siblings), whatever the target. `signed` says how the narrowed
    /// value extends back into the slot, exactly as it does for
    /// [`Crossing::Csize`]: a signed scalar's canonical word is
    /// sign-extended (`I8`'s `-2` is `-2`, not `254`), an unsigned
    /// scalar's and a float's bits zero-extend.
    Bits { bits: u32, signed: bool },
    /// A word whose every value fits the target's pointer width: a
    /// counted pointer (`Obj`), or a `Nat`/`Int`, whose immediate payload
    /// is sized to `csize` for exactly this reason. It is the slot on a
    /// 64-bit target and narrows only where `csize` is smaller. `signed`
    /// says how the narrowed value extends back into the slot: an `Int`
    /// immediate sign-extends, a pointer or a `Nat` zero-extends.
    Csize { signed: bool },
    /// A native LLVM `ptr` crossing: pointer roles (`RawPtr`, `Borrowed`,
    /// `Retained`, `Owned`, `Out`, `MaybeNull`) and opaque handles keep
    /// pointer provenance across direct calls, `prim` bodies, and foreign
    /// bindings without assuming pointers are `i64`.
    Ptr,
}

/// One definition's facts for the LLVM contract surface (the plan note
/// `design/llvm-contract-attributes.md`): what the analyses proved so
/// code generation can spell it in LLVM's own vocabulary. Everything is
/// proof-derived; a fact the analyses did not establish stays `false` or
/// `None` and the attribute is omitted rather than guessed.
#[derive(Clone, Debug, Default)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FnContract {
    /// Checked before representation specialization erases the payload to Raw.
    #[serde(default)]
    pub result_niche: Option<(usize, i64)>,
    /// The result value's range `[lo, hi)` as canonical words when the
    /// result type is bounded (`U8` and friends, `Bool`, `Fin n`):
    /// `!range` metadata on calls and the `range` attribute on the
    /// definition's return value.
    pub result_range: Option<(i64, i64)>,
    /// Per-parameter facts, parallel to [`FnDef::params`].
    pub params: Vec<ParamContract>,
    /// P20's `#[no-alloc]` verified at the definition (its D112 row):
    /// the unit allocates nothing, so it frees nothing (`nofree`).
    pub no_alloc: bool,
    /// The totality or `bounded` machinery proved the definition
    /// returns (a verified `#[recursion("bounded(n)")]` or
    /// `#[recursion("none")]` row): `willreturn`, never guessed.
    pub returns: bool,
    /// P20's `#[checked-params]` verified at the definition: every
    /// parameter is validated before first use, so the parameter
    /// contracts restate as `llvm.assume` operand bundles.
    pub checked_params: bool,
    /// The width the result crosses at when the analysis proved one
    /// (design/narrow-value-representation.md section 4). `None` is the
    /// uniform word.
    pub result_narrow: Option<Crossing>,
}

/// A record field projection's lowering plan: the runtime field slot,
/// and for boundary-layout types (`repr(C)`, `repr(packed)`,
/// `repr(transparent)`) the recorded-offset access (attribute
/// annotations specification section 4.3). `class` is the projected
/// field's representation class: the projection hands out an owned
/// reference to the field, so code generation counts it by this class.
#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub struct ProjField {
    pub slot: usize,
    pub access: Option<Box<FieldAccess>>,
    pub class: Class,
    pub mutable: bool,
    /// The classes of the runtime fields before `slot`, when one of them
    /// may be `Wide` (design/wide-scalars.md): a wide field takes two
    /// payload words, so the field's word offset is `slot` plus the wide
    /// classes here. Empty means every earlier field is one word, which
    /// is every projection but a record's or a tuple's.
    pub before: CompactVec<Class>,
}

pub(crate) const MUTABLE_CELL: &str = "<builtin>.MutCell";

impl ProjField {
    /// A uniform-word slot projection (no recorded layout) of a field of
    /// class `class`.
    pub(crate) fn mutable_cell() -> ProjField {
        ProjField { mutable: true, ..Self::slot(0, Class::Raw) }
    }

    pub fn slot(slot: usize, class: Class) -> ProjField {
        ProjField { slot, access: None, class, mutable: false, before: CompactVec::new() }
    }

    /// The payload word the field starts at: sum of word widths of all fields before it.
    pub fn word(&self) -> usize {
        if self.before.is_empty() {
            self.slot
        } else {
            self.before.iter().map(|c| c.words()).sum()
        }
    }
}

/// One field's runtime access inside a boundary-layout block (attribute
/// annotations specification section 4.3): the recorded offset and size
/// from the interface ABI table, plus how the stored bytes convert to
/// and from the value word.
#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub struct FieldAccess {
    /// Byte offset from the payload base (the recorded layout offset).
    pub offset: u64,
    /// Byte size (the recorded layout size).
    pub size: u64,
    pub shape: FieldShape,
    /// The field type's value range `[lo, hi)` as value words when its
    /// type bounds them (`Ty::value_range`): the `!range` fact of a
    /// typed load (the plan note's item 3).
    pub range: Option<(i64, i64)>,
}

/// The stored shape of a boundary-layout field.
#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub enum FieldShape {
    /// A machine scalar stored in `size` bytes (including `Bool` and
    /// `Unit` at their recorded widths): `signed` selects sign
    /// extension into the value word; floats and `Char` are unsigned bit
    /// patterns (the word holds `F32` bits zero-extended, `F64` bits).
    Scalar { size: u64, signed: bool },
    /// A boxed or pointer word: 8 bytes holding the value word directly.
    /// `align` is the alignment the field's type asserts of the stored
    /// pointer (0 asserts none, as for `RawPtr`): the `!align` metadata
    /// of the LLVM contract surface.
    Word { align: u64 },
    /// A nested boundary-layout aggregate stored inline: its payload is
    /// `size` bytes of `fields`, boxed out (with `tag`) when projected.
    Inline { size: u64, tag: usize, fields: Vec<FieldAccess> },
}

/// A constructor's boundary layout plan: fields stored at their recorded
/// offsets in the block payload (uniform-word types have none and keep
/// the slot convention).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtorLayout {
    /// The recorded payload size in bytes (the whole block payload).
    pub payload: u64,
    /// The store plan per runtime field slot.
    pub fields: Vec<FieldAccess>,
}

/// The marshalling class of one foreign parameter or result (foreign
/// function interface specification section 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbiClass {
    /// `Unit`: void (elided parameter; void result).
    Unit,
    /// A machine scalar crossing by value.
    Scalar(crate::types::Scalar),
    /// Any pointer role, including opaque handles: crossing as `ptr`.
    Ptr,
    /// A C-layout aggregate: by default a parameter crossing by
    /// const-pointer to a call-scoped copy; with `by_value`, a struct
    /// passed or returned by value as the target's C convention says
    /// (`crate::cabi`). A result is an aggregate only by value.
    Aggregate,
}

/// The canonical ABI plan of one generated WIT binding (WebAssembly and
/// WASI specification section 4): the flattened core wasm signature and
/// the value-conversion steps the adapter performs. The plan is the
/// canonical table both sides of the boundary agree on; code generation
/// emits the adapter glue directly from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonCall {
    /// The flattened core parameter types (the canonical ABI's
    /// `flatten_functype`, wasm32 pointer width).
    pub core_params: Vec<CanonType>,
    /// The core result types; empty when the result crosses through the
    /// return area (more than one flattened result).
    pub core_results: Vec<CanonType>,
    /// Per surface parameter, in order: the flat steps it lowers to.
    pub params: Vec<Vec<CanonStep>>,
    /// The return-area plan when the result crosses through memory.
    pub ret: Option<CanonRet>,
    /// The payload shape when the result crosses as one core value (the
    /// value itself is the shape's source; its offsets are ignored).
    pub ret_flat: Option<CanonShape>,
    /// The shape the glue refuses (the bootstrap glue marshals scalars,
    /// byte buffers, handles, enums/flags and single-layer records and
    /// variants of those), `None` when the glue covers the binding.
    pub glue_gap: Option<String>,
}

/// A core wasm value type of the canonical lowering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanonType {
    I32,
    I64,
    F32,
    F64,
}

impl CanonType {
    /// The LLVM spelling of the core type.
    pub fn spelling(self) -> &'static str {
        match self {
            CanonType::I32 => "i32",
            CanonType::I64 => "i64",
            CanonType::F32 => "f32",
            CanonType::F64 => "f64",
        }
    }
}

/// One surface parameter's canonical flattening step: how a safe word
/// becomes (or is recovered from) the flat core values of the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanonStep {
    /// One core value: a machine scalar, `Bool` or `Char` word (`bits`
    /// and `signed` are the safe word's width and signedness; the core
    /// value is `core`).
    Word { core: CanonType, bits: u32, signed: bool },
    /// Two core values `(ptr, len)` over a copy of a byte payload
    /// (`list<u8>` and `string`; the canonical ABI copies, zero-copy
    /// needs its own sharing arrangement). `wrapped` selects the safe
    /// representation: the `String` block's field is the `Bytes` word
    /// when set, else the safe word is the `Bytes` word itself.
    Bytes { wrapped: bool },
    /// One `i32`: an opaque resource handle (`own`/`borrow`, `stream`,
    /// `future`) indexing the adapter's handle table.
    Handle,
    /// One `i32`: an enum value's constructor tag (the safe word is its
    /// block; the discriminant crosses).
    Tag,
    /// One `i32`: a `flags` value's packed bits (the safe word is its
    /// one-field block; the field crosses masked to `size` bytes).
    FlagField { size: u64 },
}

/// The safe-word to canonical-memory correspondence of one value in the
/// return area: how the adapter stores it on the way out and rebuilds
/// the safe word on the way in. `offset` is relative to the value's
/// base (the return-area base plus the case payload offset).
#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub enum CanonShape {
    /// A machine scalar stored in `size` bytes.
    Scalar { offset: u64, size: u64, signed: bool },
    /// A `(ptr, len)` pair (8 bytes) over a byte payload; `wrapped` as
    /// in [`CanonStep::Bytes`].
    Bytes { offset: u64, wrapped: bool },
    /// A resource handle (4 bytes).
    Handle { offset: u64 },
    /// An ADT block: `tag` the constructor index, or read from
    /// `tag_at` `(offset, size)` when the tag comes from memory (an
    /// enum payload); `fields` are the stored fields in slot order.
    Ctor { tag: u64, tag_at: Option<(u64, u64)>, fields: Vec<CanonShape> },
    /// The unit word.
    Unit,
}

/// One result case of a return-area crossing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonRetCase {
    /// The discriminant value stored in the return area (the WIT
    /// variant's case index).
    pub disc: u64,
    /// The safe constructor tag to build (the prelude `Result` order:
    /// `Err` is 0, `Ok` is 1).
    pub safe_tag: u64,
    /// The payload shape inside the case.
    pub payload: CanonShape,
}

/// The return-area layout of a result crossing through memory (the
/// canonical ABI's `store_variant` layout: the discriminant, then the
/// max-aligned payload area).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonRet {
    pub size: u64,
    pub align: u64,
    pub cases: Vec<CanonRetCase>,
    /// The whole-value shape when the result is not a variant family (a
    /// record, tuple, string or list crossing through the return area).
    pub plain: Option<CanonShape>,
}

/// One foreign parameter or result's binding contract: the widths,
/// signedness, offsets, alignment, role, nullability and ownership the
/// binding must specify (foreign function interface specification
/// section 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbiParam {
    /// The Cinch type as written (contract text).
    pub ty: String,
    pub class: AbiClass,
    /// The ownership role: `value`, `raw`, `borrowed`, `retained`,
    /// `owned`, `out`, `maybe-null`, or `opaque-handle` (section 3).
    pub role: String,
    /// The `Owned` allocator identity (empty otherwise).
    pub allocator: String,
    /// Whether the pointer may be null (only `MaybeNull` roles may).
    pub nullable: bool,
    /// The byte width crossing the boundary, its alignment, and (for
    /// scalars) signedness.
    pub width: u64,
    pub align: u64,
    pub signed: bool,
    /// For pointer roles: the alignment the role asserts of its pointee
    /// (0 asserts none, as for `RawPtr` and opaque handles). This is the
    /// `align` parameter attribute and the `align` operand bundle.
    pub pointee_align: u64,
    /// The aggregate crosses by value (`#[byval]` parameters, the
    /// `#[sret]` result): where the bytes travel, in registers, as a
    /// stack copy, behind a pointer or through a result buffer, is the
    /// target's C convention's decision over `leaves`, made in
    /// `crate::cabi` rather than guessed. Without it an aggregate
    /// parameter crosses as D66's const-pointer to a call-scoped copy
    /// and an aggregate result is rejected.
    pub by_value: bool,
    /// For aggregates: the constructor tag of the boxed block built on
    /// the way in (the C-layout field plan is `fields`).
    pub tag: u64,
    /// For aggregates: the C-layout field plan (recorded offsets).
    pub fields: Vec<FieldAccess>,
    /// For aggregates: the machine scalars the C ABI sees in the
    /// aggregate, nested aggregates flattened, in offset order. A
    /// by-value crossing's passing mode is a function of these and the
    /// target's calling convention (`crate::cabi`), never of the Cinch
    /// field plan: the field plan stores bits, while the classifier
    /// needs to know which bits live in a float register.
    pub leaves: Vec<CLeaf>,
    /// When this aggregate is a POD `#[repr(value)]` type, its interned
    /// `ValueLayout` id in `Program::value_layouts` (marshaled directly
    /// without heap boxing).
    pub value_layout: Option<u32>,
}

/// One machine scalar inside a C aggregate, as the target's calling
/// convention classifies it: its byte offset from the aggregate's base,
/// its byte width, and whether it is a floating-point value (SysV's
/// SSE class, AAPCS64's homogeneous floating-point aggregates) or an
/// integer, pointer or `Bool` (SysV's INTEGER class).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CLeaf {
    pub offset: u64,
    pub size: u64,
    pub float: bool,
}

/// One foreign binding's contract and marshalling plan (foreign function
/// interface specification sections 2-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForeignPlan {
    /// The C symbol identity.
    pub symbol: String,
    /// `foreign export`: emit a C-callable entry for `unit`.
    pub export: bool,
    /// The synthesized wrapper unit (import) or target unit (export).
    pub unit: String,
    /// The calling convention (`ccall`).
    pub convention: String,
    pub params: Vec<AbiParam>,
    pub result: AbiParam,
    /// For an `Owned` result: the matching deallocator's external symbol
    /// (section 4); empty when the result is not owned.
    pub deallocator: String,
    /// The canonical ABI plan of a generated WIT adapter binding
    /// (WebAssembly and WASI specification section 4): when present, the
    /// unit marshals through the canonical flattening and the return
    /// area instead of the C ABI classes, and `symbol` is the canonical
    /// import/export symbol (`ns:name/interface#func`).
    pub canon: Option<CanonCall>,
    /// An import whose declared row carries `Blocking`: the call may
    /// block its thread in the operating system, so the wrapper makes it
    /// a blocking region of the runtime's scheduler (concurrency
    /// specification section 9; `seed/runtime/src/sched.rs`).
    pub blocking: bool,
}

impl ForeignPlan {
    pub fn arity(&self) -> usize {
        self.params.len()
    }
}

/// A method projection's instantiation: the signature, and the classes
/// of the method's own type parameters (those beyond the class's).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodSite {
    pub class: String,
    pub own: Vec<Class>,
}

/// A unit's representation facts, attached at lowering.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitRepr {
    /// How many type parameters the unit's classes range over: zero for a
    /// monomorphic unit, which has exactly one copy. Hoisted lambdas and
    /// `letrec` members share their definition's parameters.
    pub tparams: usize,
    /// The actual checked result word, before hoisting. Needed when a
    /// nullary dictionary method stores its computed value in a slot.
    pub result: Option<Class>,
    /// Leading environment words containing this dictionary's initialized
    /// strict value slots; indices refer to the declaring dictionary.
    pub dictionary_values: Vec<usize>,
    /// The class of each runtime parameter, parallel to `FnDef::params`
    /// (a hoisted lambda's environment slots come first).
    pub params: Vec<Class>,
    /// For constructor units: the class of each runtime field, over the
    /// data type's own parameters (`Cons` is `[Param(0), Obj]`).
    pub fields: Vec<Class>,
    /// For constructor units: the qualified data type the constructor
    /// builds (`Data.Core.List`), so code generation can give each type's
    /// constructors consecutive layout ids. `None` for a type of one
    /// constructor that the unit itself names (tuples) and for every
    /// other unit.
    pub data: Option<String>,
    /// For functions with unboxed POD value parameters (`#[repr(value)]` or
    /// `FixedArray n a`), the interned `ValueLayout` id per parameter slot.
    pub value_params: Vec<Option<u32>>,
    /// For functions returning an unboxed POD value type, its interned
    /// `ValueLayout` id in `Program::value_layouts`.
    pub value_result: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct FnDef {
    pub id: GlobalId,
    /// Parameter names for diagnostics only.
    pub params: Vec<String>,
    pub body: Core,
    /// Non-null for `foreign import ccall "cinch.prim.*"` functions; the
    /// body is ignored and the primitive is emitted instead.
    pub prim: Option<PrimOp>,
    /// For constructors: `(tag, field_count)`; the body is generated as
    /// block allocation.
    pub ctor: Option<(usize, usize)>,
    /// Hint attributes on the function (erasable; never in the contract
    /// projection).
    pub hints: FnHints,
    /// Optimizer metadata (usage multiplicities, purity, dictionaries).
    pub meta: FnMeta,
    /// Representation classes of the parameters and fields.
    pub repr: UnitRepr,
}

impl CPat {
    #[crate::grows_stack]
    pub fn shrink_to_fit(&mut self) {
        if let CPat::Con { fields, classes, .. } = self {
            fields.shrink_to_fit();
            classes.shrink_to_fit();
        }
    }
}

impl Core {
    /// Recursively release spare capacity in all inner `Vec`/`String`/`CompactVec` buffers.
    #[crate::grows_stack]
    pub fn shrink_to_fit(&mut self) {
        match self {
            Core::ConstBig { digits, .. } => digits.shrink_to_fit(),
            Core::ConstBytes(bytes) => bytes.shrink_to_fit(),
            Core::ConstString { bytes, .. } => bytes.shrink_to_fit(),
            Core::ConstSym(s) | Core::Foreign(s) | Core::StrLit(s) => s.shrink_to_fit(),
            Core::Global(_, classes) | Core::Ctor(_, classes) => classes.shrink_to_fit(),
            Core::DictProj(e, _, site, _) => {
                e.shrink_to_fit();
                if let Some(s) = site.as_mut() {
                    s.class.shrink_to_fit();
                    s.own.shrink_to_fit();
                }
            }
            Core::Proj(e, field) => {
                e.shrink_to_fit();
                field.before.shrink_to_fit();
            }
            Core::ClosureIs { closure, .. } | Core::ClosureEnv { closure, .. } => {
                closure.shrink_to_fit();
            }
            Core::InstDict(_, args, classes) => {
                for a in args.as_mut_slice() {
                    a.shrink_to_fit();
                }
                args.shrink_to_fit();
                classes.shrink_to_fit();
            }
            Core::App(head, args) => {
                head.shrink_to_fit();
                for a in args.iter_mut() {
                    a.shrink_to_fit();
                }
                args.shrink_to_fit();
            }
            Core::Lam { env, classes, .. } => {
                for a in env.as_mut_slice() {
                    a.shrink_to_fit();
                }
                env.shrink_to_fit();
                classes.shrink_to_fit();
            }
            Core::Let(_, _, v, b) => {
                v.shrink_to_fit();
                b.shrink_to_fit();
            }
            Core::Join { params, body, rest, .. } => {
                params.shrink_to_fit();
                body.shrink_to_fit();
                rest.shrink_to_fit();
            }
            Core::Jump { args, .. } => {
                for a in args.iter_mut() {
                    a.shrink_to_fit();
                }
                args.shrink_to_fit();
            }
            Core::If(c, t, e) => {
                c.shrink_to_fit();
                t.body.shrink_to_fit();
                e.body.shrink_to_fit();
            }
            Core::Case { scrut, alts } => {
                scrut.shrink_to_fit();
                for alt in alts.iter_mut() {
                    alt.pat.shrink_to_fit();
                    alt.body.shrink_to_fit();
                }
                alts.shrink_to_fit();
            }
            Core::Demand(e, _)
            | Core::LazyInit(_, e)
            | Core::BoxInit(_, e, _)
            | Core::BoxGet(e, _)
            | Core::BoxClear(e, _)
            | Core::RefSet(_, e, _)
            | Core::Dup(_, _, e)
            | Core::Drop(_, _, e) => e.shrink_to_fit(),
            Core::Release(r) => {
                r.moved.shrink_to_fit();
                r.rest.shrink_to_fit();
                r.body.shrink_to_fit();
            }
            Core::Reuse { args, already_set, .. } => {
                for a in args.as_mut_slice() {
                    a.shrink_to_fit();
                }
                args.shrink_to_fit();
                already_set.shrink_to_fit();
            }
            Core::Quote { holes, body, .. } => {
                for h in holes.as_mut_slice() {
                    h.shrink_to_fit();
                }
                holes.shrink_to_fit();
                if let Some(b) = body.as_mut() {
                    b.shrink_to_fit();
                }
            }
            Core::DeclsQuote { template, holes, name_holes } => {
                template.shrink_to_fit();
                for h in holes.as_mut_slice() {
                    h.shrink_to_fit();
                }
                holes.shrink_to_fit();
                name_holes.shrink_to_fit();
            }
            Core::SyntaxLit(tokens, _) => tokens.shrink_to_fit(),
            Core::Int(_)
            | Core::Wide(_)
            | Core::Bool(_)
            | Core::Unit
            | Core::Var(_)
            | Core::SpliceVal(_)
            | Core::Prim(_)
            | Core::LazyAlloc
            | Core::BoxAlloc
            | Core::Fault
            | Core::EvAllocEntry
            | Core::Bubble
            | Core::Zero(_) => {}
        }
    }
}

impl FnDef {
    pub fn arity(&self) -> usize {
        self.params.len()
    }

    /// Release spare heap capacity across the function's body and metadata vectors.
    #[crate::grows_stack]
    pub fn shrink_to_fit(&mut self) {
        self.body.shrink_to_fit();
        self.params.shrink_to_fit();
        for p in &mut self.params {
            p.shrink_to_fit();
        }
        self.repr.params.shrink_to_fit();
        self.repr.fields.shrink_to_fit();
        self.meta.linear.shrink_to_fit();
        self.meta.unique_params.shrink_to_fit();
        self.meta.immortal_params.shrink_to_fit();
        self.meta.pure_arrows.shrink_to_fit();
        self.meta.dicts.shrink_to_fit();
        self.meta.contract.params.shrink_to_fit();
    }
}

#[derive(Clone, Debug)]
pub struct InstanceDef {
    /// Dictionary construction unit, e.g. `"Main.Add_Int"`.
    pub id: GlobalId,
    pub method_count: usize,
    /// Arity of `mk`: one parameter per `using` constraint on the instance.
    pub subdict_count: usize,
    /// Method function ids, parallel to the signature's method order (one
    /// per dictionary slot once the collector has run).
    pub methods: Vec<GlobalId>,
    /// The signature the instance implements.
    pub class: String,
    /// The instance's own type parameters (its dictionary's vector).
    pub tparams: usize,
    /// Per method: how many type parameters the method quantifies beyond
    /// the class's. A method unit's vector is the instance's followed by
    /// those.
    pub own: Vec<usize>,
    /// (logical method, own parameter) positions of higher-kinded type
    /// formers. These always use the object ABI, even across modules.
    pub own_formers: Vec<(usize, usize)>,
}

/// Per-constructor plan inside a polymorphic pointer-tagged niche sum (Tier 1C).
#[derive(Clone, Debug)]
pub enum PolyNicheCtor {
    Nullary { sentinel: i64 },
    Ptr { ptr_tag: i64, check_nonnull: bool },
}

/// Polymorphic pointer-tagged niche plan for a generic user sum `D p0..pk`.
/// Activates whenever every type parameter bit in `req_mask` specializes to `Class::Obj`.
#[derive(Clone, Debug)]
pub struct PolyNichePlan {
    pub req_mask: u16,
    pub by_tag: Vec<(usize, String, PolyNicheCtor)>,
    pub nullary_sentinels: Vec<i64>,
}

impl PolyNichePlan {
    pub fn active(&self, classes: &[Class]) -> bool {
        for i in 0..16usize {
            if (self.req_mask & (1u16 << i)) != 0 && classes.get(i).copied() != Some(Class::Obj) {
                return false;
            }
        }
        true
    }
}

#[derive(Clone, Debug)]
pub struct Program {
    /// Original checked built-in constructor identities, nominal types, tags
    /// and runtime field counts. Only validation of this program's complete
    /// inventory can create it; independent program assembly cannot transplant
    /// a certificate from a different checked program.
    checked_builtin_constructors: Option<BuiltinConstructorInventory>,
    /// Typed, acyclic primitive body descriptions captured from actual checked
    /// definitions. Not admitted by schema-7 interfaces.
    pub total_bodies: crate::total::CheckedGraph,
    pub fns: Vec<FnDef>,
    pub instances: Vec<InstanceDef>,
    /// The synthesized exit adapter for `main :: Int`, when the entry module
    /// defines `main`. `None` for library modules, which check fine but
    /// cannot be emitted or run (codegen names the requirement).
    pub main: Option<GlobalId>,
    /// Checked rewrite rules (modules and compilation specification
    /// section 5), in declaration order, and their `target rewrite` forms
    /// (platform proofs and SIMD specification section 3). Rules never
    /// extend definitional equality: conversion is exactly the D28 rules.
    pub rewrites: Vec<RewriteRule>,
    /// Boundary layout plans for constructors of `repr(C)`,
    /// `repr(packed)` and `repr(transparent)` types, keyed by the
    /// constructor unit name (attribute annotations specification
    /// section 4.3: runtime field access uses the recorded offsets).
    pub plans: std::collections::BTreeMap<String, CtorLayout>,
    /// Foreign binding contracts, keyed by unit name (foreign function
    /// interface specification section 2).
    pub foreigns: std::collections::BTreeMap<String, ForeignPlan>,
    /// Checked `prim` declarations in declaration order (primitive
    /// operations and inline target IR specification sections 2-8):
    /// their bodies, tier, selection and identity, for the artifact
    /// manifest.
    pub prims: Vec<PrimPlan>,
    /// Class law check rows in check order (primitive operations and
    /// inline target IR specification section 5), for the manifest's
    /// honest reporting.
    pub laws: Vec<LawRow>,
    /// Borrowed parameters of the primitive units by unit symbol, `true`
    /// where the caller lends the argument (`crate::rc::insert_closed`).
    /// A primitive wrapper releases only its other counted parameters.
    /// Empty until reference counting, and for every artifact whose units
    /// other artifacts call.
    pub lent: std::collections::BTreeMap<String, Vec<bool>>,
    /// Frame allocation decisions by unit name (`crate::stack`,
    /// design/stack-allocation.md): the allocations the pass lowered into
    /// each unit's own frame. Empty until that pass and whenever it is
    /// disabled (`--no-stack-alloc`), which is also the program the code
    /// generator emitted before the pass existed.
    pub frame: std::collections::BTreeMap<String, crate::stack::Plan>,
    /// The stack allocation pass's totals over this program: slots, bytes
    /// and refused allocations by reason, for the artifact manifest.
    pub stack: crate::stack::Report,
    /// The inliner's per-unit facts (`crate::simplify`): the call sites whose
    /// body was copied into this unit, and the callees those copies came
    /// from. Empty before the simplifier and whenever inlining is disabled.
    pub inline: std::collections::BTreeMap<String, crate::simplify::InlineFacts>,
    /// The borrow inference's parameter modes by unit name
    /// (`crate::rc::borrow_modes`), `true` where the caller only lends the
    /// argument. Empty for an open program, whose units other artifacts
    /// call and which therefore keeps every parameter owned. `crate::stack`
    /// derives separate frame-noncapture facts from it: an ARC-borrowed
    /// primitive may retain or return an alias, so this convention alone
    /// never proves that a caller's frame allocation is safe.
    pub borrowed: std::collections::BTreeMap<String, Vec<bool>>,
    /// Non-escaping parameter summaries imported from precompiled dependency
    /// `.cpk` package objects (`"non_escape"` per unit row), enabling callers
    /// in open/package builds to stack-allocate (`RC_FRAME`) values passed to
    /// proven non-escaping imported parameters.
    pub imported_non_escape: std::collections::BTreeMap<String, Vec<bool>>,
    /// Higher-order / lambda-set summaries imported from `.cpk` package
    /// objects (`"lss"` per unit row), preserving closed target sets, param
    /// forwarding, and non-called closure parameters across package boundaries.
    pub imported_lss: std::collections::BTreeMap<String, ImportedLssSummary>,
    /// Exported unit ABI signatures (`params`, `result`) imported from `.cpk`
    /// package objects so devirtualization can emit direct external calls and
    /// `ClosureIs` checks against imported targets.
    pub imported_units: std::collections::BTreeMap<String, ImportedUnitAbi>,
    /// Instance dictionaries a linked `.cpk` package object defines
    /// (`"dictionaries"` in its ABI), for an instance this program knows
    /// only by its header: code generation builds or reads the dictionary
    /// from these rows instead of the method units' definitions.
    pub imported_dictionaries: std::collections::BTreeMap<String, ImportedDictionaryAbi>,
    /// Fixed dictionary prefixes read by separately compiled projections.
    pub imported_families: std::collections::BTreeMap<String, crate::specialize::MethodFamily>,
    /// Target-IR `prim` plans carried by linked `.cpk` package optimisations so
    /// saturated direct calls can emit local `alwaysinline` target-IR workers
    /// without polluting this build's own `prims` manifest.
    pub imported_prims: Vec<PrimPlan>,
    /// Module names owned by external `.cpk` package objects in this build:
    /// `lambda_set` treats units in these modules as external boundaries fed by
    /// `imported_lss` rather than peeking at their checked bodies.
    pub external_modules: Vec<String>,
    /// The units of an open program whose lent convention lives in a
    /// worker rather than at their own symbol (`crate::rc::insert_open`):
    /// the symbol stays owned for callers in other artifacts, and the
    /// direct calls the count pass placed go to the worker. Empty for a
    /// closed program, where the symbol itself takes the lent convention.
    pub lent_entries: std::collections::BTreeMap<String, LentEntry>,
    /// Modules this artifact carries as private copies: defined here with
    /// internal linkage, emitted only as far as the artifact's own units
    /// reach them, and never part of its ABI. A package object and a
    /// program linking package objects take the prelude this way, so each
    /// artifact is self-contained for it and no two artifacts' copies can
    /// meet at link time. Empty for a whole program, where every module is
    /// simply emitted.
    pub private_modules: Vec<String>,
    /// Units this artifact defines with weak-ODR linkage: an instantiation
    /// object's copies of a package's polymorphic units (design/interface-
    /// checking.md section 4.9). Every object that defines one of them
    /// defines the same code, and the linker keeps one.
    pub odr_units: Vec<String>,
    /// Interned POD unboxed value layouts (`#[repr(value)]`, `FixedArray`,
    /// and `withLocal` cells) referenced by `ValueLayoutId` (`u32`).
    pub value_layouts: Vec<ValueLayout>,
    /// Per unit, the `Core::Release` block locals whose runtime refcount is
    /// statically proven to be 1 (`crate::rc::prove_uniqueness`): code
    /// generation emits branchless `Release` and unconditional `Reuse` for
    /// them (when not in `--rc-debug` mode and not receiving a frame block).
    pub unique_releases: std::collections::BTreeMap<String, std::collections::BTreeSet<usize>>,
    /// Function unit names whose return type has `type_mult(τ) in {%1, %aff}`
    /// (including imported external declarations), guaranteeing `rc == 1`.
    pub type_returns_unique: std::collections::BTreeSet<String>,
    /// Lifted `spawn` closure worker unit names whose counted captures are all
    /// statically `DeepUnique` (`%1`/`%aff` with zero `%many` heap descendants),
    /// allowing `@cinch_task_spawn_unique` to skip `cinch_mark_mt`.
    pub deep_unique_spawn_closures: std::collections::BTreeSet<String>,
    /// Polymorphic pointer-tagged niche plans keyed by data nominal identity.
    pub poly_niche: std::collections::HashMap<String, PolyNichePlan>,
    /// Constructor unit name -> `(data_identity, PolyNicheCtor)`.
    pub poly_niche_ctors: std::collections::HashMap<String, (String, PolyNicheCtor)>,
    /// Resolved process-wide `#[global-heap]` binding (top-level 0-arity `Heap` unit).
    pub global_heap: Option<GlobalHeapBinding>,
    /// Cited signature laws from `Represent` instance `justify` clauses
    /// (merged into `assumptions.declared` in the build manifest).
    pub repr_assumptions: Vec<String>,
    /// Recorded `Represent` fast-path specialization firings (merged into
    /// `specialization.sites` in the build manifest).
    pub repr_sites: Vec<OptSite>,
    /// Zero-initialized POD static and thread-local storage definitions.
    pub statics: Vec<StaticDef>,
    /// True once `crate::wide::insert_edges` has already run on this program.
    pub(crate) wide_edges_inserted: bool,
    /// Metadata for `world`-scoped `open data` constructors (unit id -> meta).
    pub open_world_ctors: std::collections::BTreeMap<String, OpenWorldCtorMeta>,
    /// Step-4 sealed `world` `open data` definitions emitted once in the root link unit.
    pub open_world_sealed_defs: Vec<OpenWorldCtorMeta>,
    /// Module whose `.o` emits `open_world_sealed_defs` (None = whole-program / entry module).
    pub open_world_seal_module: Option<String>,
    /// Per-function effect labels (`"Mod.fn"` -> set of effect names) for `RequireCond::EffectDisjoint`.
    pub fn_effects: HashMap<String, std::collections::BTreeSet<String>>,
}

/// Separate-compilation metadata for a `world`-scoped `open data` constructor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenWorldCtorMeta {
    pub open_type: String,
    pub owner_module: String,
    pub ctor_name: String,
    pub placeholder_tag: usize,
    pub sealed_tag: Option<usize>,
    pub tag_sym: String,
    pub desc_sym: String,
    pub fields: usize,
    pub counted_mask: u64,
}

pub fn mangle_open_symbol_part(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    out
}

pub fn open_world_tag_symbol(open_type: &str, owner_module: &str, ctor_name: &str) -> String {
    format!(
        "__cinch_open_tag_{}_{}_{}",
        mangle_open_symbol_part(open_type),
        mangle_open_symbol_part(owner_module),
        mangle_open_symbol_part(ctor_name),
    )
}

pub fn open_world_desc_symbol(open_type: &str, owner_module: &str, ctor_name: &str) -> String {
    format!(
        "__cinch_open_desc_{}_{}_{}",
        mangle_open_symbol_part(open_type),
        mangle_open_symbol_part(owner_module),
        mangle_open_symbol_part(ctor_name),
    )
}

/// Resolved process-wide `#[global-heap]` binding (top-level 0-arity `Heap` unit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalHeapBinding {
    /// Qualified unit name of the `#[global-heap]` top-level `Heap` binding.
    pub unit: String,
}

/// Higher-order lambda-set summary published per unit row (`"lss"`) in `.cpk`
/// package object ABI metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportedLssSummary {
    pub ret_closed: bool,
    pub ret_params: Vec<usize>,
    pub ret_targets: Vec<(String, usize, usize)>,
    pub called_params: Vec<bool>,
}

/// Physical unit ABI signature published per unit row in `.cpk` metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportedUnitAbi {
    /// Optional direct-call companion. None for objects built before this ABI.
    pub result_niche: Option<(String, String, usize, i64)>,
    pub params: Vec<Class>,
    pub result: Option<Class>,
}

/// An instance dictionary published per `"dictionaries"` row in `.cpk`
/// metadata: each method unit with its arity, the stored word classes, and
/// the value slots captured ahead of the factory context.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportedDictionaryAbi {
    pub context_arity: usize,
    pub methods: Vec<(String, usize)>,
    pub fields: Vec<Class>,
    pub values: Vec<Vec<usize>>,
}

/// Where a unit with lent parameters takes them ([`Program::lent_entries`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LentEntry {
    /// Defined here: code generation runs the body in a worker of the
    /// unit's tail width and makes the symbol an owned wrapper.
    Local,
    /// Defined by a linked object, which published its worker's width.
    Imported { width: usize },
}

impl Program {
    /// Assemble untrusted Core function units with empty auxiliary metadata.
    /// Built-in constructor layouts remain uncertified until the complete
    /// inventory is validated; emission never infers missing constructors.
    pub fn from_functions(fns: Vec<FnDef>) -> Program {
        Program {
            checked_builtin_constructors: None,
            total_bodies: crate::total::CheckedGraph::empty(),
            fns,
            instances: Vec::new(),
            main: None,
            rewrites: Vec::new(),
            plans: Default::default(),
            foreigns: Default::default(),
            prims: Vec::new(),
            laws: Vec::new(),
            lent: Default::default(),
            frame: Default::default(),
            stack: Default::default(),
            inline: Default::default(),
            borrowed: Default::default(),
            imported_non_escape: Default::default(),
            imported_lss: Default::default(),
            imported_units: Default::default(),
            imported_dictionaries: Default::default(),
            imported_families: Default::default(),
            imported_prims: Vec::new(),
            external_modules: Vec::new(),
            lent_entries: Default::default(),
            private_modules: Vec::new(),
            odr_units: Vec::new(),
            value_layouts: Vec::new(),
            unique_releases: Default::default(),
            type_returns_unique: Default::default(),
            deep_unique_spawn_closures: Default::default(),
            poly_niche: Default::default(),
            poly_niche_ctors: Default::default(),
            global_heap: None,
            repr_assumptions: Vec::new(),
            repr_sites: Vec::new(),
            statics: Vec::new(),
            wide_edges_inserted: false,
            open_world_ctors: Default::default(),
            open_world_sealed_defs: Vec::new(),
            open_world_seal_module: None,
            fn_effects: Default::default(),
        }
    }

    /// Validate this independently assembled program's complete built-in
    /// constructor inventory before any specialization or reachability pruning.
    pub(crate) fn certify_builtin_constructors(&mut self) -> Result<()> {
        self.checked_builtin_constructors =
            Some(crate::codegen::check_full_builtin_constructors(&self.fns)?);
        Ok(())
    }

    /// Borrow the original validated inventory for surviving-unit consistency
    /// checks. The certificate stays private to this program and its transforms.
    pub(crate) fn checked_builtin_constructors(&self) -> Option<&BuiltinConstructorInventory> {
        self.checked_builtin_constructors.as_ref()
    }

    /// Every non-unit field copied, with no functions and no dictionaries.
    /// A pass that rebuilds both lists from scratch takes this instead of
    /// cloning units it will only discard.
    pub fn skeleton(&self) -> Program {
        Program {
            checked_builtin_constructors: self.checked_builtin_constructors.clone(),
            total_bodies: self.total_bodies.clone(),
            fns: Vec::new(),
            instances: Vec::new(),
            main: self.main.clone(),
            rewrites: self.rewrites.clone(),
            plans: self.plans.clone(),
            foreigns: self.foreigns.clone(),
            prims: self.prims.clone(),
            laws: self.laws.clone(),
            lent: self.lent.clone(),
            frame: self.frame.clone(),
            stack: self.stack.clone(),
            inline: self.inline.clone(),
            borrowed: self.borrowed.clone(),
            imported_non_escape: self.imported_non_escape.clone(),
            imported_lss: self.imported_lss.clone(),
            imported_units: self.imported_units.clone(),
            imported_dictionaries: self.imported_dictionaries.clone(),
            imported_families: self.imported_families.clone(),
            imported_prims: self.imported_prims.clone(),
            external_modules: self.external_modules.clone(),
            lent_entries: self.lent_entries.clone(),
            private_modules: self.private_modules.clone(),
            odr_units: self.odr_units.clone(),
            value_layouts: self.value_layouts.clone(),
            unique_releases: self.unique_releases.clone(),
            type_returns_unique: self.type_returns_unique.clone(),
            deep_unique_spawn_closures: self.deep_unique_spawn_closures.clone(),
            poly_niche: self.poly_niche.clone(),
            poly_niche_ctors: self.poly_niche_ctors.clone(),
            global_heap: self.global_heap.clone(),
            repr_assumptions: self.repr_assumptions.clone(),
            repr_sites: self.repr_sites.clone(),
            statics: self.statics.clone(),
            wide_edges_inserted: self.wide_edges_inserted,
            open_world_ctors: self.open_world_ctors.clone(),
            open_world_sealed_defs: self.open_world_sealed_defs.clone(),
            open_world_seal_module: self.open_world_seal_module.clone(),
            fn_effects: self.fn_effects.clone(),
        }
    }
}

/// Base constructor unit to its original nominal type, tag and runtime field
/// count. This inventory records checked declarations, never inferred payloads.
pub(crate) type BuiltinConstructorInventory =
    std::collections::BTreeMap<String, (String, usize, usize)>;

/// A checked rewrite rule. `pattern` is the elaborated form of the rule's
/// `match` term, whose occurrences of the pattern variables (the rule's
/// `forall` and `using` binders, by [`LocalId`]) are the match holes;
/// `template` is the elaborated `replace` term over the same binder ids.
/// Matching is first-order: a hole matches any subterm, and a repeated
/// hole must match structurally equal subterms.
#[derive(Clone, Debug)]
pub struct RewriteRule {
    pub name: String,
    pub module: String,
    /// `target rewrite`: may only be applied where its capability
    /// condition is valid (platform proofs and SIMD specification
    /// section 3).
    pub target: bool,
    /// The pattern variables' local ids (the match holes).
    pub holes: Vec<LocalId>,
    pub pattern: Core,
    pub template: Core,
    /// The `require` applicability condition over the same binders.
    pub require: Option<Core>,
    /// The condition's operative form (the optimizer evaluates this at a
    /// match site; `require` is kept for the report).
    pub cond: RequireCond,
    /// Holes whose bound argument must be a pure callback for the rule to
    /// apply (modules and compilation specification section 5: a theorem
    /// proved for pure values must not be reused for effectful callbacks).
    pub pure_holes: Vec<LocalId>,
    /// Holes whose bound argument supplies a capability or dictionary of
    /// this class (the rule's `using` binders).
    pub dict_holes: Vec<(LocalId, String)>,
    /// Justification identities recorded in the artifact manifest
    /// (`assumptions.declared` when no instance discharges them).
    pub assumptions: Vec<String>,
    /// Source line of the declaration (for the specialization report).
    pub line: u32,
}

/// A `require` clause's operative form. The optimizer applies a rule only
/// where its condition holds (platform proofs and SIMD specification
/// section 3: a target rule applies only in a region where the required
/// capability is valid).
#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub enum RequireCond {
    /// No `require` clause (or one that is statically true).
    Always,
    /// Conjunction of multiple conditions (e.g., multiple `%0` preconditions).
    All(Vec<RequireCond>),
    /// `Available v` over the rule's `using` binder `hole` of class
    /// `class`: the rule applies only where that capability is in the
    /// enclosing function's validity scope.
    CapabilityInScope { hole: LocalId, class: String },
    /// `%0` side condition discharged via dominating `meta/core-guards` + `DomTree`
    /// or active branch guard in scope, matching guarded argument holes.
    GuardDominated {
        cond_fn: String,
        arg_holes: Vec<Option<LocalId>>,
        sense: bool,
    },
    /// A refinement comparison over rule holes and integer literals. The
    /// optimizer discharges it only when both operands are integer literals
    /// at the match site; every other firing is refused.
    RefinementCmp {
        op: CmpOp,
        lhs: CondOperand,
        rhs: CondOperand,
    },
    /// Effect-aware commutation / pure hole / disjoint effect check via `meta/fn-effects`.
    EffectDisjoint { holes: Vec<LocalId> },
    /// Statically false: the rule never applies.
    Never,
    /// Not statically decidable at the match site: refused there.
    Unknown,
}

/// One operand of a [`RequireCond::RefinementCmp`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CondOperand {
    Hole(LocalId),
    Int(i128),
}

/// A `prim` declaration's tier (primitive operations and inline target
/// IR specification section 5): every body justified makes the prim
/// `Justified` (the contract is the signature plus the law identity and
/// bodies are representation), otherwise the prim is `Assumed` (the
/// body content is contract: editing it stales dependents).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrimTier {
    /// Every target-IR body was formally verified by `prim_verify` with
    /// checked `TrustReceipt`s (bodies are representation-only in `iface_hash`).
    Verified,
    Justified,
    Assumed,
}

/// One checked target-IR body of a `prim` (primitive operations and
/// inline target IR specification sections 2-4): the verbatim fragment
/// with its family, capability condition, immediate parameters, `uses`
/// contracts and containment validation result.
#[derive(Clone, Debug)]
pub struct PrimBodyPlan {
    /// The target-IR family (`llvm`, `asm`, `wasm`).
    pub family: String,
    /// The inline fragment, verbatim.
    pub fragment: String,
    /// The `when` condition's capability name (`None`: the baseline
    /// body).
    pub when: Option<String>,
    /// Immediate parameter indices (`immarg`).
    pub immarg: Vec<u64>,
    /// The `uses` contracts the fragment may call.
    pub uses: Vec<PrimUseContract>,
    /// Justification identities this body cites (the tier is per-`prim`:
    /// the weakest body governs).
    pub assumptions: Vec<String>,
    /// The body is marked `unsafe`: containment cannot verify its
    /// effects, so its declared row is trusted, not verified, and the
    /// trust is recorded as an assumption with this per-body identity
    /// (primitive operations and inline target IR specification
    /// section 4).
    pub trusted: bool,
    /// The per-body trust identity (`prim:unit#bodyhash`) when trusted.
    pub trust_id: String,
    /// The containment validation result (specification section 4).
    pub validation: String,
    /// Produced by actual register-only LLVM containment, or the same
    /// fully-verified typed NoUF scalar/vector lowering. Neither an effect
    /// row nor an opaque/imported/synthesized body's metadata grants it.
    pub(crate) guard_memory_free: bool,
    /// Formal verification receipts emitted when `justify verify*` discharges
    /// this body's obligations through `prim_verify`.
    pub receipts: Vec<crate::prim_verify::TrustReceipt>,
}

/// One `uses` contract of a `prim` body (primitive operations and
/// inline target IR specification section 4): an external symbol the
/// fragment may call, the contract as written, and the machine shapes the
/// emitted module declares. A fragment calls the symbol directly, so the
/// contract states the C ABI each position crosses as: one machine scalar
/// per parameter slot, and a machine scalar or no value (`Unit`, a `void`
/// return). Nothing here marshals a pointer or an aggregate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrimUseContract {
    pub symbol: String,
    /// The contract as written, for the manifest and diagnostics.
    pub ty: String,
    /// The parameter slots, in order.
    pub args: Vec<PrimAbiTy>,
    /// The result shape, `None` for `Unit` (the symbol returns nothing).
    pub result: Option<PrimAbiTy>,
}

/// A `prim` ABI scalar (primitive operations and inline target IR
/// specification section 4's declared ABI): the bridge shape between
/// the canonical word convention and the inline fragment's parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrimAbiTy {
    /// An integer or character scalar at `bits` width.
    Int { bits: u32, signed: bool },
    F32,
    F64,
    /// A native target pointer (`ptr` in LLVM IR, target pointer width in bytes).
    Ptr,
    /// A `Unit` return (`void` in LLVM IR).
    Unit,
}

/// One runtime-detectable ISA specialization of a `prim` retained beside its
/// baseline fallback when `TargetProfile::runtime_dispatch` is enabled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimePrimVariant {
    /// Index into `PrimPlan::bodies`.
    pub body_index: usize,
    /// Canonical ISA feature bitmask (`crate::isa`) required by this body.
    pub required_isa: u64,
    /// LLVM `"target-features"` string for this variant (e.g. `"+aes"`).
    pub llvm_features: String,
}

/// A checked `prim` (primitive operations and inline target IR
/// specification section 8): the report and artifact manifest record,
/// per prim, the selected body's family and condition, its tier, its
/// `uses` list and its validation result; selection never enters the
/// compiled interface's contract projection (section 6).
#[derive(Clone, Debug)]
pub struct PrimPlan {
    /// The synthesized unit name (`Module.name`).
    pub unit: String,
    pub module: String,
    pub name: String,
    /// The rendered declared signature.
    pub ty: String,
    /// The canonical word arity.
    pub arity: usize,
    /// The declared ABI's argument and result shapes (the fragment's).
    pub args: Vec<PrimAbiTy>,
    pub res: PrimAbiTy,
    /// Whether the declared result type is `Bool` (which crosses LLVM as `i8`).
    pub res_bool: bool,
    /// The declared effect row is empty (the body is pure computation).
    pub pure: bool,
    pub tier: PrimTier,
    /// The law identities the contract is stated over (the justified
    /// tier's contract identity).
    pub laws: Vec<String>,
    /// Checked proof of the selected body, not a law or solver certificate.
    pub proof: Option<String>,
    /// Optional resolved specification identity (`Module.spec#<hash>`) from
    /// a `prim ... spec <expr> where` declaration.
    pub spec: Option<String>,
    /// The selected body's index into `bodies`, and why (section 6).
    pub selected: usize,
    pub selected_why: String,
    /// Per-family implementation units: the family and its body's index
    /// (the family's matching conditional body or its baseline), for the
    /// emission path's synthesized implementation units.
    pub family_units: Vec<(String, usize)>,
    pub bodies: Vec<PrimBodyPlan>,
    /// The artifact identity: the signature plus the law identities for
    /// a justified prim; the body content hash for an assumed one.
    pub identity: String,
    /// Runtime-detectable ISA variants retained beside the baseline body,
    /// ordered from most specific (highest bit count) to least specific.
    pub runtime_variants: Vec<RuntimePrimVariant>,
    /// ISA bitmask required unconditionally by `selected` (non-zero on
    /// specialized `$isa_<hex>` prim clones or statically guaranteed ISA builds).
    pub required_isa: u64,
}

/// One instance's law check row for the artifact manifest (primitive
/// operations and inline target IR specification section 5): what the
/// sample-wise check decided, honestly (`checked` over the samples it
/// ran, or `not checked` at the law machinery's boundary).
#[derive(Clone, Debug)]
pub struct LawRow {
    pub instance: String,
    pub class: String,
    pub law: String,
    /// `checked (N samples)` or `not checked (reason)`.
    pub status: String,
}

// ============================== the tail-call report (D104) ==============================

/// The unit a call head names, with its arity (`None` for a dynamically
/// dispatched head): the tail-call report's notion of a callable unit.
fn scan_unit_of(
    e: &Core,
    fns: &std::collections::HashMap<String, usize>,
    insts: &std::collections::HashMap<String, usize>,
    foreigns: &std::collections::BTreeMap<String, ForeignPlan>,
) -> Option<(String, usize)> {
    match e {
        Core::Global(id, _) | Core::Ctor(id, _) => fns
            .get(id.as_str())
            .or_else(|| insts.get(id.as_str()))
            .map(|a| (id.to_string(), *a)),
        Core::Prim(op) => Some((op.symbol(), op.arity())),
        Core::Foreign(n) => foreigns.get(n).map(|p| (n.clone(), p.arity())),
        _ => None,
    }
}

/// One recursive group of the call graph with its tail-call mark
/// (surface grammar local amendments section 9): `"marked"` when the
/// group's self and mutual tail calls compile to jumps or `musttail`
/// calls (constant stack), `"fallback (<reason>)"` when one compiles to
/// an ordinary call (the reason names the call that could not be
/// tail-marked).
#[derive(Clone, Debug)]
pub struct TailGroup {
    /// The group's units, sorted.
    pub members: Vec<String>,
    /// `"marked"` or `"fallback (<reason>)"`.
    pub mark: String,
}

/// The recursive groups of `program`'s call graph with their tail-call
/// marks (surface grammar local amendments section 9), for the
/// `tail_calls` section of the artifact manifest. Non-recursive units
/// form no group: they need no marking.
///
/// The mark is exactly the language's guarantee: a tail call to a member
/// of the group (a self call, or a mutual call) lowers to a jump or a
/// `musttail` call when the callee is a known unit applied to its exact
/// arity. Members of different arities share one widened tail signature
/// ([`tail_widths`]), so a mutual call between them is a `musttail` call
/// too. Tail calls to units outside the group and dynamically dispatched
/// tail calls are outside the claim (a dynamic cycle through a
/// first-class self value is not statically visible). The tail positions
/// mirror the code generator's [`crate::codegen`] `emit_tail`: `Let`
/// bodies, `If` branches and `Case` alternatives, stopping at the first
/// call.
pub fn tail_report(program: &Program) -> Vec<TailGroup> {
    tail_groups(program).into_iter().map(|(g, _)| g).collect()
}

/// The widened tail signature of every unit that needs one: the unit's
/// name to its group's width, for each member of a recursive group whose
/// member tail calls cross arities and whose own arity is below the
/// group's widest. `musttail` needs the caller's and the callee's
/// prototypes to be identical, so code generation runs such a member's
/// body in a worker taking `width` words (the trailing ones unused) and
/// keeps the unit's own symbol as a one-call wrapper for closures and
/// other entries; every member then tail-calls every other through
/// prototypes of one shape.
pub fn tail_widths(program: &Program) -> HashMap<String, usize> {
    tail_widths_for_groups(program, &tail_groups(program))
}

pub(crate) fn tail_widths_for_groups(
    program: &Program,
    groups: &[(TailGroup, Option<usize>)],
) -> HashMap<String, usize> {
    let arities: HashMap<&str, usize> =
        program.fns.iter().map(|f| (f.id.as_str(), f.arity())).collect();
    let mut widths = HashMap::new();
    for (group, width) in groups {
        let Some(width) = *width else {
            continue;
        };
        for member in &group.members {
            if arities.get(member.as_str()).is_some_and(|&arity| arity < width) {
                widths.insert(member.clone(), width);
            }
        }
    }
    widths
}

/// Strongly connected components of a graph given as adjacency lists
/// (Tarjan, iterative: the graphs are declaration counts, and recursion
/// would be the only depth limit). Components come out in reverse
/// topological order and each component's members are sorted.
pub(crate) fn strongly_connected(edges: &[Vec<usize>]) -> Vec<Vec<usize>> {
    #[derive(Clone, Copy)]
    struct Node {
        index: usize,
        low: usize,
        on_stack: bool,
    }
    let n = edges.len();
    let mut nodes: Vec<Option<Node>> = vec![None; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut next_index = 0usize;
    let mut out: Vec<Vec<usize>> = Vec::new();
    // (node, next edge position to consider)
    let mut frames: Vec<(usize, usize)> = Vec::new();
    for root in 0..n {
        if nodes[root].is_some() {
            continue;
        }
        nodes[root] = Some(Node { index: next_index, low: next_index, on_stack: true });
        next_index += 1;
        stack.push(root);
        frames.push((root, 0));
        while let Some(&mut (node, ref mut cursor)) = frames.last_mut() {
            if *cursor < edges[node].len() {
                let to = edges[node][*cursor];
                *cursor += 1;
                match nodes[to] {
                    None => {
                        nodes[to] = Some(Node { index: next_index, low: next_index, on_stack: true });
                        next_index += 1;
                        stack.push(to);
                        frames.push((to, 0));
                    }
                    Some(other) if other.on_stack => {
                        let low = nodes[node].unwrap().low.min(other.index);
                        nodes[node] = Some(Node { low, ..nodes[node].unwrap() });
                    }
                    Some(_) => {}
                }
            } else {
                frames.pop();
                let finished = nodes[node].unwrap();
                if let Some(&mut (parent, _)) = frames.last_mut() {
                    let low = nodes[parent].unwrap().low.min(finished.low);
                    nodes[parent] = Some(Node { low, ..nodes[parent].unwrap() });
                }
                if finished.low == finished.index {
                    let mut component: Vec<usize> = Vec::new();
                    while let Some(top) = stack.pop() {
                        nodes[top] = Some(Node { on_stack: false, ..nodes[top].unwrap() });
                        component.push(top);
                        if top == node {
                            break;
                        }
                    }
                    component.sort_unstable();
                    out.push(component);
                }
            }
        }
    }
    out
}

/// [`tail_report`]'s groups, each with the width its members lower
/// under when their tail calls cross arities ([`tail_widths`]).
pub(crate) fn tail_groups(program: &Program) -> Vec<(TailGroup, Option<usize>)> {
    // Only units with Core bodies can be members of a cycle. Resolve
    // symbolic names once at the call edge and use dense IDs thereafter.
    let bodies = program.fns.iter()
        .filter(|f| f.prim.is_none() && f.ctor.is_none())
        .map(|f| (f.id.as_str(), f))
        .collect::<HashMap<_, _>>();
    let mut functions: Vec<_> = bodies.into_values().collect();
    functions.sort_unstable_by(|a, b| a.id.symbol().cmp(&b.id.symbol()));
    let index: HashMap<_, _> = functions.iter().enumerate()
        .map(|(id, f)| (f.id.as_str(), id)).collect();

    #[crate::grows_stack]
    fn collect_edges(e: &Core, index: &HashMap<&str, usize>, out: &mut Vec<usize>) {
        match e {
            Core::App(head, _) => {
                if let Core::Global(name, _) = &**head {
                    if let Some(&id) = index.get(name.as_str()) {
                        out.push(id);
                    }
                }
                collect_edges(head, index, out);
            }
            Core::Quote { body: Some(body), .. } => collect_edges(body, index, out),
            _ => {}
        }
        each_child(e, &mut |child| collect_edges(child, index, out));
    }

    let edges: Vec<_> = functions.iter().map(|f| {
        let mut out = Vec::new();
        collect_edges(&f.body, &index, &mut out);
        out.sort_unstable();
        out.dedup();
        out
    }).collect();

    #[crate::grows_stack]
    fn visit_tail_calls(e: &Core, apply: &mut impl FnMut(&str, usize)) {
        match e {
            Core::Let(_, _, _, body) => visit_tail_calls(body, apply),
            Core::If(_, then_, else_) => {
                visit_tail_calls(&then_.body, apply);
                visit_tail_calls(&else_.body, apply);
            }
            Core::Case { alts, .. } => {
                for alt in alts {
                    visit_tail_calls(&alt.body, apply);
                }
            }
            Core::App(head, args) => {
                if let Core::Global(name, _) = &**head {
                    apply(&name.symbol(), args.len());
                }
            }
            _ => {}
        }
    }

    let components = strongly_connected(&edges);
    let mut component_of = vec![0; functions.len()];
    for (id, members) in components.iter().enumerate() {
        for &member in members {
            component_of[member] = id;
        }
    }
    let mut groups = Vec::new();
    for (id, members) in components.into_iter().enumerate() {
        if members.len() == 1 && !edges[members[0]].contains(&members[0]) {
            continue;
        }
        let width = members.iter().map(|&member| functions[member].arity()).max().unwrap_or(0);
        let widenable = members.iter().all(|&member| !functions[member].meta.prim_body);
        let mut widen = false;
        let mut fallback = None;
        for &member in &members {
            let caller = functions[member];
            visit_tail_calls(&caller.body, &mut |name, args| {
                let Some(&callee) = index.get(name) else { return };
                if component_of[callee] != id {
                    return;
                }
                let callee_arity = functions[callee].arity();
                let caller_arity = caller.arity();
                if args != callee_arity {
                    fallback.get_or_insert_with(|| format!(
                        "tail call {} -> {name}: applied to {args} arguments, unit arity {callee_arity}", caller.id.symbol()
                    ));
                } else if callee_arity != caller_arity && !widenable {
                    fallback.get_or_insert_with(|| format!(
                        "tail call {} -> {name}: arity {callee_arity} differs from caller arity {caller_arity}", caller.id.symbol()
                    ));
                } else {
                    widen |= callee_arity != caller_arity;
                }
            });
        }
        let names = members.iter().map(|&member| functions[member].id.to_string()).collect();
        let mark = fallback.map_or_else(|| "marked".into(), |reason| format!("fallback ({reason})"));
        groups.push((TailGroup { members: names, mark }, widen.then_some(width)));
    }
    groups.sort_by(|a, b| a.0.members.cmp(&b.0.members));
    groups
}

/// One call from a unit's body to a named callee, with whether the call
/// sits in a tail position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallSite {
    pub callee: String,
    pub tail: bool,
}

/// Every call from `unit`'s body to a unit named in `callees`, in
/// traversal order. The tail-position notion is the tail-call report's
/// own (decisions D104 and D138): the same walk that decides which
/// calls lower to jumps or `musttail` calls, over the same call-head
/// resolution. P20's recursion assertions read this scan as the source
/// of truth for "a tail call"; a body under a hoisted lambda is its own
/// unit and is scanned by naming that unit.
pub fn calls_to(
    program: &Program,
    unit: &str,
    callees: &std::collections::BTreeSet<String>,
) -> Vec<CallSite> {
    let mut fns: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut insts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for f in &program.fns {
        fns.insert(f.id.to_string(), f.arity());
    }
    for i in &program.instances {
        insts.insert(format!("{}.mk", i.id.symbol()), i.subdict_count);
    }
    let body = program
        .fns
        .iter()
        .find(|f| f.id.symbol() == unit && f.prim.is_none() && f.ctor.is_none())
        .map(|f| &f.body);
    let Some(body) = body else {
        return Vec::new();
    };
    let mut out = Vec::new();
    calls_walk(body, true, &fns, &insts, &program.foreigns, callees, &mut out);
    out
}

/// The `calls_to` walk: `tail` mirrors `tail_report`'s `tail_calls`
/// (a `Let` body, an `If` branch, a `Case` alternative, or the head of
/// an application), and every other subterm is scanned in non-tail
/// position. A hoisted lambda's body is another unit's body, so only
/// its captured environment is scanned here.
#[crate::grows_stack]
fn calls_walk(
    e: &Core,
    tail: bool,
    fns: &std::collections::HashMap<String, usize>,
    insts: &std::collections::HashMap<String, usize>,
    foreigns: &std::collections::BTreeMap<String, ForeignPlan>,
    callees: &std::collections::BTreeSet<String>,
    out: &mut Vec<CallSite>,
) {
    match e {
        Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit
        | Core::Var(_) | Core::Global(..) | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_)
        | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc
        | Core::SyntaxLit(..) | Core::StrLit(_) => {}
        Core::Reuse { ctor, args, .. } => {
            if callees.contains(ctor.as_str()) {
                out.push(CallSite { callee: ctor.to_string(), tail: false });
            }
            for a in args {
                calls_walk(a, false, fns, insts, foreigns, callees, out);
            }
        }
        Core::Quote { holes, body, .. } => {
            for h in holes {
                calls_walk(h, false, fns, insts, foreigns, callees, out);
            }
            if let Some(b) = body {
                calls_walk(b, false, fns, insts, foreigns, callees, out);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                calls_walk(h, false, fns, insts, foreigns, callees, out);
            }
        }
        Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) | Core::BoxGet(d, _) | Core::BoxClear(d, _) => {
            calls_walk(d, false, fns, insts, foreigns, callees, out)
        }
        Core::InstDict(_, args, _) => {
            for a in args {
                calls_walk(a, false, fns, insts, foreigns, callees, out);
            }
        }
        Core::App(f, args) => {
            if let Some((u, _)) = scan_unit_of(f, fns, insts, foreigns) {
                if callees.contains(&u) {
                    out.push(CallSite { callee: u, tail });
                }
            }
            calls_walk(f, false, fns, insts, foreigns, callees, out);
            for a in args {
                calls_walk(a, false, fns, insts, foreigns, callees, out);
            }
        }
        Core::Lam { env, .. } => {
            for a in env {
                calls_walk(a, false, fns, insts, foreigns, callees, out);
            }
        }
        Core::Let(_, _, v, body) => {
            calls_walk(v, false, fns, insts, foreigns, callees, out);
            calls_walk(body, tail, fns, insts, foreigns, callees, out);
        }
        // A join body is a tail position of this unit (its jumps return
        // from the join), and so is the continuation.
        Core::Join { body, rest, .. } => {
            calls_walk(body, tail, fns, insts, foreigns, callees, out);
            calls_walk(rest, tail, fns, insts, foreigns, callees, out);
        }
        Core::Jump { args, .. } => {
            for a in args {
                calls_walk(a, false, fns, insts, foreigns, callees, out);
            }
        }
        Core::BoxInit(_, v, _) | Core::LazyInit(_, v) | Core::RefSet(_, v, _) => {
            calls_walk(v, false, fns, insts, foreigns, callees, out)
        }
        Core::Dup(_, _, body) | Core::Drop(_, _, body) => {
            calls_walk(body, tail, fns, insts, foreigns, callees, out)
        }
        Core::Release(r) => {
            calls_walk(&r.body, tail, fns, insts, foreigns, callees, out)
        }
        Core::If(c, t, fe) => {
            calls_walk(c, false, fns, insts, foreigns, callees, out);
            calls_walk(&t.body, tail, fns, insts, foreigns, callees, out);
            calls_walk(&fe.body, tail, fns, insts, foreigns, callees, out);
        }
        Core::Case { scrut, alts } => {
            calls_walk(scrut, false, fns, insts, foreigns, callees, out);
            for a in alts {
                calls_walk(&a.body, tail, fns, insts, foreigns, callees, out);
            }
        }
    }
}

// ============================== P10: the optimizer ==============================
//
// Rewrites, the driving engine, and target profiles (modules and
// compilation specification sections 5, 6, 10 and 13; supercompilation
// and JIT specification sections 2-5, 8 and 9; attribute annotations
// specification section 2.4). The engine is a library over the core
// language: it drives symbolic evaluation bounded by a whistle and a fuel
// bound taken from the target profile, residualizes at the barriers of
// supercompilation section 3, reconciles decision-point weights as the
// attribute chapter requires, and rechecks every residual program before
// installing it (trust level 2, full recheck).

/// The target's vector shape (platform proofs and SIMD specification
/// section 6): a fixed lane width, or a scalable vector whose active
/// length is a runtime parameter of the proof. A rule over a scalable
/// shape must not assume an observed length stays fixed beyond the
/// capability's validity scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorShape {
    Fixed(u64),
    Scalable,
}

/// The artifact shape of a deployment (WebAssembly and WASI
/// specification section 2): core Wasm, a browser deployment, or a
/// component artifact, each an independent dimension from the
/// instruction features it assumes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactProfile {
    /// The bootstrap host target.
    Native,
    /// A core Wasm module with explicit imports and exports for
    /// embedding.
    CoreWasm,
    /// A core module plus generated host bindings and an explicit
    /// browser capability policy.
    Browser,
    /// A Component Model artifact: a WIT world, canonical bindings and
    /// pinned WASI dependencies (the preferred WASI 0.3 profile).
    WasiComponent,
    /// Versioned older interfaces and checked or explicitly trusted
    /// adapters (the pinned WASI 0.2 compatibility profile).
    Wasi02Compat,
}

impl ArtifactProfile {
    /// The spelling recorded in artifacts.
    pub fn spelling(self) -> &'static str {
        match self {
            ArtifactProfile::Native => "native",
            ArtifactProfile::CoreWasm => "core-wasm",
            ArtifactProfile::Browser => "browser",
            ArtifactProfile::WasiComponent => "wasi-component",
            ArtifactProfile::Wasi02Compat => "wasi-0.2-compat",
        }
    }
}

/// A target profile: the instruction semantics and deployment assumptions
/// of the artifact, and the driving bounds of specialization (platform
/// proofs and SIMD specification section 1; supercompilation and JIT
/// specification section 5: fuel and measure bounds are target profile
/// parameters). The profile records which fields a proof depends on; a
/// changed intrinsic model invalidates dependent specializations.
#[derive(Clone, Debug)]
pub struct TargetProfile {
    pub name: String,
    /// The target triple (the identity cross-compilation keys on; the
    /// `when arch <name>` platform predicates match its arch component,
    /// primitive operations and inline target IR specification
    /// section 13). A real triple, `arch-vendor-os[-abi]`, because a
    /// package manifest selects modules and link words by operating
    /// system, architecture, and version (design/base-as-a-package.md
    /// section 4.1).
    pub triple: String,
    /// The triple's operating-system component: `darwin`, `linux`, or
    /// `windows`. Read by a condition through the profile the position
    /// resolves in ([`condition_context`]): the compile target for emitted
    /// code, this machine for compile-time code, so a cross compile cannot
    /// pick up the laptop's conditions in the artifact and an availability
    /// question cannot borrow the target's answer.
    pub os: String,
    /// The triple's architecture component: `aarch64`, `x86_64`, `wasm32`.
    pub arch: String,
    /// The C library the target links: `libSystem`, `glibc`, `musl`,
    /// `none` for a kernel-only or Wasm target. A package condition on
    /// `libc` distinguishes the Linux splits.
    pub libc: String,
    /// The target platform version (`14.0` on Darwin, `6.8` as a kernel
    /// version on Linux), or `None` when the caller did not state one.
    /// A manifest condition on `os_version` cannot be evaluated against
    /// `None`, and the resolver refuses rather than guessing, because a
    /// host-derived version would make the lock machine-specific.
    pub os_version: Option<String>,
    /// Pointer and word width in bits (`Usize`/`Isize` width).
    pub word_size: u32,
    /// `"little"` or `"big"`.
    pub endian: String,
    pub vector_shape: VectorShape,
    /// Feature assumptions the deployment contract requires.
    pub features: Vec<String>,
    /// Driving fuel: how many unfoldings one driving site may spend
    /// before it must residualize (supercompilation section 5).
    pub fuel: u32,
    /// The whistle's measure bound: residual programs may not grow past
    /// `measure` times the original size.
    pub measure: u32,
    /// Whether this profile admits runtime code generation (`eval` of a
    /// typed quote; supercompilation section 7: a profile MAY forbid it).
    pub allow_eval: bool,
    /// The artifact shape (WebAssembly and WASI specification section 2).
    pub artifact: ArtifactProfile,
    /// Capabilities the deployment contract assumes (an assumed
    /// deployment baseline, enforced at artifact admission: platform
    /// proofs and SIMD specification section 3).
    pub required: Vec<String>,
    /// The `jpl` target profile (attribute annotations specification
    /// section 10; decision D114): the whole safety assertion set is
    /// mandatory at the JPL rule numbers for every user definition.
    pub jpl: bool,
    /// Reference count debugging (design/reclamation.md sections 3 and
    /// 9): every dup and drop the compiled program performs calls the
    /// runtime's out-of-line `cinch_dup`/`cinch_drop` instead of the
    /// inline fast paths, so that running it under `CINCH_RC_DEBUG=1`
    /// checks every count operation against a live header and traps on a
    /// use after free. It is a build property (the inline paths cannot
    /// check), off by default.
    pub rc_debug: bool,
    /// Reclamation (design/reclamation.md slice S6): `crate::rc` inserts
    /// dup and drop over the residual program, and code generation emits
    /// the matching ownership in the apply stubs, primitive and foreign
    /// wrappers, dictionary construction and projections. On by default;
    /// with it off, nothing is counted and every block leaks.
    pub reclaim: bool,
    /// Constructed product results (`design/cps-optimisation.md`,
    /// "Multi-word results"): a unit that always returns one small
    /// constructor returns its fields in registers. On by default;
    /// `CINCH_NO_CPR=1` turns it off for measurement.
    pub no_cpr: bool,
    /// Formal verification mode for `prim ... justify verify*` declarations
    /// (`--prim-verify=default|strict|lax|off` or `CINCH_PRIM_VERIFY=...`).
    pub prim_verify: crate::prim_verify::PrimVerifyMode,
    /// Optional content-addressed LRAT proof cache directory (`--proof-cache` or `CINCH_PROOF_CACHE`).
    pub proof_cache: Option<std::path::PathBuf>,
    /// Air-gapped replay-only verification (`--replay-only` or `CINCH_REPLAY_ONLY=1`).
    pub replay_only: bool,
    /// Hard-reject unfinished `by todo` / `Proof.todo` proof holes (`--deny-todo`).
    pub deny_todo: bool,
    /// Retain runtime-detectable ISA `prim` variants and run Core clone-then-inline
    /// multi-versioning on native targets. On by default for `native()`; disabled on
    /// Wasm, `--no-runtime-dispatch` / `CINCH_NO_RUNTIME_DISPATCH=1`, or `--target-cpu=native`.
    pub runtime_dispatch: bool,
}

/// The build host's `(os, arch, libc)` as last-resort defaults for the
/// native profile. `os` is the manifest's spelling (`darwin`, `linux`,
/// `windows`), `arch` is the triple spelling (`arm64`, `x86_64`), and
/// `libc` names the C library the host links.
fn host_target_components() -> (&'static str, &'static str, &'static str) {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        "linux" => "linux",
        "windows" => "windows",
        "freebsd" => "freebsd",
        "openbsd" => "openbsd",
        "netbsd" => "netbsd",
        "dragonfly" => "dragonfly",
        "illumos" => "illumos",
        "solaris" => "solaris",
        "aix" => "aix",
        other => other,
    };
    // Kept in the triple spelling (`aarch64`, `x86_64`, ...) so `--target`
    // compares against a real triple; manifest conditions normalise the
    // friendly `arm64` to it.
    let arch = match std::env::consts::ARCH {
        "x86" => "i686",
        other => other,
    };
    let libc = match os {
        "darwin" => "libSystem",
        "linux" => "glibc",
        "windows" => "msvcrt",
        "freebsd" | "openbsd" | "netbsd" | "dragonfly" | "illumos" | "solaris" | "aix" => "libc",
        _ => "none",
    };
    (os, arch, libc)
}

/// The vendor component a triple of this operating system carries.
fn host_vendor(os: &str) -> &'static str {
    match os {
        "darwin" => "apple",
        "windows" | "solaris" => "pc",
        "aix" => "ibm",
        _ => "unknown",
    }
}

/// The triple's operating-system component for a host OS name.
fn host_os_component(os: &str) -> String {
    match os {
        "darwin" => "darwin".to_string(),
        "linux" => "linux-gnu".to_string(),
        "windows" => "windows-msvc".to_string(),
        other => other.to_string(),
    }
}

/// The triple's operating-system component for a Wasm artifact shape.
fn wasm_os(artifact: ArtifactProfile) -> &'static str {
    match artifact {
        ArtifactProfile::WasiComponent | ArtifactProfile::Wasi02Compat => "wasi",
        _ => "unknown",
    }
}

impl TargetProfile {
    /// The profile of the build host's own 64-bit target: little endian,
    /// fixed 8-lane 32-bit vectors, the bootstrap's driving defaults.
    pub fn native() -> Self {
        let (os, arch, libc) = host_target_components();
        TargetProfile {
            name: "native64".to_string(),
            triple: format!("{arch}-{vendor}-{os_family}",
                vendor = host_vendor(os),
                os_family = host_os_component(os)),
            os: os.to_string(),
            arch: arch.to_string(),
            libc: libc.to_string(),
            os_version: None,
            word_size: 64,
            endian: if cfg!(target_endian = "big") {
                "big".to_string()
            } else {
                "little".to_string()
            },
            vector_shape: VectorShape::Fixed(8),
            features: vec!["u32.wrappingAdd".to_string()],
            fuel: 8,
            measure: 8,
            allow_eval: true,
            artifact: ArtifactProfile::Native,
            required: Vec::new(),
            jpl: false,
            rc_debug: false,
            reclaim: reclaim_from_env(),
            no_cpr: no_cpr_from_env(),
            prim_verify: crate::prim_verify::PrimVerifyMode::from_env(),
            proof_cache: crate::prim_verify::proof_cache_dir_from_env(),
            replay_only: crate::prim_verify::replay_only_from_env(),
            deny_todo: false,
            runtime_dispatch: runtime_dispatch_from_env(),
        }
    }

    /// Native profile populated with the live host CPU's detected ISA capabilities
    /// (`--target-cpu=native` and `cinch jit`). Statically guarantees every host
    /// ISA extension so zero runtime dispatch checks are emitted and optimal
    /// implementations inline directly across all callers.
    pub fn native_detected() -> Self {
        let mut p = Self::native();
        p.name = "native-host".to_string();
        for cap in crate::isa::detect_host_capability_names(&p.arch) {
            if !p.features.contains(&cap) {
                p.features.push(cap);
            }
        }
        p.runtime_dispatch = false;
        p
    }

    /// A wasm32 target (WebAssembly and WASI specification sections 2
    /// and 8): `Usize`/`Isize` are 32 bits (primitive types
    /// specification section 2: widths key on the target, never the build
    /// host), and the artifact shape supplies the component capabilities
    /// it guarantees.
    pub fn wasm32(artifact: ArtifactProfile) -> Self {
        let mut features = Vec::new();
        match artifact {
            ArtifactProfile::WasiComponent => {
                features.push("wasm.component-model".to_string());
                features.push("wasi.0.3".to_string());
            }
            ArtifactProfile::Wasi02Compat => {
                features.push("wasm.component-model".to_string());
                features.push("wasi.0.2".to_string());
            }
            _ => {}
        }
        TargetProfile {
            name: format!("wasm32-{}", artifact.spelling()),
            triple: format!("wasm32-unknown-{}", wasm_os(artifact)),
            os: wasm_os(artifact).to_string(),
            arch: "wasm32".to_string(),
            libc: "none".to_string(),
            os_version: None,
            word_size: 32,
            endian: "little".to_string(),
            vector_shape: VectorShape::Fixed(4),
            features,
            fuel: 8,
            measure: 8,
            allow_eval: true,
            artifact,
            required: Vec::new(),
            jpl: false,
            rc_debug: false,
            reclaim: reclaim_from_env(),
            no_cpr: no_cpr_from_env(),
            prim_verify: crate::prim_verify::PrimVerifyMode::from_env(),
            proof_cache: crate::prim_verify::proof_cache_dir_from_env(),
            replay_only: crate::prim_verify::replay_only_from_env(),
            deny_todo: false,
            runtime_dispatch: false,
        }
    }

    /// A wasm64 target (WebAssembly Memory64): `Usize`/`Isize` and pointers
    /// are 64 bits, with the same freestanding/component artifact shapes as
    /// `wasm32`.
    pub fn wasm64(artifact: ArtifactProfile) -> Self {
        let mut profile = Self::wasm32(artifact);
        profile.name = format!("wasm64-{}", artifact.spelling());
        profile.triple = format!("wasm64-unknown-{}", wasm_os(artifact));
        profile.arch = "wasm64".to_string();
        profile.word_size = 64;
        profile
    }
}

/// Runtime CPU ISA dispatch is enabled on native builds unless
/// `CINCH_NO_RUNTIME_DISPATCH=1` is set in the compiler environment.
pub fn runtime_dispatch_from_env() -> bool {
    std::env::var_os("CINCH_NO_RUNTIME_DISPATCH").is_none_or(|v| v == "0" || v.is_empty())
}

/// Reclamation is on unless `CINCH_RECLAIM=0` is in the compiler's
/// environment: the switch builds the leak-everything baseline that
/// allocation measurements and A/B debugging of a suspected ownership
/// bug compare against.
fn reclaim_from_env() -> bool {
    std::env::var_os("CINCH_RECLAIM").is_none_or(|v| v != "0")
}

fn no_cpr_from_env() -> bool {
    std::env::var_os("CINCH_NO_CPR").is_some_and(|v| v != "0")
}

impl TargetProfile {
    /// The `jpl` target profile (attribute annotations specification
    /// section 10; decision D114): the host's native target with the
    /// whole safety assertion set mandatory at the JPL rule numbers
    /// (complexity 10, lines 60, `assert-min 2` on exported functions,
    /// bounded recursion, no allocation outside initialization, no
    /// macros, no raw pointers, warnings as errors) for every user
    /// definition, with a whole-program summary. A definition's own
    /// attributes may be stricter than the profile, never looser.
    pub fn jpl() -> Self {
        TargetProfile {
            name: "jpl".to_string(),
            jpl: true,
            ..TargetProfile::native()
        }
    }
}

/// One specialization site's outcome (supercompilation and JIT
/// specification section 8: the report says where specialization stopped
/// and which barrier or bound stopped it).
#[derive(Clone, Debug)]
pub struct OptSite {
    /// The residual unit the transformation applies to.
    pub fn_id: String,
    /// `"unfold"`, `"case-fold"`, `"const-fold"`, `"dictionary-specialize"`,
    /// `"effect-static"`, `"rewrite:<name>"`, `"fusion"`, `"case-merge"`,
    /// `"dead-alternative"`, or `"case-push"`.
    pub kind: String,
    /// `None` when the transformation ran to completion, otherwise the
    /// barrier or bound that stopped it (`"fuel-exhausted"`,
    /// `"whistle: ..."`, `"effect barrier: ..."`, `"allocation barrier:
    /// ..."`, `"linear value: ..."`, `"opaque boundary: ..."`,
    /// `"capability scope: ..."`).
    pub stop: Option<String>,
}

/// The compiler report of specialization (modules and compilation
/// specification section 10; supercompilation section 8).
#[derive(Clone, Debug, Default)]
pub struct OptReport {
    /// Every driving site with its stopping reason, in program order.
    pub sites: Vec<OptSite>,
    /// Fusion steps that occurred (the map-fusion case of modules
    /// section 6: which allocation or effect prevented a requested
    /// transformation is named in `sites[].stop`).
    pub fused: Vec<String>,
    /// Residual programs rechecked before installation (trust level 2).
    pub rechecked: Vec<String>,
    /// Candidates whose recheck failed: discarded, never installed
    /// (supercompilation section 9).
    pub discarded: Vec<String>,
    /// Justification identities the rules relied on, for the artifact
    /// manifest's `assumptions.declared`.
    pub assumptions: Vec<String>,
    /// Representation copies the collector emitted (`crate::specialize`),
    /// one `unit@letters` name per reached class vector, sorted.
    pub versions: Vec<String>,
    /// Instantiation sites whose class vector was missing or not concrete
    /// (padded with `Raw`, which can only leak, never free a live block).
    pub unrecorded: usize,
    /// The Core simplifier's budget use (`crate::simplify`,
    /// design/compilation-speed.md section 10).
    pub simplify: SimplifyReport,
}

/// What the Core simplifier did (design/compilation-speed.md section 10):
/// how many passes it ran, how many rewrites fired, and how many of each
/// rule. A tick is one rewrite application, so the tick count is the work
/// the fixed point cost.
#[derive(Clone, Debug, Default)]
pub struct SimplifyReport {
    /// Dictionary-specialised clones made (`simplify::spec_static_args`).
    pub dict_specialised: usize,
    /// The passes actually run, at most the iteration cap.
    pub iterations: usize,
    /// The iteration cap the run was given (`--max-simplifier-iterations`).
    pub max_iterations: usize,
    /// Rewrite applications over the whole program.
    pub ticks: usize,
    /// Merged nested decisions (rule `case-merge`).
    pub case_merge: usize,
    /// Decisions reduced by a known constructor (rule `known-constructor`).
    pub known_ctor: usize,
    /// Decisions on a known constructor application whose arguments are
    /// computed, folded because every field binder the fold substitutes is
    /// read at most once (rule `known-constructor`'s read-order half).
    pub known_ctor_once: usize,
    /// Record field projections of a known constructor application turned
    /// into the field itself (rule `projection`).
    pub projection: usize,
    /// Join points whose body reads a local from the enclosing scope,
    /// lifted under the release-point test (rule `join-scope`).
    pub join_scope: usize,
    /// Static dictionary projections turned into direct calls (rule
    /// `direct-dict-call`).
    pub dict_call: usize,
    /// Local continuations called only in tail position, turned into join
    /// points (rule `contify`).
    pub contified: usize,
    /// Calls of a known closure made direct calls of its unit (rule
    /// `known-closure-call`).
    pub closure_calls: usize,
    /// Calls redirected to a copy of their callee specialised to a known
    /// argument (rule `specialise-arguments`).
    pub specialised: usize,
    /// Partial applications applied exactly once and merged into one
    /// saturated direct call (rule `saturate-partial`).
    pub saturate: usize,
    /// Outer decisions pushed into the decision they scrutinize (rule
    /// `case-of-case`).
    pub case_of_case: usize,
    /// Join points the rule introduced to avoid duplicating a body.
    pub joins: usize,
    /// Nodes the rule duplicated by copying a small alternative instead of
    /// sharing it through a join.
    pub duplicated: usize,
    /// Call sites the inliner replaced with the callee's body (rule
    /// `inline`).
    pub inlined: usize,
    /// The Core nodes those bodies added (the bodies' own size, summed over
    /// every site; the call node each one replaced is not subtracted).
    pub inlined_nodes: usize,
    /// Units whose body was inlined at least once, sorted, so the Core dump
    /// can say which callers carry a copy.
    pub inlined_units: Vec<String>,
    /// Units the reachability sweep removed after inlining
    /// (`crate::simplify::prune`).
    pub pruned: usize,
    /// The Core nodes those units held: IR the artifact no longer carries.
    pub pruned_nodes: usize,
    /// Which inlining decision the run used, as the manifest spells it
    /// (`threshold` or `benefit`).
    pub inline_model: &'static str,
    /// The benefit model's site decisions: the sites it inlined and the
    /// sites it refused, per reason. Every call site the sweep considered
    /// lands in exactly one bucket, so this is the rule's whole verdict on
    /// the program rather than the difference between two IR line counts.
    pub benefit: crate::simplify::BenefitTally,
    /// Lambda-set specialization (LSS) and web-lowering counters.
    pub lss: LssStats,
}

/// Telemetry counters recorded by closed lambda-set flow analysis and
/// defunctionalization (`crate::lambda_set`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LssStats {
    pub devirtualized_calls: usize,
    pub guarded_devirt_calls: usize,
    pub poly_clones: usize,
    pub factory_clones: usize,
    pub dicts_concretized: usize,
    pub webs_obj: usize,
    pub webs_raw: usize,
    pub webs_enum: usize,
    pub webs_adt: usize,
    pub pruned_slots: usize,
    pub deduped_slots: usize,
    pub flattened_slots: usize,
    pub contified_webs: usize,
    pub remaining_indirect_apply: usize,
}

impl LssStats {
    pub fn merge_from(&mut self, other: &LssStats) {
        self.devirtualized_calls += other.devirtualized_calls;
        self.guarded_devirt_calls += other.guarded_devirt_calls;
        self.poly_clones += other.poly_clones;
        self.factory_clones += other.factory_clones;
        self.dicts_concretized += other.dicts_concretized;
        self.webs_obj += other.webs_obj;
        self.webs_raw += other.webs_raw;
        self.webs_enum += other.webs_enum;
        self.webs_adt += other.webs_adt;
        self.pruned_slots += other.pruned_slots;
        self.deduped_slots += other.deduped_slots;
        self.flattened_slots += other.flattened_slots;
        self.contified_webs += other.contified_webs;
        self.remaining_indirect_apply = other.remaining_indirect_apply;
    }
}

// -------------------------------------------------- target conditions (`when`)

/// The `when` vocabulary, spelled once for every error that names it
/// (primitive operations and inline target IR specification sections 2
/// and 13; modules specification section 11).
pub(crate) const WHEN_VOCABULARY: &str = "A `when` clause is one atom over the compile target: `Available <capability>`, `arch <name>`, `os <name>`, `libc <name>`, `endian <little|big>`, `word-size <bits>`, or `target <triple>`, and a clause may negate its atom as `not (<atom>)`; repeated `when` clauses are a conjunction (primitive operations and inline target IR specification sections 2 and 13; modules specification section 11)";

/// One atom of a `when` condition (primitive operations and inline target
/// IR specification sections 2 and 13; modules specification section 11).
/// Every atom reads one component of the compile target profile, never the
/// build host, so a cross compile selects by the artifact's target.
#[derive(Clone, Debug)]
pub(crate) enum WhenKind {
    /// `Available <capability>`: the profile's capability evidence (its
    /// required set and its feature assumptions) names it.
    Capability(String),
    /// `arch <name>`: the profile's architecture.
    Arch(String),
    /// `os <name>`: the profile's operating system.
    Os(String),
    /// `libc <name>`: the C library the profile links.
    Libc(String),
    /// `endian <little|big>`.
    Endian(String),
    /// `word-size <bits>`: the `Usize`/`Isize` width.
    WordSize(u32),
    /// `target <triple>`: the whole triple.
    Target(String),
}

impl WhenKind {
    /// The atom as written, without its negation.
    pub(crate) fn render(&self) -> String {
        match self {
            WhenKind::Capability(c) => format!("Available {c}"),
            WhenKind::Arch(a) => format!("arch {a}"),
            WhenKind::Os(o) => format!("os {o}"),
            WhenKind::Libc(l) => format!("libc {l}"),
            WhenKind::Endian(e) => format!("endian {e}"),
            WhenKind::WordSize(b) => format!("word-size {b}"),
            WhenKind::Target(t) => format!("target {t}"),
        }
    }

    /// The target profile's value for this atom's component, spelled for
    /// an error's account of why the atom failed.
    pub(crate) fn actual(&self, target: &TargetProfile) -> String {
        match self {
            WhenKind::Capability(_) => {
                let mut caps = target.required.clone();
                for f in &target.features {
                    if !caps.contains(f) {
                        caps.push(f.clone());
                    }
                }
                if caps.is_empty() {
                    "the target profile carries no capability evidence".to_string()
                } else {
                    format!("the target profile carries {}", caps.join(", "))
                }
            }
            WhenKind::Arch(_) => format!("the target's arch is `{}`", target.arch),
            WhenKind::Os(_) => format!("the target's os is `{}`", target.os),
            WhenKind::Libc(_) => format!("the target links `{}`", target.libc),
            WhenKind::Endian(_) => format!("the target's endian is `{}`", target.endian),
            WhenKind::WordSize(_) => format!("the target's word size is {} bits", target.word_size),
            WhenKind::Target(_) => format!("the target's triple is `{}`", target.triple),
        }
    }

    /// Does the atom name what the target profile is?
    pub(crate) fn holds(&self, target: &TargetProfile) -> bool {
        match self {
            // The profile's components are the toolchain's canonical
            // spellings (`darwin`, `aarch64`, `libSystem`); the surface
            // writes them as type-like names (`Darwin`, `Aarch64`). The
            // comparison is therefore case-insensitive, which is what
            // makes `target/os == Darwin` select the Darwin profile.
            WhenKind::Capability(c) => target.required.iter().any(|x| x == c)
                || target.features.iter().any(|x| x == c),
            WhenKind::Arch(a) => a.eq_ignore_ascii_case(&target.arch),
            WhenKind::Os(o) => o.eq_ignore_ascii_case(&target.os),
            WhenKind::Libc(l) => l.eq_ignore_ascii_case(&target.libc),
            WhenKind::Endian(e) => e.eq_ignore_ascii_case(&target.endian),
            WhenKind::WordSize(b) => *b == target.word_size,
            WhenKind::Target(t) => t.eq_ignore_ascii_case(&target.triple),
        }
    }

    /// Do these two atoms read the same component of the profile?
    pub(crate) fn same_component(&self, other: &WhenKind) -> bool {
        match (self, other) {
            (WhenKind::Capability(a), WhenKind::Capability(b)) => a == b,
            (WhenKind::Arch(_), WhenKind::Arch(_))
            | (WhenKind::Os(_), WhenKind::Os(_))
            | (WhenKind::Libc(_), WhenKind::Libc(_))
            | (WhenKind::Endian(_), WhenKind::Endian(_))
            | (WhenKind::WordSize(_), WhenKind::WordSize(_))
            | (WhenKind::Target(_), WhenKind::Target(_)) => true,
            _ => false,
        }
    }

    /// The value this atom fixes on its component (`None` for a
    /// capability, whose component has no single value).
    pub(crate) fn value(&self) -> Option<String> {
        match self {
            WhenKind::Capability(_) => None,
            WhenKind::Arch(v)
            | WhenKind::Os(v)
            | WhenKind::Libc(v)
            | WhenKind::Endian(v)
            | WhenKind::Target(v) => Some(v.clone()),
            WhenKind::WordSize(b) => Some(b.to_string()),
        }
    }
}

/// One `when` clause: an atom, or that atom negated (the `not (<atom>)`
/// spelling).
#[derive(Clone, Debug)]
pub(crate) struct WhenAtom {
    pub(crate) negated: bool,
    pub(crate) kind: WhenKind,
}

impl WhenAtom {
    /// One clause, read off its surface term: `<atom> <name>`, or
    /// `not (<atom>)` for the negation.
    #[crate::grows_stack]
    pub(crate) fn lower(t: &crate::ast::Term) -> Result<WhenAtom> {
        let bad = |span: crate::ast::Span| Error::at(span, WHEN_VOCABULARY.to_string());
        let (head, args, span) = match t {
            crate::ast::Term::App(f, args, span) => (f, args, *span),
            other => return Err(bad(other.span())),
        };
        let head_last = match &**head {
            crate::ast::Term::Var(p) => p.name.text.clone(),
            crate::ast::Term::Con(p) => p.parts().last().copied().unwrap_or("").to_string(),
            other => return Err(bad(other.span())),
        };
        // `not (<atom>)`: the atom in parentheses, negated.
        if head_last == "not" {
            let [inner] = args.as_slice() else {
                return Err(Error::at(
                    span,
                    format!("a negated `when` atom is written `not (<atom>)`, with the atom in parentheses: {WHEN_VOCABULARY}"),
                ));
            };
            let atom = WhenAtom::lower(inner)?;
            if atom.negated {
                return Err(Error::at(
                    span,
                    format!("a `when` clause is negated once: `not ({})` is the clause itself ({WHEN_VOCABULARY})", atom.kind.render()),
                ));
            }
            return Ok(WhenAtom { negated: true, kind: atom.kind });
        }
        let [arg] = args.as_slice() else {
            return Err(bad(span));
        };
        let name = || -> Result<String> {
            match arg {
                crate::ast::Term::Var(p) if p.quals.is_empty() => Ok(p.name.text.clone()),
                crate::ast::Term::Con(p) => Ok(p.parts().join("/")),
                other => Err(bad(other.span())),
            }
        };
        let kind = match head_last.as_str() {
            "Available" => WhenKind::Capability(name()?),
            "arch" => WhenKind::Arch(name()?),
            "os" => WhenKind::Os(name()?),
            "libc" => WhenKind::Libc(name()?),
            "endian" => {
                let name = name()?;
                if name != "little" && name != "big" {
                    return Err(Error::at(
                        span,
                        format!("an `endian` atom is `little` or `big`, and `{name}` is neither (primitive operations and inline target IR specification section 13)"),
                    ));
                }
                WhenKind::Endian(name)
            }
            "word-size" => match arg {
                crate::ast::Term::Int(bits, _) => match bits.parse::<u32>() {
                    Ok(bits) => WhenKind::WordSize(bits),
                    Err(_) => return Err(bad(span)),
                },
                other => {
                    return Err(Error::at(
                        other.span(),
                        "a `word-size` atom is a bit width as an integer, such as `word-size 32` or `word-size 64` (primitive operations and inline target IR specification section 13)".to_string(),
                    ))
                }
            },
            "target" => WhenKind::Target(name()?),
            _ => return Err(bad(span)),
        };
        Ok(WhenAtom { negated: false, kind })
    }

    #[crate::grows_stack]
    pub(crate) fn render(&self) -> String {
        if self.negated {
            format!("not ({})", self.kind.render())
        } else {
            self.kind.render()
        }
    }

    #[crate::grows_stack]
    pub(crate) fn holds(&self, target: &TargetProfile) -> bool {
        self.kind.holds(target) != self.negated
    }

    /// Why this atom does not hold, in one account naming the atom and
    /// what the target profile is instead. `None` when it holds. A
    /// negated atom reports the same component, because the clause is
    /// false exactly where that component is what it negates.
    pub(crate) fn unmet(&self, target: &TargetProfile) -> Option<String> {
        if self.holds(target) {
            return None;
        }
        Some(format!("`{}` fails: {}", self.render(), self.kind.actual(target)))
    }

    /// Can no single target profile hold both atoms? Two atoms of one
    /// component settle the question between them: the same value with
    /// one negated, or two different values both asserted, are the
    /// contradictions. A capability component has no value, so only its
    /// own negation contradicts it.
    pub(crate) fn contradicts(&self, other: &WhenAtom) -> bool {
        if !self.kind.same_component(&other.kind) {
            return false;
        }
        match (self.kind.value(), other.kind.value()) {
            (Some(a), Some(b)) if a != b => !self.negated && !other.negated,
            _ => self.negated != other.negated,
        }
    }
}

/// Does one `#[when(...)]` clause hold in the profile?
///
/// Draft 0.3 spells a target condition as an attribute over the Step-1
/// `meta/target` components (surface syntax v2 sections 4 and 14):
/// `target/os == Linux`, `target/arch == Aarch64`, `target/endian ==
/// Little`, `target/libc == Glibc`, `target/word-size == 64`,
/// `target/triple == ...`, and `Available <cap>`; atoms combine with
/// `&&`, `||` and `!`. The reader is a small recursive descent over the
/// clause text so both the import scanner (which decides the file set)
/// and the checker (which prunes declarations) read the same grammar.
pub fn when_clause_holds(text: &str, profile: &TargetProfile) -> Result<bool> {
    Ok(when_clause_atoms(text)?.iter().all(|atom| atom.holds(profile)))
}

/// The atoms one `#[when(...)]` clause names, for a caller that also needs
/// them structurally (the disjointness rule compares conditions).
pub(crate) fn when_clause_atoms(text: &str) -> Result<Vec<WhenAtom>> {
    let tokens = crate::lexer::lex(text)?;
    let mut reader = WhenClauseReader { tokens: &tokens, pos: 0, text };
    let atoms = reader.read_disjunction()?;
    reader.expect_end()?;
    if atoms.is_empty() {
        return Err(Error::plain(format!(
            "`#[when({text})]` names no atom: {WHEN_VOCABULARY}"
        )));
    }
    let _ = reader.position();
    Ok(atoms)
}

/// The token cursor of one `#[when(...)]` clause.
struct WhenClauseReader<'a> {
    tokens: &'a [crate::lexer::Token],
    pos: usize,
    text: &'a str,
}

impl WhenClauseReader<'_> {
    fn peek(&self) -> Option<&crate::lexer::Tok> {
        self.tokens.get(self.pos).map(|t| &t.tok)
    }

    fn bump(&mut self) -> Option<&crate::lexer::Tok> {
        let t = self.tokens.get(self.pos).map(|t| &t.tok);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn err(&self, what: &str) -> Error {
        Error::plain(format!(
            "`#[when({})]`: {what}: {WHEN_VOCABULARY}",
            self.text
        ))
    }

    fn at_op(&self, op: &str) -> bool {
        matches!(self.peek(), Some(crate::lexer::Tok::Op(s)) if s == op)
    }

    fn expect_end(&self) -> Result<()> {
        match self.peek() {
            None | Some(crate::lexer::Tok::Eof) => Ok(()),
            Some(_) => Err(self.err("trailing tokens after the clause")),
        }
    }

    /// The number of atoms read, for the caller's non-vacuity check: a
    /// clause that consumed only part of its text would otherwise report
    /// a condition the source never stated.
    fn position(&self) -> usize {
        self.pos
    }

    fn read_disjunction(&mut self) -> Result<Vec<WhenAtom>> {
        let out = self.read_conjunction()?;
        if self.at_op("||") {
            return Err(self.err(
                "a `#[when]` clause is a conjunction of atoms; write the alternatives as separate declarations, one per condition",
            ));
        }
        Ok(out)
    }

    #[crate::grows_stack]
    fn read_conjunction(&mut self) -> Result<Vec<WhenAtom>> {
        let mut out = self.read_unary()?;
        while self.at_op("&&") {
            let _ = self.bump();
            out.extend(self.read_unary()?);
        }
        Ok(out)
    }

    #[crate::grows_stack]
    fn read_unary(&mut self) -> Result<Vec<WhenAtom>> {
        if matches!(self.peek(), Some(crate::lexer::Tok::Bang)) {
            let _ = self.bump();
            let mut inner = self.read_unary()?;
            if inner.len() != 1 {
                return Err(self.err("`!` applies to one atom, not to a conjunction"));
            }
            let mut atom = inner.pop().expect("one atom");
            atom.negated = !atom.negated;
            return Ok(vec![atom]);
        }
        if matches!(self.peek(), Some(crate::lexer::Tok::LParen)) {
            let _ = self.bump();
            let inner = self.read_conjunction()?;
            match self.bump() {
                Some(crate::lexer::Tok::RParen) => {}
                _ => return Err(self.err("expected `)`")),
            }
            return Ok(inner);
        }
        Ok(vec![self.read_atom()?])
    }

    fn read_atom(&mut self) -> Result<WhenAtom> {
        if let Some(crate::lexer::Tok::ConId(word) | crate::lexer::Tok::VarId(word)) = self.peek() {
            if word == "Available" {
                let _ = self.bump();
                let cap = self.read_name("a capability name")?;
                return Ok(WhenAtom {
                    negated: false,
                    kind: WhenKind::Capability(cap),
                });
            }
        }
        let head = self.read_name("`target/<component>`")?;
        if head != "target" {
            return Err(self.err("an atom is `target/<component> == <value>` or `Available <cap>`"));
        }
        if !matches!(self.peek(), Some(crate::lexer::Tok::QualSlash)) {
            return Err(self.err("an atom is `target/<component> == <value>`"));
        }
        let _ = self.bump();
        let component = self.read_name("a target component")?;
        if !self.at_op("==") {
            return Err(self.err("expected `==` between the target component and its value"));
        }
        let _ = self.bump();
        let value = self.read_value()?;
        let kind = match component.as_str() {
            "os" => WhenKind::Os(value),
            "arch" => WhenKind::Arch(value),
            "libc" => WhenKind::Libc(value),
            "endian" => {
                if value != "Little" && value != "Big" {
                    return Err(self.err("`target/endian` is `Little` or `Big`"));
                }
                WhenKind::Endian(value)
            }
            "word-size" => match value.parse::<u32>() {
                Ok(bits) => WhenKind::WordSize(bits),
                Err(_) => return Err(self.err("`target/word-size` is a bit width")),
            },
            "triple" => WhenKind::Target(value),
            other => {
                return Err(self.err(&format!(
                    "`{other}` is not a target component (os, arch, libc, endian, word-size, triple)"
                )))
            }
        };
        Ok(WhenAtom { negated: false, kind })
    }

    fn read_name(&mut self, what: &str) -> Result<String> {
        match self.bump() {
            Some(crate::lexer::Tok::VarId(s) | crate::lexer::Tok::ConId(s)) => Ok(s.clone()),
            _ => Err(self.err(&format!("expected {what}"))),
        }
    }

    fn read_value(&mut self) -> Result<String> {
        match self.bump() {
            Some(crate::lexer::Tok::VarId(s) | crate::lexer::Tok::ConId(s)) => Ok(s.clone()),
            Some(crate::lexer::Tok::Int(digits)) => Ok(digits.clone()),
            Some(crate::lexer::Tok::StrLit(s)) => Ok(s.clone()),
            _ => Err(self.err("expected a value")),
        }
    }
}

/// A `when` condition: the conjunction of its clauses (primitive
/// operations and inline target IR specification sections 2 and 13;
/// modules specification section 11). An empty condition holds
/// everywhere.
#[derive(Clone, Debug, Default)]
pub(crate) struct WhenCond {
    pub(crate) atoms: Vec<WhenAtom>,
}

impl WhenCond {
    /// The condition a clause list spells. Repeated clauses are a
    /// conjunction, so one clause list is one condition.
    #[crate::grows_stack]
    pub(crate) fn lower(clauses: &[crate::ast::Term]) -> Result<WhenCond> {
        let mut cond = WhenCond::default();
        for clause in clauses {
            cond.atoms.push(WhenAtom::lower(clause)?);
        }
        Ok(cond)
    }

    #[crate::grows_stack]
    pub(crate) fn is_empty(&self) -> bool {
        self.atoms.is_empty()
    }

    /// The condition as written, its clauses joined as the conjunction
    /// they are: `os darwin and arch aarch64`.
    pub(crate) fn render(&self) -> String {
        self.atoms
            .iter()
            .map(WhenAtom::render)
            .collect::<Vec<_>>()
            .join(" and ")
    }

    /// The condition as an error names it: the clauses, or `no `when`
    /// clause` for the unconditional case.
    pub(crate) fn describe(&self) -> String {
        if self.is_empty() {
            "no `when` clause".to_string()
        } else {
            format!("`{}`", self.render())
        }
    }

    /// Does every atom hold in the target profile?
    #[crate::grows_stack]
    pub(crate) fn holds(&self, target: &TargetProfile) -> bool {
        self.atoms.iter().all(|a| a.holds(target))
    }

    /// If this `when` condition does not statically hold in `target` ONLY
    /// because one or more positive `Available <Cap>` atoms name runtime-
    /// detectable ISA capabilities for `target.arch`, return the combined
    /// canonical ISA bitmask required at runtime. Returns `None` if the
    /// condition already holds statically, if any platform atom fails, if any
    /// negated atom fails, or if any failing capability is not detectable.
    pub(crate) fn runtime_detectable_isa(&self, target: &TargetProfile) -> Option<u64> {
        if !target.runtime_dispatch || target.artifact != ArtifactProfile::Native {
            return None;
        }
        let mut mask = 0u64;
        for atom in &self.atoms {
            if atom.holds(target) {
                continue;
            }
            if atom.negated {
                return None;
            }
            match &atom.kind {
                WhenKind::Capability(cap) => {
                    let info = crate::isa::lookup_for_arch(&target.arch, cap)?;
                    mask |= info.bit;
                }
                _ => return None,
            }
        }
        if mask != 0 {
            Some(mask)
        } else {
            None
        }
    }

    /// The ISA bitmask statically required by positive `Available <Cap>` atoms
    /// in this condition when it already holds statically (e.g. `--target-cpu=native`).
    pub(crate) fn static_isa_mask(&self, target: &TargetProfile) -> u64 {
        let mut mask = 0u64;
        for atom in &self.atoms {
            if !atom.negated {
                if let WhenKind::Capability(cap) = &atom.kind {
                    if let Some(info) = crate::isa::lookup_for_arch(&target.arch, cap) {
                        mask |= info.bit;
                    }
                }
            }
        }
        mask
    }

    /// Every atom with its outcome in the target profile, so a false
    /// condition says which atom decided it as well as which atoms held:
    /// `os darwin` holds, `arch aarch64` fails: the target's arch is
    /// `x86_64`. The failing atoms carry what the profile is instead.
    pub(crate) fn account(&self, target: &TargetProfile) -> String {
        self.atoms
            .iter()
            .map(|a| match a.unmet(target) {
                Some(why) => why,
                None => format!("`{}` holds", a.render()),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Can one target profile satisfy both conditions? The disjointness
    /// rule for a name two declarations define (modules specification
    /// section 11): `None` when some atom of one contradicts some atom of
    /// the other, otherwise the atom (or the pair of components) that
    /// leaves them both possible.
    pub(crate) fn overlap(&self, other: &WhenCond) -> Option<String> {
        for a in &self.atoms {
            for b in &other.atoms {
                if a.contradicts(b) {
                    return None;
                }
            }
        }
        Some(self.overlap_account(other))
    }

    /// The reason two conditions overlap, naming the atom that holds
    /// under both when one does, and the absence of a contradicting atom
    /// when none does.
    fn overlap_account(&self, other: &WhenCond) -> String {
        if self.is_empty() || other.is_empty() {
            return "one of them is unconditional, so it holds on every target".to_string();
        }
        for a in &self.atoms {
            for b in &other.atoms {
                if a.kind.same_component(&b.kind) && a.kind.value() == b.kind.value() {
                    return format!("the atom `{}` holds under both", a.render());
                }
            }
        }
        "no atom of one contradicts an atom of the other, so a target can satisfy both".to_string()
    }
}

/// The two profiles one build carries (design/base-as-a-package.md, "Host
/// and target are different questions"): the host, where anything that
/// runs during the build executes (staged units, macros, `eval`), and the
/// target, which the artifact is emitted for. Nothing derives one from the
/// other. The host is always the machine running the compiler, and the
/// target is that machine's own profile unless `--target` names another
/// triple, which is the only case where the two differ.
#[derive(Clone, Debug)]
pub struct BuildProfiles {
    pub host: TargetProfile,
    pub target: TargetProfile,
}

impl BuildProfiles {
    /// The build this compiler runs by default: host and target are the
    /// machine's own profile.
    #[crate::grows_stack]
    pub fn native() -> Self {
        let host = TargetProfile::native();
        BuildProfiles { target: host.clone(), host }
    }

    /// The build for one target profile. The host stays this machine,
    /// because the compiler runs on it whatever `--target` asked for.
    pub fn of_target(target: &TargetProfile) -> Self {
        BuildProfiles { host: TargetProfile::native(), target: target.clone() }
    }

    /// Whether the artifact is emitted for a machine other than this one.
    pub fn cross(&self) -> bool {
        self.host.triple != self.target.triple
    }
}

/// Where a conditional position sits in the build. Emitted code belongs to
/// the target; anything that runs during the build belongs to the host
/// (modules specification section 11; design/base-as-a-package.md, "Host
/// and target are different questions").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildContext {
    /// Code and modules that become part of the artifact.
    Emitted,
    /// Code and modules that run while the build is happening: a `stage`
    /// or `macro` definition and the modules it imports.
    CompileTime,
}

impl BuildContext {
    /// The profile this context's conditions resolve against.
    pub fn profile<'a>(self, build: &'a BuildProfiles) -> &'a TargetProfile {
        match self {
            BuildContext::Emitted => &build.target,
            BuildContext::CompileTime => &build.host,
        }
    }
}

/// The profile a conditional import or declaration resolves against
/// (modules specification section 11; design/base-as-a-package.md, "Host
/// and target are different questions").
///
/// This is the one place that decision lives: nothing else invents a
/// profile or recovers a host. A module's availability is a per-profile
/// fact, and the rule reads "emitted code and its modules are the target;
/// anything that runs during the build is the host". A `prim` body is
/// emitted code and stays target even when the `prim` is reached from a
/// staged definition, because the body becomes part of the artifact.
pub fn condition_context(build: &BuildProfiles, context: BuildContext) -> &TargetProfile {
    context.profile(build)
}

// ------------------------------------------------------------- core utilities

/// Structural equality of core terms (pattern matching needs it for a
/// repeated pattern variable).
#[crate::grows_stack]
pub(crate) fn core_eq(a: &Core, b: &Core) -> bool {
    match (a, b) {
        (Core::Int(x), Core::Int(y)) => x == y,
        (Core::Wide(x), Core::Wide(y)) => x == y,
        (Core::ConstBig { nat: n1, digits: d1 }, Core::ConstBig { nat: n2, digits: d2 }) => {
            n1 == n2 && d1 == d2
        }
        (Core::ConstBytes(x), Core::ConstBytes(y)) => x == y,
        (Core::ConstString { ctor: c1, bytes: b1 }, Core::ConstString { ctor: c2, bytes: b2 }) => {
            c1 == c2 && b1 == b2
        }
        (Core::Bool(x), Core::Bool(y)) => x == y,
        (Core::Zero(x), Core::Zero(y)) => x == y,
        (Core::Unit, Core::Unit) | (Core::Fault, Core::Fault) | (Core::EvAllocEntry, Core::EvAllocEntry) | (Core::Bubble, Core::Bubble) | (Core::LazyAlloc, Core::LazyAlloc) => true,
        (Core::Var(x), Core::Var(y)) => x == y,
        (Core::Global(x, v1), Core::Global(y, v2)) | (Core::Ctor(x, v1), Core::Ctor(y, v2)) => x == y && v1 == v2,
        (Core::Prim(x), Core::Prim(y)) => x == y,
        (Core::Foreign(x), Core::Foreign(y)) => x == y,
        (Core::DictProj(d1, i1, s1, c1), Core::DictProj(d2, i2, s2, c2)) => {
            i1 == i2 && s1 == s2 && c1 == c2 && core_eq(d1, d2)
        }
        (Core::ClosureIs { closure: d1, fn_id: f1, env_len: n1, check_env_len: k1 }, Core::ClosureIs { closure: d2, fn_id: f2, env_len: n2, check_env_len: k2 }) => {
            f1 == f2 && n1 == n2 && k1 == k2 && core_eq(d1, d2)
        }
        (Core::ClosureEnv { closure: d1, index: i1, class: c1, borrowed: b1 }, Core::ClosureEnv { closure: d2, index: i2, class: c2, borrowed: b2 }) => {
            i1 == i2 && c1 == c2 && b1 == b2 && core_eq(d1, d2)
        }
        (Core::Proj(d1, i1), Core::Proj(d2, i2)) => i1 == i2 && core_eq(d1, d2),
        (Core::InstDict(g1, a1, v1), Core::InstDict(g2, a2, v2)) => {
            g1 == g2 && v1 == v2 && a1.len() == a2.len() && a1.iter().zip(a2).all(|(x, y)| core_eq(x, y))
        }
        (Core::App(f1, a1), Core::App(f2, a2)) => {
            core_eq(f1, f2) && a1.len() == a2.len() && a1.iter().zip(a2).all(|(x, y)| core_eq(x, y))
        }
        (Core::Lam { fn_id: g1, env: e1, classes: c1 }, Core::Lam { fn_id: g2, env: e2, classes: c2 }) => {
            g1 == g2 && c1 == c2 && e1.len() == e2.len() && e1.iter().zip(e2).all(|(x, y)| core_eq(x, y))
        }
        (Core::Let(l1, c1, v1, b1), Core::Let(l2, c2, v2, b2)) => {
            l1 == l2 && c1 == c2 && core_eq(v1, v2) && core_eq(b1, b2)
        }
        (Core::If(c1, t1, f1), Core::If(c2, t2, f2)) => {
            core_eq(c1, c2)
                && t1.weight == t2.weight
                && f1.weight == f2.weight
                && core_eq(&t1.body, &t2.body)
                && core_eq(&f1.body, &f2.body)
        }
        (Core::Case { scrut: s1, alts: a1 }, Core::Case { scrut: s2, alts: a2 }) => {
            core_eq(s1, s2)
                && a1.len() == a2.len()
                && a1.iter().zip(a2).all(|(x, y)| {
                    x.weight == y.weight && pat_eq(&x.pat, &y.pat) && core_eq(&x.body, &y.body)
                })
        }
        (Core::Demand(d1, c1), Core::Demand(d2, c2)) => c1 == c2 && core_eq(d1, d2),
        (Core::LazyInit(l1, t1), Core::LazyInit(l2, t2)) => l1 == l2 && core_eq(t1, t2),
        (Core::StrLit(s1), Core::StrLit(s2)) => s1 == s2,
        (Core::SyntaxLit(t1, s1), Core::SyntaxLit(t2, s2)) => s1 == s2 && format!("{t1:?}") == format!("{t2:?}"),
        _ => false,
    }
}

fn pat_eq(a: &CPat, b: &CPat) -> bool {
    match (a, b) {
        (CPat::Var(x, c1), CPat::Var(y, c2)) => x == y && c1 == c2,
        (CPat::Wild, CPat::Wild) => true,
        (CPat::Con { tag: t1, fields: f1, classes: k1 }, CPat::Con { tag: t2, fields: f2, classes: k2 }) => {
            t1 == t2 && f1 == f2 && k1 == k2
        }
        _ => false,
    }
}

/// The largest local id a term mentions (fresh ids must exceed it).
pub(crate) fn max_local(e: &Core) -> usize {
    let mut m = 0;
    walk_locals(e, &mut |l: LocalId| {
        m = m.max(l.0);
    });
    m
}

/// One past every local or continuation identity in an existing residual.
fn fresh_identity_bound(e: &Core) -> usize {
    let (mut local, mut join) = (0, 0);
    walk_identities(e, &mut |id| local = local.max(id.0 + 1), &mut |id| join = join.max(id.0 + 1));
    local.max(join)
}

pub fn walk_locals(e: &Core, f: &mut impl FnMut(LocalId)) {
    walk_identities(e, f, &mut |_| {});
}

#[crate::grows_stack]
fn walk_identities(e: &Core, f: &mut impl FnMut(LocalId), join: &mut impl FnMut(JoinId)) {
    match e {
        Core::Var(l) => f(*l),
        Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
        | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::SyntaxLit(..)
        | Core::StrLit(_) => {}
        Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) => walk_identities(d, f, join),
        Core::InstDict(_, args, _) => {
            for a in args {
                walk_identities(a, f, join);
            }
        }
        Core::App(h, args) => {
            walk_identities(h, f, join);
            for a in args {
                walk_identities(a, f, join);
            }
        }
        Core::Lam { env, .. } => {
            for a in env {
                walk_identities(a, f, join);
            }
        }
        Core::Let(l, _, v, body) => {
            f(*l);
            walk_identities(v, f, join);
            walk_identities(body, f, join);
        }
        Core::Join { id, params, body, rest } => {
            join(*id);
            for (l, _) in params {
                f(*l);
            }
            walk_identities(body, f, join);
            walk_identities(rest, f, join);
        }
        Core::Jump { id, args } => {
            join(*id);
            for a in args {
                walk_identities(a, f, join);
            }
        }
        Core::LazyInit(l, t) => {
            f(*l);
            walk_identities(t, f, join);
        }
        Core::BoxInit(l, v, _) => {
            f(*l);
            walk_identities(v, f, join);
        }
        Core::RefSet(l, v, _) => {
            f(*l);
            walk_identities(v, f, join);
        }
        Core::BoxGet(v, _) | Core::BoxClear(v, _) => walk_identities(v, f, join),
        Core::Dup(l, _, body) | Core::Drop(l, _, body) => {
            f(*l);
            walk_identities(body, f, join);
        }
        Core::Release(rel) => {
            let crate::core::CoreRelease { block, moved, rest, token, body  } = &**rel;
            f(*block);
            moved.iter().chain(rest).for_each(|(l, _)| f(*l));
            if let Some(t) = token {
                f(*t);
            }
            walk_identities(body, f, join);
        }
        Core::Reuse { token, args, .. } => {
            f(*token);
            for a in args {
                walk_identities(a, f, join);
            }
        }
        Core::If(c, t, fe) => {
            walk_identities(c, f, join);
            walk_identities(&t.body, f, join);
            walk_identities(&fe.body, f, join);
        }
        Core::Case { scrut, alts } => {
            walk_identities(scrut, f, join);
            for a in alts {
                match &a.pat {
                    CPat::Var(l, _) => f(*l),
                    CPat::Con { fields, .. } => {
                        for l in fields {
                            f(*l);
                        }
                    }
                    CPat::Wild => {}
                }
                walk_identities(&a.body, f, join);
            }
        }
        Core::Quote { holes, .. } => {
            for h in holes {
                walk_identities(h, f, join);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                walk_identities(h, f, join);
            }
        }
    }
}

/// Per-path use counts of one local: `(min, max)` over the evaluation
/// paths (a branch contributes the sum across its taken side only).
#[crate::grows_stack]
fn use_range(e: &Core, l: LocalId) -> (usize, usize) {
    let seq = |parts: &[(usize, usize)]| {
        (
            parts.iter().map(|p| p.0).sum(),
            parts.iter().map(|p| p.1).sum(),
        )
    };
    match e {
        Core::Var(v) => {
            if *v == l {
                (1, 1)
            } else {
                (0, 0)
            }
        }
        Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
        | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::SyntaxLit(..)
        | Core::StrLit(_) => (0, 0),
        Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) => use_range(d, l),
        Core::Reuse { token, args, .. } => {
            let mut parts: Vec<(usize, usize)> = Vec::new();
            if *token == l {
                return (0, 0);
            }
            for a in args {
                parts.push(use_range(a, l));
            }
            seq(&parts)
        }
        Core::InstDict(_, args, _) => {
            let mut parts: Vec<(usize, usize)> = Vec::new();
            for a in args {
                parts.push(use_range(a, l));
            }
            seq(&parts)
        }
        Core::App(h, args) => {
            let mut parts: Vec<(usize, usize)> = Vec::new();
            parts.push(use_range(h, l));
            for a in args {
                parts.push(use_range(a, l));
            }
            seq(&parts)
        }
        Core::Lam { env, .. } => {
            let parts: Vec<(usize, usize)> = env.iter().map(|a| use_range(a, l)).collect();
            seq(&parts)
        }
        Core::Join { params, body, rest, .. } => {
            // The join's parameters are binders of their own; a use of `l`
            // inside them is not a use of `l`.
            if params.iter().any(|(x, _)| *x == l) {
                return (0, 0);
            }
            seq(&[use_range(body, l), use_range(rest, l)])
        }
        Core::Jump { args, .. } => {
            let parts: Vec<(usize, usize)> = args.iter().map(|a| use_range(a, l)).collect();
            seq(&parts)
        }
        Core::Let(x, _, v, body) => {
            let (vmin, vmax) = use_range(v, l);
            if *x == l {
                (vmin, vmax)
            } else {
                let (bmin, bmax) = use_range(body, l);
                (vmin + bmin, vmax + bmax)
            }
        }
        Core::LazyInit(x, t) => {
            if *x == l {
                (0, 0)
            } else {
                use_range(t, l)
            }
        }
        Core::BoxInit(x, v, _) => {
            if *x == l {
                (0, 0)
            } else {
                use_range(v, l)
            }
        }
        Core::RefSet(x, v, _) => {
            if *x == l {
                (0, 0)
            } else {
                use_range(v, l)
            }
        }
        Core::BoxGet(v, _) | Core::BoxClear(v, _) => use_range(v, l),
        Core::Dup(x, _, body) | Core::Drop(x, _, body) => {
            let (bmin, bmax) = use_range(body, l);
            let k = usize::from(*x == l);
            (bmin + k, bmax + k)
        }
        Core::Release(r) => {
            let (bmin, bmax) = use_range(&r.body, l);
            let k = usize::from(r.block == l);
            (bmin + k, bmax + k)
        }
        Core::If(c, t, fe) => {
            let (cmin, cmax) = use_range(c, l);
            let (tmin, tmax) = use_range(&t.body, l);
            let (fmin, fmax) = use_range(&fe.body, l);
            (cmin + tmin.min(fmin), cmax + tmax.max(fmax))
        }
        Core::Case { scrut, alts } => {
            let (smin, smax) = use_range(scrut, l);
            let mut mins = Vec::new();
            let mut maxs = Vec::new();
            for a in alts {
                let shadowed = match &a.pat {
                    CPat::Var(x, _) => *x == l,
                    CPat::Con { fields, .. } => fields.contains(&l),
                    CPat::Wild => false,
                };
                let r = if shadowed { (0, 0) } else { use_range(&a.body, l) };
                mins.push(r.0);
                maxs.push(r.1);
            }
            let (bmin, bmax) = if alts.is_empty() {
                (0, 0)
            } else {
                (mins.into_iter().min().unwrap_or(0), maxs.into_iter().max().unwrap_or(0))
            };
            (smin + bmin, smax + bmax)
        }
        Core::Quote { holes, .. } => {
            let parts: Vec<(usize, usize)> = holes.iter().map(|h| use_range(h, l)).collect();
            seq(&parts)
        }
        Core::DeclsQuote { holes, .. } => {
            let parts: Vec<(usize, usize)> = holes.iter().map(|h| use_range(h, l)).collect();
            seq(&parts)
        }
    }
}

/// Alpha-rename every binder of `e` densely, parameters first (mirroring
/// the checker's `renumber_fn` for lowered core).
fn renumber_core(e: &Core, nparams: usize) -> Core {
    renumber_core_projected(e, nparams, None)
}

fn renumber_core_projected(e: &Core, nparams: usize, actual_map: Option<&mut HashMap<LocalId, LocalId>>) -> Core {
    let mut map: HashMap<LocalId, LocalId> = HashMap::new();
    for i in 0..nparams {
        map.insert(LocalId(i), LocalId(i));
    }
    let mut next = nparams;
    let mut note = |l: LocalId, map: &mut HashMap<LocalId, LocalId>, next: &mut usize| {
        map.entry(l).or_insert_with(|| {
            let id = LocalId(*next);
            *next += 1;
            id
        });
    };
    // First assign, then rewrite (a body use may precede its binder's
    // textual position in the id order).
    #[crate::grows_stack]
    fn assign(e: &Core, map: &mut HashMap<LocalId, LocalId>, next: &mut usize) {
        let note = |l: LocalId, map: &mut HashMap<LocalId, LocalId>, next: &mut usize| {
            map.entry(l).or_insert_with(|| {
                let id = LocalId(*next);
                *next += 1;
                id
            });
        };
        match e {
            Core::Var(l) => note(*l, map, next),
            Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
            | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::SyntaxLit(..)
            | Core::StrLit(_) => {}
            Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) => assign(d, map, next),
            Core::InstDict(_, args, _) => {
                for a in args {
                    assign(a, map, next);
                }
            }
            Core::App(h, args) => {
                assign(h, map, next);
                for a in args {
                    assign(a, map, next);
                }
            }
            Core::Lam { env, .. } => {
                for a in env {
                    assign(a, map, next);
                }
            }
            Core::Let(l, _, v, body) => {
                note(*l, map, next);
                assign(v, map, next);
                assign(body, map, next);
            }
            Core::Join { params, body, rest, .. } => {
                for (l, _) in params {
                    note(*l, map, next);
                }
                assign(body, map, next);
                assign(rest, map, next);
            }
            Core::Jump { args, .. } => {
                for a in args {
                    assign(a, map, next);
                }
            }
            Core::LazyInit(l, t) => {
                note(*l, map, next);
                assign(t, map, next);
            }
            Core::BoxInit(l, v, _) => {
                note(*l, map, next);
                assign(v, map, next);
            }
            Core::RefSet(l, v, _) => {
                note(*l, map, next);
                assign(v, map, next);
            }
            Core::BoxGet(v, _) | Core::BoxClear(v, _) => assign(v, map, next),
            Core::Dup(l, _, body) | Core::Drop(l, _, body) => {
                note(*l, map, next);
                assign(body, map, next);
            }
            Core::Release(rel) => {
                let crate::core::CoreRelease { block, moved, rest, token, body  } = &**rel;
                note(*block, map, next);
                moved.iter().chain(rest).for_each(|(l, _)| note(*l, map, next));
                if let Some(t) = token {
                    note(*t, map, next);
                }
                assign(body, map, next);
            }
            Core::Reuse { token, args, .. } => {
                note(*token, map, next);
                for a in args {
                    assign(a, map, next);
                }
            }
            Core::If(c, t, fe) => {
                assign(c, map, next);
                assign(&t.body, map, next);
                assign(&fe.body, map, next);
            }
            Core::Case { scrut, alts } => {
                assign(scrut, map, next);
                for a in alts {
                    match &a.pat {
                        CPat::Var(l, _) => note(*l, map, next),
                        CPat::Con { fields, .. } => {
                            for l in fields {
                                note(*l, map, next);
                            }
                        }
                        CPat::Wild => {}
                    }
                    assign(&a.body, map, next);
                }
            }
            Core::Quote { holes, .. } => {
                for h in holes {
                    assign(h, map, next);
                }
            }
            Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    assign(h, map, next);
                }
            }
        }
    }
    let _ = &mut note;
    assign(e, &mut map, &mut next);
    let body = rename_core_locals(e, &map);
    if let Some(actual_map) = actual_map { *actual_map = map; }
    body
}

#[crate::grows_stack]
pub(crate) fn rename_core_locals(e: &Core, map: &HashMap<LocalId, LocalId>) -> Core {
    let rw = |x: &Core| rename_core_locals(x, map);
    match e {
        Core::Var(l) => Core::Var(*map.get(l).unwrap_or(l)),
        Core::SpliceVal(i) => Core::SpliceVal(*i),
        Core::Int(v) => Core::Int(*v),
        Core::Wide(v) => Core::Wide(v.clone()),
        Core::ConstBig { nat, digits } => Core::ConstBig { nat: *nat, digits: digits.clone() },
        Core::ConstBytes(b) => Core::ConstBytes(b.clone()),
        Core::ConstString { ctor, bytes } => Core::ConstString {
            ctor: ctor.clone(),
            bytes: bytes.clone(),
        },
        Core::ConstSym(s) => Core::ConstSym(s.clone()),
        Core::Bool(b) => Core::Bool(*b),
        Core::Unit => Core::Unit,
        Core::Global(g, v) => Core::Global(g.clone(), v.clone()),
        Core::Ctor(g, v) => Core::Ctor(g.clone(), v.clone()),
        Core::Prim(p) => Core::Prim(*p),
        Core::Foreign(n) => Core::Foreign(n.clone()),
        Core::Fault => Core::Fault,
        Core::EvAllocEntry => Core::EvAllocEntry,
        Core::Bubble => Core::Bubble,
        Core::Zero(c) => Core::Zero(*c),
        Core::LazyAlloc => Core::LazyAlloc,
        Core::BoxAlloc => Core::BoxAlloc,
        Core::SyntaxLit(t, scope) => Core::SyntaxLit(t.clone(), scope.clone()),
        Core::StrLit(s) => Core::StrLit(s.clone()),
        Core::DictProj(d, i, s, c) => Core::DictProj(Box::new(rw(d)), *i, s.clone(), *c),
        Core::ClosureIs { closure, fn_id, env_len, check_env_len } => Core::ClosureIs { closure: Box::new(rw(closure)), fn_id: fn_id.clone(), env_len: *env_len, check_env_len: *check_env_len },
        Core::ClosureEnv { closure, index, class, borrowed } => Core::ClosureEnv { closure: Box::new(rw(closure)), index: *index, class: *class, borrowed: *borrowed },
        Core::Proj(d, f) => Core::Proj(Box::new(rw(d)), f.clone()),
        Core::Demand(d, c) => Core::Demand(Box::new(rw(d)), *c),
        Core::InstDict(g, args, v) => Core::InstDict(g.clone(), args.iter().map(rw).collect(), v.clone()),
        Core::App(f, args) => Core::App(Box::new(rw(f)), args.iter().map(rw).collect()),
        Core::Lam { fn_id, env, classes } => Core::Lam {
            fn_id: fn_id.clone(),
            env: env.iter().map(rw).collect(),
            classes: classes.clone(),
        },
        Core::Let(l, c, v, body) => Core::Let(
            *map.get(l).unwrap_or(l),
            *c,
            Box::new(rw(v)),
            Box::new(rw(body)),
        ),
        Core::Join { id, params, body, rest } => Core::Join {
            id: *id,
            params: params
                .iter()
                .map(|(l, c)| (*map.get(l).unwrap_or(l), *c))
                .collect(),
            body: Box::new(rw(body)),
            rest: Box::new(rw(rest)),
        },
        Core::Jump { id, args } => Core::Jump {
            id: *id,
            args: args.iter().map(rw).collect(),
        },
        Core::LazyInit(l, t) => {
            Core::LazyInit(*map.get(l).unwrap_or(l), Box::new(rw(t)))
        }
        Core::BoxInit(l, v, c) => {
            Core::BoxInit(*map.get(l).unwrap_or(l), Box::new(rw(v)), *c)
        }
        Core::RefSet(l, v, class) => {
            Core::RefSet(*map.get(l).unwrap_or(l), Box::new(rw(v)), *class)
        }
        Core::BoxGet(v, c) => Core::BoxGet(Box::new(rw(v)), *c),
        Core::BoxClear(v, c) => Core::BoxClear(Box::new(rw(v)), *c),
        Core::Dup(l, c, body) => Core::Dup(*map.get(l).unwrap_or(l), *c, Box::new(rw(body))),
        Core::Drop(l, c, body) => Core::Drop(*map.get(l).unwrap_or(l), *c, Box::new(rw(body))),
        Core::Release(rel) => {
            let crate::core::CoreRelease { block, moved, rest, token, body  } = &**rel;
            let m = |fields: &[(LocalId, Class)]| fields.iter().map(|(l, c)| (*map.get(l).unwrap_or(l), *c)).collect();
            Core::Release(Box::new(crate::core::CoreRelease {
                block: *map.get(block).unwrap_or(block),
                moved: m(moved),
                rest: m(rest),
                token: token.map(|t| *map.get(&t).unwrap_or(&t)),
                body: Box::new(rw(body)),
            }))
        }
        Core::Reuse { token, ctor, args, already_set } => Core::Reuse {
            token: *map.get(token).unwrap_or(token),
            ctor: ctor.clone(),
            args: args.iter().map(rw).collect(),
            already_set: already_set.clone(),
        },
        Core::If(c, t, fe) => Core::If(
            Box::new(rw(c)),
            CBranch(Box::new(crate::core::CBranchInner { weight: t.weight, body: Box::new(rw(&t.body)) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: fe.weight, body: Box::new(rw(&fe.body)) })),
        ),
        Core::Case { scrut, alts } => Core::Case {
            scrut: Box::new(rw(scrut)),
            alts: alts
                .iter()
                .map(|a| {
                    let pat = match &a.pat {
                        CPat::Var(l, c) => CPat::Var(*map.get(l).unwrap_or(l), *c),
                        CPat::Con { tag, fields, classes } => CPat::Con {
                            tag: *tag,
                            fields: fields
                                .iter()
                                .map(|l| *map.get(l).unwrap_or(l))
                                .collect(),
                            classes: classes.clone(),
                        },
                        CPat::Wild => CPat::Wild,
                    };
                    CAlt { pat, weight: a.weight, body: Box::new(rw(&a.body)) }
                })
                .collect(),
        },
        Core::Quote { template, holes, body } => Core::Quote {
            template: template.clone(),
            holes: holes.iter().map(rw).collect(),
            body: body.as_ref().map(|b| Box::new(rw(b))),
        },
        Core::DeclsQuote { template, holes, name_holes } => Core::DeclsQuote {
            template: template.clone(),
            holes: holes.iter().map(rw).collect(),
            name_holes: name_holes.clone(),
        },
    }
}

/// Instantiate a rule's template (or an unfolded callee's body) at a
/// match site: pattern variables (`holes`) take their bound subterms, the
/// template's own binders are alpha-renamed away from the residual
/// program's locals, and its parameter classes resolve against `cv` (the
/// rule's matched classes or the call's instantiation vector, in the
/// residual's own parameter space).
fn instantiate(
    tmpl: &Core,
    holes: &std::collections::HashSet<LocalId>,
    binds: &HashMap<LocalId, Core>,
    next: &mut usize,
    cv: &[Class],
) -> Core {
    instantiate_projected(tmpl, holes, binds, next, cv, None)
}

fn instantiate_projected(
    tmpl: &Core,
    holes: &std::collections::HashSet<LocalId>,
    binds: &HashMap<LocalId, Core>,
    next: &mut usize,
    cv: &[Class],
    mut trace: Option<&mut HashMap<LocalId, LocalId>>,
) -> Core {
    let substituted;
    let tmpl = if cv.is_empty() {
        tmpl
    } else {
        let mut t = tmpl.clone();
        subst_classes(&mut t, cv);
        substituted = t;
        &substituted
    };
    let mut ren: HashMap<LocalId, LocalId> = HashMap::new();
    #[crate::grows_stack]
    fn go(
        e: &Core,
        holes: &std::collections::HashSet<LocalId>,
        binds: &HashMap<LocalId, Core>,
        ren: &mut HashMap<LocalId, LocalId>,
        next: &mut usize,
        joins: &mut Vec<(JoinId, JoinId)>,
        trace: &mut Option<&mut HashMap<LocalId, LocalId>>,
    ) -> Core {
        let fresh = |l: LocalId, ren: &mut HashMap<LocalId, LocalId>, next: &mut usize, trace: &mut Option<&mut HashMap<LocalId, LocalId>>| {
            let copied = *ren.entry(l).or_insert_with(|| {
                let id = LocalId(*next);
                *next += 1;
                id
            });
            if let Some(trace) = trace.as_deref_mut() { trace.insert(l, copied); }
            copied
        };
        match e {
            Core::Var(l) => {
                if holes.contains(l) {
                    match binds.get(l) {
                        Some(value @ (Core::Var(_) | Core::SpliceVal(_) | Core::Int(_) | Core::Wide(_)
                            | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. }
                            | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
                            | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::Fault
                            | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc
                            | Core::BoxAlloc | Core::SyntaxLit(..) | Core::StrLit(_))) => value.clone(),
                        // A substituted expression belongs to the caller, not
                        // the template's renaming environment. Each insertion
                        // owns its binders; free caller targets stay unchanged.
                        Some(value) => go(value, &Default::default(), &Default::default(),
                            &mut HashMap::new(), next, &mut Vec::new(), &mut None),
                        None => Core::Fault,
                    }
                } else {
                    Core::Var(*ren.get(l).unwrap_or(l))
                }
            }
            Core::SpliceVal(i) => Core::SpliceVal(*i),
            Core::Int(v) => Core::Int(*v),
            Core::Wide(v) => Core::Wide(v.clone()),
            Core::ConstBig { nat, digits } => Core::ConstBig { nat: *nat, digits: digits.clone() },
            Core::ConstBytes(b) => Core::ConstBytes(b.clone()),
            Core::ConstString { ctor, bytes } => Core::ConstString {
                ctor: ctor.clone(),
                bytes: bytes.clone(),
            },
            Core::ConstSym(s) => Core::ConstSym(s.clone()),
            Core::Bool(b) => Core::Bool(*b),
            Core::Unit => Core::Unit,
            Core::Global(g, v) => Core::Global(g.clone(), v.clone()),
            Core::Ctor(g, v) => Core::Ctor(g.clone(), v.clone()),
            Core::Prim(p) => Core::Prim(*p),
            Core::Foreign(n) => Core::Foreign(n.clone()),
            Core::Fault => Core::Fault,
        Core::EvAllocEntry => Core::EvAllocEntry,
        Core::Bubble => Core::Bubble,
        Core::Zero(c) => Core::Zero(*c),
            Core::LazyAlloc => Core::LazyAlloc,
            Core::BoxAlloc => Core::BoxAlloc,
            Core::SyntaxLit(t, scope) => Core::SyntaxLit(t.clone(), scope.clone()),
            Core::StrLit(s) => Core::StrLit(s.clone()),
            Core::DictProj(d, i, s, c) => {
                Core::DictProj(Box::new(go(d, holes, binds, ren, next, joins, trace)), *i, s.clone(), *c)
            }
            Core::ClosureIs { closure, fn_id, env_len, check_env_len } => {
                Core::ClosureIs { closure: Box::new(go(closure, holes, binds, ren, next, joins, trace)), fn_id: fn_id.clone(), env_len: *env_len, check_env_len: *check_env_len }
            }
            Core::ClosureEnv { closure, index, class, borrowed } => {
                Core::ClosureEnv { closure: Box::new(go(closure, holes, binds, ren, next, joins, trace)), index: *index, class: *class, borrowed: *borrowed }
            }
            Core::Proj(d, f) => Core::Proj(Box::new(go(d, holes, binds, ren, next, joins, trace)), f.clone()),
            Core::Demand(d, c) => Core::Demand(Box::new(go(d, holes, binds, ren, next, joins, trace)), *c),
            Core::InstDict(g, args, v) => Core::InstDict(
                g.clone(),
                args.iter().map(|a| go(a, holes, binds, ren, next, joins, trace)).collect(),
                v.clone(),
            ),
            Core::App(f, args) => Core::App(
                Box::new(go(f, holes, binds, ren, next, joins, trace)),
                args.iter().map(|a| go(a, holes, binds, ren, next, joins, trace)).collect(),
            ),
            Core::Lam { fn_id, env, classes } => Core::Lam {
                fn_id: fn_id.clone(),
                env: env.iter().map(|a| go(a, holes, binds, ren, next, joins, trace)).collect(),
                classes: classes.clone(),
            },
            Core::Let(l, c, v, body) => {
                let v = go(v, holes, binds, ren, next, joins, trace);
                let nl = fresh(*l, ren, next, trace);
                let body = go(body, holes, binds, ren, next, joins, trace);
                ren.remove(l);
                Core::Let(nl, *c, Box::new(v), Box::new(body))
            }
            Core::Join { id, params, body, rest } => {
                let copied_id = JoinId(*next);
                *next += 1;
                let copied_params = params.iter()
                    .map(|(l, c)| (fresh(*l, ren, next, trace), *c)).collect();
                // Parameters bind only the target's body; the target itself
                // binds only its rest. Enclosing and free targets retain
                // their actual lexical authority.
                let body = go(body, holes, binds, ren, next, joins, trace);
                for (local, _) in params { ren.remove(local); }
                joins.push((*id, copied_id));
                let rest = go(rest, holes, binds, ren, next, joins, trace);
                joins.pop();
                Core::Join { id: copied_id, params: copied_params, body: Box::new(body), rest: Box::new(rest) }
            }
            Core::Jump { id, args } => Core::Jump {
                id: joins.iter().rev().find(|(original, _)| original == id)
                    .map(|(_, copied)| *copied).unwrap_or(*id),
                args: args.iter().map(|a| go(a, holes, binds, ren, next, joins, trace)).collect(),
            },
            Core::LazyInit(l, t) => {
                let nl = fresh(*l, ren, next, trace);
                let t = go(t, holes, binds, ren, next, joins, trace);
                ren.remove(l);
                Core::LazyInit(nl, Box::new(t))
            }
            Core::BoxInit(l, v, c) => {
                let nl = fresh(*l, ren, next, trace);
                let v = go(v, holes, binds, ren, next, joins, trace);
                ren.remove(l);
                Core::BoxInit(nl, Box::new(v), *c)
            }
            Core::RefSet(l, v, class) => {
                Core::RefSet(*ren.get(l).unwrap_or(l), Box::new(go(v, holes, binds, ren, next, joins, trace)), *class)
            }
            Core::BoxGet(v, c) => Core::BoxGet(Box::new(go(v, holes, binds, ren, next, joins, trace)), *c),
            Core::BoxClear(v, c) => Core::BoxClear(Box::new(go(v, holes, binds, ren, next, joins, trace)), *c),
            Core::Dup(l, c, body) => {
                Core::Dup(*ren.get(l).unwrap_or(l), *c, Box::new(go(body, holes, binds, ren, next, joins, trace)))
            }
            Core::Drop(l, c, body) => {
                Core::Drop(*ren.get(l).unwrap_or(l), *c, Box::new(go(body, holes, binds, ren, next, joins, trace)))
            }
            Core::Release(rel) => {
                let crate::core::CoreRelease { block, moved, rest, token, body  } = &**rel;
                let m = |fields: &[(LocalId, Class)]| fields.iter().map(|(l, c)| (*ren.get(l).unwrap_or(l), *c)).collect();
                let (moved, rest) = (m(moved), m(rest));
                // The token is the node's own binder, so it is fresh in the
                // copied code exactly as a `let` binder is.
                let token = token.map(|t| (t, fresh(t, ren, next, trace)));
                let body = go(body, holes, binds, ren, next, joins, trace);
                if let Some((original, _)) = token {
                    ren.remove(&original);
                }
                Core::Release(Box::new(crate::core::CoreRelease {
                    block: *ren.get(block).unwrap_or(block),
                    moved,
                    rest,
                    token: token.map(|(_, fresh)| fresh),
                    body: Box::new(body),
                }))
            }
            Core::Reuse { token, ctor, args, already_set } => Core::Reuse {
                token: *ren.get(token).unwrap_or(token),
                ctor: ctor.clone(),
                args: args.iter().map(|a| go(a, holes, binds, ren, next, joins, trace)).collect(),
                already_set: already_set.clone(),
            },
            Core::If(c, t, fe) => Core::If(
                Box::new(go(c, holes, binds, ren, next, joins, trace)),
                CBranch(Box::new(crate::core::CBranchInner {
                    weight: t.weight,
                    body: Box::new(go(&t.body, holes, binds, ren, next, joins, trace)),
                })),
                CBranch(Box::new(crate::core::CBranchInner {
                    weight: fe.weight,
                    body: Box::new(go(&fe.body, holes, binds, ren, next, joins, trace)),
                })),
            ),
            Core::Case { scrut, alts } => Core::Case {
                scrut: Box::new(go(scrut, holes, binds, ren, next, joins, trace)),
                alts: alts
                    .iter()
                    .map(|a| {
                        let mut locals: Vec<LocalId> = Vec::new();
                        let pat = match &a.pat {
                            CPat::Var(l, c) => {
                                let nl = fresh(*l, ren, next, trace);
                                locals.push(*l);
                                CPat::Var(nl, *c)
                            }
                            CPat::Con { tag, fields, classes } => {
                                let mut out = Vec::new();
                                for l in fields {
                                    let nl = fresh(*l, ren, next, trace);
                                    locals.push(*l);
                                    out.push(nl);
                                }
                                CPat::Con { tag: *tag, fields: (out).into(), classes: classes.clone() }
                            }
                            CPat::Wild => CPat::Wild,
                        };
                        let body = go(&a.body, holes, binds, ren, next, joins, trace);
                        for l in locals {
                            ren.remove(&l);
                        }
                        CAlt { pat, weight: a.weight, body: Box::new(body) }
                    })
                    .collect(),
            },
            Core::Quote { template, holes: hs, body } => Core::Quote {
                template: template.clone(),
                holes: hs.iter().map(|h| go(h, holes, binds, ren, next, joins, trace)).collect(),
                body: body.as_ref().map(|b| Box::new(go(b, holes, binds, ren, next, &mut Vec::new(), trace))),
            },
            Core::DeclsQuote { template, holes: hs, name_holes } => Core::DeclsQuote {
                template: template.clone(),
                holes: hs.iter().map(|h| go(h, holes, binds, ren, next, joins, trace)).collect(),
                name_holes: name_holes.clone(),
            },
        }
    }
    go(tmpl, holes, binds, &mut ren, next, &mut Vec::new(), &mut trace)
}

/// First-order matching of a rule's pattern against a core subterm: a
/// pattern variable matches anything, and a repeated variable must match
/// structurally equal subterms. The pattern's classes are in the rule's
/// own parameter space: a parameter class binds to the subterm's class
/// (into `cb`), and a concrete one must be equal.
#[crate::grows_stack]
fn match_pat(
    pat: &Core,
    holes: &std::collections::HashSet<LocalId>,
    sub: &Core,
    binds: &mut HashMap<LocalId, Core>,
    cb: &mut Vec<Option<Class>>,
) -> bool {
    if let Core::Var(l) = pat {
        if holes.contains(l) {
            match binds.get(l) {
                Some(prev) => return core_eq(prev, sub),
                None => {
                    binds.insert(*l, sub.clone());
                    return true;
                }
            }
        }
    }
    match (pat, sub) {
        (Core::Int(x), Core::Int(y)) => x == y,
        (Core::Wide(x), Core::Wide(y)) => x == y,
        (Core::ConstBig { nat: n1, digits: d1 }, Core::ConstBig { nat: n2, digits: d2 }) => {
            n1 == n2 && d1 == d2
        }
        (Core::ConstBytes(x), Core::ConstBytes(y)) => x == y,
        (Core::ConstString { ctor: c1, bytes: b1 }, Core::ConstString { ctor: c2, bytes: b2 }) => {
            c1 == c2 && b1 == b2
        }
        (Core::Bool(x), Core::Bool(y)) => x == y,
        (Core::Zero(x), Core::Zero(y)) => x == y,
        (Core::Unit, Core::Unit) | (Core::Fault, Core::Fault) | (Core::EvAllocEntry, Core::EvAllocEntry) | (Core::Bubble, Core::Bubble) | (Core::LazyAlloc, Core::LazyAlloc) => {
            true
        }
        (Core::Var(x), Core::Var(y)) => x == y,
        (Core::Global(x, v1), Core::Global(y, v2)) | (Core::Ctor(x, v1), Core::Ctor(y, v2)) => {
            x == y && match_classes(v1, v2, cb)
        }
        (Core::Prim(x), Core::Prim(y)) => x == y,
        (Core::Foreign(x), Core::Foreign(y)) => x == y,
        (Core::DictProj(d1, i1, s1, c1), Core::DictProj(d2, i2, s2, c2)) => {
            i1 == i2
                && match_class(*c1, *c2, cb)
                && match (s1, s2) {
                    (Some(a), Some(b)) => a.class == b.class && match_classes(&a.own, &b.own, cb),
                    (None, None) => true,
                    _ => false,
                }
                && match_pat(d1, holes, d2, binds, cb)
        }
        (Core::Proj(d1, i1), Core::Proj(d2, i2)) => {
            i1 == i2 && match_pat(d1, holes, d2, binds, cb)
        }
        (Core::ClosureIs { closure: d1, fn_id: f1, env_len: n1, check_env_len: k1 }, Core::ClosureIs { closure: d2, fn_id: f2, env_len: n2, check_env_len: k2 }) => {
            f1 == f2 && n1 == n2 && k1 == k2 && match_pat(d1, holes, d2, binds, cb)
        }
        (Core::ClosureEnv { closure: d1, index: i1, class: c1, borrowed: b1 }, Core::ClosureEnv { closure: d2, index: i2, class: c2, borrowed: b2 }) => {
            i1 == i2 && b1 == b2 && match_class(*c1, *c2, cb) && match_pat(d1, holes, d2, binds, cb)
        }
        (Core::InstDict(g1, a1, v1), Core::InstDict(g2, a2, v2)) => {
            g1 == g2
                && a1.len() == a2.len()
                && match_classes(v1, v2, cb)
                && a1.iter().zip(a2).all(|(x, y)| match_pat(x, holes, y, binds, cb))
        }
        (Core::App(f1, a1), Core::App(f2, a2)) => {
            a1.len() == a2.len()
                && match_pat(f1, holes, f2, binds, cb)
                && a1.iter().zip(a2).all(|(x, y)| match_pat(x, holes, y, binds, cb))
        }
        (Core::Lam { fn_id: g1, env: e1, .. }, Core::Lam { fn_id: g2, env: e2, .. }) => {
            g1 == g2
                && e1.len() == e2.len()
                && e1.iter().zip(e2).all(|(x, y)| match_pat(x, holes, y, binds, cb))
        }
        (Core::Let(_, c1, v1, b1), Core::Let(_, c2, v2, b2)) => {
            match_class(*c1, *c2, cb)
                && match_pat(v1, holes, v2, binds, cb)
                && match_pat(b1, holes, b2, binds, cb)
        }
        (Core::If(c1, t1, f1), Core::If(c2, t2, f2)) => {
            t1.weight == t2.weight
                && f1.weight == f2.weight
                && match_pat(c1, holes, c2, binds, cb)
                && match_pat(&t1.body, holes, &t2.body, binds, cb)
                && match_pat(&f1.body, holes, &f2.body, binds, cb)
        }
        (Core::Case { scrut: s1, alts: a1 }, Core::Case { scrut: s2, alts: a2 }) => {
            a1.len() == a2.len()
                && match_pat(s1, holes, s2, binds, cb)
                && a1.iter().zip(a2).all(|(x, y)| {
                    x.weight == y.weight
                        && pat_shape_eq(&x.pat, &y.pat, cb)
                        && match_pat(&x.body, holes, &y.body, binds, cb)
                })
        }
        (Core::Demand(d1, c1), Core::Demand(d2, c2)) => {
            match_class(*c1, *c2, cb) && match_pat(d1, holes, d2, binds, cb)
        }
        (Core::LazyInit(_, t1), Core::LazyInit(_, t2)) => match_pat(t1, holes, t2, binds, cb),
        (Core::StrLit(s1), Core::StrLit(s2)) => s1 == s2,
        (Core::SyntaxLit(t1, s1), Core::SyntaxLit(t2, s2)) => s1 == s2 && format!("{t1:?}") == format!("{t2:?}"),
        _ => false,
    }
}

/// One pattern class against one subterm class (see [`match_pat`]). A
/// rule fires where its untyped pattern matches, as it did before
/// classes existed, so classes never block a match: the first subterm
/// class a rule parameter meets is the one its template uses.
fn match_class(p: Class, s: Class, cb: &mut Vec<Option<Class>>) -> bool {
    if let Class::Param(i) = p {
        let i = i as usize;
        if cb.len() <= i {
            cb.resize(i + 1, None);
        }
        if cb[i].is_none() {
            cb[i] = Some(s);
        }
    }
    true
}

fn match_classes(p: &[Class], s: &[Class], cb: &mut Vec<Option<Class>>) -> bool {
    for (a, b) in p.iter().zip(s) {
        match_class(*a, *b, cb);
    }
    true
}

/// Pattern shapes match when their binders are alpha-equivalent (the
/// pattern's own binders are freshened at every use).
fn pat_shape_eq(a: &CPat, b: &CPat, cb: &mut Vec<Option<Class>>) -> bool {
    match (a, b) {
        (CPat::Var(_, c1), CPat::Var(_, c2)) => match_class(*c1, *c2, cb),
        (CPat::Wild, CPat::Wild) => true,
        (CPat::Con { tag: t1, fields: f1, classes: k1 }, CPat::Con { tag: t2, fields: f2, classes: k2 }) => {
            t1 == t2 && f1.len() == f2.len() && match_classes(k1, k2, cb)
        }
        _ => false,
    }
}

// ------------------------------------------------------- constant folding

/// Whether an operation ranges over a wide scalar: its own scalar, a
/// conversion's either end, or a packed array's element. Read from the
/// operation itself, not its signature, because `PrimOp::sig` is defined
/// only for the operations a foreign import can name.
fn prim_touches_wide(op: PrimOp) -> bool {
    use PrimOp::*;
    match op {
        Bound { ty, .. }
        | Arith { ty, .. }
        | Neg { ty, .. }
        | CheckedDiv { ty }
        | CheckedRem { ty }
        | Div { ty }
        | Rem { ty }
        | Shift { ty, .. }
        | Rotate { ty, .. }
        | Bit { ty, .. }
        | BitNot { ty }
        | BitScan { ty, .. }
        | Cmp { ty, .. } => ty.is_wide(),
        Conv { from, to, .. } => from.is_wide() || to.is_wide(),
        Array { classes, packed, .. } => packed.is_some_and(Scalar::is_wide)
            || packed.is_none() && classes.contains(&Class::Wide),
        Nat(NatOp::FromU128 | NatOp::ToU128)
        | Int(IntOp::FromI128 | IntOp::ToI128)
        | Bytes(
            BytesOp::LoadU128
            | BytesOp::LoadU128At
            | BytesOp::StoreU128
            | BytesOp::StoreU128At,
        ) => true,
        _ => false,
    }
}

/// Word width and signedness of a machine scalar (the word model stores
/// every scalar as its raw `i64` bit pattern, zero/sign extended).
fn scalar_bits(s: Scalar) -> (u32, bool) {
    use Scalar::*;
    match s {
        I8 => (8, true),
        I16 => (16, true),
        I32 => (32, true),
        I64 => (64, true),
        U8 => (8, false),
        U16 => (16, false),
        U32 => (32, false),
        U64 => (64, false),
        Usize | Isize => (64, s == Isize),
        Char => (32, false),
        F32 | F64 => (64, false),
        // Never folded here: `fold_prim` refuses any operation over a
        // wide scalar, whose values are not words.
        I128 | U128 => (128, s == I128),
    }
}

fn scalar_max(s: Scalar) -> i128 {
    let (bits, signed) = scalar_bits(s);
    if signed {
        (1i128 << (bits - 1)) - 1
    } else if bits >= 64 {
        u64::MAX as i128
    } else {
        (1i128 << bits) - 1
    }
}

fn scalar_min(s: Scalar) -> i128 {
    let (bits, signed) = scalar_bits(s);
    if signed {
        -(1i128 << (bits - 1))
    } else {
        0
    }
}

/// Truncate a raw word to the scalar's stored pattern.
fn trunc_word(v: i128, s: Scalar) -> i64 {
    let (bits, signed) = scalar_bits(s);
    if bits >= 64 {
        v as i64
    } else {
        let m = (1i128 << bits) - 1;
        let t = v & m;
        if signed && (t & (1i128 << (bits - 1))) != 0 {
            (t | !m) as i64
        } else {
            t as i64
        }
    }
}

/// Interpret a stored word using its scalar's width and signedness.
/// Unsigned 64-bit values retain their high bit when widened for folding.
/// Wide operations are refused before this helper; pointer widths are resolved first.
fn scalar_value(word: i64, scalar: Scalar) -> i128 {
    let (bits, signed) = scalar_bits(scalar);
    if signed {
        trunc_word(word as i128, scalar) as i128
    } else {
        (word as u64 as i128) & ((1i128 << bits) - 1)
    }
}

/// The Option constructors a folded checked primitive returns to.
struct FoldCtors {
    none: Option<GlobalId>,
    some: Option<GlobalId>,
}

/// A folded checked operation's `Option` result: every caller folds a
/// machine scalar, so the payload class is `Raw`.
fn opt_value(ctors: &FoldCtors, v: Option<Core>) -> Option<Core> {
    match v {
        Some(v) => {
            let g = ctors.some.as_ref()?;
            Some(Core::App(Box::new(Core::Ctor(g.clone(), vec![Class::Raw])), vec![v]))
        }
        None => {
            let g = ctors.none.as_ref()?;
            Some(Core::App(Box::new(Core::Ctor(g.clone(), vec![Class::Raw])), vec![]))
        }
    }
}

/// Fold a symbol primitive on known constant arguments: the interned
/// constants fold by name (equal names are equal cells), so the fold
/// agrees with the runtime table's identity (primitive types
/// specification section 9). An argument that is not a constant is not
/// folded and keeps its runtime call.
fn fold_sym(op: SymOp, args: &[Core]) -> Option<Core> {
    fn name(a: &Core) -> Option<&str> {
        match a {
            Core::ConstSym(s) => Some(s.as_str()),
            _ => None,
        }
    }
    match op {
        SymOp::Intern => match &args[0] {
            Core::ConstBytes(b) => {
                let s = std::str::from_utf8(b).ok()?;
                Some(Core::ConstSym(s.to_string()))
            }
            _ => None,
        },
        SymOp::Name => Some(Core::ConstBytes(name(&args[0])?.as_bytes().to_vec())),
        SymOp::Eq => Some(Core::Bool(name(&args[0])? == name(&args[1])?)),
        SymOp::Cmp => {
            let o = name(&args[0])?.as_bytes().cmp(name(&args[1])?.as_bytes());
            Some(Core::Int(match o {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }))
        }
    }
}

/// Fold a primitive application on known arguments (supercompilation and
/// JIT specification section 2: constant folding of pure total
/// primitives, with the defined fault behavior for out-of-domain results:
/// a folded `checkedDiv` on zero folds to `None` and a division that
/// faults is never silently dropped).
#[crate::grows_stack]
fn fold_prim(op: PrimOp, args: &[Core], ctors: &FoldCtors) -> Option<Core> {
    use self::big::Big;
    if let PrimOp::Sym(sop) = op {
        return fold_sym(sop, args);
    }
    // The folder computes over `i64` words; an operation that takes or
    // gives a wide scalar is left to the emitter.
    if prim_touches_wide(op) {
        return None;
    }
    let words: Vec<i64> = args
        .iter()
        .map(|a| match a {
            Core::Int(v) => Some(*v),
            Core::Bool(b) => Some(*b as i64),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let bigs: Option<Vec<(bool, Big)>> = args
        .iter()
        .map(|a| match a {
            Core::ConstBig { nat, digits } => Some((*nat, Big::from_dec(digits)?)),
            Core::Int(v) => Some((false, Big::from_i64(*v))),
            _ => None,
        })
        .collect();
    match op {
        PrimOp::Arith { ty, op: aop, mode } => {
            let (x, y) = (scalar_value(words[0], ty), scalar_value(words[1], ty));
            let exact = match aop {
                ArithOp::Add => x.checked_add(y),
                ArithOp::Sub => x.checked_sub(y),
                ArithOp::Mul => x.checked_mul(y),
            };
            // Only a positive unsigned product can exceed i128 here.
            // Its low word still wraps exactly; checked and saturating
            // operations must retain the positive overflow information.
            let raw = exact.unwrap_or_else(|| x.wrapping_mul(y));
            Some(Core::Int(match mode {
                ArithMode::Wrapping => trunc_word(raw, ty),
                ArithMode::Saturating => trunc_word(
                    exact.map_or(scalar_max(ty), |value| value.clamp(scalar_min(ty), scalar_max(ty))),
                    ty,
                ),
                ArithMode::Checked => {
                    return opt_value(
                        ctors,
                        if exact.is_none() || raw < scalar_min(ty) || raw > scalar_max(ty) {
                            None
                        } else {
                            Some(Core::Int(trunc_word(raw, ty)))
                        },
                    )
                }
            }))
        }
        PrimOp::Neg { ty, mode } => {
            let raw = -scalar_value(words[0], ty);
            Some(Core::Int(match mode {
                ArithMode::Wrapping => trunc_word(raw, ty),
                ArithMode::Saturating => trunc_word(raw.clamp(scalar_min(ty), scalar_max(ty)), ty),
                ArithMode::Checked => {
                    return opt_value(
                        ctors,
                        if raw < scalar_min(ty) || raw > scalar_max(ty) {
                            None
                        } else {
                            Some(Core::Int(trunc_word(raw, ty)))
                        },
                    )
                }
            }))
        }
        PrimOp::CheckedDiv { ty } | PrimOp::CheckedRem { ty } => {
            let (x, y) = (scalar_value(words[0], ty), scalar_value(words[1], ty));
            let (_, signed) = scalar_bits(ty);
            if y == 0 || (signed && x == scalar_min(ty) && y == -1) {
                return opt_value(ctors, None);
            }
            let q = if matches!(op, PrimOp::CheckedDiv { .. }) { x / y } else { x % y };
            if q < scalar_min(ty) || q > scalar_max(ty) {
                return opt_value(ctors, None);
            }
            opt_value(ctors, Some(Core::Int(trunc_word(q, ty))))
        }
        PrimOp::Div { ty } | PrimOp::Rem { ty } => {
            let (x, y) = (scalar_value(words[0], ty), scalar_value(words[1], ty));
            if y == 0 {
                return None;
            }
            let q = if matches!(op, PrimOp::Div { .. }) { x / y } else { x % y };
            Some(Core::Int(trunc_word(q, ty)))
        }
        PrimOp::Shift { ty, op: sop, checked } => {
            let (x, sh) = (scalar_value(words[0], ty), words[1] as u32);
            let (bits, _) = scalar_bits(ty);
            if checked {
                return opt_value(
                    ctors,
                    if sh >= bits {
                        None
                    } else {
                        Some(Core::Int(match sop {
                            ShiftOp::Shl => trunc_word(x << sh, ty),
                            ShiftOp::Shr => trunc_word(x >> sh, ty),
                        }))
                    },
                );
            }
            let sh = sh % bits.max(1);
            Some(Core::Int(match sop {
                ShiftOp::Shl => trunc_word(x << sh, ty),
                ShiftOp::Shr => trunc_word(x >> sh, ty),
            }))
        }
        PrimOp::Rotate { ty, right } => {
            let (bits, _) = scalar_bits(ty);
            let mask: u64 = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let pat = (words[0] as u64) & mask;
            let sh = (words[1] as u32) % bits.max(1);
            let r = if sh == 0 {
                pat
            } else if right {
                (pat >> sh) | (pat << (bits - sh))
            } else {
                (pat << sh) | (pat >> (bits - sh))
            };
            Some(Core::Int(trunc_word((r & mask) as i128, ty)))
        }
        PrimOp::Bit { op: bop, ty } => {
            let (x, y) = (words[0], words[1]);
            let raw = match bop {
                BitOp::And => x & y,
                BitOp::Or => x | y,
                BitOp::Xor => x ^ y,
            };
            Some(Core::Int(trunc_word(raw as i128, ty)))
        }
        PrimOp::BitNot { ty } => Some(Core::Int(trunc_word(!(words[0] as i128), ty))),
        PrimOp::BitScan { op: bop, ty } => {
            let (bits, _) = scalar_bits(ty);
            let mask: u64 = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let pat = (words[0] as u64) & mask;
            let v = match bop {
                BitScanOp::CountOnes => pat.count_ones(),
                BitScanOp::LeadingZeros => pat.leading_zeros() - (64 - bits),
                BitScanOp::TrailingZeros => {
                    if pat == 0 {
                        bits
                    } else {
                        pat.trailing_zeros()
                    }
                }
                BitScanOp::ReverseBits => {
                    return Some(Core::Int(trunc_word((pat.reverse_bits() >> (64 - bits)) as i128, ty)))
                }
                BitScanOp::SwapBytes => {
                    return Some(Core::Int(trunc_word(((pat.swap_bytes() >> (64 - bits)) & mask) as i128, ty)))
                }
            };
            Some(Core::Int(v as i64))
        }
        PrimOp::Cmp { op: cop, ty } => {
            let (x, y) = (scalar_value(words[0], ty), scalar_value(words[1], ty));
            let b = match cop {
                CmpOp::Eq => x == y,
                CmpOp::Ne => x != y,
                CmpOp::Lt => x < y,
                CmpOp::Le => x <= y,
                CmpOp::Gt => x > y,
                CmpOp::Ge => x >= y,
            };
            Some(Core::Bool(b))
        }
        PrimOp::WordCmp { op: cop, unsigned } => {
            let b = if unsigned {
                let (x, y) = (words[0] as u64, words[1] as u64);
                match cop {
                    CmpOp::Eq => x == y,
                    CmpOp::Ne => x != y,
                    CmpOp::Lt => x < y,
                    CmpOp::Le => x <= y,
                    CmpOp::Gt => x > y,
                    CmpOp::Ge => x >= y,
                }
            } else {
                let (x, y) = (words[0], words[1]);
                match cop {
                    CmpOp::Eq => x == y,
                    CmpOp::Ne => x != y,
                    CmpOp::Lt => x < y,
                    CmpOp::Le => x <= y,
                    CmpOp::Gt => x > y,
                    CmpOp::Ge => x >= y,
                }
            };
            Some(Core::Bool(b))
        }
        PrimOp::WordOp { op } => {
            let v = match op {
                WordOp::TestMask | WordOp::Untag | WordOp::And => words[0] & words[1],
                WordOp::TagOr | WordOp::Or => words[0] | words[1],
                WordOp::Shl => words[0].wrapping_shl((words[1] as u32) & 63),
                WordOp::Shr => words[0].wrapping_shr((words[1] as u32) & 63),
                WordOp::Ushr => ((words[0] as u64).wrapping_shr((words[1] as u32) & 63)) as i64,
                WordOp::Add => words[0].wrapping_add(words[1]),
                WordOp::Sub => words[0].wrapping_sub(words[1]),
                WordOp::NanCanon => {
                    let f = f64::from_bits(words[0] as u64);
                    if f.is_nan() { 0x7FF8_0000_0000_0000u64 as i64 } else { words[0] }
                }
            };
            Some(Core::Int(v))
        }
        PrimOp::NotBool => Some(Core::Bool(words[0] == 0)),
        PrimOp::AndBool => Some(Core::Bool(words[0] != 0 && words[1] != 0)),
        PrimOp::OrBool => Some(Core::Bool(words[0] != 0 || words[1] != 0)),
        PrimOp::Nat(nop) => {
            let bs = bigs?;
            match nop {
                NatOp::FromU128 | NatOp::ToU128 => unreachable!("a wide conversion is not folded (`prim_touches_wide`)"),
                NatOp::WordCount | NatOp::WordAt => None,
                NatOp::Add => {
                    let v = bs[0].1.add(&bs[1].1);
                    Some(Core::ConstBig { nat: true, digits: v.to_dec() })
                }
                NatOp::Sub => {
                    let v = bs[0].1.sub(&bs[1].1);
                    Some(Core::ConstBig { nat: true, digits: v.to_dec() })
                }
                NatOp::Mul => {
                    let v = bs[0].1.mul(&bs[1].1);
                    Some(Core::ConstBig { nat: true, digits: v.to_dec() })
                }
                NatOp::Div | NatOp::Rem => {
                    if bs[1].1.is_zero() {
                        return None;
                    }
                    let (q, r) = bs[0].1.divmod(&bs[1].1)?;
                    let v = if matches!(nop, NatOp::Div) { q } else { r };
                    Some(Core::ConstBig { nat: true, digits: v.to_dec() })
                }
                NatOp::Cmp => {
                    let c = match bs[0].1.cmp(&bs[1].1) {
                        std::cmp::Ordering::Less => -1,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    };
                    Some(Core::Int(c))
                }
                NatOp::FromI64 => {
                    let v = Big::from_i64(words[0]);
                    Some(Core::ConstBig { nat: true, digits: v.to_dec() })
                }
                NatOp::ToI64 => {
                    let v = bs[0].1.to_i64()?;
                    Some(Core::Int(v))
                }
            }
        }
        PrimOp::Int(iop) => {
            let bs = bigs?;
            match iop {
                IntOp::FromI128 | IntOp::ToI128 => unreachable!("a wide conversion is not folded (`prim_touches_wide`)"),
                IntOp::WordCount | IntOp::WordAt => None,
                IntOp::Add => {
                    let v = bs[0].1.add(&bs[1].1);
                    Some(Core::ConstBig { nat: false, digits: v.to_dec() })
                }
                IntOp::Sub => {
                    let v = bs[0].1.add(&bs[1].1.negate());
                    Some(Core::ConstBig { nat: false, digits: v.to_dec() })
                }
                IntOp::Mul => {
                    let v = bs[0].1.mul(&bs[1].1);
                    Some(Core::ConstBig { nat: false, digits: v.to_dec() })
                }
                IntOp::Div | IntOp::Rem => {
                    if bs[1].1.is_zero() {
                        return None;
                    }
                    let (q, r) = bs[0].1.divmod(&bs[1].1)?;
                    let v = if matches!(iop, IntOp::Div) { q } else { r };
                    Some(Core::ConstBig { nat: false, digits: v.to_dec() })
                }
                IntOp::Neg => {
                    let v = bs[0].1.negate();
                    Some(Core::ConstBig { nat: false, digits: v.to_dec() })
                }
                IntOp::Cmp => {
                    let c = match bs[0].1.cmp(&bs[1].1) {
                        std::cmp::Ordering::Less => -1,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    };
                    Some(Core::Int(c))
                }
                IntOp::FromI64 => {
                    let v = Big::from_i64(words[0]);
                    Some(Core::ConstBig { nat: false, digits: v.to_dec() })
                }
                IntOp::ToI64 => {
                    let v = bs[0].1.to_i64()?;
                    Some(Core::Int(v))
                }
                IntOp::FromNat => Some(Core::ConstBig { nat: false, digits: bs[0].1.to_dec() }),
                IntOp::ToNat => {
                    if bs[0].1.neg {
                        return None;
                    }
                    Some(Core::ConstBig { nat: true, digits: bs[0].1.to_dec() })
                }
            }
        }
        PrimOp::Conv { from, to, mode } => {
            // Integer-to-integer only: a float operand's word model is
            // the backend's business, and folding it here would invent a
            // representation.
            if matches!(from, Scalar::F32 | Scalar::F64)
                || matches!(to, Scalar::F32 | Scalar::F64)
            {
                return None;
            }
            let raw = scalar_value(words[0], from);
            Some(Core::Int(match mode {
                ConvMode::Total => trunc_word(raw, to),
                ConvMode::Wrapping => trunc_word(raw, to),
                ConvMode::Saturating => {
                    trunc_word(raw.clamp(scalar_min(to), scalar_max(to)), to)
                }
                ConvMode::Checked => {
                    return opt_value(
                        ctors,
                        if raw < scalar_min(to) || raw > scalar_max(to) {
                            None
                        } else {
                            Some(Core::Int(trunc_word(raw, to)))
                        },
                    )
                }
            }))
        }
        _ => None,
    }
}

// ------------------------------------------------------------- purity map

/// Whether a primitive is pure (performed effects are observable order:
/// the buffer operations mutate, everything else is total computation).
fn prim_is_pure(op: PrimOp) -> bool {
    // `eval` runs a reified program at runtime: it can fault and its
    // work is opaque here, so the optimizer must not reorder or drop it.
    // A zero-word application runs a closure with its own effect row.
    // The platform ops mutate the filesystem, consume entropy and
    // deliver signals, so they are effects too.
    !matches!(op, PrimOp::Bytes(_) | PrimOp::Eval | PrimOp::ApplyErased | PrimOp::Platform(_) | PrimOp::Heap { .. } | PrimOp::HeapCtorIn { .. } | PrimOp::HeapPromoteIn { .. } | PrimOp::MVar { .. } | PrimOp::Atomic(_) | PrimOp::RwLock { .. } | PrimOp::Channel { .. } | PrimOp::Select(_) | PrimOp::Ev { .. } | PrimOp::ViewProxyNew { .. } | PrimOp::ViewProxyIs | PrimOp::ViewProxyCarrier { .. })
}

/// A term's allocation and demand structure (supercompilation section 3:
/// a memo cell or thunk is never duplicated or reordered). Used as a
/// fusion barrier when it appears inside a callback.
fn has_alloc(e: &Core) -> bool {
    let mut found = false;
    #[crate::grows_stack]
    fn go(e: &Core, found: &mut bool) {
        if *found {
            return;
        }
        match e {
            Core::LazyAlloc | Core::LazyInit(_, _) | Core::BoxAlloc | Core::BoxInit(..)
            | Core::RefSet(_, _, _)
            | Core::BoxGet(..) | Core::BoxClear(..) | Core::Demand(..) | Core::Quote { .. }
            | Core::DeclsQuote { .. } | Core::EvAllocEntry | Core::Bubble => *found = true,
            Core::Prim(
                PrimOp::Delay
                | PrimOp::Ev { .. }
                | PrimOp::Heap { .. }
                | PrimOp::HeapCtorIn { .. }
                | PrimOp::HeapPromoteIn { .. },
            ) => *found = true,
            Core::Reuse { .. } => *found = true,
            Core::App(head, _)
                if matches!(
                    &**head,
                    Core::Ctor(id, _) if id.symbol() == MUTABLE_CELL
                ) || matches!(
                    &**head,
                    Core::Prim(
                        PrimOp::Heap { .. }
                            | PrimOp::HeapCtorIn { .. }
                            | PrimOp::HeapPromoteIn { .. }
                    )
                ) =>
            {
                *found = true
            }
            Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
            | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_)
            | Core::Fault | Core::Zero(_) | Core::SyntaxLit(..) | Core::StrLit(_)
            | Core::Var(_) => {}
            Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } => go(d, found),
            Core::Join { body, rest, .. } => {
                go(body, found);
                go(rest, found);
            }
            Core::Jump { args, .. } => {
                for a in args {
                    go(a, found);
                }
            }
            Core::InstDict(_, args, _) | Core::Lam { env: args, .. } => {
                for a in args {
                    go(a, found);
                }
            }
            Core::App(_, args) => {
                for a in args {
                    go(a, found);
                }
            }
            Core::Let(_, _, v, body) => {
                go(v, found);
                go(body, found);
            }
            Core::Dup(_, _, body) | Core::Drop(_, _, body) => go(body, found),
            Core::Release(rel) => { let body = &rel.body; go(body, found) },
            Core::If(c, t, fe) => {
                go(c, found);
                go(&t.body, found);
                go(&fe.body, found);
            }
            Core::Case { scrut, alts } => {
                go(scrut, found);
                for a in alts {
                    go(&a.body, found);
                }
            }
        }
    }
    go(e, &mut found);
    found
}

// ---------------------------------------------------- the driving engine

/// Per-program optimization context.
struct OptCx {
    /// Purity per global id (effect honesty plus a scan for the mutating
    /// primitives and the fault path).
    pure: HashMap<String, bool>,
    ctors: FoldCtors,
    /// Resolve pointer-sized primitives against the compilation target before folding.
    usize_bits: u32,
    /// Units that must residualize: replaceable dispatch boundaries
    /// retain their selection ability (platform proofs and SIMD
    /// specification section 7).
    opaque: std::collections::HashSet<String>,
    fn_effects: HashMap<String, std::collections::BTreeSet<String>>,
}

#[crate::grows_stack]
fn scan_calls(e: &Core, f: &mut impl FnMut(&GlobalId)) {
    match e {
        Core::Global(g, _) => f(g),
        Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Ctor(..)
        | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::SyntaxLit(..) | Core::StrLit(_)
        | Core::Var(_) => {}
        Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) => scan_calls(d, f),
        Core::Reuse { args, .. } => {
            for a in args {
                scan_calls(a, f);
            }
        }
        Core::InstDict(_, args, _) => {
            for a in args {
                scan_calls(a, f);
            }
        }
        Core::App(h, args) => {
            scan_calls(h, f);
            for a in args {
                scan_calls(a, f);
            }
        }
        Core::Lam { fn_id, env, .. } => {
            f(fn_id);
            for a in env {
                scan_calls(a, f);
            }
        }
        Core::Let(_, _, v, body) => {
            scan_calls(v, f);
            scan_calls(body, f);
        }
        Core::Join { body, rest, .. } => {
            scan_calls(body, f);
            scan_calls(rest, f);
        }
        Core::Jump { args, .. } => {
            for a in args {
                scan_calls(a, f);
            }
        }
        Core::Dup(_, _, body) | Core::Drop(_, _, body) => scan_calls(body, f),
        Core::Release(rel) => { let body = &rel.body; scan_calls(body, f) },
        Core::LazyInit(_, t) => scan_calls(t, f),
        Core::BoxInit(_, v, _) => scan_calls(v, f),
        Core::RefSet(_, v, _) => scan_calls(v, f),
        Core::BoxGet(v, _) | Core::BoxClear(v, _) => scan_calls(v, f),
        Core::If(c, t, fe) => {
            scan_calls(c, f);
            scan_calls(&t.body, f);
            scan_calls(&fe.body, f);
        }
        Core::Case { scrut, alts } => {
            scan_calls(scrut, f);
            for a in alts {
                scan_calls(&a.body, f);
            }
        }
        Core::Quote { holes, .. } => {
            for h in holes {
                scan_calls(h, f);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                scan_calls(h, f);
            }
        }
    }
}

/// Count memo and demand nodes (the recheck pins the residual's memo
/// sharing: supercompilation section 4).
fn memo_count(e: &Core) -> usize {
    let mut n = 0;
    scan_memo(e, &mut n);
    n
}

#[crate::grows_stack]
fn scan_memo(e: &Core, n: &mut usize) {
    match e {
        Core::LazyAlloc | Core::BoxAlloc => *n += 1,
        Core::LazyInit(_, t)
        | Core::BoxInit(_, t, _)
        | Core::RefSet(_, t, _)
        | Core::BoxGet(t, _)
        | Core::BoxClear(t, _)
        | Core::Demand(t, _) => {
            *n += 1;
            scan_memo(t, n);
        }
        Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
        | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_)
        | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::SyntaxLit(..) | Core::StrLit(_)
        | Core::Var(_) => {}
        Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } => scan_memo(d, n),
        Core::Dup(_, _, body) | Core::Drop(_, _, body) => scan_memo(body, n),
        Core::Release(rel) => { let body = &rel.body; scan_memo(body, n) },
        Core::Reuse { args, .. } => {
            for a in args {
                scan_memo(a, n);
            }
        }
        Core::InstDict(_, args, _) | Core::Lam { env: args, .. } => {
            for a in args {
                scan_memo(a, n);
            }
        }
        Core::App(_, args) => {
            for a in args {
                scan_memo(a, n);
            }
        }
        Core::Let(_, _, v, body) => {
            scan_memo(v, n);
            scan_memo(body, n);
        }
        Core::Join { body, rest, .. } => {
            scan_memo(body, n);
            scan_memo(rest, n);
        }
        Core::Jump { args, .. } => {
            for a in args {
                scan_memo(a, n);
            }
        }
        Core::If(c, t, fe) => {
            scan_memo(c, n);
            scan_memo(&t.body, n);
            scan_memo(&fe.body, n);
        }
        Core::Case { scrut, alts } => {
            scan_memo(scrut, n);
            for a in alts {
                scan_memo(&a.body, n);
            }
        }
        Core::Quote { holes, .. } => {
            for h in holes {
                scan_memo(h, n);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                scan_memo(h, n);
            }
        }
    }
}

/// Every residual decision point keeps the attribute chapter's
/// all-or-nothing rule (attribute annotations specification section 2.1).
fn weights_ok(e: &Core) -> bool {
    let mut ok = true;
    #[crate::grows_stack]
    fn go(e: &Core, ok: &mut bool) {
        match e {
            Core::Reuse { args, .. } => {
                for a in args {
                    go(a, ok);
                }
            }
            Core::If(c, t, fe) => {
                if t.weight.is_some() != fe.weight.is_some() {
                    *ok = false;
                }
                go(c, ok);
                go(&t.body, ok);
                go(&fe.body, ok);
            }
            Core::Case { scrut, alts } => {
                let any = alts.iter().any(|a| a.weight.is_some());
                let all = alts.iter().all(|a| a.weight.is_some());
                if any && !all {
                    *ok = false;
                }
                go(scrut, ok);
                for a in alts {
                    go(&a.body, ok);
                }
            }
            Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
            | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::SyntaxLit(..)
            | Core::StrLit(_) | Core::Var(_) => {}
            Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) | Core::BoxGet(d, _) | Core::BoxClear(d, _) => {
                go(d, ok)
            }
            Core::BoxInit(_, v, _) => go(v, ok),
            Core::Dup(_, _, body) | Core::Drop(_, _, body) => go(body, ok),
            Core::Release(rel) => { let body = &rel.body; go(body, ok) },
            Core::RefSet(_, v, _) => go(v, ok),
            Core::InstDict(_, args, _) | Core::Lam { env: args, .. } => {
                for a in args {
                    go(a, ok);
                }
            }
            Core::App(_, args) => {
                for a in args {
                    go(a, ok);
                }
            }
            Core::Let(_, _, v, body) => {
                go(v, ok);
                go(body, ok);
            }
            Core::Join { body, rest, .. } => {
                go(body, ok);
                go(rest, ok);
            }
            Core::Jump { args, .. } => {
                for a in args {
                    go(a, ok);
                }
            }
            Core::LazyInit(_, t) => go(t, ok),
            Core::Quote { holes, .. } => {
                for h in holes {
                    go(h, ok);
                }
            }
            Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    go(h, ok);
                }
            }
        }
    }
    go(e, &mut ok);
    ok
}

/// Scope well-formedness of a residual body (every local bound).
fn scope_ok(e: &Core, nparams: usize) -> bool {
    let mut bound: std::collections::HashSet<LocalId> = (0..nparams).map(LocalId).collect();
    #[crate::grows_stack]
    fn go(e: &Core, bound: &mut std::collections::HashSet<LocalId>) -> bool {
        match e {
            Core::Var(l) => bound.contains(l),
            Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
            | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::SyntaxLit(..)
            | Core::StrLit(_) => true,
            Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) | Core::BoxGet(d, _) | Core::BoxClear(d, _) => {
                go(d, bound)
            }
            Core::BoxInit(l, v, _) => {
                bound.insert(*l);
                let ok = go(v, bound);
                bound.remove(l);
                ok
            }
            Core::Dup(l, _, body) | Core::Drop(l, _, body) => bound.contains(l) && go(body, bound),
            Core::Release(rel) => {
                let crate::core::CoreRelease { block, moved, rest, token, body  } = &**rel;
                if !(bound.contains(block) && moved.iter().chain(rest).all(|(l, _)| bound.contains(l))) {
                    return false;
                }
                if let Some(t) = token {
                    bound.insert(*t);
                    let ok = go(body, bound);
                    bound.remove(t);
                    ok
                } else {
                    go(body, bound)
                }
            }
            Core::Reuse { token, args, .. } => bound.contains(token) && args.iter().all(|a| go(a, bound)),
            Core::RefSet(l, v, _) => bound.contains(l) && go(v, bound),
            Core::InstDict(_, args, _) | Core::Lam { env: args, .. } => {
                args.iter().all(|a| go(a, bound))
            }
            Core::App(_, args) => {
                args.iter().all(|a| go(a, bound))
            }
            Core::Let(l, _, v, body) => {
                if !go(v, bound) {
                    return false;
                }
                bound.insert(*l);
                let ok = go(body, bound);
                bound.remove(l);
                ok
            }
            // A join's parameters are bound in its body and not in its
            // continuation, and every jump argument is a use in scope.
            Core::Join { params, body, rest, .. } => {
                let mut added: Vec<LocalId> = Vec::new();
                for (l, _) in params {
                    bound.insert(*l);
                    added.push(*l);
                }
                let ok = go(body, bound);
                for l in added {
                    bound.remove(&l);
                }
                ok && go(rest, bound)
            }
            Core::Jump { args, .. } => args.iter().all(|a| go(a, bound)),
            Core::LazyInit(l, t) => {
                bound.insert(*l);
                let ok = go(t, bound);
                bound.remove(l);
                ok
            }
            Core::If(c, t, fe) => go(c, bound) && go(&t.body, bound) && go(&fe.body, bound),
            Core::Case { scrut, alts } => {
                if !go(scrut, bound) {
                    return false;
                }
                for a in alts {
                    let mut added: Vec<LocalId> = Vec::new();
                    match &a.pat {
                        CPat::Var(l, _) => {
                            bound.insert(*l);
                            added.push(*l);
                        }
                        CPat::Con { fields, .. } => {
                            for l in fields {
                                bound.insert(*l);
                                added.push(*l);
                            }
                        }
                        CPat::Wild => {}
                    }
                    let ok = go(&a.body, bound);
                    for l in added {
                        bound.remove(&l);
                    }
                    if !ok {
                        return false;
                    }
                }
                true
            }
            Core::Quote { holes, .. } => {
                holes.iter().all(|h| go(h, bound))
            }
            Core::DeclsQuote { holes, .. } => {
                holes.iter().all(|h| go(h, bound))
            }
        }
    }
    go(e, &mut bound)
}

/// Build the purity map: effect honesty gives each unit's own flag, and
/// the closure over calls covers indirect effects. The mutating `Bytes`
/// primitives and the fault path are impure regardless.
fn build_purity(program: &Program) -> HashMap<String, bool> {
    let mut pure = HashMap::new();
    for f in &program.fns {
        let own = if let Some(op) = f.prim {
            prim_is_pure(op)
        } else if f.ctor.is_some() {
            true
        } else {
            f.meta.pure && !body_impure(&f.body)
        };
        pure.insert(f.id.to_string(), own);
    }
    loop {
        let mut changed = false;
        for f in &program.fns {
            if !pure.get(f.id.as_str()).copied().unwrap_or(false) {
                continue;
            }
            let mut impure = false;
            scan_calls(&f.body, &mut |g: &GlobalId| {
                if !pure.get(g.as_str()).copied().unwrap_or(false) {
                    impure = true;
                }
            });
            if impure {
                pure.insert(f.id.to_string(), false);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    pure
}

fn body_impure(e: &Core) -> bool {
    let mut bad = false;
    #[crate::grows_stack]
    fn go(e: &Core, bad: &mut bool) {
        if *bad {
            return;
        }
        match e {
            Core::Fault | Core::EvAllocEntry | Core::Bubble => *bad = true,
            Core::Zero(_) => {}
            // A real foreign call is opaque and effectful by contract
            // (foreign function interface specification section 4).
            Core::Foreign(_) => *bad = true,
            // Reads and writes observe one mutable location. Treat them
            // as opaque to prevent motion or duplication across a write.
            Core::RefSet(..) => *bad = true,
            Core::Proj(_, pf) if pf.mutable => *bad = true,
            Core::Ctor(id, _) if id.symbol() == MUTABLE_CELL => *bad = true,
            Core::Reuse { .. } => {}
            Core::Prim(op) => {
                if !prim_is_pure(*op) {
                    *bad = true;
                }
            }
            Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
            | Core::Ctor(..) | Core::SpliceVal(_) | Core::LazyAlloc | Core::BoxAlloc
            | Core::SyntaxLit(..) | Core::StrLit(_) | Core::Var(_) => {}
            Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) | Core::BoxGet(d, _) | Core::BoxClear(d, _) => {
                go(d, bad)
            }
            Core::BoxInit(_, v, _) => go(v, bad),
            Core::Dup(_, _, body) | Core::Drop(_, _, body) => go(body, bad),
            Core::Release(rel) => { let body = &rel.body; go(body, bad) },
            Core::InstDict(_, args, _) | Core::Lam { env: args, .. } => {
                for a in args {
                    go(a, bad);
                }
            }
            Core::App(_, args) => {
                for a in args {
                    go(a, bad);
                }
            }
            Core::Let(_, _, v, body) => {
                go(v, bad);
                go(body, bad);
            }
            Core::Join { body, rest, .. } => {
                go(body, bad);
                go(rest, bad);
            }
            Core::Jump { args, .. } => {
                for a in args {
                    go(a, bad);
                }
            }
            Core::LazyInit(_, t) => go(t, bad),
            Core::If(c, t, fe) => {
                go(c, bad);
                go(&t.body, bad);
                go(&fe.body, bad);
            }
            Core::Case { scrut, alts } => {
                go(scrut, bad);
                for a in alts {
                    go(&a.body, bad);
                }
            }
            Core::Quote { holes, .. } => {
                for h in holes {
                    go(h, bad);
                }
            }
            Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    go(h, bad);
                }
            }
        }
    }
    go(e, &mut bad);
    bad
}

#[derive(Clone, Copy)]
struct DefTable<'a> {
    fns: &'a [FnDef],
    index: &'a HashMap<String, usize>,
}

impl<'a> DefTable<'a> {
    #[crate::grows_stack]
    fn get(self, name: &str) -> Option<&'a FnDef> {
        self.index.get(name).and_then(|&i| self.fns.get(i))
    }
}

/// A callback argument is usable in a fused or rewritten position when it
/// is an honest pure function and allocates no memo cells (modules and
/// compilation specification section 5; supercompilation section 3).
#[crate::grows_stack]
fn pure_value(
    v: &Core,
    cx: &OptCx,
    defs: DefTable<'_>,
    caller: &FnDef,
) -> Result<(), String> {
    match v {
        Core::Global(g, _) => {
            if !cx.pure.get(g.as_str()).copied().unwrap_or(false) {
                return Err("effect barrier: the callback performs effects".to_string());
            }
            if let Some(f) = defs.get(&g.symbol()) {
                if has_alloc(&f.body) {
                    return Err("allocation barrier: the callback allocates a memo cell".to_string());
                }
            }
            Ok(())
        }
        Core::Lam { fn_id, env, .. } => {
            if !cx.pure.get(fn_id.as_str()).copied().unwrap_or(false) {
                return Err("effect barrier: the callback performs effects".to_string());
            }
            if let Some(f) = defs.get(&fn_id.symbol()) {
                if has_alloc(&f.body) {
                    return Err("allocation barrier: the callback allocates a memo cell".to_string());
                }
            }
            for a in env {
                pure_value(a, cx, defs, caller)?;
            }
            Ok(())
        }
        Core::Var(l) => {
            if caller.meta.pure_arrows.iter().any(|i| *i == l.0) {
                Ok(())
            } else {
                Err("effect barrier: the callback's purity is unknown (an effectful argument would change effect order)".to_string())
            }
        }
        _ => Err("effect barrier: the callback is not a known pure function".to_string()),
    }
}

/// A hole bound to one of these cannot observe, duplicate or drop an
/// effect: the value is a leaf with no evaluation order of its own.
fn is_atomic_core(v: &Core) -> bool {
    matches!(
        v,
        Core::Var(_)
            | Core::Int(_)
            | Core::Wide(_)
            | Core::ConstBig { .. }
            | Core::ConstBytes(_)
            | Core::ConstString { .. }
            | Core::ConstSym(_)
            | Core::Bool(_)
            | Core::Unit
            | Core::Global(..)
            | Core::Ctor(..)
            | Core::Prim(_)
            | Core::Foreign(_)
            | Core::StrLit(_)
            | Core::SyntaxLit(..)
            | Core::Bubble
    )
}

/// Split a producer pipeline into its stages and base producer
/// (`prodMap`/`prodTake` are the prelude's step-form producer library).
/// Each stage keeps its head (name and class vector) beside its argument.
fn split_chain(e: &Core) -> (Vec<ChainStage>, Core) {
    let mut stages: Vec<ChainStage> = Vec::new();
    let mut cur = e.clone();
    loop {
        let stage = match &cur {
            Core::App(h, args) if args.len() == 2 => match &**h {
                Core::Global(g, v) if is_unit(g, "data/producer.prod-map") => {
                    Some(ChainStage { map: true, arg: args[0].clone(), head: g.clone(), classes: v.clone() })
                }
                Core::Global(g, v) if is_unit(g, "data/producer.prod-take-step") => {
                    Some(ChainStage { map: false, arg: args[0].clone(), head: g.clone(), classes: v.clone() })
                }
                _ => None,
            },
            _ => None,
        };
        let Some(stage) = stage else { break };
        cur = match &cur {
            Core::App(_, args) => args[1].clone(),
            _ => unreachable!("a stage is an application"),
        };
        stages.push(stage);
    }
    (stages, cur)
}

/// One stage of a producer pipeline (see [`split_chain`]).
struct ChainStage {
    map: bool,
    arg: Core,
    head: GlobalId,
    classes: Vec<Class>,
}

/// Whether a unit is the library definition `identity`, in any
/// representation copy.
fn is_unit(g: &GlobalId, identity: &str) -> bool {
    crate::repr::base_unit(&g.symbol()) == identity
}

/// The class at `i` of a producer library unit's vector: `prod-map` and
/// `prod-fold` quantify `s a b`, `prod-take` quantifies `s a`.
fn stage_class(v: &[Class], i: usize) -> Class {
    v.get(i).copied().unwrap_or(Class::Raw)
}

#[derive(Clone, Debug)]
struct ActiveGuard {
    cond_fn: String,
    args: Vec<Core>,
    sense: bool,
}

/// The transformation set of supercompilation section 2 and the weight
/// reconciliation of attribute annotations section 2.4, driven over one
/// residual unit with the profile's fuel and whistle bounds.
struct Driver<'a> {
    projection: Option<&'a mut crate::production_provenance::ProductionSourceProjection>,
    cx: &'a OptCx,
    // A driver only reads this table. Borrow the current definitions so
    // optimizing each unit does not deep-clone every other function body.
    defs: DefTable<'a>,
    /// `size_of` of every body in `defs`, kept in step with it, so an
    /// unfolding decision does not walk the callee's whole body per call.
    def_sizes: &'a HashMap<String, usize>,
    instances: &'a [InstanceDef],
    imported_units: &'a std::collections::BTreeMap<String, ImportedUnitAbi>,
    imported_dictionaries: &'a std::collections::BTreeMap<String, ImportedDictionaryAbi>,
    rules: &'a [(&'a RewriteRule, std::collections::HashSet<LocalId>)],
    rule_tree: &'a crate::discr_tree::DiscrTree,
    rule_interner: &'a mut crate::meta_eval::TwoTierInterner,
    active_guards: Vec<ActiveGuard>,
    let_aliases: HashMap<LocalId, Core>,
    caller: &'a FnDef,
    stack: Vec<String>,
    sites: Vec<OptSite>,
    fused: Vec<String>,
    new_fns: Vec<FnDef>,
    fuse_counter: usize,
    fresh: usize,
    changed: bool,
    fuel_left: u32,
    fuel_reported: bool,
    residual_limit: usize,
}

impl<'a> Driver<'a> {
    fn site(&mut self, kind: &str, stop: Option<String>) {
        self.sites.push(OptSite {
            fn_id: self.caller.id.to_string(),
            kind: kind.to_string(),
            stop,
        });
    }

    /// Fuse producer/consumer pipelines over the `Done`/`Skip`/`Yield`
    /// step form into a single state machine (modules and compilation
    /// specification section 6: no intermediate allocation, the
    /// observation model preserved).
    fn fuse(&mut self, e: &Core) -> Option<Core> {
        let (is_fold, head, head_classes, args) = match e {
            Core::App(h, args) => match &**h {
                Core::Global(g, v) if is_unit(g, "data/producer.prod-fold") && args.len() == 3 => {
                    (true, g.clone(), v.clone(), args.clone())
                }
                Core::Global(g, v) if is_unit(g, "data/producer.prod-map") && args.len() == 2 => {
                    (false, g.clone(), v.clone(), args.clone())
                }
                _ => return None,
            },
            _ => return None,
        };
        let (stages, base) = split_chain(if is_fold { &args[2] } else { &args[1] });
        let maps: Vec<Core> = stages.iter().filter(|s| s.map).map(|s| s.arg.clone()).collect();
        if maps.len() < 2 && !(is_fold && maps.len() == 1) {
            return None;
        }
        if self.fuel_left == 0 {
            self.note_fuel();
            return None;
        }
        // Barriers: composition over the pull-based step form runs each
        // callback at the same point of the same element's processing as
        // the unfused pipeline, so effects keep their order; what fusion
        // must not move is memo and demand structure (supercompilation
        // section 3). An eager pipeline's pure-justification rule is the
        // one that refuses effectful callbacks (modules section 5).
        // A map-headed chain's own callback (`args[0]`) is the outermost
        // stage: it is a callback like every other and passes the same
        // barrier.
        let callbacks: Vec<&Core> = {
            let mut v = vec![if is_fold { &args[1] } else { &args[0] }];
            v.extend(maps.iter());
            v
        };
        for c in callbacks {
            let blocked = match c {
                Core::Global(g, _) => self
                    .defs
                    .get(&g.symbol())
                    .map(|f| has_alloc(&f.body))
                    .unwrap_or(false),
                Core::Lam { fn_id, env, .. } => {
                    self.defs
                        .get(&fn_id.symbol())
                        .map(|f| has_alloc(&f.body))
                        .unwrap_or(false)
                        || env.iter().any(has_alloc)
                }
                other => has_alloc(other),
            };
            if blocked {
                self.site(
                    "fusion",
                    Some("allocation barrier: the callback allocates a memo cell, which fusion would reorder relative to its demand".to_string()),
                );
                return None;
            }
        }
        // Composed callback: `\acc x -> k acc (m1 (m2 ... (mn x)))` for a
        // fold, `\x -> m0 (m1 (... (mn x)))` for a map, where `m0` is the
        // map head's own callback. Env slot 0 is `k` or `m0`; inner stage i
        // is slot i + 1.
        let mut env: Vec<Core> = vec![if is_fold { args[1].clone() } else { args[0].clone() }];
        env.extend(maps.iter().cloned());
        let nmaps = maps.len();
        let gid = GlobalId::from_interned(format!("$fuse.{}", self.fuse_counter).into());
        self.fuse_counter += 1;
        let (params, body) = if is_fold {
            let acc = LocalId(nmaps + 1);
            let x = LocalId(nmaps + 2);
            // k is env slot 0; map i is slot i + 1.
            let mut inner = Core::Var(x);
            for i in (1..=nmaps).rev() {
                inner = Core::App(Box::new(Core::Var(LocalId(i))), vec![inner]);
            }
            let body = Core::App(Box::new(Core::Var(LocalId(0))), vec![Core::Var(acc), inner]);
            let params: Vec<String> = std::iter::once("k".to_string())
                .chain((1..=nmaps).map(|i| format!("m{i}")))
                .chain(["acc".to_string(), "x".to_string()])
                .collect();
            (params, body)
        } else {
            let x = LocalId(nmaps + 1);
            let mut inner = Core::Var(x);
            for i in (0..=nmaps).rev() {
                inner = Core::App(Box::new(Core::Var(LocalId(i))), vec![inner]);
            }
            let params: Vec<String> = (0..=nmaps)
                .map(|i| format!("m{i}"))
                .chain(["x".to_string()])
                .collect();
            (params, inner)
        };
        // The composed unit's classes: the closures are `Obj`, the
        // element is the base producer's (`a` of the innermost stage),
        // and a fold's accumulator is the fold's `b`. It is built inside
        // the caller, so it shares the caller's type parameters.
        let innermost = stages.last().map(|s| s.classes.clone()).unwrap_or_default();
        let state0 = stage_class(&innermost, 0);
        let elem = stage_class(&innermost, 1);
        let out = stage_class(&head_classes, 2);
        let mut param_classes = vec![Class::Obj; env.len()];
        if is_fold {
            param_classes.push(out);
        }
        param_classes.push(elem);
        let nparams = params.len();
        let body = renumber_core(&body, nparams);
        if let Some(projection) = self.projection.as_deref_mut() {
            projection.generated(&gid, nparams);
            for (slot, expression) in env.iter().enumerate() {
                projection.meet_capture(&gid, LocalId(slot), &self.caller.id, expression);
            }
            fn callback_parameter(callback: &Core, own: usize) -> Option<(&GlobalId, LocalId)> {
                match callback {
                    Core::Global(unit, _) => Some((unit, LocalId(own))),
                    Core::Lam { fn_id, env, .. } => Some((fn_id, LocalId(env.len() + own))),
                    _ => None,
                }
            }
            if is_fold {
                if let Some((unit, local)) = callback_parameter(&env[0], 0) {
                    projection.copy_local(unit, local, &gid, LocalId(env.len()));
                }
            }
            if let Some(callback) = env.last() {
                let own = if is_fold && nmaps == 0 { 1 } else { 0 };
                if let Some((unit, local)) = callback_parameter(callback, own) {
                    projection.copy_local(unit, local, &gid, LocalId(nparams - 1));
                }
            }
        }
        self.new_fns.push(FnDef {
            id: gid.clone(),
            params,
            body,
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta { pure: true, ..FnMeta::default() },
            repr: UnitRepr {
                tparams: self.caller.repr.tparams,
                params: param_classes,
                fields: Vec::new(),
                data: None,
                result: None,
                dictionary_values: Vec::new(),
                ..Default::default()
            },
        });
        // Rebuild the producer: the map stages collapse into the composed
        // callback, the take stages keep their order over the base, now
        // over the base's element (each take wraps the state in `TakeSt`).
        let mut producer = base;
        let mut state = state0;
        for stage in stages.iter().rev() {
            if stage.map {
                continue;
            }
            producer = Core::App(
                Box::new(Core::Global(stage.head.clone(), vec![state, elem])),
                vec![stage.arg.clone(), producer],
            );
            state = Class::Obj;
        }
        self.changed = true;
        self.fuel_left -= 1;
        self.fused.push(format!(
            "{}: fused {} map stage(s) into the {} state machine (Done/Skip/Yield); eliminated the intermediate step allocation",
            self.caller.id.symbol(),
            nmaps,
            if is_fold { "fold loop" } else { "map" }
        ));
        self.site("fusion", None);
        let lam = Core::Lam { fn_id: gid, env: env.into(), classes: crate::repr::identity(self.caller.repr.tparams).into() };
        let head = Core::Global(head, vec![state, elem, out]);
        Some(if is_fold {
            Core::App(Box::new(head), vec![args[0].clone(), lam, producer])
        } else {
            Core::App(Box::new(head), vec![lam, producer])
        })
    }

    /// Dead alternatives in the default alternatives of a decision (the
    /// branch that decided the scrutinee's negation): dropping an
    /// impossible alternative is conditioning on its negation, and the
    /// surviving weights are NOT rescaled (attribute annotations
    /// specification section 2.4).
    fn dead_alts(&mut self, e: &mut Core) {
        let mut syn: HashMap<LocalId, LocalId> = HashMap::new();
        self.dead_alts_in(e, &mut syn);
    }

    #[crate::grows_stack]
    fn dead_alts_in(&mut self, e: &mut Core, syn: &mut HashMap<LocalId, LocalId>) {
        match e {
            Core::Let(l, _, v, _) => {
                if let Core::Var(src) = &**v {
                    let root = syn.get(src).copied().unwrap_or(*src);
                    syn.insert(*l, root);
                }
            }
            Core::Case { scrut, alts } => {
                if let Core::Var(v) = &**scrut {
                    let root = syn.get(v).copied().unwrap_or(*v);
                    // The default alternatives share one nested decision
                    // on the scrutinee; the explicit alternatives are the
                    // constructors the default excludes.
                    let mut shared: Vec<usize> = Vec::new();
                    let mut neg: Vec<usize> = Vec::new();
                    for (i, a) in alts.iter().enumerate() {
                        if contains_case_on(&a.body, syn, root) {
                            shared.push(i);
                        } else if let CPat::Con { tag, .. } = &a.pat {
                            neg.push(*tag);
                        }
                    }
                    if !shared.is_empty() && !neg.is_empty() {
                        for i in shared {
                            drop_dead(&mut alts[i].body, root, syn, &neg, self);
                        }
                    }
                }
            }
            _ => {}
        }
        let mut kids = child_slots(e);
        for k in kids.iter_mut() {
            self.dead_alts_in(k, syn);
        }
        let _ = &mut kids;
    }

    /// Decision merging: two decisions on the same scrutinee merge into
    /// one, reconciling the weight spaces by the rescale formula and a
    /// greatest-common-divisor reduction (attribute annotations
    /// specification section 2.4). The pattern compiler expands a default
    /// alternative into one alternative per uncovered constructor, all
    /// sharing the default's body and weight: those are the alternatives
    /// the merged decision absorbs.
    fn merge_cases(&mut self, e: &mut Core) {
        let mut syn: HashMap<LocalId, LocalId> = HashMap::new();
        self.merge_cases_in(e, &mut syn);
    }

    #[crate::grows_stack]
    fn merge_cases_in(&mut self, e: &mut Core, syn: &mut HashMap<LocalId, LocalId>) {
        if let Core::Let(l, _, v, _) = e {
            if let Core::Var(src) = &**v {
                let root = syn.get(src).copied().unwrap_or(*src);
                syn.insert(*l, root);
            }
        }
        if let Some(merged) = try_merge_case(e, syn) {
            *e = merged;
            self.changed = true;
            self.site("case-merge", None);
        }
        let mut kids = child_slots(e);
        for k in kids.iter_mut() {
            self.merge_cases_in(k, syn);
        }
        let _ = &mut kids;
    }

    /// Decision-of-decision independence: a decision on a value produced
    /// by another decision is pushed inward; every duplicated decision
    /// keeps its original weights.
    #[crate::grows_stack]
    fn push_cases(&mut self, e: &mut Core) {
        if let Core::Case { scrut, alts } = e {
            if let Core::If(c, t, fe) = &**scrut {
                let then_case = Core::Case {
                    scrut: Box::new((*t.body).clone()),
                    alts: alts.clone(),
                };
                let else_raw = Core::Case {
                    scrut: Box::new((*fe.body).clone()),
                    alts: alts.clone(),
                };
                let empty_holes = std::collections::HashSet::new();
                let empty_binds = HashMap::new();
                let mut next = self.fresh;
                let else_case = instantiate(&else_raw, &empty_holes, &empty_binds, &mut next, &[]);
                self.fresh = next;
                let new = Core::If(
                    c.clone(),
                    CBranch(Box::new(crate::core::CBranchInner { weight: t.weight, body: Box::new(then_case) })),
                    CBranch(Box::new(crate::core::CBranchInner { weight: fe.weight, body: Box::new(else_case) })),
                );
                *e = new;
                self.changed = true;
                self.site("case-push", None);
            }
        }
        let mut kids = child_slots(e);
        for k in kids.iter_mut() {
            self.push_cases(k);
        }
        let _ = &mut kids;
    }

    fn resolve_alias<'b>(mut e: &'b Core, aliases: &'b HashMap<LocalId, Core>) -> &'b Core {
        for _ in 0..8 {
            if let Core::Var(l) = e {
                if let Some(rhs) = aliases.get(l) {
                    e = rhs;
                    continue;
                }
            }
            break;
        }
        e
    }

    #[crate::grows_stack]
    fn decompose_guard(
        cond: &Core,
        aliases: &HashMap<LocalId, Core>,
        out: &mut Vec<ActiveGuard>,
    ) {
        let c = Self::resolve_alias(cond, aliases);
        match c {
            Core::App(h, args) => match &**h {
                Core::Global(g, _) if g.as_str() == "data/bool.not" && args.len() == 1 => {
                    let mut inner = Vec::new();
                    Self::decompose_guard(&args[0], aliases, &mut inner);
                    for mut g in inner {
                        g.sense = !g.sense;
                        out.push(g);
                    }
                }
                Core::Global(g, _) if g.as_str().ends_with(".&&") && args.len() == 2 => {
                    Self::decompose_guard(&args[0], aliases, out);
                    Self::decompose_guard(&args[1], aliases, out);
                }
                Core::Global(g, _) if g.as_str().ends_with(".==") && args.len() == 2 => {
                    let lhs = Self::resolve_alias(&args[0], aliases);
                    let rhs = Self::resolve_alias(&args[1], aliases);
                    if let Core::Bool(b) = rhs {
                        let mut inner = Vec::new();
                        Self::decompose_guard(lhs, aliases, &mut inner);
                        for mut ig in inner {
                            if !*b {
                                ig.sense = !ig.sense;
                            }
                            out.push(ig);
                        }
                    } else if let Core::Bool(b) = lhs {
                        let mut inner = Vec::new();
                        Self::decompose_guard(rhs, aliases, &mut inner);
                        for mut ig in inner {
                            if !*b {
                                ig.sense = !ig.sense;
                            }
                            out.push(ig);
                        }
                    }
                    out.push(ActiveGuard {
                        cond_fn: g.to_string(),
                        args: args
                            .iter()
                            .map(|a| Self::resolve_alias(a, aliases).clone())
                            .collect(),
                        sense: true,
                    });
                }
                Core::Global(g, _) => {
                    out.push(ActiveGuard {
                        cond_fn: g.to_string(),
                        args: args
                            .iter()
                            .map(|a| Self::resolve_alias(a, aliases).clone())
                            .collect(),
                        sense: true,
                    });
                }
                Core::Prim(op) => {
                    if let PrimOp::Cmp { op: CmpOp::Eq, .. } = op {
                        if args.len() == 2 {
                            let lhs = Self::resolve_alias(&args[0], aliases);
                            let rhs = Self::resolve_alias(&args[1], aliases);
                            if let Core::Bool(b) = rhs {
                                let mut inner = Vec::new();
                                Self::decompose_guard(lhs, aliases, &mut inner);
                                for mut ig in inner {
                                    if !*b {
                                        ig.sense = !ig.sense;
                                    }
                                    out.push(ig);
                                }
                            }
                        }
                    }
                    out.push(ActiveGuard {
                        cond_fn: format!("prim:{op:?}"),
                        args: args
                            .iter()
                            .map(|a| Self::resolve_alias(a, aliases).clone())
                            .collect(),
                        sense: true,
                    });
                }
                _ => {}
            },
            Core::Global(g, _) => {
                out.push(ActiveGuard {
                    cond_fn: g.to_string(),
                    args: Vec::new(),
                    sense: true,
                });
            }
            _ => {}
        }
    }

    /// One driving pass over a term: rewrite rules and fusion see the
    /// pipeline as written (before its children are driven), then the
    /// children, then the local managed transformations.
    #[crate::grows_stack]
    fn drive(&mut self, e: &mut Core) {
        if self.try_rules(e) {
            let mut kids = child_slots(e);
            for k in kids.iter_mut() {
                self.drive(k);
            }
            return;
        }
        if let Some(fused) = self.fuse(e) {
            *e = fused;
            self.drive(e);
            return;
        }
        if let Core::Let(lid, _, rhs, body) = e {
            self.drive(rhs);
            let prev = self.let_aliases.insert(*lid, (**rhs).clone());
            self.drive(body);
            if let Some(old) = prev {
                self.let_aliases.insert(*lid, old);
            } else {
                self.let_aliases.remove(lid);
            }
            self.node(e);
            return;
        }
        if let Core::If(cond, then_br, else_br) = e {
            let mut guards = Vec::new();
            Self::decompose_guard(cond, &self.let_aliases, &mut guards);
            self.drive(cond);
            let saved_guards = self.active_guards.len();
            self.active_guards.extend(guards.iter().cloned());
            self.drive(&mut then_br.body);
            self.active_guards.truncate(saved_guards);
            for mut g in guards {
                g.sense = !g.sense;
                self.active_guards.push(g);
            }
            self.drive(&mut else_br.body);
            self.active_guards.truncate(saved_guards);
            self.node(e);
            return;
        }
        if let Core::Case { scrut, alts } = e {
            let mut guards = Vec::new();
            Self::decompose_guard(scrut, &self.let_aliases, &mut guards);
            self.drive(scrut);
            let saved_guards = self.active_guards.len();
            for alt in alts.iter_mut() {
                if let CPat::Con { tag, fields, .. } = &alt.pat {
                    if fields.is_empty() && !guards.is_empty() && (*tag == 0 || *tag == 1) {
                        for mut g in guards.clone() {
                            if *tag == 0 {
                                g.sense = !g.sense;
                            }
                            self.active_guards.push(g);
                        }
                    }
                }
                self.drive(&mut alt.body);
                self.active_guards.truncate(saved_guards);
            }
            self.node(e);
            return;
        }
        let mut kids = child_slots(e);
        for k in kids.iter_mut() {
            self.drive(k);
        }
        drop(kids);
        self.node(e);
    }

    /// Note fuel exhaustion once per residual unit.
    fn note_fuel(&mut self) {
        if !self.fuel_reported {
            self.fuel_reported = true;
            self.site("unfold", Some("fuel-exhausted".to_string()));
        }
    }

    /// Rewrite-rule application at one node (modules and compilation
    /// specification section 5): a rule fires where its pattern matches
    /// and its barriers hold; the template's weights replace the target's
    /// entirely (attribute annotations specification section 2.4).
    fn try_rules(&mut self, e: &mut Core) -> bool {
        let rules = self.rules;
        if rules.is_empty() {
            return false;
        }
        let empty_holes = std::collections::HashSet::new();
        let qkeys = crate::discr_tree::flatten_core(e, &empty_holes, self.rule_interner);
        let candidates = self.rule_tree.query(&qkeys);
        for cand_id in candidates {
            let Some(&(rule, ref holes)) = rules.get(cand_id as usize) else {
                continue;
            };
            let mut binds: HashMap<LocalId, Core> = HashMap::new();
            let mut cb: Vec<Option<Class>> = Vec::new();
            if !match_pat(&rule.pattern, holes, e, &mut binds, &mut cb) {
                continue;
            }
            if self.fuel_left == 0 {
                self.note_fuel();
                return false;
            }
            // A `using` binder the pattern does not bind comes from the
            // firing unit's capability parameters of that class.
            let mut outside: Option<String> = None;
            for (hole, class) in &rule.dict_holes {
                if binds.contains_key(hole) {
                    continue;
                }
                match self.caller.meta.dicts.iter().find(|(_, c)| c == class) {
                    Some((i, _)) => {
                        binds.insert(*hole, Core::Var(LocalId(*i)));
                    }
                    None => {
                        outside = Some(format!(
                            "capability scope: the rule applies only where a `{class}` capability is valid"
                        ));
                        break;
                    }
                }
            }
            if let Some(stop) = outside {
                self.site(&format!("rewrite:{}", rule.name), Some(stop));
                continue;
            }
            if let Err(stop) = self.rule_barriers(rule, &binds) {
                self.site(&format!("rewrite:{}", rule.name), Some(stop));
                continue;
            }
            let mut next = self.fresh;
            // The template's rule-parameter classes take the classes the
            // pattern met; a parameter the pattern does not mention has no
            // word in the residual's space and stays uncounted.
            let cv: Vec<Class> = cb.iter().map(|c| c.unwrap_or(Class::Raw)).collect();
            let inst = instantiate(&rule.template, holes, &binds, &mut next, &cv);
            self.fresh = next.max(self.fresh);
            *e = inst;
            self.changed = true;
            self.fuel_left -= 1;
            self.site(&format!("rewrite:{}", rule.name), None);
            return true;
        }
        false
    }

    #[crate::grows_stack]
    fn node(&mut self, e: &mut Core) {
        // Constant folding of total primitives on known arguments.
        if let Core::App(h, args) = e {
            if let Core::Prim(op) = &**h {
                let ctors = FoldCtors {
                    none: self.cx.ctors.none.clone(),
                    some: self.cx.ctors.some.clone(),
                };
                if let Some(v) = fold_prim(op.resolve_widths(self.cx.usize_bits), args, &ctors) {
                    if !self.spend_fuel() {
                        return;
                    }
                    *e = v;
                    self.changed = true;
                    self.site("const-fold", None);
                    return;
                }
            }
        }
        // Case of a known constructor (its weights are discarded: the
        // decision point is eliminated).
        if let Core::Case { scrut, alts } = e {
            let (tag, fields) = ctor_shape(&**scrut, self.defs);
            if let Some(tag) = tag {
                let mut pick: Option<usize> = None;
                let mut fallback: Option<usize> = None;
                for (i, a) in alts.iter().enumerate() {
                    match &a.pat {
                        CPat::Con { tag: t, .. } if *t == tag => pick = Some(i),
                        CPat::Var(..) | CPat::Wild => fallback = Some(i),
                        _ => {}
                    }
                }
                if let Some(i) = pick.or(fallback) {
                    if !self.spend_fuel() {
                        return;
                    }
                    // The chosen alternative is read in place: cloning it whole
                    // and then cloning its body again copied the residual three
                    // times (alternative, body, and the field values it names).
                    let out = {
                        let alt = &alts[i];
                        let mut out = (*alt.body).clone();
                        match &alt.pat {
                            CPat::Con { fields: fs, classes, .. } => {
                                for (slot, f) in fs.iter().enumerate() {
                                    if let Some(val) = fields.get(slot) {
                                        let c = classes.get(slot).copied().unwrap_or(Class::Raw);
                                        out = Core::Let(*f, c, Box::new(val.clone()), Box::new(out));
                                    }
                                }
                            }
                            CPat::Var(l, c) => {
                                out = Core::Let(*l, *c, Box::new((**scrut).clone()), Box::new(out));
                            }
                            CPat::Wild => {}
                        }
                        out
                    };
                    *e = out;
                    self.changed = true;
                    self.site("case-fold", None);
                    return;
                }
            }
        }
        // Dictionary and effect-static specialization: a call through a
        // statically known dictionary becomes a direct call.
        if let Core::App(h, args) = e {
            if let Core::DictProj(d, idx, site, _) = &**h {
                if let Core::InstDict(id, subs, iv) = &**d {
                    if let Some(inst_def) = self.caller_program_instance(id) {
                        if let Some(mid) = inst_def.methods.get(*idx) {
                            let want = self
                                .defs
                                .get(&mid.symbol())
                                .map(|f| f.params.len())
                                .or_else(|| {
                                    self.imported_dictionaries
                                        .get(id.as_str())
                                        .and_then(|d| d.methods.get(*idx))
                                        .map(|(_, arity)| *arity)
                                })
                                .or_else(|| self.imported_units.get(mid.as_str()).map(|u| u.params.len()));
                            let strict_values = self
                                .imported_dictionaries
                                .get(id.as_str())
                                .map_or_else(
                                    || {
                                        inst_def.methods.iter().any(|method| {
                                            self.defs.get(&method.symbol()).is_some_and(|f| {
                                                f.arity()
                                                    == inst_def.subdict_count
                                                        + f.repr.dictionary_values.len()
                                            })
                                        })
                                    },
                                    |dict| {
                                        dict.methods
                                            .iter()
                                            .zip(&dict.values)
                                            .any(|((_, arity), vals)| *arity == dict.context_arity + vals.len())
                                    },
                                );
                            if !strict_values && want == Some(subs.len() + args.len()) && self.spend_fuel() {
                                let mut new_args = subs.to_vec();
                                new_args.extend(args.iter().cloned());
                                // The method unit's vector: the instance's,
                                // then the method's own parameters'.
                                let mut mv = iv.to_vec();
                                if let Some(s) = site {
                                    mv.extend(s.own.iter().copied());
                                }
                                *e = Core::App(Box::new(Core::Global(mid.clone(), mv)), new_args);
                                self.changed = true;
                                self.site("dictionary-specialize", None);
                                return;
                            }
                        }
                    }
                }
            }
        }
        // Known-application unfolding, bounded by fuel and the whistle.
        if let Core::App(h, args) = e {
            if let Core::Global(g, v) = &**h {
                if let Some(new) = self.try_unfold(g, v, args) {
                    *e = new;
                    return;
                }
            }
        }
    }

    /// One unit of driving fuel, or a noted exhaustion.
    fn spend_fuel(&mut self) -> bool {
        if self.fuel_left == 0 {
            self.note_fuel();
            return false;
        }
        self.fuel_left -= 1;
        true
    }

    fn caller_program_instance(&self, id: &GlobalId) -> Option<InstanceDef> {
        self.instances
            .iter()
            .find(|i| i.id.symbol() == id.symbol())
            .cloned()
    }

    #[crate::grows_stack]
    fn expr_effects(
        v: &Core,
        cx: &OptCx,
        caller: &FnDef,
        aliases: &HashMap<LocalId, Core>,
    ) -> Option<std::collections::BTreeSet<String>> {
        let mut out = std::collections::BTreeSet::new();
        let resolved = Self::resolve_alias(v, aliases);
        match resolved {
            Core::Int(_)
            | Core::Wide(_)
            | Core::ConstBig { .. }
            | Core::ConstBytes(_)
            | Core::ConstString { .. }
            | Core::ConstSym(_)
            | Core::Bool(_)
            | Core::Unit
            | Core::Ctor(..) => Some(out),
            Core::Var(l) => {
                if caller.meta.pure_arrows.iter().any(|i| *i == l.0) || caller.meta.pure {
                    Some(out)
                } else {
                    None
                }
            }
            Core::Global(g, _) => {
                if cx.pure.get(g.as_str()).copied() == Some(true) {
                    Some(out)
                } else {
                    cx.fn_effects.get(g.as_str()).cloned()
                }
            }
            Core::Lam { fn_id, env, .. } => {
                if cx.pure.get(fn_id.as_str()).copied() == Some(true) {
                    // pure closure body; still check captured env
                } else if let Some(effs) = cx.fn_effects.get(fn_id.as_str()) {
                    out.extend(effs.iter().cloned());
                } else {
                    return None;
                }
                for a in env {
                    out.extend(Self::expr_effects(a, cx, caller, aliases)?);
                }
                Some(out)
            }
            Core::App(h, args) => {
                match &**h {
                    Core::Global(g, _) => {
                        if cx.pure.get(g.as_str()).copied() != Some(true) {
                            let effs = cx.fn_effects.get(g.as_str())?;
                            out.extend(effs.iter().cloned());
                        }
                    }
                    Core::Ctor(..) => {}
                    Core::Prim(op) => {
                        if !prim_is_pure(*op) {
                            out.insert(format!("prim:{op:?}"));
                        }
                    }
                    _ => return None,
                }
                for a in args {
                    out.extend(Self::expr_effects(a, cx, caller, aliases)?);
                }
                Some(out)
            }
            Core::Proj(inner, _) | Core::Demand(inner, _) => {
                Self::expr_effects(inner, cx, caller, aliases)
            }
            _ => None,
        }
    }

    #[crate::grows_stack]
    fn check_cond(&self, cond: &RequireCond, binds: &HashMap<LocalId, Core>) -> Result<(), String> {
        match cond {
            RequireCond::Always => Ok(()),
            RequireCond::All(cs) => {
                for c in cs {
                    self.check_cond(c, binds)?;
                }
                Ok(())
            }
            RequireCond::Never => {
                Err("applicability condition: the `require` clause is false here".to_string())
            }
            RequireCond::Unknown => Err(
                "applicability condition: the `require` clause is not statically decidable here"
                    .to_string(),
            ),
            RequireCond::CapabilityInScope { hole, class } => {
                let v = binds
                    .get(hole)
                    .ok_or_else(|| "capability scope: the capability is not in scope".to_string())?;
                match v {
                    Core::Var(l)
                        if self
                            .caller
                            .meta
                            .dicts
                            .iter()
                            .any(|(i, c)| *i == l.0 && c == class) =>
                    {
                        Ok(())
                    }
                    _ => Err(format!(
                        "capability scope: the rule applies only where a `{class}` capability is valid"
                    )),
                }
            }
            RequireCond::GuardDominated {
                cond_fn,
                arg_holes,
                sense,
            } => {
                // The guard must be the same qualified function applied to the
                // same arguments. An argument the rule does not bind to a hole
                // cannot be compared here, so it refuses the firing.
                let ok = self.active_guards.iter().any(|ag| {
                    ag.sense == *sense
                        && ag.cond_fn == *cond_fn
                        && ag.args.len() == arg_holes.len()
                        && arg_holes.iter().zip(&ag.args).all(|(opt_hole, guard_arg)| {
                            let Some(bound_val) = opt_hole.and_then(|h| binds.get(&h)) else {
                                return false;
                            };
                            core_eq(
                                Self::resolve_alias(guard_arg, &self.let_aliases),
                                Self::resolve_alias(bound_val, &self.let_aliases),
                            )
                        })
                });
                if !ok {
                    return Err(format!(
                        "guard condition: `{cond_fn}` ({sense}) does not dominate this call site with matching argument"
                    ));
                }
                Ok(())
            }
            RequireCond::RefinementCmp { op, lhs, rhs } => {
                let value = |o: &CondOperand| match o {
                    CondOperand::Int(k) => Some(*k),
                    CondOperand::Hole(h) => match binds
                        .get(h)
                        .map(|v| Self::resolve_alias(v, &self.let_aliases))
                    {
                        Some(Core::Int(k)) => Some(i128::from(*k)),
                        _ => None,
                    },
                };
                let (Some(a), Some(b)) = (value(lhs), value(rhs)) else {
                    return Err(
                        "refinement condition: its operands are not integer literals at this match site"
                            .to_string(),
                    );
                };
                // A `Core::Int` literal of an unsigned type may carry a
                // wrapped (negative) payload, so only literals on which the
                // signed and unsigned readings agree are compared.
                if a < 0 || b < 0 {
                    return Err(
                        "refinement condition: negative literals are not decided at the match site"
                            .to_string(),
                    );
                }
                let holds = match op {
                    CmpOp::Eq => a == b,
                    CmpOp::Ne => a != b,
                    CmpOp::Lt => a < b,
                    CmpOp::Le => a <= b,
                    CmpOp::Gt => a > b,
                    CmpOp::Ge => a >= b,
                };
                if holds {
                    Ok(())
                } else {
                    Err(format!(
                        "refinement condition: `{a} {} {b}` is false at this match site",
                        op.name()
                    ))
                }
            }
            RequireCond::EffectDisjoint { holes } => {
                let mut eff_sets: Vec<std::collections::BTreeSet<String>> =
                    Vec::with_capacity(holes.len());
                for h in holes {
                    if let Some(v) = binds.get(h) {
                        let effs = Self::expr_effects(v, self.cx, &self.caller, &self.let_aliases)
                            .ok_or_else(|| {
                                "effect barrier: rewrite argument has unknown effects".to_string()
                            })?;
                        eff_sets.push(effs);
                    }
                }
                for i in 0..eff_sets.len() {
                    for j in (i + 1)..eff_sets.len() {
                        if !eff_sets[i].is_disjoint(&eff_sets[j]) {
                            return Err(format!(
                                "effect barrier: rewrite holes share overlapping effects ({:?} vs {:?})",
                                eff_sets[i], eff_sets[j]
                            ));
                        }
                    }
                }
                Ok(())
            }
        }
    }

    /// The barriers of supercompilation section 3 for one rule firing.
    fn rule_barriers(&self, rule: &RewriteRule, binds: &HashMap<LocalId, Core>) -> Result<(), String> {
        for (hole, class) in &rule.dict_holes {
            let v = binds.get(hole).ok_or_else(|| {
                "capability scope: the capability is not in scope".to_string()
            })?;
            match v {
                Core::Var(l)
                    if self.caller.meta.dicts.iter().any(|(i, c)| *i == l.0 && c == class) => {}
                _ => {
                    return Err(format!(
                        "capability scope: the rule applies only where a `{class}` capability is valid"
                    ))
                }
            }
        }
        self.check_cond(&rule.cond, binds)?;
        for hole in &rule.pure_holes {
            if let Some(v) = binds.get(hole) {
                pure_value(v, self.cx, self.defs, &self.caller)?;
            }
        }
        // A lemma proved over values does not license deleting, duplicating
        // or reordering an effectful subterm: a hole bound to a non-atomic
        // expression must be effect-free at the match site (the module and
        // compilation specification section 5 barrier on `RewriteRule`).
        for hole in &rule.holes {
            let Some(v) = binds.get(hole) else { continue };
            if is_atomic_core(v) {
                continue;
            }
            match Self::expr_effects(v, self.cx, &self.caller, &self.let_aliases) {
                Some(effs) if effs.is_empty() => {}
                _ => {
                    return Err(format!(
                        "effect barrier: rewrite hole `{}` is bound to a non-atomic, non-pure subexpression",
                        hole.0
                    ))
                }
            }
        }
        Ok(())
    }

    /// Unfold a saturated call of `g` at instantiation vector `v`: the
    /// callee's body is copied into the caller's parameter space.
    #[crate::grows_stack]
    fn try_unfold(&mut self, g: &GlobalId, v: &[Class], args: &[Core]) -> Option<Core> {
        if self.cx.opaque.contains(g.as_str()) {
            self.site("unfold", Some("opaque boundary: a replaceable dispatch boundary residualizes".to_string()));
            return None;
        }
        // The definition table belongs to the caller of this driver.
        // Copy its reference out so updating driver state does not require
        // cloning the callee and its entire Core body before unfolding.
        let definitions = self.defs;
        let f = definitions.get(&g.symbol())?;
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body || args.len() != f.params.len() {
            return None;
        }
        // `#[inline(never)]` (attribute annotations specification section
        // 5): the function must not be inlined, by driving either.
        if f.hints.inline == Some(InlineHint::Never) {
            self.site("unfold", Some("inline(never): the callee is never unfolded".to_string()));
            return None;
        }
        // Do not even copy a previously optimized callee that exceeds
        // this caller's entire residual allowance. Otherwise expansion
        // can multiply across units before the round-level whistle runs.
        if self.def_sizes.get(g.as_str()).copied().unwrap_or_else(|| size_of(&f.body)) > self.residual_limit {
            self.site("unfold", Some("whistle: the callee exceeds the residual measure bound".to_string()));
            return None;
        }
        // The caller is already active. Keep its constructor-tail recursion
        // residual without allocating an initial stack entry for every unit.
        if self.caller.id.symbol() == g.symbol() || self.stack.iter().any(|s| s == &g.symbol()) {
            self.site("unfold", Some("whistle: a repeated configuration folds to a residual call".to_string()));
            return None;
        }
        if self.fuel_left == 0 {
            self.note_fuel();
            return None;
        }
        // Linear values are never duplicated or dropped; a configuration
        // that would require either generalizes instead.
        let mut binds: HashMap<LocalId, Core> = HashMap::new();
        for (i, arg) in args.iter().enumerate() {
            let l = LocalId(i);
            let (min, max) = use_range(&f.body, l);
            let arg_is_linear = matches!(arg, Core::Var(v)
                if self.caller.meta.linear.iter().any(|(j, _)| *j == v.0));
            let param_is_linear = self.caller_callee_linear(&f, i);
            if arg_is_linear || param_is_linear {
                if min != 1 || max != 1 {
                    self.site(
                        "unfold",
                        Some("linear value: generalizing instead of duplicating or dropping a %1/%aff value".to_string()),
                    );
                    return None;
                }
                binds.insert(l, arg.clone());
                continue;
            }
            let atom = matches!(
                arg,
                Core::Var(_) | Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_)
                    | Core::Unit | Core::Global(..) | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_)
            );
            if atom {
                binds.insert(l, arg.clone());
            } else {
                // Let-sharing keeps the strict argument order of the
                // original call (effect order is a barrier of its own).
                let fresh_v = LocalId(self.fresh);
                self.fresh += 1;
                binds.insert(l, Core::Var(fresh_v));
                // Enclose after building the body (below).
                binds.insert(LocalId(0x8000_0000 + i), Core::Var(fresh_v));
                binds.insert(LocalId(0x4000_0000 + i), arg.clone());
            }
        }
        let holes: std::collections::HashSet<LocalId> = (0..args.len()).map(LocalId).collect();
        let mut next = self.fresh;
        let mut copied = self.projection.as_ref().map(|_| HashMap::new());
        let mut body = instantiate_projected(&f.body, &holes, &binds, &mut next, v, copied.as_mut());
        if let (Some(projection), Some(copied)) = (self.projection.as_deref_mut(), copied.as_ref()) {
            projection.copy_locals(g, &self.caller.id, copied);
        }
        self.fresh = next;
        for i in (0..args.len()).rev() {
            let fresh_v = LocalId(0x8000_0000 + i);
            let arg = LocalId(0x4000_0000 + i);
            if let (Some(Core::Var(x)), Some(a)) = (binds.get(&fresh_v), binds.get(&arg)) {
                let c = f.repr.params.get(i).copied().unwrap_or(Class::Raw).subst(v);
                body = Core::Let(*x, c, Box::new(a.clone()), Box::new(body));
                if let Some(projection) = self.projection.as_deref_mut() {
                    projection.copy_local(g, LocalId(i), &self.caller.id, *x);
                }
            }
        }
        self.fuel_left -= 1;
        self.changed = true;
        self.stack.push(g.to_string());
        self.node(&mut body);
        self.stack.pop();
        self.site("unfold", None);
        Some(body)
    }

    fn caller_callee_linear(&self, f: &FnDef, i: usize) -> bool {
        f.meta.linear.iter().any(|(j, _)| *j == i)
    }
}

/// Dead-alternative pruning inside `e`: the nested decision on `v` drops
/// the alternatives the enclosing decision excluded (`impossible`),
/// conditioning on their negation without rescaling the survivors.
#[crate::grows_stack]
fn drop_dead(
    e: &mut Core,
    v: LocalId,
    syn: &mut HashMap<LocalId, LocalId>,
    impossible: &[usize],
    drv: &mut Driver,
) {
    match e {
        Core::Let(l, _, src, _) => {
            if let Core::Var(s) = &**src {
                let root = syn.get(s).copied().unwrap_or(*s);
                syn.insert(*l, root);
            }
        }
        Core::Case { scrut, alts } => {
            if let Core::Var(sv) = &**scrut {
                let root = syn.get(sv).copied().unwrap_or(*sv);
                if root == v {
                    let before = alts.len();
                    alts.retain(|a| match &a.pat {
                        CPat::Con { tag, .. } => !impossible.contains(tag),
                        _ => true,
                    });
                    if alts.len() != before {
                        drv.changed = true;
                        drv.site("dead-alternative", None);
                    }
                }
            }
        }
        _ => {}
    }
    let mut kids = child_slots(e);
    for k in kids.iter_mut() {
        drop_dead(k, v, syn, impossible, drv);
    }
    let _ = &mut kids;
}

/// Mutable views of a term's child positions (for bottom-up rewrites).
pub(crate) fn child_slots(e: &mut Core) -> Vec<&mut Core> {
    let mut out: Vec<&mut Core> = Vec::new();
    match e {
        Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
        | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::SyntaxLit(..)
        | Core::StrLit(_) | Core::Var(_) => {}
        Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) | Core::BoxGet(d, _) | Core::BoxClear(d, _) => {
            out.push(&mut **d)
        }
        Core::BoxInit(_, v, _) => out.push(&mut **v),
        Core::Dup(_, _, body) | Core::Drop(_, _, body) => out.push(&mut **body),
        Core::Release(rel) => out.push(&mut *rel.body),
        Core::Reuse { args, .. } => out.extend(args.iter_mut()),
        Core::RefSet(_, v, _) => out.push(&mut **v),
        Core::InstDict(_, args, _) | Core::Lam { env: args, .. } => {
            for a in args {
                out.push(a);
            }
        }
        Core::App(_, args) => {
            for a in args {
                out.push(a);
            }
        }
        Core::Let(_, _, v, body) => {
            out.push(&mut **v);
            out.push(&mut **body);
        }
        Core::Join { body, rest, .. } => {
            out.push(&mut **body);
            out.push(&mut **rest);
        }
        Core::Jump { args, .. } => {
            for a in args {
                out.push(a);
            }
        }
        Core::LazyInit(_, t) => out.push(&mut **t),
        Core::If(c, t, fe) => {
            out.push(&mut **c);
            out.push(&mut *t.body);
            out.push(&mut *fe.body);
        }
        Core::Case { scrut, alts } => {
            out.push(&mut **scrut);
            for a in alts {
                out.push(&mut *a.body);
            }
        }
        Core::Quote { holes, .. } => {
            for h in holes {
                out.push(h);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                out.push(h);
            }
        }
    }
    out
}

/// Resolve every parameter class in `e` (binders, pattern fields,
/// instantiation vectors, method sites) against `cv`.
#[crate::grows_stack]
pub fn subst_classes(e: &mut Core, cv: &[Class]) {
    let sub = |cs: &mut [Class]| {
        for c in cs.iter_mut() {
            *c = c.subst(cv);
        }
    };
    match e {
        Core::Global(_, v) | Core::Ctor(_, v) => sub(v),
        Core::InstDict(_, _, v) | Core::Lam { classes: v, .. } => sub(v),
        Core::DictProj(_, _, site, c) => {
            if let Some(s) = site {
                sub(&mut s.own);
            }
            *c = c.subst(cv);
        }
        Core::Proj(_, f) => {
            f.class = f.class.subst(cv);
            sub(&mut f.before);
        }
        Core::ClosureEnv { class: c, .. } | Core::Demand(_, c) | Core::BoxGet(_, c) | Core::BoxClear(_, c) | Core::BoxInit(_, _, c) | Core::RefSet(_, _, c) => *c = c.subst(cv),
        Core::Dup(_, c, _) | Core::Drop(_, c, _) => *c = c.subst(cv),
        Core::Let(_, c, _, _) => *c = c.subst(cv),
        Core::Prim(PrimOp::Par { op, classes }) => {
            for c in classes.iter_mut().take(op.class_count()) {
                *c = c.subst(cv);
            }
        }
        Core::Prim(PrimOp::Ev { op, class }) if op.uses_class() => *class = class.subst(cv),
        Core::Prim(PrimOp::ViewProxyNew { carrier_class } | PrimOp::ViewProxyCarrier { carrier_class }) => {
            *carrier_class = carrier_class.subst(cv);
        }
        Core::Prim(PrimOp::HeapPromoteIn { class }) => {
            *class = class.subst(cv);
        }
        Core::Zero(c) => *c = c.subst(cv),
        Core::Case { alts, .. } => {
            for a in alts.iter_mut() {
                match &mut a.pat {
                    CPat::Var(_, c) => *c = c.subst(cv),
                    CPat::Con { classes, .. } => sub(classes),
                    CPat::Wild => {}
                }
            }
        }
        Core::Quote { body: Some(b), .. } => subst_classes(b, cv),
        // `child_slots` leaves a spine's head out.
        Core::App(f, _) => subst_classes(f, cv),
        _ => {}
    }
    for k in child_slots(e) {
        subst_classes(k, cv);
    }
}

/// Every representation class written in `e`, at exactly the sites
/// [`subst_classes`] rewrites: the read-only twin, so a check over the
/// classes a body uses cannot miss a site the collector substitutes.
#[crate::grows_stack]
pub fn for_each_class(e: &Core, f: &mut impl FnMut(Class)) {
    let all = |cs: &[Class], f: &mut dyn FnMut(Class)| cs.iter().for_each(|c| f(*c));
    match e {
        Core::Global(_, v) | Core::Ctor(_, v) => all(v, f),
        Core::InstDict(_, _, v) | Core::Lam { classes: v, .. } => all(v, f),
        Core::DictProj(_, _, site, c) => {
            if let Some(s) = site {
                all(&s.own, f);
            }
            f(*c);
        }
        Core::Proj(_, p) => {
            f(p.class);
            all(&p.before, f);
        }
        Core::ClosureEnv { class: c, .. } | Core::Demand(_, c) | Core::BoxGet(_, c) | Core::BoxClear(_, c) | Core::BoxInit(_, _, c) | Core::RefSet(_, _, c) => f(*c),
        Core::Dup(_, c, _) | Core::Drop(_, c, _) => f(*c),
        Core::Let(_, c, _, _) => f(*c),
        // Joins are made after the collector runs, so their classes are
        // concrete and `subst_classes` has nothing to rewrite; a reader
        // still sees them.
        Core::Join { params, .. } => params.iter().for_each(|(_, c)| f(*c)),
        Core::Prim(PrimOp::Par { op, classes }) => all(&classes[..op.class_count().min(classes.len())], f),
        Core::Prim(PrimOp::HeapPromoteIn { class }) => f(*class),
        Core::Case { alts, .. } => {
            for a in alts {
                match &a.pat {
                    CPat::Var(_, c) => f(*c),
                    CPat::Con { classes, .. } => all(classes, f),
                    CPat::Wild => {}
                }
            }
        }
        Core::Quote { body: Some(b), .. } => for_each_class(b, f),
        Core::App(h, _) => for_each_class(h, f),
        _ => {}
    }
    for k in child_slots_imm(e) {
        for_each_class(k, f);
    }
}

impl PrimOp {
    /// Whether the operation's signature mentions a wide scalar anywhere,
    /// including generic cell/slot payloads and `Option` results (`design/wide-scalars.md`).
    pub fn touches_wide(self) -> bool {
        if let PrimOp::MVar { classes, .. } | PrimOp::RwLock { classes, .. } | PrimOp::Channel { classes, .. } = self {
            return classes[0] == Class::Wide;
        }
        if let PrimOp::Slots { op, classes } = self {
            return op != crate::slots::SlotOp::FoldNat && classes[0] == Class::Wide;
        }
        if let PrimOp::Managed { op, classes } = self {
            return op.params().iter().enumerate().any(|(i, _)| classes.get(i) == Some(&Class::Wide));
        }
        if let PrimOp::Heap { op, classes } = self {
            return op.params().iter().enumerate().any(|(i, _)| classes.get(i) == Some(&Class::Wide));
        }
        prim_touches_wide(self)
    }
}

/// The constructor a scrutinee applies, if it is a known one.
fn ctor_shape(e: &Core, defs: DefTable<'_>) -> (Option<usize>, Vec<Core>) {
    match e {
        Core::Ctor(g, _) => {
            let tag = defs.get(&g.symbol()).and_then(|f| f.ctor).map(|(t, _)| t);
            (tag, Vec::new())
        }
        Core::App(h, args) => match &**h {
            Core::Ctor(g, _) => {
                let tag = defs.get(&g.symbol()).and_then(|f| f.ctor).map(|(t, _)| t);
                (tag, args.clone())
            }
            _ => (None, Vec::new()),
        },
        _ => (None, Vec::new()),
    }
}

/// Alpha-equivalence of two terms: the pattern compiler clones a default
/// alternative's body once per uncovered constructor, renaming its local
/// binders.
pub(crate) fn alpha_eq(a: &Core, b: &Core) -> bool {
    #[crate::grows_stack]
    fn go(a: &Core, b: &Core, map: &mut HashMap<LocalId, LocalId>) -> bool {
        match (a, b) {
            (Core::Var(x), Core::Var(y)) => match map.get(x) {
                Some(q) => q == y,
                None => x == y,
            },
            (Core::Int(x), Core::Int(y)) => x == y,
            (Core::Wide(x), Core::Wide(y)) => x == y,
            (
                Core::ConstBig { nat: n1, digits: d1 },
                Core::ConstBig { nat: n2, digits: d2 },
            ) => n1 == n2 && d1 == d2,
            (Core::Bool(x), Core::Bool(y)) => x == y,
        (Core::Zero(x), Core::Zero(y)) => x == y,
            (Core::Unit, Core::Unit) | (Core::Fault, Core::Fault) | (Core::EvAllocEntry, Core::EvAllocEntry) | (Core::Bubble, Core::Bubble) | (Core::LazyAlloc, Core::LazyAlloc) => true,
            (Core::Global(x, v1), Core::Global(y, v2)) | (Core::Ctor(x, v1), Core::Ctor(y, v2)) => x == y && v1 == v2,
            (Core::Prim(x), Core::Prim(y)) => x == y,
            (Core::Foreign(x), Core::Foreign(y)) => x == y,
            (Core::DictProj(d1, i1, s1, c1), Core::DictProj(d2, i2, s2, c2)) => {
                i1 == i2 && s1 == s2 && c1 == c2 && go(d1, d2, map)
            }
            (Core::ClosureIs { closure: d1, fn_id: f1, env_len: n1, check_env_len: k1 }, Core::ClosureIs { closure: d2, fn_id: f2, env_len: n2, check_env_len: k2 }) => {
                f1 == f2 && n1 == n2 && k1 == k2 && go(d1, d2, map)
            }
            (Core::ClosureEnv { closure: d1, index: i1, class: c1, borrowed: b1 }, Core::ClosureEnv { closure: d2, index: i2, class: c2, borrowed: b2 }) => {
                i1 == i2 && c1 == c2 && b1 == b2 && go(d1, d2, map)
            }
            (Core::Proj(d1, i1), Core::Proj(d2, i2)) => i1 == i2 && go(d1, d2, map),
            (Core::InstDict(g1, a1, v1), Core::InstDict(g2, a2, v2)) => {
                g1 == g2 && v1 == v2 && a1.len() == a2.len() && a1.iter().zip(a2).all(|(x, y)| go(x, y, map))
            }
            (Core::App(f1, a1), Core::App(f2, a2)) => {
                a1.len() == a2.len()
                    && go(f1, f2, map)
                    && a1.iter().zip(a2).all(|(x, y)| go(x, y, map))
            }
            (Core::Lam { fn_id: g1, env: e1, classes: c1 }, Core::Lam { fn_id: g2, env: e2, classes: c2 }) => {
                g1 == g2 && c1 == c2 && e1.len() == e2.len() && e1.iter().zip(e2).all(|(x, y)| go(x, y, map))
            }
            (Core::Let(l1, c1, v1, b1), Core::Let(l2, c2, v2, b2)) => {
                if c1 != c2 {
                    return false;
                }
                if !go(v1, v2, map) {
                    return false;
                }
                map.insert(*l1, *l2);
                let ok = go(b1, b2, map);
                map.remove(l1);
                ok
            }
            (Core::LazyInit(l1, t1), Core::LazyInit(l2, t2)) => {
                map.insert(*l1, *l2);
                let ok = go(t1, t2, map);
                map.remove(l1);
                ok
            }
            (Core::If(c1, t1, f1), Core::If(c2, t2, f2)) => {
                t1.weight == t2.weight
                    && f1.weight == f2.weight
                    && go(c1, c2, map)
                    && go(&t1.body, &t2.body, map)
                    && go(&f1.body, &f2.body, map)
            }
            (Core::Case { scrut: s1, alts: a1 }, Core::Case { scrut: s2, alts: a2 }) => {
                if !go(s1, s2, map) || a1.len() != a2.len() {
                    return false;
                }
                for (x, y) in a1.iter().zip(a2) {
                    if x.weight != y.weight {
                        return false;
                    }
                    let mut bound: Vec<LocalId> = Vec::new();
                    let ok = match (&x.pat, &y.pat) {
                        (CPat::Wild, CPat::Wild) => true,
                        (CPat::Var(p, c1), CPat::Var(q, c2)) if c1 == c2 => {
                            map.insert(*p, *q);
                            bound.push(*p);
                            true
                        }
                        (CPat::Con { tag: t1, fields: f1, classes: k1 }, CPat::Con { tag: t2, fields: f2, classes: k2 })
                            if t1 == t2 && f1.len() == f2.len() && k1 == k2 =>
                        {
                            for (p, q) in f1.iter().zip(f2) {
                                map.insert(*p, *q);
                                bound.push(*p);
                            }
                            true
                        }
                        _ => false,
                    };
                    let ok = ok && go(&x.body, &y.body, map);
                    for p in bound {
                        map.remove(&p);
                    }
                    if !ok {
                        return false;
                    }
                }
                true
            }
            (Core::StrLit(s1), Core::StrLit(s2)) => s1 == s2,
            (Core::SyntaxLit(t1, s1), Core::SyntaxLit(t2, s2)) => s1 == s2 && format!("{t1:?}") == format!("{t2:?}"),
            _ => false,
        }
    }
    go(a, b, &mut HashMap::new())
}

/// The nested decision an outer alternative's body holds on the same
/// scrutinee, through the compiler's synonym `let`s only: a default
/// alternative is `let y = x in case y of ...` up to renaming.
fn shared_inner_case<'a>(
    body: &'a Core,
    syn: &HashMap<LocalId, LocalId>,
    root: LocalId,
) -> Option<(LocalId, &'a Vec<CAlt<Core>>)> {
    let (sub, case): (LocalId, &Core) = match body {
        Core::Let(l, _, src, rest) => match &**src {
            Core::Var(s) if syn.get(s).copied().unwrap_or(*s) == root => (*l, &**rest),
            _ => return None,
        },
        _ => (LocalId(usize::MAX), body),
    };
    match case {
        Core::Case { scrut: s2, alts: inner } => {
            let w = match &**s2 {
                Core::Var(w) => *w,
                _ => return None,
            };
            let resolved = syn.get(&w).copied().unwrap_or(w);
            if w == sub || resolved == root {
                Some((sub, inner))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Does the term contain a decision on the scrutinee's root synonym?
fn contains_case_on(e: &Core, syn: &HashMap<LocalId, LocalId>, root: LocalId) -> bool {
    let mut syn = syn.clone();
    let mut found = false;
    #[crate::grows_stack]
    fn go(e: &Core, syn: &mut HashMap<LocalId, LocalId>, root: LocalId, found: &mut bool) {
        if *found {
            return;
        }
        match e {
            Core::Let(l, _, src, _) => {
                if let Core::Var(s) = &**src {
                    let r = syn.get(s).copied().unwrap_or(*s);
                    syn.insert(*l, r);
                }
            }
            Core::Case { scrut, .. } => {
                if let Core::Var(sv) = &**scrut {
                    if syn.get(sv).copied().unwrap_or(*sv) == root {
                        *found = true;
                        return;
                    }
                }
            }
            _ => {}
        }
        each_child(e, &mut |k| go(k, syn, root, found));
    }
    go(e, &mut syn, root, &mut found);
    found
}

/// Merge a decision with the nested decision its default alternatives
/// share (attribute annotations specification section 2.4): for each
/// outer alternative of weight `w_i` the merged weight is `w_i * S` (S
/// the sum of the inner weights), for each inner alternative of weight
/// `u_j` under the outer default `w_d` it is `w_d * u_j`, and the merged
/// set is divided by its greatest common divisor. A partially annotated
/// decision merges with no weights at all.
fn try_merge_case(e: &Core, syn: &HashMap<LocalId, LocalId>) -> Option<Core> {
    let (scrut, alts) = match e {
        Core::Case { scrut, alts } => (scrut, alts),
        _ => return None,
    };
    let v = match &**scrut {
        Core::Var(v) => *v,
        _ => return None,
    };
    let root = syn.get(&v).copied().unwrap_or(v);
    // The shared nested decision: every alternative whose body is the
    // same case on the scrutinee is a default alternative.
    let mut default_idx: Vec<usize> = Vec::new();
    let mut shared: Option<(LocalId, &Vec<CAlt<Core>>)> = None;
    for (i, a) in alts.iter().enumerate() {
        if let Some(inner) = shared_inner_case(&a.body, syn, root) {
            match &shared {
                None => shared = Some(inner),
                Some((_sub, alts2)) => {
                    let same = alts2.len() == inner.1.len()
                        && alts2.iter().zip(inner.1).all(|(x, y)| {
                            x.weight == y.weight
                                && pat_eq(&x.pat, &y.pat)
                                && alpha_eq(&x.body, &y.body)
                        });
                    if !same {
                        return None;
                    }
                }
            }
            default_idx.push(i);
        }
    }
    let (sub, inner) = shared?;
    if default_idx.is_empty() || default_idx.len() == alts.len() {
        return None;
    }
    // A wildcard default stands for constructors it does not name, so the
    // tag bookkeeping below cannot account for it.
    if default_idx.iter().any(|i| !matches!(alts[*i].pat, CPat::Con { .. })) {
        return None;
    }
    // The inner decision must cover the default alternatives'
    // constructors (first-match semantics would change otherwise). Its
    // own alternatives outside that set are impossible under the default
    // and are conditioned away without rescaling (section 2.4's
    // dead-alternative rule).
    let mut inner_tags: Vec<usize> = Vec::new();
    for a in inner.iter() {
        match &a.pat {
            CPat::Con { tag, .. } => {
                if inner_tags.contains(tag) {
                    return None;
                }
                inner_tags.push(*tag);
            }
            _ => return None,
        }
    }
    let mut default_tags: Vec<usize> = Vec::new();
    let mut other_tags: Vec<usize> = Vec::new();
    for (i, a) in alts.iter().enumerate() {
        if let CPat::Con { tag, .. } = &a.pat {
            if default_idx.contains(&i) {
                default_tags.push(*tag);
            } else {
                other_tags.push(*tag);
            }
        }
    }
    default_tags.sort();
    if !default_tags.iter().all(|t| inner_tags.contains(t)) {
        return None;
    }
    let kept: Vec<usize> = (0..inner.len())
        .filter(|j| match &inner[*j].pat {
            CPat::Con { tag, .. } => default_tags.contains(tag),
            _ => false,
        })
        .collect();
    // Weights: all-or-nothing on both decisions, and the default
    // alternatives must agree on their weight.
    let w_d = alts[default_idx[0]].weight;
    if default_idx.iter().any(|i| alts[*i].weight != w_d) {
        return None;
    }
    let outer_w: Vec<Option<u32>> = alts.iter().map(|a| a.weight).collect();
    let inner_w: Vec<Option<u32>> = kept.iter().map(|j| inner[*j].weight).collect();
    let outer_all = outer_w.iter().all(|w| w.is_some()) && outer_w.iter().any(|w| w.is_some());
    let inner_all = inner_w.iter().all(|w| w.is_some()) && inner_w.iter().any(|w| w.is_some());
    let mut merged_w: Vec<Option<u32>> = Vec::new();
    if outer_all && inner_all {
        let s: u128 = inner_w.iter().map(|w| w.unwrap() as u128).sum();
        let wd = w_d.unwrap() as u128;
        let mut vals: Vec<u128> = Vec::new();
        for (i, w) in outer_w.iter().enumerate() {
            if !default_idx.contains(&i) {
                vals.push(w.unwrap() as u128 * s);
            }
        }
        for w in &inner_w {
            vals.push(wd * w.unwrap() as u128);
        }
        let g = vals.iter().copied().reduce(|a, b| gcd(a, b)).unwrap_or(1).max(1);
        merged_w = vals.iter().map(|v| Some((v / g) as u32)).collect();
    }
    // Assemble: the outer alternatives keep their bodies, the inner
    // alternatives arrive from the shared default body.
    let mut out: Vec<CAlt<Core>> = Vec::new();
    let mut wi = 0;
    for (i, a) in alts.iter().enumerate() {
        if default_idx.contains(&i) {
            continue;
        }
        out.push(CAlt {
            pat: a.pat.clone(),
            weight: merged_w.get(wi).copied().flatten(),
            body: a.body.clone(),
        });
        wi += 1;
    }
    for j in kept {
        let a = &inner[j];
        let body = if sub != LocalId(usize::MAX) {
            Box::new(subst_var(&a.body, sub, &Core::Var(v)))
        } else {
            a.body.clone()
        };
        out.push(CAlt {
            pat: a.pat.clone(),
            weight: merged_w.get(wi).copied().flatten(),
            body,
        });
        wi += 1;
    }
    Some(Core::Case { scrut: scrut.clone(), alts: out })
}

#[crate::grows_stack]
fn gcd(a: u128, b: u128) -> u128 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Substitute one local throughout a term.
fn subst_var(e: &Core, from: LocalId, to: &Core) -> Core {
    let mut out = e.clone();
    subst_in_place(&mut out, from, to);
    out
}

#[crate::grows_stack]
fn subst_in_place(e: &mut Core, from: LocalId, to: &Core) {
    for slot in child_slots(e) {
        subst_in_place(slot, from, to);
    }
    if let Core::Var(l) = e {
        if *l == from {
            *e = to.clone();
        }
    }
}

/// The residual program recheck (supercompilation and JIT specification
/// section 4): every candidate passes before it is installed; a failing
/// candidate is discarded and the generic form stays.
fn verify_residual(orig: &FnDef, body: &Core) -> Result<(), String> {
    if !scope_ok(body, orig.params.len()) {
        return Err("recheck failed: an unbound local in the residual".to_string());
    }
    for (i, _) in &orig.meta.linear {
        let before = use_range(&orig.body, LocalId(*i));
        let after = use_range(body, LocalId(*i));
        if before != after {
            return Err(format!(
                "recheck failed: the usage of linear parameter {i} changed ({before:?} to {after:?})"
            ));
        }
    }
    if memo_count(&orig.body) != memo_count(body) {
        return Err("recheck failed: memo/demand sharing changed".to_string());
    }
    if !weights_ok(body) {
        return Err("recheck failed: a decision point lost its all-or-nothing weights".to_string());
    }
    Ok(())
}

/// Specialize a checked program (supercompilation and JIT specification
/// sections 2-5 and 8-9). Returns the residual program and the compiler
/// report; the residual's contract identity is the generic form's.
pub fn optimize(program: &Program, profile: &TargetProfile) -> Result<(Program, OptReport)> {
    optimize_with_projection(program, profile, None)
}

pub(crate) fn optimize_with_projection(program: &Program, profile: &TargetProfile,
    projection: Option<&mut crate::production_provenance::ProductionSourceProjection>) -> Result<(Program, OptReport)> {
    optimize_with_projection_owned(program.clone(), profile, projection)
}

pub(crate) fn optimize_with_projection_owned(mut program: Program, profile: &TargetProfile,
    mut projection: Option<&mut crate::production_provenance::ProductionSourceProjection>) -> Result<(Program, OptReport)> {
    // Public hand-built Core enters without checker provenance. Validate it
    // before driving can erase a malformed, unreferenced constructor.
    let checked_builtin_constructors = crate::codegen::check_builtin_constructors(&program)?;
    crate::simplify::pipeline::prepare(&mut program, projection.as_deref_mut());
    let pure = build_purity(&program);
    let mut def_index: HashMap<String, usize> = HashMap::with_capacity(program.fns.len());
    let mut def_sizes: HashMap<String, usize> = HashMap::with_capacity(program.fns.len());
    for (i, f) in program.fns.iter().enumerate() {
        def_index.insert(f.id.to_string(), i);
        def_sizes.insert(f.id.to_string(), size_of(&f.body));
    }
    let mut ctor_none = None;
    let mut ctor_some = None;
    for f in &program.fns {
        if f.ctor == Some((0, 0)) && f.id.as_str().ends_with(".None") {
            ctor_none = Some(f.id.clone());
        }
        if f.ctor == Some((1, 1)) && f.id.as_str().ends_with(".Some") {
            ctor_some = Some(f.id.clone());
        }
    }
    let cx = OptCx {
        pure,
        ctors: FoldCtors { none: ctor_none, some: ctor_some },
        usize_bits: profile.word_size,
        opaque: std::collections::HashSet::new(),
        fn_effects: program.fn_effects.clone(),
    };
    program.checked_builtin_constructors = Some(checked_builtin_constructors);
    let mut rule_interner = crate::meta_eval::TwoTierInterner::new();
    let mut rules = Vec::with_capacity(program.rewrites.len());
    let rule_tree = {
        let mut b = crate::discr_tree::DiscrTreeBuilder::new();
        for (idx, r) in program.rewrites.iter().enumerate() {
            let holes: std::collections::HashSet<LocalId> = r.holes.iter().copied().collect();
            let keys = crate::discr_tree::flatten_core(&r.pattern, &holes, &mut rule_interner);
            b.insert(&keys, idx as u32);
            rules.push((r, holes));
        }
        b.freeze()
    };
    let mut report = OptReport::default();
    let mut new_fns: Vec<FnDef> = Vec::new();
    let orig_len = program.fns.len();
    for fi in 0..orig_len {
        let (kept, sites, fused, drv_new_fns) = {
            let orig = &program.fns[fi];
            if orig.prim.is_some() || orig.ctor.is_some() {
                continue;
            }
            let base_size = size_of(&orig.body).max(1);
            let residual_limit = base_size.saturating_mul(profile.measure.max(1) as usize);
            let original_projection = projection.as_deref().and_then(|p| p.checkpoint(&orig.id));
            let mut drv = Driver {
                projection: projection.as_deref_mut(),
                cx: &cx,
                defs: DefTable { fns: &program.fns, index: &def_index },
                def_sizes: &def_sizes,
                instances: &program.instances,
                imported_units: &program.imported_units,
                imported_dictionaries: &program.imported_dictionaries,
                rules: &rules,
                rule_tree: &rule_tree,
                rule_interner: &mut rule_interner,
                active_guards: Vec::new(),
                let_aliases: HashMap::new(),
                caller: orig,
                stack: Vec::new(),
                sites: Vec::new(),
                fused: Vec::new(),
                new_fns: Vec::new(),
                fuse_counter: 0,
                // Copies own both local and continuation identities. Reserve
                // above every existing definition and use in one shared walk;
                // an unused parameter is also part of the caller's namespace.
                fresh: fresh_identity_bound(&orig.body).max(orig.params.len()),
                changed: false,
                fuel_left: profile.fuel,
                fuel_reported: false,
                residual_limit,
            };
            let mut body = orig.body.clone();
            let mut rounds = 0;
            loop {
                let previous = if rounds == 0 { None } else { Some(body.clone()) };
                let previous_projection = drv.projection.as_deref().and_then(|p| p.checkpoint(&orig.id));
                let previous_fns = drv.new_fns.len();
                let previous_fusions = drv.fused.len();
                let previous_sites = drv.sites.len();
                drv.changed = false;
                drv.drive(&mut body);
                drv.merge_cases(&mut body);
                drv.push_cases(&mut body);
                drv.dead_alts(&mut body);
                rounds += 1;
                if size_of(&body) > residual_limit {
                    // A whistle must residualize the bounded configuration,
                    // not install the expansion that triggered it. Helpers
                    // created only by the rejected round are discarded too.
                    body = previous.unwrap_or_else(|| orig.body.clone());
                    if let Some(projection) = drv.projection.as_deref_mut() {
                        projection.restore(&orig.id, previous_projection);
                        for f in &drv.new_fns[previous_fns..] { projection.remove(&f.id); }
                    }
                    drv.new_fns.truncate(previous_fns);
                    drv.fused.truncate(previous_fusions);
                    drv.sites.truncate(previous_sites);
                    drv.site("unfold", Some("whistle: the residual grew past the measure bound; retained the preceding residual".to_string()));
                    break;
                }
                if !drv.changed || rounds >= 8 {
                    break;
                }
            }
            let mut renumbered = drv.projection.as_ref().map(|_| HashMap::new());
            body = renumber_core_projected(&body, orig.params.len(), renumbered.as_mut());
            // A rejected residual leaves the unit's checked body in place, as
            // the pre-specialization program had it.
            let kept = match verify_residual(orig, &body) {
                Ok(()) => {
                    report.rechecked.push(orig.id.to_string());
                    if let (Some(projection), Some(renumbered)) = (drv.projection.as_deref_mut(), renumbered.as_ref()) {
                        projection.rename_unit(&orig.id, renumbered, orig.params.len());
                    }
                    body.shrink_to_fit();
                    Some(body)
                }
                Err(why) => {
                    report.discarded.push(format!("{}: {why}", orig.id.symbol()));
                    if let Some(projection) = drv.projection.as_deref_mut() {
                        projection.restore(&orig.id, original_projection);
                        for f in &drv.new_fns { projection.remove(&f.id); }
                    }
                    drv.new_fns.clear();
                    drv.fused.clear();
                    None
                }
            };
            (kept, drv.sites, drv.fused, drv.new_fns)
        };
        report.sites.extend(sites);
        report.fused.extend(fused);
        new_fns.extend(drv_new_fns);
        if let Some(body) = kept {
            let new_size = size_of(&body);
            let id = program.fns[fi].id.to_string();
            program.fns[fi].body = body;
            def_sizes.insert(id.to_string(), new_size);
        }
    }
    program.fns.extend(new_fns);
    // The justification identities the rules relied on (supercompilation
    // and JIT specification section 8; decision D55).
    report.assumptions = program
        .rewrites
        .iter()
        .flat_map(|r| r.assumptions.clone())
        .chain(program.repr_assumptions.iter().cloned())
        .collect();
    report.sites.extend(program.repr_sites.iter().cloned());
    Ok((program, report))
}

/// Node count for the whistle's measure bound.
pub(crate) fn size_of(e: &Core) -> usize {
    #[crate::grows_stack]
    fn count(e: &Core, n: &mut usize) {
        *n += 1;
        each_child(e, &mut |slot| count(slot, n));
    }
    let mut n = 0;
    count(e, &mut n);
    n
}

pub(crate) fn child_slots_imm(e: &Core) -> Vec<&Core> {
    let mut out: Vec<&Core> = Vec::new();
    each_child(e, &mut |child| out.push(child));
    out
}

/// Visit a term's immediate children in `child_slots` order without
/// collecting them.
pub(crate) fn each_child<'a>(e: &'a Core, visit: &mut impl FnMut(&'a Core)) {
    match e {
        Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstBytes(_) | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_) | Core::Unit | Core::Global(..)
        | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) | Core::SpliceVal(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::SyntaxLit(..)
        | Core::StrLit(_) | Core::Var(_) => {}
        Core::DictProj(d, ..) | Core::Proj(d, _) | Core::ClosureIs { closure: d, .. } | Core::ClosureEnv { closure: d, .. } | Core::Demand(d, _) | Core::BoxGet(d, _) | Core::BoxClear(d, _) => visit(d),
        Core::BoxInit(_, v, _) => visit(v),
        Core::Dup(_, _, body) | Core::Drop(_, _, body) => visit(body),
        Core::Release(rel) => { let body = &rel.body; visit(body) },
        Core::Reuse { args, .. } => {
            for a in args {
                visit(a);
            }
        }
        Core::RefSet(_, v, _) => visit(v),
        Core::InstDict(_, args, _) | Core::Lam { env: args, .. } => {
            for a in args {
                visit(a);
            }
        }
        Core::App(_, args) => {
            for a in args {
                visit(a);
            }
        }
        Core::Let(_, _, v, body) => {
            visit(v);
            visit(body);
        }
        Core::Join { body, rest, .. } => {
            visit(body);
            visit(rest);
        }
        Core::Jump { args, .. } => {
            for a in args {
                visit(a);
            }
        }
        Core::LazyInit(_, t) => visit(t),
        Core::If(c, t, fe) => {
            visit(c);
            visit(&t.body);
            visit(&fe.body);
        }
        Core::Case { scrut, alts } => {
            visit(scrut);
            for a in alts {
                visit(&a.body);
            }
        }
        Core::Quote { holes, .. } => {
            for h in holes {
                visit(h);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                visit(h);
            }
        }
    }
}

// ============================== shared repeated subterms ==============================

/// The smallest subterm, in nodes, worth moving into a shared unit.
const SHARE_MIN_NODES: usize = 48;
/// The most free locals a shared unit takes as parameters.
const SHARE_MAX_PARAMS: usize = 24;

/// Move repeated subterms of each unit into shared units.
///
/// Pattern-matrix compilation reaches a row from every leaf whose path
/// admits it and elaborates the row's body at each, so one source body can
/// stand many times in a unit (dozens of copies under nested patterns).
/// Copies equal up to a renaming of their locals become calls of one new
/// unit `<unit>.shared<n>` whose parameters are the copy's free locals in
/// first-occurrence order. Evaluation is strict and every argument is a
/// variable, so the call computes what the inline copy computed. A copy in
/// tail position becomes a tail call and the new unit joins its caller's
/// tail group ([`tail_widths`]), so tail calls inside it stay
/// constant-stack. Only monomorphic units take part (this runs after the
/// collector), and it runs before reference counting, which then balances
/// each unit on its own.
pub fn share_repeated_subterms(program: &mut Program) {
    share_repeated_subterms_with_projection(program, None)
}

pub(crate) fn share_repeated_subterms_with_projection(program: &mut Program,
    mut projection: Option<&mut crate::production_provenance::ProductionSourceProjection>) {
    let mut taken: std::collections::HashSet<String> = program.fns.iter().map(|f| f.id.to_string()).collect();
    let mut wide_results: HashMap<String, usize> = program.fns.iter()
        .filter(|f| f.repr.result == Some(Class::Wide))
        .map(|f| (f.id.to_string(), f.arity()))
        .collect();
    // Shared units are appended and visited in turn: a shared body can
    // hold repeats of its own.
    let mut index = 0;
    while index < program.fns.len() {
        let f = &program.fns[index];
        // Never outline subterms inside `#[no-alloc]` hot kernels/loops: a `bl`
        // call to `.shared<n>` forces AAPCS64 to spill live 128-bit `q` SIMD
        // registers across the call boundary.
        if f.prim.is_none()
            && f.ctor.is_none()
            && !f.meta.prim_body
            && !f.meta.contract.no_alloc
            && f.repr.tparams == 0
        {
            if let Some((body, shared)) = share_in_unit(f, &mut taken, &wide_results, projection.as_deref_mut()) {
                program.fns[index].body = body;
                for unit in &shared {
                    if unit.repr.result == Some(Class::Wide) {
                        wide_results.insert(unit.id.to_string(), unit.arity());
                    }
                }
                program.fns.extend(shared);
            }
        }
        index += 1;
    }
}

/// One subterm of a unit, by preorder position (see [`each_operand`]).
struct ShareNode {
    /// Nodes in the subterm, itself included: it spans preorder positions
    /// `[pre, pre + size)`.
    size: usize,
    /// Shape hash ignoring local identities: equal shapes are candidates,
    /// which [`share_match`] then compares exactly.
    hash: u64,
    /// No staging construct below (quotes, splices, syntax and
    /// compile-time strings belong to the evaluator).
    shareable: bool,
}

fn share_in_unit(f: &FnDef, taken: &mut std::collections::HashSet<String>, wide_results: &HashMap<String, usize>,
    mut projection: Option<&mut crate::production_provenance::ProductionSourceProjection>) -> Option<(Core, Vec<FnDef>)> {
    let mut classes: HashMap<usize, Class> = HashMap::new();
    for (i, c) in f.repr.params.iter().enumerate() {
        classes.insert(i, *c);
    }
    let mut nodes: Vec<ShareNode> = Vec::new();
    let mut refs: Vec<&Core> = Vec::new();
    share_scan(&f.body, &mut nodes, &mut refs, &mut classes);
    let mut groups: HashMap<(u64, usize), Vec<usize>> = HashMap::new();
    for (pre, n) in nodes.iter().enumerate() {
        if n.shareable && n.size >= SHARE_MIN_NODES {
            groups.entry((n.hash, n.size)).or_default().push(pre);
        }
    }
    let mut order: Vec<Vec<usize>> = groups.into_values().filter(|g| g.len() >= 2).collect();
    if order.is_empty() {
        return None;
    }
    // Largest first, so a copy is shared whole rather than piecewise; a
    // subterm inside a shared copy is no longer in this unit.
    order.sort_by_key(|g| (std::cmp::Reverse(nodes[g[0]].size), g[0]));
    let mut covered = vec![false; nodes.len()];
    let mut plan: HashMap<usize, Core> = HashMap::new();
    let mut shared: Vec<FnDef> = Vec::new();
    let mut counter = 0usize;
    for group in order {
        let live: Vec<usize> = group.into_iter().filter(|p| !covered[*p]).collect();
        if live.len() < 2 {
            continue;
        }
        // Exact classes within the shape group: a representative with its
        // free locals, and every other copy with its arguments.
        let mut buckets: Vec<(usize, Vec<LocalId>, Vec<(usize, Vec<LocalId>)>)> = Vec::new();
        for p in live {
            let mut placed = false;
            for (rep, free, members) in buckets.iter_mut() {
                if let Some(map) = share_match(refs[*rep], refs[p], &classes) {
                    let args = free.iter().map(|l| LocalId(map[&l.0])).collect();
                    members.push((p, args));
                    placed = true;
                    break;
                }
            }
            if !placed {
                buckets.push((p, share_free(refs[p]), Vec::new()));
            }
        }
        for (rep, free, others) in buckets {
            if others.is_empty() || free.is_empty() || free.len() > SHARE_MAX_PARAMS || has_free_joins(refs[rep]) {
                continue;
            }
            // Do not outline a small repeated subterm that calls `f` itself:
            // turning a self-recursive `br label %loop` into mutual recursion
            // (`f <-> f.shared0`) defeats single-function loop optimization and
            // introduces cross-function `musttail` calls on every iteration.
            if others.len() <= 4 && nodes[rep].size <= 128 && subterm_calls_unit(refs[rep], &f.id) {
                continue;
            }
            let Some(param_classes) = free.iter().map(|l| classes.get(&l.0).copied()).collect::<Option<Vec<Class>>>() else {
                continue;
            };
            if param_classes.iter().any(|c| c.is_val()) || classes.values().any(|c| c.is_val()) {
                continue;
            }
            let name = loop {
                let candidate = format!("{}.shared{counter}", f.id.symbol());
                counter += 1;
                if taken.insert(candidate.clone()) {
                    break candidate;
                }
            };
            // A wide result must retain its carrier across the extracted call:
            // a word return would allocate boxes and break recursive tail calls.
            let result = share_returns_wide(refs[rep], &classes, wide_results).then_some(Class::Wide);
            let mut body = refs[rep].clone();
            let actual_renames = share_rename(&mut body, &free);
            let mut shared_hints = FnHints::default();
            shared_hints.required_isa = f.hints.required_isa;
            shared.push(FnDef {
                id: GlobalId::from_interned(name.clone().into()),
                params: (0..free.len()).map(|i| format!("shared{i}")).collect(),
                body,
                prim: None,
                ctor: None,
                hints: shared_hints,
                meta: FnMeta { pure: f.meta.pure, ..FnMeta::default() },
                repr: UnitRepr { params: param_classes, result, ..UnitRepr::default() },
            });
            if let Some(projection) = projection.as_deref_mut() {
                let helper = shared.last().expect("the real shared helper was just emitted");
                let renames = actual_renames.iter().map(|(old, new)| (LocalId(*old), LocalId(*new))).collect();
                projection.project_unit(&f.id, &helper.id, helper.params.len(), &renames);
                for args in std::iter::once(&free).chain(others.iter().map(|(_, args)| args)) {
                    for (slot, local) in args.iter().enumerate() {
                        projection.meet_capture(&helper.id, LocalId(slot), &f.id, &Core::Var(*local));
                    }
                }
                // A representation-equivalent shared body can receive differently
                // typed values. No local in that body inherits a single site's
                // checked domain when its actual invocations disagree.
                if (0..free.len()).any(|slot| projection.source_parameter(&helper.id, slot).is_err()) {
                    projection.unavailable(helper);
                }
            }
            for (p, args) in std::iter::once((rep, free)).chain(others) {
                covered[p..p + nodes[p].size].iter_mut().for_each(|c| *c = true);
                plan.insert(
                    p,
                    Core::App(Box::new(Core::Global(GlobalId::from_interned(name.clone().into()), Vec::new())), args.into_iter().map(Core::Var).collect()),
                );
            }
        }
    }
    if plan.is_empty() {
        return None;
    }
    let mut body = f.body.clone();
    let mut pre = 0;
    share_rewrite(&mut body, &mut pre, &nodes, &mut plan);
    Some((body, shared))
}

/// Whether every returned path is an unboxed wide scalar. Unknown result
/// shapes keep the existing word convention; only proved-wide paths specialize.
#[crate::grows_stack]
fn share_returns_wide(e: &Core, classes: &HashMap<usize, Class>, units: &HashMap<String, usize>) -> bool {
    let wide = |body: &Core| share_returns_wide(body, classes, units);
    match e {
        Core::Wide(_) => true,
        Core::Var(local) => classes.get(&local.0) == Some(&Class::Wide),
        Core::Proj(_, field) => field.class == Class::Wide,
        Core::Let(_, _, _, body) | Core::Dup(_, _, body) | Core::Drop(_, _, body) => wide(body),
        Core::Release(rel) => { let body = &rel.body; wide(body) },
        Core::If(_, yes, no) => wide(&yes.body) && wide(&no.body),
        Core::Case { alts, .. } => !alts.is_empty() && alts.iter().all(|alt| wide(&alt.body)),
        Core::Join { body, rest, .. } => wide(body) && wide(rest),
        Core::App(head, args) => match &**head {
            Core::Global(unit, _) => units.get(unit.as_str()) == Some(&args.len()),
            Core::Prim(op) if op.touches_wide() && op.arity() == args.len() => matches!(op.sig().1, crate::types::Ty::Prim(s) if s.is_wide()),
            _ => false,
        },
        Core::Global(unit, _) => units.get(unit.as_str()) == Some(&0),
        _ => false,
    }
}

/// Whether `e` contains a direct reference to unit `target`.
#[crate::grows_stack]
fn subterm_calls_unit(e: &Core, target: &GlobalId) -> bool {
    if matches!(e, Core::Global(id, _) if id == target) {
        return true;
    }
    let mut found = false;
    each_operand(e, &mut |child| {
        if !found && subterm_calls_unit(child, target) {
            found = true;
        }
    });
    found
}

/// A term's operands in preorder: an application's head, then
/// [`each_child`]'s children.
fn each_operand<'a>(e: &'a Core, visit: &mut impl FnMut(&'a Core)) {
    if let Core::App(head, _) = e {
        visit(head);
    }
    each_child(e, visit);
}

#[crate::grows_stack]
fn share_scan<'a>(e: &'a Core, nodes: &mut Vec<ShareNode>, refs: &mut Vec<&'a Core>, classes: &mut HashMap<usize, Class>) -> usize {
    use std::hash::{Hash, Hasher};
    let pre = nodes.len();
    nodes.push(ShareNode { size: 1, hash: 0, shareable: true });
    refs.push(e);
    match e {
        Core::Let(x, c, ..) => {
            classes.insert(x.0, *c);
        }
        Core::Join { params, .. } => {
            for (x, c) in params {
                classes.insert(x.0, *c);
            }
        }
        Core::Case { alts, .. } => {
            for a in alts {
                match &a.pat {
                    CPat::Var(x, c) => {
                        classes.insert(x.0, *c);
                    }
                    CPat::Con { fields, classes: cs, .. } => {
                        for (x, c) in fields.iter().zip(cs) {
                            classes.insert(x.0, *c);
                        }
                    }
                    CPat::Wild => {}
                }
            }
        }
        _ => {}
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    share_head(e, &mut hasher);
    let mut size = 1;
    let mut shareable = !matches!(
        e,
        Core::Quote { .. }
            | Core::DeclsQuote { .. }
            | Core::SpliceVal(_)
            | Core::SyntaxLit(..)
            | Core::StrLit(_)
            // A reuse writes one specific cell, so two equal-looking nodes
            // are not interchangeable.
            | Core::Reuse { .. }
    );
    each_operand(e, &mut |child| {
        let c = share_scan(child, nodes, refs, classes);
        size += nodes[c].size;
        nodes[c].hash.hash(&mut hasher);
        shareable &= nodes[c].shareable;
    });
    nodes[pre] = ShareNode { size, hash: hasher.finish(), shareable };
    pre
}

/// Hash a node's own payload: everything but its operands and its locals.
fn share_head(e: &Core, h: &mut impl std::hash::Hasher) {
    use std::hash::Hash;
    std::mem::discriminant(e).hash(h);
    match e {
        Core::Int(n) => n.hash(h),
        Core::Wide(n) => n.hash(h),
        Core::ConstBig { nat, digits } => (nat, digits).hash(h),
        Core::ConstBytes(b) => b.hash(h),
        Core::ConstString { ctor, bytes } => (ctor, bytes).hash(h),
        Core::ConstSym(s) | Core::Foreign(s) | Core::StrLit(s) => s.hash(h),
        Core::Bool(b) => b.hash(h),
        Core::SpliceVal(i) => i.hash(h),
        Core::Global(id, cs) | Core::Ctor(id, cs) => (id, cs).hash(h),
        Core::Prim(op) => op.hash(h),
        Core::DictProj(_, i, site, c) => (i, format!("{site:?}"), c).hash(h),
        Core::ClosureIs { fn_id, env_len, check_env_len, .. } => (fn_id, env_len, check_env_len).hash(h),
        Core::ClosureEnv { index, class, borrowed, .. } => (index, class, borrowed).hash(h),
        Core::Proj(_, field) => format!("{field:?}").hash(h),
        Core::InstDict(id, args, cs) => (id, args.len(), cs).hash(h),
        Core::App(_, args) => args.len().hash(h),
        Core::Reuse { ctor, args, .. } => (ctor, args.len()).hash(h),
        Core::Lam { fn_id, env, classes } => (fn_id, env.len(), classes).hash(h),
        Core::Let(_, c, ..) | Core::Demand(_, c) | Core::BoxInit(_, _, c) | Core::BoxGet(_, c) | Core::BoxClear(_, c)
        | Core::RefSet(_, _, c) | Core::Dup(_, c, _) | Core::Drop(_, c, _) => c.hash(h),
        Core::Release(rel) => {
            let crate::core::CoreRelease { moved, rest, token, ..  } = &**rel;
            moved.iter().map(|(_, c)| c).collect::<Vec<_>>().hash(h);
            rest.iter().map(|(_, c)| c).collect::<Vec<_>>().hash(h);
            token.is_some().hash(h);
        }
        Core::If(_, t, f) => (t.weight, f.weight).hash(h),
        Core::Case { alts, .. } => {
            alts.len().hash(h);
            for a in alts {
                a.weight.hash(h);
                match &a.pat {
                    CPat::Var(_, c) => (0u8, c).hash(h),
                    CPat::Wild => 1u8.hash(h),
                    CPat::Con { tag, fields, classes } => (2u8, tag, fields.len(), classes).hash(h),
                }
            }
        }
        Core::Join { params, .. } => {
            for (_, c) in params {
                c.hash(h);
            }
            params.len().hash(h);
        }
        Core::Jump { args, .. } => args.len().hash(h),
        Core::Quote { holes, .. } => holes.len().hash(h),
        Core::DeclsQuote { holes, .. } => holes.len().hash(h),
        Core::Unit | Core::Var(_) | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) | Core::LazyAlloc | Core::BoxAlloc | Core::LazyInit(..) | Core::SyntaxLit(..) => {}
    }
}

/// Every local a subterm mentions, in preorder of first mention, with
/// whether a binder inside the subterm introduces it.
#[derive(Default)]
struct ShareLocals {
    order: Vec<(usize, bool)>,
    index: HashMap<usize, usize>,
}

impl ShareLocals {
    fn of(e: &Core) -> ShareLocals {
        let mut seen = ShareLocals::default();
        seen.scan(e);
        seen
    }

    fn mention(&mut self, l: LocalId, binder: bool) {
        match self.index.get(&l.0) {
            Some(&i) => self.order[i].1 |= binder,
            None => {
                self.index.insert(l.0, self.order.len());
                self.order.push((l.0, binder));
            }
        }
    }

    #[crate::grows_stack]
    fn scan(&mut self, e: &Core) {
        match e {
            Core::Var(l) | Core::LazyInit(l, _) | Core::BoxInit(l, ..) | Core::RefSet(l, ..) | Core::Dup(l, ..) | Core::Drop(l, ..) => {
                self.mention(*l, false)
            }
            Core::Let(l, ..) => self.mention(*l, true),
            Core::Join { params, .. } => {
                for (l, _) in params {
                    self.mention(*l, true);
                }
            }
            Core::Case { alts, .. } => {
                for a in alts {
                    match &a.pat {
                        CPat::Var(l, _) => self.mention(*l, true),
                        CPat::Con { fields, .. } => fields.iter().for_each(|l| self.mention(*l, true)),
                        CPat::Wild => {}
                    }
                }
            }
            _ => {}
        }
        each_operand(e, &mut |child| self.scan(child));
    }
}

/// The subterm's free locals in first-mention order.
fn share_free(e: &Core) -> Vec<LocalId> {
    ShareLocals::of(e).order.into_iter().filter(|(_, bound)| !bound).map(|(l, _)| LocalId(l)).collect()
}

/// Rename a shared body into its own unit's space: the free locals become
/// the parameters `0..free.len()` and every binder follows, in order of
/// first mention.
fn share_rename(e: &mut Core, free: &[LocalId]) -> HashMap<usize, usize> {
    let mut map: HashMap<usize, usize> = free.iter().enumerate().map(|(i, l)| (l.0, i)).collect();
    for (l, bound) in ShareLocals::of(e).order {
        if bound {
            let next = map.len();
            map.insert(l, next);
        }
    }
    #[crate::grows_stack]
    fn go(e: &mut Core, map: &HashMap<usize, usize>) {
        let m = |l: &mut LocalId| *l = LocalId(map[&l.0]);
        match e {
            Core::Var(l) | Core::LazyInit(l, _) | Core::BoxInit(l, ..) | Core::RefSet(l, ..) | Core::Dup(l, ..) | Core::Drop(l, ..)
            | Core::Let(l, ..) => m(l),
            Core::Join { params, .. } => {
                for (l, _) in params.iter_mut() {
                    m(l);
                }
            }
            Core::Case { alts, .. } => {
                for a in alts.iter_mut() {
                    match &mut a.pat {
                        CPat::Var(l, _) => m(l),
                        CPat::Con { fields, .. } => fields.iter_mut().for_each(m),
                        CPat::Wild => {}
                    }
                }
            }
            _ => {}
        }
        if let Core::App(head, _) = e {
            go(head, map);
        }
        for k in child_slots(e) {
            go(k, map);
        }
    }
    go(e, &map);
    map
}

fn has_free_joins(e: &Core) -> bool {
    #[crate::grows_stack]
    fn go(e: &Core, bound: &mut std::collections::HashSet<JoinId>) -> bool {
        match e {
            Core::Join { id, body, rest, .. } => {
                if go(body, bound) {
                    return true;
                }
                let inserted = bound.insert(*id);
                let out = go(rest, bound);
                if inserted {
                    bound.remove(id);
                }
                out
            }
            Core::Jump { id, args } => !bound.contains(id) || args.iter().any(|a| go(a, bound)),
            _ => {
                let mut found = false;
                each_operand(e, &mut |child| {
                    if !found && go(child, bound) {
                        found = true;
                    }
                });
                found
            }
        }
    }
    go(e, &mut std::collections::HashSet::new())
}

/// Whether `b` is `a` up to a renaming of locals: binders correspond to
/// binders, and each free local of `a` to one local of `b` of the same
/// class. Answers the free-local correspondence.
fn share_match(a: &Core, b: &Core, classes: &HashMap<usize, Class>) -> Option<HashMap<usize, usize>> {
    struct M<'c> {
        bound: HashMap<usize, usize>,
        bound_b: std::collections::HashSet<usize>,
        bound_joins: HashMap<JoinId, JoinId>,
        bound_joins_b: std::collections::HashSet<JoinId>,
        free: HashMap<usize, usize>,
        classes: &'c HashMap<usize, Class>,
    }
    impl M<'_> {
        fn local(&mut self, a: LocalId, b: LocalId) -> bool {
            if let Some(x) = self.bound.get(&a.0) {
                return *x == b.0;
            }
            if self.bound_b.contains(&b.0) {
                return false;
            }
            match self.free.get(&a.0) {
                Some(x) => *x == b.0,
                None => {
                    let (ca, cb) = (self.classes.get(&a.0), self.classes.get(&b.0));
                    if ca.is_none() || ca != cb {
                        return false;
                    }
                    self.free.insert(a.0, b.0);
                    true
                }
            }
        }
        fn bind(&mut self, a: LocalId, b: LocalId) -> bool {
            if self.free.contains_key(&a.0) || self.bound.contains_key(&a.0) || self.bound_b.contains(&b.0) {
                return false;
            }
            self.bound.insert(a.0, b.0);
            self.bound_b.insert(b.0);
            true
        }
        fn jump(&self, a: JoinId, b: JoinId) -> bool {
            if let Some(expected) = self.bound_joins.get(&a) {
                return *expected == b;
            }
            if self.bound_joins_b.contains(&b) {
                return false;
            }
            a == b
        }
        #[crate::grows_stack]
        fn all(&mut self, a: &[Core], b: &[Core]) -> bool {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.go(x, y))
        }
        #[crate::grows_stack]
        fn go(&mut self, a: &Core, b: &Core) -> bool {
            match (a, b) {
                (Core::Int(x), Core::Int(y)) => x == y,
                (Core::Wide(x), Core::Wide(y)) => x == y,
                (Core::ConstBig { nat: n1, digits: d1 }, Core::ConstBig { nat: n2, digits: d2 }) => n1 == n2 && d1 == d2,
                (Core::ConstBytes(x), Core::ConstBytes(y)) => x == y,
                (Core::ConstString { ctor: c1, bytes: b1 }, Core::ConstString { ctor: c2, bytes: b2 }) => c1 == c2 && b1 == b2,
                (Core::ConstSym(x), Core::ConstSym(y)) | (Core::Foreign(x), Core::Foreign(y)) => x == y,
                (Core::Bool(x), Core::Bool(y)) => x == y,
        (Core::Zero(x), Core::Zero(y)) => x == y,
                (Core::Unit, Core::Unit) | (Core::Fault, Core::Fault) | (Core::EvAllocEntry, Core::EvAllocEntry) | (Core::Bubble, Core::Bubble) | (Core::LazyAlloc, Core::LazyAlloc) | (Core::BoxAlloc, Core::BoxAlloc) => true,
                (Core::Var(x), Core::Var(y)) => self.local(*x, *y),
                (Core::Global(i1, c1), Core::Global(i2, c2)) | (Core::Ctor(i1, c1), Core::Ctor(i2, c2)) => i1 == i2 && c1 == c2,
                (Core::Prim(x), Core::Prim(y)) => x == y,
                (Core::DictProj(d1, i1, s1, c1), Core::DictProj(d2, i2, s2, c2)) => i1 == i2 && s1 == s2 && c1 == c2 && self.go(d1, d2),
                (Core::ClosureIs { closure: d1, fn_id: f1, env_len: n1, check_env_len: k1 }, Core::ClosureIs { closure: d2, fn_id: f2, env_len: n2, check_env_len: k2 }) => f1 == f2 && n1 == n2 && k1 == k2 && self.go(d1, d2),
                (Core::ClosureEnv { closure: d1, index: i1, class: c1, borrowed: b1 }, Core::ClosureEnv { closure: d2, index: i2, class: c2, borrowed: b2 }) => i1 == i2 && c1 == c2 && b1 == b2 && self.go(d1, d2),
                (Core::Proj(d1, f1), Core::Proj(d2, f2)) => f1 == f2 && self.go(d1, d2),
                (Core::InstDict(i1, a1, c1), Core::InstDict(i2, a2, c2)) => i1 == i2 && c1 == c2 && self.all(a1, a2),
                (Core::App(h1, a1), Core::App(h2, a2)) => self.go(h1, h2) && self.all(a1, a2),
                (Core::Lam { fn_id: f1, env: e1, classes: c1 }, Core::Lam { fn_id: f2, env: e2, classes: c2 }) => {
                    f1 == f2 && c1 == c2 && self.all(e1, e2)
                }
                (Core::Let(x, c1, v1, b1), Core::Let(y, c2, v2, b2)) => c1 == c2 && self.go(v1, v2) && self.bind(*x, *y) && self.go(b1, b2),
                (Core::If(c1, t1, f1), Core::If(c2, t2, f2)) => {
                    t1.weight == t2.weight && f1.weight == f2.weight && self.go(c1, c2) && self.go(&t1.body, &t2.body) && self.go(&f1.body, &f2.body)
                }
                (Core::Case { scrut: s1, alts: a1 }, Core::Case { scrut: s2, alts: a2 }) => {
                    a1.len() == a2.len()
                        && self.go(s1, s2)
                        && a1.iter().zip(a2).all(|(x, y)| {
                            x.weight == y.weight
                                && match (&x.pat, &y.pat) {
                                    (CPat::Wild, CPat::Wild) => true,
                                    (CPat::Var(p, c1), CPat::Var(q, c2)) => c1 == c2 && self.bind(*p, *q),
                                    (CPat::Con { tag: t1, fields: f1, classes: k1 }, CPat::Con { tag: t2, fields: f2, classes: k2 }) => {
                                        t1 == t2 && k1 == k2 && f1.len() == f2.len() && f1.iter().zip(f2).all(|(p, q)| self.bind(*p, *q))
                                    }
                                    _ => false,
                                }
                                && self.go(&x.body, &y.body)
                        })
                }
                (Core::Demand(d1, c1), Core::Demand(d2, c2)) | (Core::BoxGet(d1, c1), Core::BoxGet(d2, c2)) | (Core::BoxClear(d1, c1), Core::BoxClear(d2, c2)) => {
                    c1 == c2 && self.go(d1, d2)
                }
                (Core::LazyInit(x, t1), Core::LazyInit(y, t2)) => self.local(*x, *y) && self.go(t1, t2),
                (Core::BoxInit(x, v1, c1), Core::BoxInit(y, v2, c2)) | (Core::RefSet(x, v1, c1), Core::RefSet(y, v2, c2)) => {
                    c1 == c2 && self.local(*x, *y) && self.go(v1, v2)
                }
                (Core::Dup(x, c1, b1), Core::Dup(y, c2, b2)) | (Core::Drop(x, c1, b1), Core::Drop(y, c2, b2)) => {
                    c1 == c2 && self.local(*x, *y) && self.go(b1, b2)
                }
                (
                    Core::Join { id: j1, params: p1, body: b1, rest: r1 },
                    Core::Join { id: j2, params: p2, body: b2, rest: r2 },
                ) => {
                    if p1.len() != p2.len()
                        || !p1.iter().zip(p2).all(|((l1, c1), (l2, c2))| c1 == c2 && self.bind(*l1, *l2))
                        || !self.go(b1, b2)
                    {
                        return false;
                    }
                    if self.bound_joins.contains_key(j1) || self.bound_joins_b.contains(j2) {
                        return false;
                    }
                    self.bound_joins.insert(*j1, *j2);
                    self.bound_joins_b.insert(*j2);
                    let ok = self.go(r1, r2);
                    self.bound_joins.remove(j1);
                    self.bound_joins_b.remove(j2);
                    ok
                }
                (Core::Jump { id: j1, args: a1 }, Core::Jump { id: j2, args: a2 }) => {
                    self.jump(*j1, *j2) && self.all(a1, a2)
                }
                _ => false,
            }
        }
    }
    let mut m = M {
        bound: HashMap::new(),
        bound_b: std::collections::HashSet::new(),
        bound_joins: HashMap::new(),
        bound_joins_b: std::collections::HashSet::new(),
        free: HashMap::new(),
        classes,
    };
    m.go(a, b).then_some(m.free)
}

/// Replace the planned subterms by their shared calls, walking in the
/// preorder [`share_scan`] numbered.
#[crate::grows_stack]
fn share_rewrite(e: &mut Core, pre: &mut usize, nodes: &[ShareNode], plan: &mut HashMap<usize, Core>) {
    let here = *pre;
    if let Some(call) = plan.remove(&here) {
        *pre += nodes[here].size;
        *e = call;
        return;
    }
    *pre += 1;
    if let Core::App(head, _) = e {
        share_rewrite(head, pre, nodes, plan);
    }
    for k in child_slots(e) {
        share_rewrite(k, pre, nodes, plan);
    }
}

#[cfg(test)]
mod word_folding_tests {
    use super::*;

    /// Fold raw scalar operands with explicit test-only Option identities.
    #[crate::grows_stack]
    fn folded(op: PrimOp, values: &[i64]) -> Core {
        let args = values.iter().copied().map(Core::Int).collect::<Vec<_>>();
        fold_prim(op, &args, &FoldCtors {
            none: Some(GlobalId::new("Fold.None")),
            some: Some(GlobalId::new("Fold.Some")),
        }).expect("constant scalar operation")
    }

    /// Observe a raw folded result without involving a runtime implementation.
    fn word(op: PrimOp, values: &[i64]) -> i64 {
        match folded(op, values) {
            Core::Int(value) => value,
            other => panic!("expected word from {op:?}, got {other:?}"),
        }
    }

    /// Observe both successful and refused checked scalar results.
    fn checked(op: PrimOp, values: &[i64]) -> Option<i64> {
        match folded(op, values) {
            Core::App(head, args) => match (head.as_ref(), args.as_slice()) {
                (Core::Ctor(id, _), []) if id.symbol() == "Fold.None" => None,
                (Core::Ctor(id, _), [Core::Int(value)]) if id.symbol() == "Fold.Some" => Some(*value),
                other => panic!("invalid checked result: {other:?}"),
            },
            other => panic!("expected checked result: {other:?}"),
        }
    }

    /// High-bit unsigned operands obey logical shifts and each declared width's count policy.
    #[test]
    fn unsigned_shifts_preserve_high_bits_at_every_width() {
        for (ty, bits, mask) in [
            (Scalar::U8, 8, u8::MAX as u64),
            (Scalar::U16, 16, u16::MAX as u64),
            (Scalar::U32, 32, u32::MAX as u64),
            (Scalar::U64, 64, u64::MAX),
        ] {
            for value in [0, 1, mask / 2, mask / 2 + 1, mask - 1, mask] {
                for count in [0, 1, bits - 1, bits, bits + 1, 127, u32::MAX] {
                    let args = [value as i64, count as i64];
                    for (op, expected) in [
                        (ShiftOp::Shr, value >> (count % bits)),
                        (ShiftOp::Shl, value.wrapping_shl(count % bits) & mask),
                    ] {
                        assert_eq!(word(PrimOp::Shift { ty, op, checked: false }, &args), expected as i64,
                            "{ty:?} {op:?}, {value:#x}, {count}");
                        assert_eq!(checked(PrimOp::Shift { ty, op, checked: true }, &args),
                            (count < bits).then_some(expected as i64));
                    }
                }
            }
        }
    }

    /// Signed right shifts keep their sign and wrapping counts remain width-relative.
    #[test]
    fn signed_shifts_match_fixed_width_scalar_operations() {
        macro_rules! cases {
            ($ty:ty, $scalar:expr) => {
                for value in [<$ty>::MIN, -1, 0, 1, <$ty>::MAX] {
                    for count in [0, 1, <$ty>::BITS - 1, <$ty>::BITS, <$ty>::BITS + 1, u32::MAX] {
                        for (op, expected) in [
                            (ShiftOp::Shr, value.wrapping_shr(count)),
                            (ShiftOp::Shl, value.wrapping_shl(count)),
                        ] {
                            let args = [value as i64, count as i64];
                            assert_eq!(word(PrimOp::Shift { ty: $scalar, op, checked: false }, &args), expected as i64);
                            assert_eq!(checked(PrimOp::Shift { ty: $scalar, op, checked: true }, &args),
                                (count < <$ty>::BITS).then_some(expected as i64));
                        }
                    }
                }
            };
        }
        cases!(i8, Scalar::I8);
        cases!(i16, Scalar::I16);
        cases!(i32, Scalar::I32);
        cases!(i64, Scalar::I64);
    }

    /// Unsigned arithmetic retains positive overflow even when the product exceeds i128.
    #[test]
    fn unsigned_arithmetic_matches_checked_saturating_and_wrapping_results() {
        let values = [0u64, 1, 2, u64::MAX / 2, u64::MAX / 2 + 1, u64::MAX - 1, u64::MAX];
        for x in values {
            for y in values {
                for (op, wrap, sat, check) in [
                    (ArithOp::Add, x.wrapping_add(y), x.saturating_add(y), x.checked_add(y)),
                    (ArithOp::Sub, x.wrapping_sub(y), x.saturating_sub(y), x.checked_sub(y)),
                    (ArithOp::Mul, x.wrapping_mul(y), x.saturating_mul(y), x.checked_mul(y)),
                ] {
                    let args = [x as i64, y as i64];
                    assert_eq!(word(PrimOp::Arith { ty: Scalar::U64, op, mode: ArithMode::Wrapping }, &args), wrap as i64);
                    assert_eq!(word(PrimOp::Arith { ty: Scalar::U64, op, mode: ArithMode::Saturating }, &args), sat as i64);
                    assert_eq!(checked(PrimOp::Arith { ty: Scalar::U64, op, mode: ArithMode::Checked }, &args), check.map(|v| v as i64));
                }
            }
            assert_eq!(word(PrimOp::Neg { ty: Scalar::U64, mode: ArithMode::Saturating }, &[x as i64]), 0);
            assert_eq!(word(PrimOp::Neg { ty: Scalar::U64, mode: ArithMode::Wrapping }, &[x as i64]), x.wrapping_neg() as i64);
            assert_eq!(checked(PrimOp::Neg { ty: Scalar::U64, mode: ArithMode::Checked }, &[x as i64]), x.checked_neg().map(|v| v as i64));
        }
    }

    /// Signed boundaries retain their independent overflow and negation behavior.
    #[test]
    fn signed_arithmetic_preserves_overflow_boundaries() {
        for x in [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX] {
            for y in [i64::MIN, -1, 0, 1, i64::MAX] {
                for (op, wrap, sat, check) in [
                    (ArithOp::Add, x.wrapping_add(y), x.saturating_add(y), x.checked_add(y)),
                    (ArithOp::Sub, x.wrapping_sub(y), x.saturating_sub(y), x.checked_sub(y)),
                    (ArithOp::Mul, x.wrapping_mul(y), x.saturating_mul(y), x.checked_mul(y)),
                ] {
                    assert_eq!(word(PrimOp::Arith { ty: Scalar::I64, op, mode: ArithMode::Wrapping }, &[x, y]), wrap);
                    assert_eq!(word(PrimOp::Arith { ty: Scalar::I64, op, mode: ArithMode::Saturating }, &[x, y]), sat);
                    assert_eq!(checked(PrimOp::Arith { ty: Scalar::I64, op, mode: ArithMode::Checked }, &[x, y]), check);
                }
            }
            assert_eq!(word(PrimOp::Neg { ty: Scalar::I64, mode: ArithMode::Saturating }, &[x]), x.saturating_neg());
            assert_eq!(checked(PrimOp::Neg { ty: Scalar::I64, mode: ArithMode::Checked }, &[x]), x.checked_neg());
        }
    }

    /// Quotients and remainders share zero and signed minimum/-one refusals.
    #[test]
    fn division_and_remainders_use_scalar_signedness() {
        for x in [0u64, 1, 2, 1 << 63, u64::MAX] {
            for y in [0u64, 1, 2, 1 << 63, u64::MAX] {
                assert_eq!(checked(PrimOp::CheckedDiv { ty: Scalar::U64 }, &[x as i64, y as i64]), x.checked_div(y).map(|v| v as i64));
                assert_eq!(checked(PrimOp::CheckedRem { ty: Scalar::U64 }, &[x as i64, y as i64]), x.checked_rem(y).map(|v| v as i64));
            }
        }
        for x in [i64::MIN, -1, 0, 1, i64::MAX] {
            for y in [i64::MIN, -1, 0, 1, i64::MAX] {
                assert_eq!(checked(PrimOp::CheckedDiv { ty: Scalar::I64 }, &[x, y]), x.checked_div(y));
                assert_eq!(checked(PrimOp::CheckedRem { ty: Scalar::I64 }, &[x, y]), x.checked_rem(y));
            }
        }
    }

    /// Unsigned comparisons order the complete word rather than its signed storage encoding.
    #[test]
    fn unsigned_comparisons_keep_the_top_bit() {
        for x in [0u64, 1, i64::MAX as u64, 1 << 63, u64::MAX] {
            for y in [0u64, 1, i64::MAX as u64, 1 << 63, u64::MAX] {
                for (op, expected) in [(CmpOp::Eq, x == y), (CmpOp::Ne, x != y),
                    (CmpOp::Lt, x < y), (CmpOp::Le, x <= y), (CmpOp::Gt, x > y), (CmpOp::Ge, x >= y)] {
                    assert!(matches!(folded(PrimOp::Cmp { ty: Scalar::U64, op }, &[x as i64, y as i64]), Core::Bool(actual) if actual == expected));
                }
            }
        }
    }

    /// Conversions preserve high unsigned bits and apply the destination's explicit overflow policy.
    #[test]
    fn conversions_keep_unsigned_magnitude_before_applying_policy() {
        for x in [0u64, 1, i64::MAX as u64, 1 << 63, u64::MAX] {
            let args = [x as i64];
            assert_eq!(word(PrimOp::Conv { from: Scalar::U64, to: Scalar::U64, mode: ConvMode::Total }, &args), x as i64);
            assert_eq!(word(PrimOp::Conv { from: Scalar::U64, to: Scalar::I64, mode: ConvMode::Wrapping }, &args), x as i64);
            assert_eq!(word(PrimOp::Conv { from: Scalar::U64, to: Scalar::I64, mode: ConvMode::Saturating }, &args), x.min(i64::MAX as u64) as i64);
            assert_eq!(checked(PrimOp::Conv { from: Scalar::U64, to: Scalar::I64, mode: ConvMode::Checked }, &args), i64::try_from(x).ok());
            assert_eq!(word(PrimOp::Conv { from: Scalar::U64, to: Scalar::U32, mode: ConvMode::Wrapping }, &args), x as u32 as i64);
            assert_eq!(checked(PrimOp::Conv { from: Scalar::U64, to: Scalar::U32, mode: ConvMode::Checked }, &args), u32::try_from(x).ok().map(i64::from));
        }
        for x in [i64::MIN, -1, 0, 1, i64::MAX] {
            assert_eq!(word(PrimOp::Conv { from: Scalar::I64, to: Scalar::U64, mode: ConvMode::Saturating }, &[x]), x.max(0));
            assert_eq!(checked(PrimOp::Conv { from: Scalar::I64, to: Scalar::U64, mode: ConvMode::Checked }, &[x]), u64::try_from(x).ok().map(|v| v as i64));
        }
    }

    /// Reversal returns every output bit even when the result occupies more than 32 bits.
    #[test]
    fn bit_and_byte_reversal_preserve_full_width_results() {
        macro_rules! cases {
            ($ty:ty, $scalar:expr) => {
                for value in [0, 1, <$ty>::MAX / 2, <$ty>::MAX / 2 + 1, <$ty>::MAX] {
                    assert_eq!(word(PrimOp::BitScan { ty: $scalar, op: BitScanOp::ReverseBits }, &[value as i64]), value.reverse_bits() as i64);
                    assert_eq!(word(PrimOp::BitScan { ty: $scalar, op: BitScanOp::SwapBytes }, &[value as i64]), value.swap_bytes() as i64);
                }
            };
        }
        cases!(u8, Scalar::U8);
        cases!(u16, Scalar::U16);
        cases!(u32, Scalar::U32);
        cases!(u64, Scalar::U64);
    }

    /// The optimizer resolves abstract pointer words against each target before evaluating constants.
    #[test]
    fn pointer_width_folding_follows_the_compilation_target() {
        let source = Program::from_functions(vec![FnDef {
            id: GlobalId::new("Fold.pointer"), params: vec![],
            body: Core::App(Box::new(Core::Prim(PrimOp::Shift {
                ty: Scalar::Usize, op: ShiftOp::Shr, checked: false,
            })), vec![Core::Int(-1), Core::Int(1)]),
            prim: None, ctor: None, hints: FnHints::default(),
            meta: FnMeta { pure: true, ..FnMeta::default() },
            repr: UnitRepr::default(),
        }]);
        for (bits, expected) in [(32, 2147483647), (64, 9223372036854775807)] {
            let mut profile = TargetProfile::native();
            profile.word_size = bits;
            let (result, _) = optimize(&source, &profile).unwrap();
            assert!(matches!(result.fns[0].body, Core::Int(actual) if actual == expected));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qualified_global_preserves_the_full_owner_and_member() {
        let id = GlobalId::from_parts("unicode/λ.sub", "read-value");
        assert_eq!(id.parts(), Some(("unicode/λ.sub", "read-value")));
        assert_ne!(id, GlobalId::from_parts("other", "read-value"));
        for bare in ["main", ".member", "module."] {
            assert_eq!(GlobalId::new(bare).qualified(), None);
        }
    }

    #[test]
    fn symbol_ownership_matches_at_module_boundaries() {
        let modules = HashSet::from(["data", "other/nested", "unicode/λ"]);
        for name in ["data.f", "data.sub.f", "other/nested.f", "unicode/λ.f"] {
            assert!(symbol_has_module_prefix(name, &modules));
        }
        for name in ["database.f", "other/nestedness.f", "unicode/λλ.f", "other"] {
            assert!(!symbol_in_modules(name, &modules));
        }
        assert!(symbol_in_modules("other/nested", &modules));
        assert!(!symbol_has_module_prefix("other/nested", &modules));
    }

    #[test]
    fn optimizer_measure_bounds_transitive_unfolding() {
        // Each caller has two calls to the preceding unit. Feeding an
        // already expanded callee into the next caller used to multiply
        // residuals even after the measure whistle had fired.
        let mut fns = Vec::new();
        for i in 0..12 {
            let branch = |value| if i == 0 {
                Core::Int(value)
            } else {
                Core::App(
                    Box::new(Core::Global(GlobalId::from_interned(format!("Growth.f{}", i - 1).into()), vec![])),
                    vec![Core::Var(LocalId(0))],
                )
            };
            fns.push(FnDef {
                id: GlobalId::new(format!("Growth.f{i}")),
                params: vec!["condition".into()].into(),
                body: Core::If(
                    Box::new(Core::Var(LocalId(0))),
                    CBranch::weighted(None, branch(7)),
                    CBranch::weighted(None, branch(9)),
                ),
                prim: None,
                ctor: None,
                hints: FnHints::default(),
                meta: FnMeta { pure: true, ..FnMeta::default() },
                repr: UnitRepr { params: vec![Class::Raw].into(), ..UnitRepr::default() },
            });
        }
        let mut program = Program {
            checked_builtin_constructors: None,
            total_bodies: crate::total::CheckedGraph::empty(),
            fns, instances: vec![], main: None, rewrites: vec![],
            plans: Default::default(), foreigns: Default::default(),
            prims: vec![], laws: vec![], lent: Default::default(),
            frame: Default::default(),
            stack: Default::default(),
            borrowed: Default::default(),
            imported_non_escape: Default::default(),
            imported_lss: Default::default(),
            imported_units: Default::default(),
            imported_dictionaries: Default::default(),
            imported_families: Default::default(),
            imported_prims: Vec::new(),
            external_modules: Vec::new(),
            lent_entries: Default::default(),
            private_modules: Vec::new(),
            odr_units: Vec::new(),
            unique_releases: Default::default(),
            type_returns_unique: Default::default(),
            deep_unique_spawn_closures: Default::default(),
            poly_niche: Default::default(),
            poly_niche_ctors: Default::default(),
            repr_assumptions: Vec::new(),
            repr_sites: Vec::new(),
            inline: Default::default(),
            value_layouts: Vec::new(),
            global_heap: None,
            statics: Vec::new(),
            wide_edges_inserted: false,
            open_world_ctors: Default::default(),
            open_world_sealed_defs: Vec::new(),
            open_world_seal_module: None,
            fn_effects: Default::default(),
        };
        for reverse in [false, true] {
            if reverse { program.fns.reverse(); }
            for measure in [1, 2, 8] {
                let mut profile = TargetProfile::native();
                profile.measure = measure;
                let (residual, report) = optimize(&program, &profile).expect("bounded optimization");
                for (original, result) in program.fns.iter().zip(&residual.fns) {
                    assert!(size_of(&result.body) <= size_of(&original.body) * measure as usize,
                        "{} grew from {} to {} nodes with measure {measure}",
                        original.id.symbol(), size_of(&original.body), size_of(&result.body));
                }
                if measure == 1 {
                    assert!(report.sites.iter().any(|site|
                        site.stop.as_deref().is_some_and(|reason| reason.contains("measure bound"))));
                    assert!(!report.sites.iter().any(|site|
                        site.kind == "unfold" && site.stop.is_none()),
                        "discarded expansions must not be reported as installed");
                }
            }
        }
    }

    #[test]
    fn repeated_subterms_move_into_one_shared_unit() {
        // Two copies of one body under different binders, as two leaves
        // of a compiled match produce them: equal up to renaming.
        let copy = |binder: usize| Core::Let(
            LocalId(binder),
            Class::Obj,
            Box::new(Core::Var(LocalId(0))),
            Box::new(Core::App(
                Box::new(Core::Global(GlobalId::new("T.g"), vec![])),
                vec![Core::Var(LocalId(binder)); SHARE_MIN_NODES],
            )),
        );
        let unit = FnDef {
            id: GlobalId::new("T.f"),
            params: vec!["x".into()].into(),
            body: Core::If(Box::new(Core::Bool(true)), CBranch::new(copy(1)), CBranch::new(copy(2))),
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { params: vec![Class::Obj].into(), ..UnitRepr::default() },
        };
        let mut program = Program {
            checked_builtin_constructors: None,
            total_bodies: crate::total::CheckedGraph::empty(),
            fns: vec![unit], instances: vec![], main: None, rewrites: vec![],
            plans: Default::default(), foreigns: Default::default(),
            prims: vec![], laws: vec![], lent: Default::default(),
            frame: Default::default(),
            stack: Default::default(),
            borrowed: Default::default(),
            imported_non_escape: Default::default(),
            imported_lss: Default::default(),
            imported_units: Default::default(),
            imported_dictionaries: Default::default(),
            imported_families: Default::default(),
            imported_prims: Vec::new(),
            external_modules: Vec::new(),
            lent_entries: Default::default(),
            private_modules: Vec::new(),
            odr_units: Vec::new(),
            unique_releases: Default::default(),
            type_returns_unique: Default::default(),
            deep_unique_spawn_closures: Default::default(),
            poly_niche: Default::default(),
            poly_niche_ctors: Default::default(),
            repr_assumptions: Vec::new(),
            repr_sites: Vec::new(),
            inline: Default::default(),
            value_layouts: Vec::new(),
            global_heap: None,
            statics: Vec::new(),
            wide_edges_inserted: false,
            open_world_ctors: Default::default(),
            open_world_sealed_defs: Vec::new(),
            open_world_seal_module: None,
            fn_effects: Default::default(),
        };
        share_repeated_subterms(&mut program);
        assert_eq!(program.fns.len(), 2);
        let shared = &program.fns[1];
        assert_eq!(shared.id.symbol(), "T.f.shared0");
        assert_eq!(shared.repr.params, vec![Class::Obj]);
        assert!(matches!(&shared.body, Core::Let(LocalId(1), Class::Obj, value, _) if matches!(**value, Core::Var(LocalId(0)))));
        let Core::If(_, then, otherwise) = &program.fns[0].body else { panic!("the decision stays") };
        for branch in [&then.body, &otherwise.body] {
            assert!(matches!(&**branch, Core::App(head, args)
                if matches!(&**head, Core::Global(id, _) if id.symbol() == "T.f.shared0")
                    && matches!(args.as_slice(), [Core::Var(LocalId(0))])));
        }
    }

    #[test]
    fn repeated_subterms_with_inner_joins_deduplicate() {
        let copy = |join_id: usize, param_id: usize| Core::Join {
            id: JoinId(join_id),
            params: vec![(LocalId(param_id), Class::Obj)].into(),
            body: Box::new(Core::App(
                Box::new(Core::Global(GlobalId::new("T.g"), vec![])),
                vec![Core::Var(LocalId(param_id)); SHARE_MIN_NODES],
            )),
            rest: Box::new(Core::Jump {
                id: JoinId(join_id),
                args: vec![Core::Var(LocalId(0))],
            }),
        };
        let unit = FnDef {
            id: GlobalId::new("T.fj"),
            params: vec!["x".into()].into(),
            body: Core::If(
                Box::new(Core::Bool(true)),
                CBranch::new(copy(10, 1)),
                CBranch::new(copy(20, 2)),
            ),
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { params: vec![Class::Obj].into(), ..UnitRepr::default() },
        };
        let mut program = Program::from_functions(vec![unit]);
        share_repeated_subterms(&mut program);
        assert_eq!(program.fns.len(), 2, "repeated arms with inner Join/Jump should share one helper");
        assert_eq!(program.fns[1].id.symbol(), "T.fj.shared0");
        assert_eq!(program.fns[1].repr.params, vec![Class::Obj]);
        let Core::If(_, then, otherwise) = &program.fns[0].body else { panic!("if stays") };
        for branch in [&then.body, &otherwise.body] {
            assert!(matches!(&**branch, Core::App(head, args)
                if matches!(&**head, Core::Global(id, _) if id.symbol() == "T.fj.shared0")
                    && matches!(args.as_slice(), [Core::Var(LocalId(0))])));
        }
    }

    #[test]
    fn repeated_subterms_refuse_mismatched_free_outer_joins() {
        let free_arm = |outer_join: usize| Core::Jump {
            id: JoinId(outer_join),
            args: vec![Core::Var(LocalId(0)); SHARE_MIN_NODES],
        };
        // Directly verify share_match rejects mismatched free outer joins.
        let classes = HashMap::from([(0usize, Class::Obj)]);
        assert!(share_match(&free_arm(100), &free_arm(200), &classes).is_none());
        assert!(share_match(&free_arm(100), &free_arm(100), &classes).is_some());

        // Even when a subterm jumps to an outer join, share_repeated_subterms must
        // never outline a subterm containing an unbound Jump into a separate unit.
        let unit = FnDef {
            id: GlobalId::new("T.f_outer"),
            params: vec!["x".into()].into(),
            body: Core::Join {
                id: JoinId(100),
                params: vec![(LocalId(1), Class::Obj)].into(),
                body: Box::new(Core::Var(LocalId(1))),
                rest: Box::new(Core::Join {
                    id: JoinId(200),
                    params: vec![(LocalId(2), Class::Obj)].into(),
                    body: Box::new(Core::Var(LocalId(2))),
                    rest: Box::new(Core::If(
                        Box::new(Core::Bool(true)),
                        CBranch::new(free_arm(100)),
                        CBranch::new(free_arm(200)),
                    )),
                }),
            },
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { params: vec![Class::Obj].into(), ..UnitRepr::default() },
        };
        let mut program = Program::from_functions(vec![unit]);
        share_repeated_subterms(&mut program);
        assert_eq!(program.fns.len(), 1, "mismatched free outer joins must not be shared");

        // Even with identical free outer JoinIds, a subterm with an unbound Jump
        // must not be outlined into a standalone helper unit.
        let same_outer = FnDef {
            id: GlobalId::new("T.f_same_outer"),
            params: vec!["x".into()].into(),
            body: Core::Join {
                id: JoinId(100),
                params: vec![(LocalId(1), Class::Obj)].into(),
                body: Box::new(Core::Var(LocalId(1))),
                rest: Box::new(Core::If(
                    Box::new(Core::Bool(true)),
                    CBranch::new(free_arm(100)),
                    CBranch::new(free_arm(100)),
                )),
            },
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { params: vec![Class::Obj].into(), ..UnitRepr::default() },
        };
        let mut program_same = Program::from_functions(vec![same_outer]);
        share_repeated_subterms(&mut program_same);
        assert_eq!(program_same.fns.len(), 1, "unbound free outer jumps must never be outlined");
    }

    /// Every operation's symbol parses back to the same operation.
    #[test]
    fn symbol_round_trips() {
        let ops = [
            PrimOp::Nat(NatOp::Add),
            PrimOp::Nat(NatOp::Sub),
            PrimOp::Nat(NatOp::Div),
            PrimOp::Nat(NatOp::Cmp),
            PrimOp::Nat(NatOp::FromI64),
            PrimOp::Nat(NatOp::ToI64),
            PrimOp::Int(IntOp::Add),
            PrimOp::Int(IntOp::Neg),
            PrimOp::Int(IntOp::Cmp),
            PrimOp::Int(IntOp::ToI64),
            PrimOp::Bytes(BytesOp::New),
            PrimOp::Bytes(BytesOp::Get),
            PrimOp::Bytes(BytesOp::Set),
            PrimOp::Bytes(BytesOp::Copy),
            PrimOp::Bytes(BytesOp::Compare),
            PrimOp::Bytes(BytesOp::Eq),
            PrimOp::NotBool,
            PrimOp::Delay,
            PrimOp::Bound { ty: Scalar::U8, max: false },
            PrimOp::Bound { ty: Scalar::I64, max: true },
            PrimOp::Arith { ty: Scalar::U32, op: ArithOp::Add, mode: ArithMode::Wrapping },
            PrimOp::Arith { ty: Scalar::I8, op: ArithOp::Mul, mode: ArithMode::Checked },
            PrimOp::Arith { ty: Scalar::Usize, op: ArithOp::Sub, mode: ArithMode::Saturating },
            PrimOp::Neg { ty: Scalar::I16, mode: ArithMode::Checked },
            PrimOp::Neg { ty: Scalar::U64, mode: ArithMode::Wrapping },
            PrimOp::CheckedDiv { ty: Scalar::I32 },
            PrimOp::CheckedRem { ty: Scalar::U8 },
            PrimOp::Shift { ty: Scalar::I64, op: ShiftOp::Shl, checked: true },
            PrimOp::Shift { ty: Scalar::U32, op: ShiftOp::Shr, checked: false },
            PrimOp::Rotate { ty: Scalar::U8, right: true },
            PrimOp::Bit { ty: Scalar::U16, op: BitOp::Xor },
            PrimOp::BitNot { ty: Scalar::Isize },
            PrimOp::BitScan { ty: Scalar::U32, op: BitScanOp::CountOnes },
            PrimOp::BitScan { ty: Scalar::U8, op: BitScanOp::SwapBytes },
            PrimOp::Cmp { ty: Scalar::Char, op: CmpOp::Ge },
            PrimOp::CharToU32,
            PrimOp::U32ToChar,
            PrimOp::Conv { from: Scalar::U8, to: Scalar::I64, mode: ConvMode::Total },
            PrimOp::Conv { from: Scalar::U64, to: Scalar::I32, mode: ConvMode::Checked },
            PrimOp::Conv { from: Scalar::F64, to: Scalar::I32, mode: ConvMode::Saturating },
            PrimOp::Conv { from: Scalar::I32, to: Scalar::U8, mode: ConvMode::Wrapping },
            PrimOp::Conv { from: Scalar::F32, to: Scalar::F64, mode: ConvMode::Total },
            PrimOp::Platform(PlatformOp::EnvGet),
            PrimOp::Platform(PlatformOp::EnvSet),
            PrimOp::Platform(PlatformOp::EnvUnset),
            PrimOp::Platform(PlatformOp::EnvList),
            PrimOp::Platform(PlatformOp::FsOpen),
            PrimOp::Platform(PlatformOp::FsFileRead),
            PrimOp::Platform(PlatformOp::FsFileWrite),
            PrimOp::Platform(PlatformOp::FsFileSeek),
            PrimOp::Platform(PlatformOp::FsFileReadAt),
            PrimOp::Platform(PlatformOp::FsFileFlush),
            PrimOp::Platform(PlatformOp::FsFileTruncate),
            PrimOp::Platform(PlatformOp::FsFileClose),
            PrimOp::Platform(PlatformOp::FsStatExt),
            PrimOp::Platform(PlatformOp::FsSymlink),
            PrimOp::Platform(PlatformOp::FsReadlink),
            PrimOp::Platform(PlatformOp::FsChmod),
            PrimOp::Platform(PlatformOp::FsGetwd),
            PrimOp::Platform(PlatformOp::FsChdir),
            PrimOp::Platform(PlatformOp::FsCanonicalize),
            PrimOp::Net(NetOp::TcpConnect),
            PrimOp::Net(NetOp::TcpConnectUntil),
            PrimOp::Net(NetOp::TcpConnectTimeout),
            PrimOp::Net(NetOp::SetReadTimeout),
            PrimOp::Net(NetOp::SetWriteTimeout),
            PrimOp::Net(NetOp::TcpListen),
            PrimOp::Net(NetOp::TcpAccept),
            PrimOp::Net(NetOp::ListenerAddr),
            PrimOp::Net(NetOp::ListenerClose),
            PrimOp::Net(NetOp::UdpSend),
            PrimOp::Net(NetOp::UdpBind),
            PrimOp::Net(NetOp::UdpRecvFrom),
            PrimOp::Net(NetOp::UdpSendTo),
            PrimOp::Net(NetOp::UdpAddr),
            PrimOp::Net(NetOp::UdpClose),
            PrimOp::Net(NetOp::UnixConnect),
            PrimOp::Net(NetOp::UnixListen),
            PrimOp::Net(NetOp::UnixDgramSend),
            PrimOp::Net(NetOp::Read),
            PrimOp::Net(NetOp::ReadUntil),
            PrimOp::Net(NetOp::Write),
            PrimOp::Net(NetOp::WriteUntil),
            PrimOp::Net(NetOp::Close),
            PrimOp::Net(NetOp::Resolve),
            PrimOp::Proc(ProcOp::Spawn),
            PrimOp::Proc(ProcOp::WriteStdin),
            PrimOp::Proc(ProcOp::CloseStdin),
            PrimOp::Proc(ProcOp::Read),
            PrimOp::Proc(ProcOp::Wait),
            PrimOp::Proc(ProcOp::Close),
            PrimOp::Proc(ProcOp::Pid),
            PrimOp::Proc(ProcOp::Kill),
            PrimOp::Pty(PtyOp::Open),
            PrimOp::Pty(PtyOp::Spawn),
            PrimOp::Pty(PtyOp::Read),
            PrimOp::Pty(PtyOp::Write),
            PrimOp::Pty(PtyOp::Wait),
            PrimOp::Pty(PtyOp::Close),
            PrimOp::Pty(PtyOp::Resize),
        ];
        for op in ops {
            let sym = op.symbol();
            assert_eq!(
                PrimOp::from_symbol(&sym),
                Some(op),
                "round trip failed for {sym}"
            );
        }
    }

    /// Conversion families follow the rules of section 7: the total family
    /// exists when the value is preserved (plus the rounding float
    /// directions), `wrapping` is integer-to-integer only, and float to
    /// integer is never total.
    #[test]
    fn conversion_family_validation() {
        let ok = PrimOp::from_symbol("cinch.prim.u8ToI32");
        assert_eq!(
            ok,
            Some(PrimOp::Conv { from: Scalar::U8, to: Scalar::I32, mode: ConvMode::Total })
        );
        assert!(PrimOp::from_symbol("cinch.prim.checkedU8ToI64").is_some());
        assert!(PrimOp::from_symbol("cinch.prim.saturatingF64ToI32").is_some());
        assert!(PrimOp::from_symbol("cinch.prim.wrappingU64ToU32").is_some());
        assert!(PrimOp::from_symbol("cinch.prim.i64ToF64").is_some());
        assert!(PrimOp::from_symbol("cinch.prim.f32ToF64").is_some());
        assert!(PrimOp::from_symbol("cinch.prim.f64ToF32").is_some());
        // No total form where values are lost, and none at all from a
        // float to an integer without a family.
        assert!(PrimOp::from_symbol("cinch.prim.i32ToU8").is_none());
        assert!(PrimOp::from_symbol("cinch.prim.u8ToI8").is_none());
        assert!(PrimOp::from_symbol("cinch.prim.f64ToI32").is_none());
        // Wrapping is integer-to-integer only.
        assert!(PrimOp::from_symbol("cinch.prim.wrappingF64ToI32").is_none());
        // Conversions never touch Char: `charToU32` and `u32ToChar` are
        // their own names.
        assert!(PrimOp::from_symbol("cinch.prim.charToU32").is_some());
        assert!(PrimOp::from_symbol("cinch.prim.u32ToChar").is_some());
        assert!(PrimOp::from_symbol("cinch.prim.checkedU32ToChar").is_none());
    }

    /// The declared primitive types (primitive types specification,
    /// sections 4 and 7): checked operations return `Option`, and there is
    /// no `Add` instance-level name for machine types.
    #[test]
    fn primitive_signatures() {
        let (args, res) = PrimOp::Arith {
            ty: Scalar::U8,
            op: ArithOp::Add,
            mode: ArithMode::Checked,
        }
        .sig();
        assert_eq!(args, vec![Ty::Prim(Scalar::U8), Ty::Prim(Scalar::U8)]);
        assert_eq!(res, Ty::Adt(crate::known::OPTION.into(), vec![Ty::Prim(Scalar::U8)]));
        let (_, res) = PrimOp::Arith {
            ty: Scalar::U8,
            op: ArithOp::Add,
            mode: ArithMode::Wrapping,
        }
        .sig();
        assert_eq!(res, Ty::Prim(Scalar::U8));
        let (args, res) = PrimOp::U32ToChar.sig();
        assert_eq!(args, vec![Ty::Prim(Scalar::U32)]);
        assert_eq!(res, Ty::Adt(crate::known::OPTION.into(), vec![Ty::Prim(Scalar::Char)]));
    }

    /// The legacy wrapping-64 `cinch.prim.*Int` family is retired: its
    /// symbols no longer resolve (the machine case is the P2 `*I64` and
    /// `*I8`-`*U64` families, the mathematical case is `cinch.runtime.*`).
    #[test]
    fn retired_int_family_does_not_resolve() {
        for name in [
            "addInt", "subInt", "mulInt", "divInt", "remInt", "negInt", "eqInt", "neInt", "ltInt",
            "leInt", "gtInt", "geInt",
        ] {
            assert!(
                PrimOp::from_symbol(&format!("cinch.prim.{name}")).is_none(),
                "cinch.prim.{name} must no longer resolve"
            );
        }
    }

    /// The mathematical and `Bytes` families (primitive types
    /// specification, section 1): bignum arithmetic on boxed words, the
    /// comparison prims returning the raw -1/0/1 immediate at `I64`, and
    /// `Nat`-typed `Bytes` helpers.
    #[test]
    fn bignum_and_bytes_signatures() {
        assert_eq!(
            PrimOp::Nat(NatOp::Add).sig(),
            (vec![Ty::Nat, Ty::Nat], Ty::Nat)
        );
        assert_eq!(
            PrimOp::Nat(NatOp::Cmp).sig(),
            (vec![Ty::Nat, Ty::Nat], Ty::Prim(Scalar::I64))
        );
        assert_eq!(PrimOp::Nat(NatOp::FromI64).sig(), (vec![Ty::Prim(Scalar::I64)], Ty::Nat));
        assert_eq!(PrimOp::Nat(NatOp::ToI64).sig(), (vec![Ty::Nat], Ty::Prim(Scalar::I64)));
        assert_eq!(PrimOp::Int(IntOp::Neg).sig(), (vec![Ty::Int], Ty::Int));
        assert_eq!(
            PrimOp::Int(IntOp::Cmp).sig(),
            (vec![Ty::Int, Ty::Int], Ty::Prim(Scalar::I64))
        );
        assert_eq!(PrimOp::Bytes(BytesOp::New).sig(), (vec![Ty::Nat], Ty::Bytes));
        assert_eq!(PrimOp::Bytes(BytesOp::Len).sig(), (vec![Ty::Bytes], Ty::Nat));
        assert_eq!(
            PrimOp::Bytes(BytesOp::Get).sig(),
            (vec![Ty::Bytes, Ty::Nat], Ty::Nat)
        );
        assert_eq!(
            PrimOp::Bytes(BytesOp::Set).sig(),
            (vec![Ty::Bytes, Ty::Nat, Ty::Nat], Ty::Unit)
        );
        assert_eq!(PrimOp::Bytes(BytesOp::Set).arity(), 3);
    }
}

#[cfg(test)]
mod join_instantiation_tests {
    use super::*;
    use std::collections::HashSet;

    #[crate::grows_stack]
    fn targets(body: &Core, scope: &mut Vec<(JoinId, usize)>, seen: &mut HashSet<JoinId>) {
        match body {
            Core::Join { id, params, body, rest } => {
                assert!(seen.insert(*id), "an actual insertion reused target {id:?}");
                targets(body, scope, seen);
                scope.push((*id, params.len()));
                targets(rest, scope, seen);
                scope.pop();
            }
            Core::Jump { id, args } => {
                let (_, arity) = scope.iter().rev().find(|(target, _)| target == id)
                    .unwrap_or_else(|| panic!("an inserted jump escaped its target {id:?}"));
                assert_eq!(*arity, args.len());
                for arg in args { targets(arg, scope, seen); }
            }
            _ => for child in child_slots_imm(body) { targets(child, scope, seen); },
        }
    }

    #[test]
    fn unfolded_template_and_substituted_values_own_distinct_targets() {
        let external = JoinId(77);
        let shared = JoinId(3);
        let parameter = LocalId(5);
        let value = LocalId(0);
        let condition = LocalId(1);
        let template = Core::Join {
            id: shared, params: vec![(parameter, Class::Raw)].into(),
            body: Box::new(Core::Var(parameter)),
            rest: Box::new(Core::If(
                Box::new(Core::Var(condition)),
                CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Jump { id: shared, args: vec![Core::Var(value)] }) })),
                CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Jump { id: external, args: vec![Core::Var(value)] }) })),
            )),
        };
        let bound = Core::Join {
            id: shared, params: Vec::new().into(), body: Box::new(Core::Int(7)),
            rest: Box::new(Core::Jump { id: shared, args: Vec::new() }),
        };
        let caller = Core::Jump { id: external, args: vec![Core::Var(LocalId(9))] };
        let mut next = fresh_identity_bound(&caller);
        assert_eq!(next, 78, "the fresh supply includes jump uses, not only local binders");
        let mut seen = HashSet::new();
        for _ in 0..2 {
            let copy = instantiate(&template, &HashSet::from([value, condition]),
                &HashMap::from([(value, bound.clone()), (condition, Core::Bool(true))]), &mut next, &[]);
            targets(&copy, &mut vec![(external, 1)], &mut seen);
            let Core::Join { id, params, body, .. } = &copy else { panic!("template target lost"); };
            assert!(id.0 >= 78);
            assert_eq!(params[0].1, Class::Raw);
            assert!(matches!(body.as_ref(), Core::Var(local) if *local == params[0].0));
        }
        assert_eq!(seen.len(), 6, "each template and both bound-value insertions need separate targets");
        let source = crate::cinch_corpus::source("src_core", "unfolded_template_and_substituted_values_own_distinct_targets");
        assert_eq!(crate::driver::run_source(source).expect("native driving keeps nested boolean target identities"), 0);
    }

    #[test]
    fn actual_unfolding_preserves_guard_order_and_strict_argument_values() {
        let source = crate::cinch_corpus::source("src_core", "actual_unfolding_preserves_guard_order_and_strict_argument_values");
        let checked = crate::driver::check_sources(source, "<unfolded-matrix-consumer>")
            .expect("the actual source consumer checks");
        for function in &checked.fns {
            targets(&function.body, &mut Vec::new(), &mut HashSet::new());
        }
        let (residual, _) = optimize(&checked, &TargetProfile::native())
            .expect("the actual supercompiler produces a checked residual");
        for function in &residual.fns {
            targets(&function.body, &mut Vec::new(), &mut HashSet::new());
        }
        assert_eq!(crate::driver::run_program(&checked, &TargetProfile::native())
            .expect("actual native optimization and LLVM execute guarded nested calls"), 0);
    }
}


#[cfg(test)]
mod production_source_copy_tests {
    use super::*;

    #[test]
    fn actual_instantiate_and_renumber_compose_source_binder_edges() {
        let original = FnDef {
            id: GlobalId::new("Input.alpha"), params: vec!["flag".into()].into(),
            body: Core::Let(LocalId(27), Class::Raw, Box::new(Core::Var(LocalId(0))), Box::new(Core::Var(LocalId(27)))),
            prim: None, ctor: None, hints: FnHints::default(), meta: FnMeta::default(),
            repr: UnitRepr { params: vec![Class::Raw].into(), ..Default::default() },
        };
        let mut projection = crate::production_provenance::ProductionSourceProjection::from_input(&Program::from_functions(vec![original.clone()]));
        let target = GlobalId::new("actual-copy");
        projection.generated(&target, 0);
        let mut trace = HashMap::new();
        let mut next = 100;
        let copied = instantiate_projected(&original.body, &HashSet::from([LocalId(0)]),
            &HashMap::from([(LocalId(0), Core::Bool(true))]), &mut next, &[], Some(&mut trace));
        projection.copy_locals(&original.id, &target, &trace);
        assert_eq!(projection.source_local(&target, LocalId(100)).unwrap(), (&original.id, LocalId(27)));
        assert!(projection.source_local(&target, LocalId(27)).is_err(), "old numeric identity is not inherited");
        let mut renumbered = HashMap::new();
        let body = renumber_core_projected(&copied, 0, Some(&mut renumbered));
        projection.rename_unit(&target, &renumbered, 0);
        assert!(matches!(body, Core::Let(LocalId(0), _, _, _)));
        assert_eq!(projection.source_local(&target, LocalId(0)).unwrap(), (&original.id, LocalId(27)));
        assert!(projection.source_local(&target, LocalId(100)).is_err());
        assert!(projection.source_parameter(&target, 0).is_err());
    }
}

#[cfg(test)]
mod require_cond_tests {
    use super::*;
    use std::collections::{BTreeSet, HashMap, HashSet};

    fn dummy_driver<'a>(
        caller: &'a FnDef,
        cx: &'a OptCx,
        index: &'a HashMap<String, usize>,
        def_sizes: &'a HashMap<String, usize>,
        rule_interner: &'a mut crate::meta_eval::TwoTierInterner,
        rule_tree: &'a crate::discr_tree::DiscrTree,
    ) -> Driver<'a> {
        static EMPTY_UNITS: std::collections::BTreeMap<String, ImportedUnitAbi> =
            std::collections::BTreeMap::new();
        static EMPTY_DICTS: std::collections::BTreeMap<String, ImportedDictionaryAbi> =
            std::collections::BTreeMap::new();
        Driver {
            projection: None,
            cx,
            defs: DefTable { fns: &[], index },
            def_sizes,
            instances: &[],
            imported_units: &EMPTY_UNITS,
            imported_dictionaries: &EMPTY_DICTS,
            rules: &[],
            rule_tree,
            rule_interner,
            active_guards: Vec::new(),
            let_aliases: HashMap::new(),
            caller,
            stack: Vec::new(),
            sites: Vec::new(),
            fused: Vec::new(),
            new_fns: Vec::new(),
            fuse_counter: 0,
            fresh: 100,
            changed: false,
            fuel_left: 64,
            fuel_reported: false,
            residual_limit: 4096,
        }
    }

    #[test]
    fn sound_require_cond_variants_check_accurately() {
        let mut fn_effects = HashMap::new();
        fn_effects.insert(
            "Mod.read_io".to_string(),
            BTreeSet::from(["IO".to_string()]),
        );
        fn_effects.insert(
            "Mod.pure_fn".to_string(),
            BTreeSet::new(),
        );
        let cx = OptCx {
            pure: HashMap::new(),
            ctors: FoldCtors { none: None, some: None },
            usize_bits: 64,
            opaque: HashSet::new(),
            fn_effects,
        };
        let caller = FnDef {
            id: GlobalId::new("Mod.caller"),
            params: vec!["x".into()].into(),
            body: Core::Unit,
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta {
                param_refinements: vec![(0, "NonZero x".to_string())],
                ..Default::default()
            },
            repr: UnitRepr { params: vec![Class::Raw].into(), ..Default::default() },
        };
        let defs = HashMap::new();
        let sizes = HashMap::new();
        let mut interner = crate::meta_eval::TwoTierInterner::new();
        let tree = crate::discr_tree::DiscrTreeBuilder::new().freeze();
        let mut drv = dummy_driver(&caller, &cx, &defs, &sizes, &mut interner, &tree);

        let binds = HashMap::from([(LocalId(0), Core::Var(LocalId(0)))]);

        // EffectDisjoint: two holes commute only when their effects are disjoint.
        let pure_call = || {
            Core::App(Box::new(Core::Global(GlobalId::new("Mod.pure_fn"), Vec::new())), vec![Core::Int(1)])
        };
        let io_call = || {
            Core::App(Box::new(Core::Global(GlobalId::new("Mod.read_io"), Vec::new())), vec![Core::Int(1)])
        };
        let pure_binds = HashMap::from([(LocalId(0), pure_call()), (LocalId(1), io_call())]);
        let io_binds = HashMap::from([(LocalId(0), io_call()), (LocalId(1), io_call())]);
        let eff_cond = RequireCond::EffectDisjoint { holes: vec![LocalId(0), LocalId(1)] };
        assert!(drv.check_cond(&eff_cond, &pure_binds).is_ok());
        assert!(drv.check_cond(&eff_cond, &io_binds).is_err());

        // GuardDominated with arg_holes + let alias resolution
        drv.let_aliases.insert(LocalId(5), Core::Var(LocalId(0)));
        drv.active_guards.push(ActiveGuard {
            cond_fn: "Mod.is_ok".into(),
            args: vec![Core::Var(LocalId(5))],
            sense: true,
        });
        let gcond = RequireCond::GuardDominated {
            cond_fn: "Mod.is_ok".into(),
            arg_holes: vec![Some(LocalId(0))],
            sense: true,
        };
        assert!(drv.check_cond(&gcond, &binds).is_ok());
        let mismatch_binds = HashMap::from([(LocalId(0), Core::Var(LocalId(1)))]);
        assert!(drv.check_cond(&gcond, &mismatch_binds).is_err());

        // A guard on a same-named function from another module does not dominate.
        let other_module = RequireCond::GuardDominated {
            cond_fn: "Other.is_ok".into(),
            arg_holes: vec![Some(LocalId(0))],
            sense: true,
        };
        assert!(drv.check_cond(&other_module, &binds).is_err());
        // A guard argument the rule does not bind cannot be compared, so it refuses.
        let unbound_arg = RequireCond::GuardDominated {
            cond_fn: "Mod.is_ok".into(),
            arg_holes: vec![None],
            sense: true,
        };
        assert!(drv.check_cond(&unbound_arg, &binds).is_err());

        // RefinementCmp decides only integer literals.
        let positive = RequireCond::RefinementCmp {
            op: CmpOp::Gt,
            lhs: CondOperand::Hole(LocalId(0)),
            rhs: CondOperand::Int(0),
        };
        let lit = |k| HashMap::from([(LocalId(0), Core::Int(k))]);
        assert!(drv.check_cond(&positive, &lit(3)).is_ok());
        assert!(drv.check_cond(&positive, &lit(0)).is_err());
        assert!(drv.check_cond(&positive, &lit(-7)).is_err());
        // A variable operand is not decided, even under the parameter's refinement.
        assert!(drv.check_cond(&positive, &binds).is_err());

        assert!(drv.check_cond(&RequireCond::All(vec![eff_cond, gcond]), &pure_binds).is_err());
        assert!(drv.check_cond(&RequireCond::GuardDominated { cond_fn: "Mod.is_ok".into(), arg_holes: vec![Some(LocalId(0))], sense: true }, &binds).is_ok());
    }

    #[test]
    fn template_prim_symbols_roundtrip() {
        let ops = [
            PrimOp::Ev { op: EvOp::IsYielding, class: Class::Raw },
            PrimOp::Ev { op: EvOp::Abort, class: Class::Param(0) },
            PrimOp::Ev { op: EvOp::Capture, class: Class::Obj },
            PrimOp::Ev { op: EvOp::TakeYieldArg, class: Class::Val { size: 16, align: 8 } },
            PrimOp::Conc(ConcOp::WithScope),
            PrimOp::Conc(ConcOp::JoinN(3)),
            PrimOp::Conc(ConcOp::RunBlockingWithCancel),
            PrimOp::Par { op: ParOp::Workers, classes: [Class::Raw, Class::Raw] },
            PrimOp::Par { op: ParOp::Both, classes: [Class::Param(0), Class::Obj] },
            PrimOp::Par { op: ParOp::MapArray, classes: [Class::TObj, Class::Raw] },
            PrimOp::ApplyErased,
            PrimOp::Eval,
            PrimOp::WordCmp { op: CmpOp::Lt, unsigned: true },
            PrimOp::WordOp { op: WordOp::TagOr },
            PrimOp::Value(ValOp::RefAsPtr),
        ];
        for op in ops {
            assert_eq!(PrimOp::from_symbol(&op.symbol()), Some(op), "roundtrip failed for {:?}", op);
        }
    }
}
