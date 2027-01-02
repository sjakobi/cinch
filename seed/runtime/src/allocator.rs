//! Scoped heap & custom allocator runtime (`mem/heap`, `mem/slab`, `In r a`,
//! `Handle r`, `Instance`, `#[global-heap]`), $O(1)$ self-identifying block
//! ownership headers, and $O(1)$-stack 25-kind iterative graph promotion.
//!
//! ## Master UAF Defense Invariant
//!
//! Every live scoped heap activation on a fiber carries a lexical depth
//! $d \in \{1, \dots, D\}$, while root `heap/global`, `.rodata`/Flash statics,
//! and refcounted `heap/Instance` heaps have depth $d = 0$:
//!
//! 1. **Immutable blocks:** No immutable block at depth $d_p$ ever retains a
//!    pointer to a block at depth $d_c > d_p$.
//! 2. **Mutable cells (`KIND_ARRAY` / `Slots`):** Word 0 packs `horizon: u16`
//!    in bits 32..48. Stores promote any element with $d_c > \text{horizon}$
//!    (via `cinch_slots_write_barrier` / `cinch_array_set_inplace`), and an
//!    escaping array lowers its `horizon` and promotes deeper slots in place.
//! 3. **Refcounted `heap/Instance` ($d = 0$):** Keeps a single race-free
//!    `total_refs = handle_rc + live_blocks` counter (`AtomicUsize`), so the
//!    backing slab cannot unmap until both every handle AND every surviving
//!    allocated block have dropped.
//! 4. **Fast-path isolation:** Entering any scoped heap or custom
//!    `#[global-heap]` nulls `@CINCH_FAST_SOLE_HEAP_V2` and increments
//!    `@CINCH_SCOPED_HEAPS_ACTIVE` only on per-thread `0 <-> 1` outer
//!    transitions (zero MESI ping-pong on nested scopes).

use std::alloc::Layout;
use std::cell::Cell;
use std::ptr::null_mut;
use std::sync::atomic::{
    fence, AtomicBool, AtomicPtr, AtomicUsize,
    Ordering::{AcqRel, Acquire, Relaxed, Release},
};

use crate::block::{
    self, CODE_PREFIX_WORDS, HEADER_BYTES, KIND_ARRAY, KIND_ATOMIC, KIND_BOXED_SCALAR, KIND_BYTES,
    KIND_BYTES_MAPPED, KIND_BYTES_STATIC, KIND_BYTES_VIEW, KIND_CHANNEL, KIND_CLOSURE, KIND_CODE,
    KIND_COLUMNAR, KIND_CTOR, KIND_DICT, KIND_FINALIZED, KIND_FREED, KIND_INT, KIND_KNOT,
    KIND_LAST, KIND_MEMO, KIND_MVAR, KIND_NAT, KIND_NONE, KIND_RAW, KIND_RWLOCK, KIND_SELECT,
    KIND_SYM, KIND_TENSOR, KIND_TVAR, LAYOUT_BIG, MEMO_OWNED_WORD, RC_FRESH, RC_IMMORTAL,
    SCAN_OBJ, SCAN_TOBJ, header_kind, header_layout, kind, layout, rc, shape_escaped,
};
use crate::bytes::{ByteView, Bytes};
use crate::effects;
use crate::escape::{self, EscapeFrame, STATUS_OK};
use crate::pool::{scrub_bytes_volatile, zero_bytes, FixedPool};
use crate::sys::{cache_line_bytes, page_size, untag_addr};

const _: () = assert!(KIND_LAST == 25, "update exhaustive 25-kind evacuation match when adding KIND_*");

/// Minimum payload alignment floor across all targets (including 32-bit).
pub(crate) const MIN_BLOCK_ALIGN: usize = 8;
/// Pointer tag mask for 8-byte-aligned `TObj` words (`0b110`).
const PTR_TAG_MASK: i64 = 6;

/// Multi-argument closure apply stub ABI (`word 0` of a closure block).
type ApplyStub = unsafe extern "C" fn(i64, i64, *mut i64) -> i64;

#[inline]
unsafe fn apply_args(clo: i64, argv: &mut [i64]) -> i64 {
    unsafe { crate::rc::cinch_dup(clo) };
    let code = unsafe { *(clo as usize as *const i64) };
    let stub: ApplyStub = unsafe { std::mem::transmute(code as usize) };
    unsafe { stub(clo, argv.len() as i64, argv.as_mut_ptr()) }
}

/// Static immortal closure header+body used as a zero-allocation `KIND_FINALIZED`
/// reclaimer for runtime-owned `HeapSpec`, `HeapInstance`, and owned `Slab` values.
#[repr(C, align(8))]
struct StaticReclaimer {
    header: u64,
    stub: ApplyStub,
    arity: i64,
    filled: i64,
}

// SAFETY: `StaticReclaimer` is immutable static metadata.
unsafe impl Sync for StaticReclaimer {}

impl StaticReclaimer {
    const fn new(stub: ApplyStub) -> Self {
        Self {
            header: block::static_header(KIND_CLOSURE, block::shape_field(0, 0)),
            stub,
            arity: 1,
            filled: 0,
        }
    }

    #[inline(always)]
    fn word(&'static self) -> i64 {
        (&raw const self.stub) as usize as i64
    }
}

/// Unwrap either a raw closure word (or `0` for `None`) or a boxed Cinch
/// `Option` closure (`None` = tag 0 or immediate odd word, `Some clo` = tag 1).
#[inline]
unsafe fn unwrap_opt_closure(w: i64) -> i64 {
    if w == 0 || (w & 1) != 0 {
        return 0;
    }
    let p = w as usize as *const u8;
    let h = unsafe { block::read_header(p) };
    match kind(h) {
        KIND_CLOSURE => w,
        KIND_CTOR => {
            if unsafe { block::ctor_tag_of(p) } == 1 {
                unsafe { p.cast::<i64>().read() }
            } else {
                0
            }
        }
        _ => 0,
    }
}

// ===========================================================================
// `no_std`-compatible deterministic FxHash table (zero `getrandom` / `RandomState`)
// ===========================================================================

#[inline(always)]
fn fx_hash_usize(k: usize) -> usize {
    #[cfg(target_pointer_width = "64")]
    const K: usize = 0x517c_c1b7_2722_0a95;
    #[cfg(target_pointer_width = "32")]
    const K: usize = 0x9e37_79b9;
    let h = k.wrapping_mul(K);
    h ^ (h >> (usize::BITS / 2))
}

/// Deterministic open-addressed map `usize -> i64` (`0` = empty key sentinel).
/// Allocates backing storage on the Rust heap without touching `getrandom`.
struct FxMap {
    entries: Vec<(usize, i64)>,
    len: usize,
}

impl FxMap {
    const fn new() -> Self {
        Self {
            entries: Vec::new(),
            len: 0,
        }
    }

    fn clear(&mut self) {
        if self.len > 0 {
            self.entries.fill((0, 0));
            self.len = 0;
        }
    }

    fn grow(&mut self) {
        let new_cap = if self.entries.is_empty() {
            64
        } else {
            self.entries.len() * 2
        };
        let old = std::mem::replace(&mut self.entries, vec![(0, 0); new_cap]);
        let mask = new_cap - 1;
        for (k, v) in old {
            if k != 0 {
                let mut i = fx_hash_usize(k) & mask;
                while self.entries[i].0 != 0 {
                    i = (i + 1) & mask;
                }
                self.entries[i] = (k, v);
            }
        }
    }

    #[inline]
    fn get(&self, key: usize) -> Option<i64> {
        if self.len == 0 || key == 0 {
            return None;
        }
        let mask = self.entries.len() - 1;
        let mut i = fx_hash_usize(key) & mask;
        loop {
            let (k, v) = self.entries[i];
            if k == key {
                return Some(v);
            }
            if k == 0 {
                return None;
            }
            i = (i + 1) & mask;
        }
    }

    #[inline]
    fn insert(&mut self, key: usize, val: i64) {
        debug_assert_ne!(key, 0);
        if self.entries.is_empty() || (self.len + 1) * 10 >= self.entries.len() * 7 {
            self.grow();
        }
        let mask = self.entries.len() - 1;
        let mut i = fx_hash_usize(key) & mask;
        loop {
            let k = self.entries[i].0;
            if k == 0 {
                self.entries[i] = (key, val);
                self.len += 1;
                return;
            }
            if k == key {
                self.entries[i].1 = val;
                return;
            }
            i = (i + 1) & mask;
        }
    }
}

/// Deterministic open-addressed set of canonical (`untag_addr`) addresses.
struct FxSet {
    keys: Vec<usize>,
    len: usize,
}

impl FxSet {
    const TOMBSTONE: usize = 1;

    const fn new() -> Self {
        Self {
            keys: Vec::new(),
            len: 0,
        }
    }

    fn grow(&mut self) {
        let new_cap = if self.keys.is_empty() {
            32
        } else {
            self.keys.len() * 2
        };
        let old = std::mem::replace(&mut self.keys, vec![0; new_cap]);
        let mask = new_cap - 1;
        for k in old {
            if k > Self::TOMBSTONE {
                let mut i = fx_hash_usize(k) & mask;
                while self.keys[i] != 0 {
                    i = (i + 1) & mask;
                }
                self.keys[i] = k;
            }
        }
    }

    fn contains(&self, key: usize) -> bool {
        if self.len == 0 || key <= Self::TOMBSTONE {
            return false;
        }
        let mask = self.keys.len() - 1;
        let mut i = fx_hash_usize(key) & mask;
        loop {
            let k = self.keys[i];
            if k == key {
                return true;
            }
            if k == 0 {
                return false;
            }
            i = (i + 1) & mask;
        }
    }

    fn insert(&mut self, key: usize) -> bool {
        if key <= Self::TOMBSTONE {
            return false;
        }
        if self.keys.is_empty() || (self.len + 1) * 10 >= self.keys.len() * 7 {
            self.grow();
        }
        let mask = self.keys.len() - 1;
        let mut i = fx_hash_usize(key) & mask;
        let mut first_tomb: Option<usize> = None;
        loop {
            let k = self.keys[i];
            if k == key {
                return false;
            }
            if k == Self::TOMBSTONE && first_tomb.is_none() {
                first_tomb = Some(i);
            }
            if k == 0 {
                let slot = first_tomb.unwrap_or(i);
                self.keys[slot] = key;
                self.len += 1;
                return true;
            }
            i = (i + 1) & mask;
        }
    }

    fn remove(&mut self, key: usize) -> bool {
        if self.len == 0 || key <= Self::TOMBSTONE {
            return false;
        }
        let mask = self.keys.len() - 1;
        let mut i = fx_hash_usize(key) & mask;
        loop {
            let k = self.keys[i];
            if k == key {
                self.keys[i] = Self::TOMBSTONE;
                self.len -= 1;
                return true;
            }
            if k == 0 {
                return false;
            }
            i = (i + 1) & mask;
        }
    }
}

// ===========================================================================
// Inline $O(1)$ block ownership metadata (`ScopedBlockMeta`)
// ===========================================================================

/// Bit in [`ScopedBlockMeta::align_and_flags`] recording that `base` starts
/// with an extra 8-byte pre-header word (`ext` descriptor or `LAYOUT_BIG` length).
const META_HAS_EXT_BIT: u64 = 1 << 2;
/// Bit in [`ScopedBlockMeta::align_and_flags`] recording that `LIVE.reserved`
/// was charged for this block individually (e.g. `Limit`/`Budget` global-backed)
/// and must be discharged on free.
const META_CHARGE_LIVE_BIT: u64 = 1 << 3;
const META_ALIGN_SHIFT: u32 = 4;

/// Inline metadata placed immediately before `base` for every mortal block
/// allocated through a [`ScopedAllocator`] or [`HeapInstance`].
///
/// The final field `tagged_size` sits at `base - 8` with bit 0 set (`1`),
/// distinguishing scoped blocks from global prefixed blocks (`bit 0 == 0`) in
/// one load. `raw_ptr` preserves full pointer provenance (CHERI/MTE safe).
#[repr(C)]
struct ScopedBlockMeta {
    prev: *mut ScopedBlockMeta,
    next: *mut ScopedBlockMeta,
    owner: *mut ScopedAllocator,
    raw_ptr: *mut u8,
    raw_total: usize,
    #[cfg(target_pointer_width = "32")]
    _pad: usize,
    /// `(align << 4) | (charge_live << 3) | (has_ext << 2) | (raw_src_tag & 3)`
    align_and_flags: u64,
    /// `(block_size << 1) | 1` — must remain the last field (`base - 8`).
    tagged_size: u64,
}

const META_BYTES: usize = std::mem::size_of::<ScopedBlockMeta>();
const _: () = assert!(META_BYTES % 8 == 0, "PREFIX_BYTES must stay 8-byte aligned");
const _: () = assert!(
    std::mem::offset_of!(ScopedBlockMeta, tagged_size) == META_BYTES - 8,
    "tagged_size must sit at base - 8"
);

/// Checked head + tail raw allocation size for a `size`-byte block aligned to
/// `align.max(MIN_BLOCK_ALIGN)`.
#[inline(always)]
const fn raw_total_for(size: usize, align: usize) -> Option<usize> {
    let align = if align < MIN_BLOCK_ALIGN {
        MIN_BLOCK_ALIGN
    } else {
        align
    };
    if !align.is_power_of_two() {
        return None;
    }
    let pad = align - MIN_BLOCK_ALIGN;
    match size.checked_add(META_BYTES) {
        Some(n) => n.checked_add(pad),
        None => None,
    }
}

#[inline(always)]
unsafe fn meta_of(base: *const u8) -> *mut ScopedBlockMeta {
    unsafe { (base as *mut ScopedBlockMeta).sub(1) }
}

#[inline(always)]
unsafe fn base_of_meta(meta: *mut ScopedBlockMeta) -> *mut u8 {
    unsafe { meta.add(1).cast::<u8>() }
}

#[inline(always)]
unsafe fn payload_of_meta(meta: *mut ScopedBlockMeta) -> *mut u8 {
    let base = unsafe { base_of_meta(meta) };
    let prefix = if (unsafe { (*meta).align_and_flags } & META_HAS_EXT_BIT) != 0 {
        2 * HEADER_BYTES
    } else {
        HEADER_BYTES
    };
    unsafe { base.add(prefix) }
}

/// Count of live custom/slab scoped blocks whose address falls inside
/// `small::Heap` or `STARTUP_POOL`. Uses `Acquire`/`Release` ordering for weak
/// memory architectures (ARM/RISC-V/POWER) and `untag_addr` for TBI/MTE.
static OVERLAPPING_SCOPED_COUNT: AtomicUsize = AtomicUsize::new(0);
static OVERLAPPING_SCOPED_BASES: std::sync::LazyLock<std::sync::RwLock<FxSet>> =
    std::sync::LazyLock::new(|| std::sync::RwLock::new(FxSet::new()));

#[inline(always)]
pub(crate) fn is_overlapping_scoped_base(base: *const u8) -> bool {
    if OVERLAPPING_SCOPED_COUNT.load(Acquire) == 0 {
        return false;
    }
    let canon = untag_addr(base as usize);
    OVERLAPPING_SCOPED_BASES
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .contains(canon)
}

#[inline(always)]
fn remove_overlapping_scoped_base(base: *const u8) {
    if OVERLAPPING_SCOPED_COUNT.load(Acquire) == 0 {
        return;
    }
    if crate::small::owns(base) || crate::pool::startup_owns(base) {
        let canon = untag_addr(base as usize);
        let removed = OVERLAPPING_SCOPED_BASES
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .remove(canon);
        if removed {
            OVERLAPPING_SCOPED_COUNT.fetch_sub(1, Release);
        }
    }
}

/// Initialize a [`ScopedBlockMeta`] inside `[raw .. raw + raw_total)` for a
/// `size`-byte block aligned to `align`, preserving full pointer provenance,
/// linking it into `owner`'s intrusive mortal list in $O(1)$, and returning `base`.
#[inline]
#[allow(clippy::too_many_arguments)]
unsafe fn init_scoped_meta(
    owner: *mut ScopedAllocator,
    raw: *mut u8,
    raw_total: usize,
    size: usize,
    align: usize,
    src_tag: usize,
    charge_live: bool,
    zeroed: bool,
    uncached: bool,
) -> *mut u8 {
    let align = align.max(MIN_BLOCK_ALIGN);
    let raw_addr = untag_addr(raw as usize);
    let base_addr = (raw_addr + META_BYTES).next_multiple_of(align);
    let delta = base_addr - raw_addr;
    let base = raw.wrapping_add(delta);
    let meta = unsafe { meta_of(base) };
    let flags = ((align as u64) << META_ALIGN_SHIFT)
        | (if charge_live { META_CHARGE_LIVE_BIT } else { 0 })
        | ((src_tag as u64) & 3);
    unsafe {
        (*owner).lock_if_sync();
        let head = (*owner).mortal_head;
        meta.write(ScopedBlockMeta {
            prev: null_mut(),
            next: head,
            owner,
            raw_ptr: raw,
            raw_total,
            #[cfg(target_pointer_width = "32")]
            _pad: 0,
            align_and_flags: flags,
            tagged_size: ((size as u64) << 1) | 1,
        });
        if !head.is_null() {
            (*head).prev = meta;
        }
        (*owner).mortal_head = meta;
        if !(*owner).instance.is_null() {
            (*(*owner).instance).total_refs.fetch_add(1, Relaxed);
        }
        (*owner).unlock_if_sync();
        if zeroed {
            zero_bytes(base, size, uncached);
        }
    }
    if crate::small::owns(base) || crate::pool::startup_owns(base) {
        let inserted = OVERLAPPING_SCOPED_BASES
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(untag_addr(base as usize));
        if inserted {
            OVERLAPPING_SCOPED_COUNT.fetch_add(1, Release);
        }
    }
    base
}

/// Unlink `meta` from `owner.mortal_head` in $O(1)$ (caller holds `owner` lock if synced).
#[inline]
unsafe fn unlink_scoped_meta_locked(owner: *mut ScopedAllocator, meta: *mut ScopedBlockMeta) {
    let prev = unsafe { (*meta).prev };
    let next = unsafe { (*meta).next };
    if !prev.is_null() {
        unsafe { (*prev).next = next };
    } else if unsafe { (*owner).mortal_head } == meta {
        unsafe { (*owner).mortal_head = next };
    }
    if !next.is_null() {
        unsafe { (*next).prev = prev };
    }
    unsafe {
        (*meta).prev = null_mut();
        (*meta).next = null_mut();
    }
}

/// Whether `base` is a mortal heap block carrying an inline [`ScopedBlockMeta`].
#[inline(always)]
unsafe fn has_scoped_meta(base: *const u8) -> bool {
    if is_overlapping_scoped_base(base) {
        return true;
    }
    !crate::small::owns(base)
        && !crate::pool::startup_owns(base)
        && (unsafe { base.sub(8).cast::<u64>().read() } & 1) != 0
}

// ===========================================================================
// Slab descriptor & inline 1-bit-per-word occupancy bitmap
// ===========================================================================

const SLAB_FLAG_UNCACHED: usize = 1 << 0;
const SLAB_FLAG_STATIC: usize = 1 << 1;
const SLAB_FLAG_OWNED_MMAP: usize = 1 << 2;

/// Runtime descriptor behind `mem/heap.Slab` (`KIND_RAW` payload).
#[repr(C)]
#[derive(Clone, Copy)]
struct SlabDesc {
    base: *mut u8,
    len: usize,
    flags: usize,
}

impl SlabDesc {
    #[inline]
    fn is_uncached(&self) -> bool {
        (self.flags & SLAB_FLAG_UNCACHED) != 0
    }
}

/// Read the [`SlabDesc`] from a `KIND_RAW` slab word, faulting on corrupt input.
unsafe fn read_slab(slab_word: i64) -> SlabDesc {
    if slab_word == 0 || (slab_word & 7) != 0 {
        crate::abi::panic_exit(b"compiler bug: corrupt Slab handle");
    }
    let p = slab_word as usize as *const u8;
    if kind(unsafe { block::read_header(p) }) != KIND_RAW {
        crate::abi::panic_exit(b"compiler bug: expected Slab block");
    }
    unsafe { p.cast::<SlabDesc>().read() }
}

/// Allocate a root-pinned `KIND_RAW` block holding a [`SlabDesc`].
fn alloc_slab_word(desc: SlabDesc) -> i64 {
    let p = unsafe {
        block::allocate_aligned_in(
            Some(null_mut()),
            std::mem::size_of::<SlabDesc>(),
            8,
            KIND_RAW,
            RC_FRESH,
            false,
        )
    };
    unsafe { p.cast::<SlabDesc>().write(desc) };
    p as usize as i64
}

/// Inline 1-bit-per-word occupancy bitmap carved from the tail of a `Slab` for
/// `heap/from-slab` / `heap/from-slab-on` (zero external allocations).
struct SlabBitmap {
    /// Start of the usable slab region `[usable_base .. usable_base + usable_bytes)`.
    usable_base: *mut u8,
    usable_bytes: usize,
    /// Inline bitmap words at `[usable_base + usable_bytes ..)` (1 bit per 8-byte word).
    bitmap: *mut u64,
    bitmap_words: usize,
    uncached: bool,
}

impl SlabBitmap {
    /// Partition `[slab_base .. slab_base + slab_len)` into usable region +
    /// inline 1-bit-per-word occupancy bitmap, zeroing the bitmap.
    unsafe fn init(slab_base: *mut u8, slab_len: usize, uncached: bool) -> Option<Self> {
        if slab_base.is_null() {
            return None;
        }
        let base_addr = untag_addr(slab_base as usize);
        let aligned_addr = base_addr.checked_next_multiple_of(8)?;
        let off = aligned_addr - base_addr;
        if off >= slab_len {
            return None;
        }
        let total_words = (slab_len - off) / 8;
        if total_words < 4 {
            return None;
        }
        // Each bitmap u64 covers 64 usable words => ratio 65 total words per 64 usable.
        let bm_words = total_words.div_ceil(65);
        let usable_words = total_words - bm_words;
        if usable_words == 0 {
            return None;
        }
        let usable_base = slab_base.wrapping_add(off);
        let usable_bytes = usable_words * 8;
        let bitmap = usable_base.wrapping_add(usable_bytes).cast::<u64>();
        unsafe { zero_bytes(bitmap.cast::<u8>(), bm_words * 8, uncached) };
        Some(Self {
            usable_base,
            usable_bytes,
            bitmap,
            bitmap_words: bm_words,
            uncached,
        })
    }

    #[inline]
    fn word_range(&self, offset: usize, len: usize) -> Option<(usize, usize)> {
        if offset % 8 != 0 || len == 0 {
            return None;
        }
        let end = offset.checked_add(len)?;
        if end > self.usable_bytes {
            return None;
        }
        let start_w = offset / 8;
        let end_w = end.div_ceil(8);
        if end_w > self.usable_bytes / 8 {
            return None;
        }
        Some((start_w, end_w))
    }

    #[inline]
    unsafe fn read_bm(&self, idx: usize) -> u64 {
        debug_assert!(idx < self.bitmap_words);
        if self.uncached {
            unsafe { self.bitmap.add(idx).read_volatile() }
        } else {
            unsafe { self.bitmap.add(idx).read() }
        }
    }

    #[inline]
    unsafe fn write_bm(&self, idx: usize, val: u64) {
        debug_assert!(idx < self.bitmap_words);
        if self.uncached {
            unsafe { self.bitmap.add(idx).write_volatile(val) }
        } else {
            unsafe { self.bitmap.add(idx).write(val) }
        }
    }

    /// Verify all words in `[start_w .. end_w)` are free (0) and mark them occupied (1).
    /// Returns `false` if ANY word was already occupied (overlap bug in custom `SlabOps`).
    unsafe fn mark_occupied(&self, offset: usize, len: usize) -> Result<bool, ()> {
        let Some((start_w, end_w)) = self.word_range(offset, len) else {
            return Err(());
        };
        for w in start_w..end_w {
            let word = unsafe { self.read_bm(w / 64) };
            if (word & (1u64 << (w % 64))) != 0 {
                return Ok(false);
            }
        }
        for w in start_w..end_w {
            let idx = w / 64;
            let cur = unsafe { self.read_bm(idx) };
            unsafe { self.write_bm(idx, cur | (1u64 << (w % 64))) };
        }
        Ok(true)
    }

    /// Verify all words in `[start_w .. end_w)` are occupied (1) and mark them free (0).
    unsafe fn mark_free(&self, offset: usize, len: usize) -> bool {
        let Some((start_w, end_w)) = self.word_range(offset, len) else {
            return false;
        };
        for w in start_w..end_w {
            let idx = w / 64;
            let bit = 1u64 << (w % 64);
            let cur = unsafe { self.read_bm(idx) };
            if (cur & bit) == 0 {
                return false;
            }
            unsafe { self.write_bm(idx, cur & !bit) };
        }
        true
    }

    /// Update occupancy bits for an in-place resize at `offset` from `old_len` to `new_len`.
    unsafe fn resize_range(&self, offset: usize, old_len: usize, new_len: usize) -> bool {
        let Some((old_start, old_end)) = self.word_range(offset, old_len) else {
            return false;
        };
        let Some((new_start, new_end)) = self.word_range(offset, new_len) else {
            return false;
        };
        if old_start != new_start {
            return false;
        }
        if new_end > old_end {
            for w in old_end..new_end {
                let cur = unsafe { self.read_bm(w / 64) };
                if (cur & (1u64 << (w % 64))) != 0 {
                    return false;
                }
            }
            for w in old_end..new_end {
                let idx = w / 64;
                let cur = unsafe { self.read_bm(idx) };
                unsafe { self.write_bm(idx, cur | (1u64 << (w % 64))) };
            }
        } else if new_end < old_end {
            for w in new_end..old_end {
                let idx = w / 64;
                let cur = unsafe { self.read_bm(idx) };
                unsafe { self.write_bm(idx, cur & !(1u64 << (w % 64))) };
            }
        }
        true
    }
}

// ===========================================================================
// Warm 64 KiB TLS bump chunk cache & `heap/loop` 256 KiB spike cap
// ===========================================================================

const MIN_BUMP_CHUNK: usize = 64 << 10;
const MAX_BUMP_CHUNK: usize = 64 << 20;
const WARM_BUMP_CAP: usize = 64 << 10;
const LOOP_RETAIN_CAP: usize = 256 << 10;

struct WarmBumpCache {
    base: Cell<*mut u8>,
    cap: Cell<usize>,
}

impl WarmBumpCache {
    const fn new() -> Self {
        Self {
            base: Cell::new(null_mut()),
            cap: Cell::new(0),
        }
    }

    fn take(&self, min_need: usize) -> Option<(*mut u8, usize)> {
        let base = self.base.get();
        let cap = self.cap.get();
        if !base.is_null() && cap >= min_need {
            self.base.set(null_mut());
            self.cap.set(0);
            Some((base, cap))
        } else {
            None
        }
    }

    fn put(&self, base: *mut u8, cap: usize) -> bool {
        let max_keep = WARM_BUMP_CAP.max(page_size());
        if self.base.get().is_null() && cap <= max_keep && !base.is_null() {
            self.base.set(base);
            self.cap.set(cap);
            true
        } else {
            false
        }
    }
}

impl Drop for WarmBumpCache {
    fn drop(&mut self) {
        let base = self.base.replace(null_mut());
        let cap = self.cap.replace(0);
        if !base.is_null() && cap > 0 {
            let _ = crate::sys::munmap(base as usize as i64, cap);
            crate::heap::discharge_backing(cap);
        }
    }
}

/// One chunk in a [`AllocatorKind::Bump`] allocator.
struct BumpChunk {
    next: *mut BumpChunk,
    base: *mut u8,
    cap: usize,
    used: usize,
}

// ===========================================================================
// Composable `HeapSpec` (backing `mem/heap.Heap`)
// ===========================================================================

enum HeapSpec {
    Default,
    System,
    BumpOver(i64),
    Fixed(usize),
    FixedOn(i64),
    Pool(usize),
    PoolOn(i64),
    Limit {
        max_bytes: usize,
        inner: i64,
    },
    Synchronized(i64),
    ZeroOnFree(i64),
    FromSlab {
        cap: usize,
        init_state: i64,
        state_class: i64,
        alloc_clo: i64,
        free_clo: i64,
        resize_clo: i64,
    },
    FromSlabOn {
        slab: i64,
        init_state: i64,
        state_class: i64,
        alloc_clo: i64,
        free_clo: i64,
        resize_clo: i64,
    },
    FromRaw {
        alloc_clo: i64,
        free_clo: i64,
        resize_clo: i64,
        realloc_clo: i64,
    },
}

impl Drop for HeapSpec {
    fn drop(&mut self) {
        unsafe {
            match self {
                HeapSpec::Default | HeapSpec::System | HeapSpec::Fixed(_) | HeapSpec::Pool(_) => {}
                HeapSpec::BumpOver(inner)
                | HeapSpec::Synchronized(inner)
                | HeapSpec::ZeroOnFree(inner) => crate::rc::cinch_drop(*inner),
                HeapSpec::FixedOn(slab) | HeapSpec::PoolOn(slab) => crate::rc::cinch_drop(*slab),
                HeapSpec::Limit { inner, .. } => crate::rc::cinch_drop(*inner),
                HeapSpec::FromSlab {
                    init_state,
                    state_class,
                    alloc_clo,
                    free_clo,
                    resize_clo,
                    ..
                } => {
                    if *state_class != 0 {
                        crate::rc::cinch_drop(*init_state);
                    }
                    crate::rc::cinch_drop(*alloc_clo);
                    crate::rc::cinch_drop(*free_clo);
                    if *resize_clo != 0 {
                        crate::rc::cinch_drop(*resize_clo);
                    }
                }
                HeapSpec::FromSlabOn {
                    slab,
                    init_state,
                    state_class,
                    alloc_clo,
                    free_clo,
                    resize_clo,
                } => {
                    crate::rc::cinch_drop(*slab);
                    if *state_class != 0 {
                        crate::rc::cinch_drop(*init_state);
                    }
                    crate::rc::cinch_drop(*alloc_clo);
                    crate::rc::cinch_drop(*free_clo);
                    if *resize_clo != 0 {
                        crate::rc::cinch_drop(*resize_clo);
                    }
                }
                HeapSpec::FromRaw {
                    alloc_clo,
                    free_clo,
                    resize_clo,
                    realloc_clo,
                } => {
                    crate::rc::cinch_drop(*alloc_clo);
                    crate::rc::cinch_drop(*free_clo);
                    if *resize_clo != 0 {
                        crate::rc::cinch_drop(*resize_clo);
                    }
                    if *realloc_clo != 0 {
                        crate::rc::cinch_drop(*realloc_clo);
                    }
                }
            }
        }
    }
}

unsafe extern "C" fn heap_spec_reclaim_stub(_self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
    let raw = unsafe { *argv } as usize as *mut HeapSpec;
    if !raw.is_null() {
        drop(unsafe { Box::from_raw(raw) });
    }
    0
}

static HEAP_SPEC_RECLAIMER: StaticReclaimer = StaticReclaimer::new(heap_spec_reclaim_stub);

fn wrap_heap_spec(spec: HeapSpec) -> i64 {
    let ptr = Box::into_raw(Box::new(spec)) as usize as i64;
    unsafe { crate::finalized::cinch_finalized_new(HEAP_SPEC_RECLAIMER.word(), ptr, 0) }
}

unsafe fn borrow_heap_spec<'a>(spec_word: i64) -> &'a HeapSpec {
    if spec_word == 0 || (spec_word & 7) != 0 {
        crate::abi::panic_exit(b"compiler bug: corrupt Heap descriptor");
    }
    let p = spec_word as usize as *const u8;
    if kind(unsafe { block::read_header(p) }) != KIND_FINALIZED {
        crate::abi::panic_exit(b"compiler bug: expected Heap descriptor");
    }
    let raw = unsafe { *p.cast::<i64>().add(1) } as usize as *const HeapSpec;
    if raw.is_null() {
        crate::abi::panic_exit(b"compiler bug: null Heap descriptor");
    }
    unsafe { &*raw }
}

/// Flattened policy configuration extracted by walking nested `Limit` /
/// `Synchronized` / `ZeroOnFree` wrappers around a core `HeapSpec`.
struct FlattenedSpec<'a> {
    core: &'a HeapSpec,
    limit: usize,
    synchronized: bool,
    zero_on_free: bool,
}

unsafe fn flatten_spec<'a>(mut spec: &'a HeapSpec) -> FlattenedSpec<'a> {
    let mut limit = 0usize;
    let mut synchronized = false;
    let mut zero_on_free = false;
    loop {
        match spec {
            HeapSpec::Limit { max_bytes, inner } => {
                limit = if limit == 0 {
                    *max_bytes
                } else {
                    limit.min(*max_bytes)
                };
                spec = unsafe { borrow_heap_spec(*inner) };
            }
            HeapSpec::Synchronized(inner) => {
                synchronized = true;
                spec = unsafe { borrow_heap_spec(*inner) };
            }
            HeapSpec::ZeroOnFree(inner) => {
                zero_on_free = true;
                spec = unsafe { borrow_heap_spec(*inner) };
            }
            _ => {
                return FlattenedSpec {
                    core: spec,
                    limit,
                    synchronized,
                    zero_on_free,
                };
            }
        }
    }
}

// ===========================================================================
// `ScopedAllocator` & `HeapInstance`
// ===========================================================================

/// Backing policy of one [`ScopedAllocator`].
enum AllocatorKind {
    /// Delegates to the process global allocator (`crate::heap`).
    Global,
    /// Delegates directly to OS `System` allocator (under single-layer accounting).
    System,
    /// Stack proxy frame pushed by `in-allocator` / `heap/in-heap` / `with_memo_owner`
    /// so switching the active allocator never truncates the lexical `prev` chain.
    Delegate {
        target: *mut ScopedAllocator,
        shallower_override: bool,
    },
    /// Growable bump arena: serves shaped blocks as `RC_IMMORTAL` (unless inside
    /// a refcounted `HeapInstance` where `allow_immortal == false`) and mortal
    /// buffers in-place with tip `resize`.
    Bump {
        head: *mut BumpChunk,
        current: *mut BumpChunk,
        next_chunk: usize,
        served_counted: Vec<*mut u8>,
        immortal_count: usize,
        immortal_bytes: usize,
        allow_immortal: bool,
        use_warm_cache: bool,
    },
    /// Non-growing fixed buffer (`mmap_anon` or static/external `Slab`), $O(1)$ reset.
    FixedBuffer {
        base: *mut u8,
        cap: usize,
        map_len: usize,
        cursor: usize,
        served_counted: Vec<*mut u8>,
        immortal_count: usize,
        immortal_bytes: usize,
        allow_immortal: bool,
        uncached: bool,
    },
    /// Counted $O(1)$ coalescing TLSF pool (`mmap_anon` or inline in `Slab`).
    Pool {
        pool: *mut FixedPool,
        backing_charged: usize,
    },
    /// Byte-budgeted wrapper over the global/system allocator.
    Budget {
        use_system: bool,
    },
    /// Legacy Cinch custom allocator closures `(U64 -> U64 -> U64)` / `(U64 -> U64 -> U64 -> Unit)`.
    Custom {
        alloc_clo: i64,
        free_clo: i64,
    },
    /// Safe `SlabOps` custom allocator over dynamic or static `Slab` with inline
    /// 1-bit-per-word occupancy bitmap, overlap trap, `uncached` zeroing, and
    /// `zero-on-free` scrubbing.
    SlabCustom {
        slab_backing: *mut u8,
        slab_map_len: usize,
        bitmap: SlabBitmap,
        /// `Slab` handle passed to `SlabOps` closures covering `[usable_base .. usable_bytes)`.
        view_slab_word: i64,
        state: i64,
        state_class: i64,
        alloc_clo: i64,
        free_clo: i64,
        resize_clo: i64,
    },
    /// Provenance-preserving `RawOps` custom allocator (`*mut u8` + `usize`).
    RawCustom {
        alloc_clo: i64,
        free_clo: i64,
        resize_clo: i64,
        realloc_clo: i64,
    },
}

/// One active scoped heap or `HeapInstance` allocator.
/// All counters use `AtomicUsize` (32-bit `thumbv6m` / `riscv32` portable).
pub struct ScopedAllocator {
    prev: *mut ScopedAllocator,
    depth: u32,
    kind: AllocatorKind,
    mortal_head: *mut ScopedBlockMeta,
    used_bytes: AtomicUsize,
    peak_bytes: AtomicUsize,
    alloc_count: AtomicUsize,
    promoted_bytes: AtomicUsize,
    budget_bytes: usize,
    escape: *mut EscapeFrame,
    synchronized: bool,
    zero_on_free: bool,
    lock: AtomicBool,
    /// Back-pointer to owning refcounted `HeapInstance` (null for stack-scoped heaps).
    instance: *mut HeapInstance,
    /// Session-wide promotion map so repeated cross-heap writes stay $O(N)$, never $O(N^2)$.
    session_promoted: FxMap,
}

/// Refcounted depth-0 heap instance (`mem/heap.Instance`), storable in structs
/// (`Shard`/`Table`/`Bank`). Backing memory stays allocated until
/// `total_refs == handle_rc + live_blocks == 0`.
struct HeapInstance {
    total_refs: AtomicUsize,
    alloc: ScopedAllocator,
}

unsafe extern "C" fn heap_instance_reclaim_stub(_self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
    let inst = unsafe { *argv } as usize as *mut HeapInstance;
    if !inst.is_null() {
        unsafe { release_heap_instance_ref(inst) };
    }
    0
}

static HEAP_INSTANCE_RECLAIMER: StaticReclaimer = StaticReclaimer::new(heap_instance_reclaim_stub);

/// Decrement `inst.total_refs` and tear down + free `HeapInstance` iff it was
/// the very last handle OR live block reference (mathematically race-free).
#[inline]
unsafe fn release_heap_instance_ref(inst: *mut HeapInstance) {
    if unsafe { (*inst).total_refs.fetch_sub(1, AcqRel) } == 1 {
        fence(Acquire);
        let boxed = unsafe { Box::from_raw(inst) };
        unsafe { boxed.alloc.teardown(false) };
    }
}

/// Installed `#[global-heap]` allocator (depth 0, synchronized), or null when default.
static GLOBAL_HEAP: AtomicPtr<ScopedAllocator> = AtomicPtr::new(null_mut());

/// Exported process-wide counter of threads/fibers currently inside one or more
/// scoped heaps. Updated ONLY on per-thread `0 <-> 1` outer transitions so
/// nested scopes pay zero MESI cache-line ping-pong, and inline LLVM barriers
/// (`slotsWrite` / Perceus `reset-reuse`) pay one predicted-zero load.
#[unsafe(no_mangle)]
pub static CINCH_SCOPED_HEAPS_ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// Monotonic generator for fiber allocator chain identifiers (`AtomicUsize` for 32-bit portability).
static NEXT_CHAIN_ID: AtomicUsize = AtomicUsize::new(1);

/// Fiber-local allocator chain snapshot saved & swapped by `sched/fiber.rs`.
#[derive(Clone, Copy)]
pub(crate) struct AllocState {
    pub current: *mut ScopedAllocator,
    pub chain_id: u64,
}

impl AllocState {
    pub(crate) const IDLE: Self = Self {
        current: null_mut(),
        chain_id: 0,
    };
}

thread_local! {
    /// Active scoped allocator chain head for the current fiber/thread, or null.
    static CURRENT_ALLOC: Cell<*mut ScopedAllocator> = const { Cell::new(null_mut()) };
    /// Fiber-local allocator chain id swapped alongside `CURRENT_ALLOC`.
    static CURRENT_CHAIN_ID: Cell<u64> = const { Cell::new(0) };
    /// Re-entrancy guard while invoking user `Custom`/`SlabOps`/`RawOps` closures.
    static IN_CUSTOM_HOOK: Cell<bool> = const { Cell::new(false) };
    /// Warm 64 KiB TLS bump chunk cache.
    static WARM_BUMP: WarmBumpCache = const { WarmBumpCache::new() };
}

/// Follow any [`AllocatorKind::Delegate`] frames to the concrete target [`ScopedAllocator`].
#[inline(always)]
unsafe fn unwrap_target(mut a: *mut ScopedAllocator) -> *mut ScopedAllocator {
    while !a.is_null() {
        match unsafe { &(*a).kind } {
            AllocatorKind::Delegate { target, .. } => a = *target,
            _ => break,
        }
    }
    a
}

/// Fast-path read of the current thread's active concrete scoped allocator.
#[inline(always)]
pub(crate) fn current() -> *mut ScopedAllocator {
    if CINCH_SCOPED_HEAPS_ACTIVE.load(Relaxed) == 0 {
        return null_mut();
    }
    unsafe { unwrap_target(CURRENT_ALLOC.with(Cell::get)) }
}

/// Raw `CURRENT_ALLOC` chain head (without unwrapping `Delegate`) for `effects.rs`.
#[inline(always)]
pub(crate) fn current_raw() -> *mut ScopedAllocator {
    if CINCH_SCOPED_HEAPS_ACTIVE.load(Relaxed) == 0 {
        return null_mut();
    }
    CURRENT_ALLOC.with(Cell::get)
}

/// Current fiber's allocator chain identifier.
#[allow(dead_code)]
#[inline(always)]
pub(crate) fn current_chain_id() -> u64 {
    CURRENT_CHAIN_ID.with(Cell::get)
}

/// Whether the current active scope is a shallower heap override (`heap/in-heap`
/// targeting an enclosing/global heap from inside a deeper scoped heap).
#[inline(always)]
pub(crate) fn is_shallower_override() -> bool {
    if !has_active_scoped_heaps() {
        return false;
    }
    let cur = CURRENT_ALLOC.with(Cell::get);
    !cur.is_null()
        && matches!(
            unsafe { &(*cur).kind },
            AllocatorKind::Delegate {
                shallower_override: true,
                ..
            }
        )
}

/// Whether any thread or fiber currently has an active scoped heap (`evolution.rs`,
/// `small.rs`, `slots.rs`).
#[inline(always)]
pub(crate) fn has_active_scoped_heaps() -> bool {
    CINCH_SCOPED_HEAPS_ACTIVE.load(Acquire) != 0
}

/// Current active lexical heap depth (`0` = global/root or `HeapInstance`,
/// `>= 1` = nested scoped heap).
#[inline(always)]
pub(crate) fn current_depth() -> u32 {
    let cur = current();
    if cur.is_null() {
        0
    } else {
        unsafe { (*cur).depth }
    }
}

/// Lexical depth of a saved allocator pointer (`0` if null or `HeapInstance`).
#[inline(always)]
pub(crate) fn depth_of_alloc(alloc: *mut ScopedAllocator) -> u32 {
    let target = unsafe { unwrap_target(alloc) };
    if target.is_null() {
        0
    } else {
        unsafe { (*target).depth }
    }
}

/// Apply per-thread `0 <-> 1` outer transition bookkeeping whenever `CURRENT_ALLOC`
/// transitions between `null` and `non-null`.
#[inline]
fn sync_outer_transition(was_null: bool, now_null: bool) {
    match (was_null, now_null) {
        (true, false) => {
            CINCH_SCOPED_HEAPS_ACTIVE.fetch_add(1, Release);
            crate::heap::inc_slow_alloc_hooks();
            crate::heap::mark_slow_free_hooks();
            crate::small::sync_fast_sole_heap();
        }
        (false, true) => {
            CINCH_SCOPED_HEAPS_ACTIVE.fetch_sub(1, Release);
            crate::heap::dec_slow_alloc_hooks();
            crate::small::sync_fast_sole_heap();
        }
        _ => {}
    }
}

/// Swap `(CURRENT_ALLOC, CURRENT_CHAIN_ID)` on fiber context switch (`sched/fiber.rs`),
/// maintaining `CINCH_SCOPED_HEAPS_ACTIVE` and `CINCH_FAST_SOLE_HEAP_V2` across
/// `null <-> non-null` transitions.
#[inline]
pub(crate) fn current_alloc_swap(next: AllocState) -> AllocState {
    let prev_cur = CURRENT_ALLOC.with(|c| c.replace(next.current));
    let prev_id = CURRENT_CHAIN_ID.with(|c| c.replace(next.chain_id));
    sync_outer_transition(prev_cur.is_null(), next.current.is_null());
    AllocState {
        current: prev_cur,
        chain_id: prev_id,
    }
}

/// Swap only `CURRENT_ALLOC` (legacy helper; preserves `CINCH_SCOPED_HEAPS_ACTIVE`).
#[allow(dead_code)]
#[inline]
pub(crate) fn replace_current(alloc: *mut ScopedAllocator) -> *mut ScopedAllocator {
    let prev = CURRENT_ALLOC.with(|c| c.replace(alloc));
    sync_outer_transition(prev.is_null(), alloc.is_null());
    prev
}

#[inline]
fn enter_scoped(alloc: *mut ScopedAllocator) -> *mut ScopedAllocator {
    let prev = CURRENT_ALLOC.with(|c| c.replace(alloc));
    if prev.is_null() && !alloc.is_null() {
        if CURRENT_CHAIN_ID.with(Cell::get) == 0 {
            CURRENT_CHAIN_ID.with(|c| c.set(NEXT_CHAIN_ID.fetch_add(1, Relaxed) as u64));
        }
    }
    sync_outer_transition(prev.is_null(), alloc.is_null());
    prev
}

/// Non-destructively restore `CURRENT_ALLOC` to a saved handler allocator (`effects.rs`).
#[inline]
pub(crate) unsafe fn restore_handler_alloc(target: *mut ScopedAllocator) -> *mut ScopedAllocator {
    enter_scoped(target)
}

/// Unwind and release any intermediate scoped allocators on the current thread's
/// lexical chain above `target` (used by `effects.rs` on `YIELD_ABORT`), leaving
/// `CURRENT_ALLOC == target`.
pub(crate) unsafe fn unwind_to_alloc(target: *mut ScopedAllocator) {
    let mut cur = CURRENT_ALLOC.with(Cell::get);
    while !cur.is_null() && cur != target {
        let prev = unsafe { (*cur).prev };
        // Only tear down concrete stack scopes; `Delegate` frames own nothing.
        if !matches!(unsafe { &(*cur).kind }, AllocatorKind::Delegate { .. }) {
            unsafe { (*cur).release_contents_in_place(true) };
        }
        cur = prev;
    }
    enter_scoped(target);
}

/// Find the active [`ScopedAllocator`] on the calling thread's lexical chain
/// with depth `<= target_depth` (closest enclosing scope at or below `target_depth`,
/// or `null` for depth 0 global heap).
fn alloc_at_or_below_depth(target_depth: u32) -> *mut ScopedAllocator {
    if target_depth == 0 {
        return null_mut();
    }
    let mut cur = CURRENT_ALLOC.with(Cell::get);
    while !cur.is_null() {
        let concrete = unsafe { unwrap_target(cur) };
        if !concrete.is_null() && unsafe { (*concrete).depth } <= target_depth {
            return concrete;
        }
        cur = unsafe { (*cur).prev };
    }
    null_mut()
}

/// Mark all counted children reachable from every active scoped allocator on
/// the current thread/fiber atomic (`par.rs` and `task.rs` call this before
/// publishing work to thief/worker threads because `cinch_mark_mt` stops at
/// `RC_IMMORTAL` bump blocks).
pub(crate) fn mark_mt_all_active() {
    if !has_active_scoped_heaps() {
        return;
    }
    let mut cur = CURRENT_ALLOC.with(Cell::get);
    while !cur.is_null() {
        let concrete = unsafe { unwrap_target(cur) };
        if !concrete.is_null() {
            unsafe { (*concrete).mark_mt_contents() };
        }
        cur = unsafe { (*cur).prev };
    }
}

/// Temporarily switch `CURRENT_ALLOC` to the birth owner of `memo_cell` (`KIND_MEMO`),
/// returning the previous `CURRENT_ALLOC` to restore via [`leave_memo_owner`].
/// Prevents depth-0 memo cache poisoning when a depth-0 thunk is forced inside
/// a depth-1 `heap/bump`.
#[allow(dead_code)]
pub(crate) unsafe fn enter_memo_owner(memo_cell: *const u8) -> *mut ScopedAllocator {
    if !has_active_scoped_heaps() {
        return null_mut();
    }
    let owner = unsafe { owner_of_block(memo_cell) };
    enter_scoped(owner)
}

/// Restore `CURRENT_ALLOC` previously saved by [`enter_memo_owner`].
#[allow(dead_code)]
pub(crate) unsafe fn leave_memo_owner(saved: *mut ScopedAllocator) {
    if saved.is_null() && !has_active_scoped_heaps() {
        return;
    }
    enter_scoped(saved);
}

/// Execute `f` with `CURRENT_ALLOC` switched to the birth owner of `memo_cell`.
pub(crate) unsafe fn with_memo_owner<R>(memo_cell: *const u8, f: impl FnOnce() -> R) -> R {
    if !has_active_scoped_heaps() {
        return f();
    }
    let owner = unsafe { owner_of_block(memo_cell) };
    let saved = enter_scoped(owner);
    let saved_arena = crate::arena::replace_current(null_mut());
    let out = f();
    crate::arena::replace_current(saved_arena);
    enter_scoped(saved);
    out
}

/// Determine the birth owning [`ScopedAllocator`] of a live block payload pointer
/// `p` (`null` if global depth-0 or static).
pub(crate) unsafe fn owner_of_block(p: *const u8) -> *mut ScopedAllocator {
    if p.is_null() {
        return null_mut();
    }
    let h = unsafe { block::read_header(p) };
    if rc(h) == RC_IMMORTAL {
        // Check active bump/fixed scopes on the current chain.
        let mut cur = CURRENT_ALLOC.with(Cell::get);
        while !cur.is_null() {
            let concrete = unsafe { unwrap_target(cur) };
            if !concrete.is_null() && unsafe { (*concrete).contains_bump_addr(p) } {
                return concrete;
            }
            cur = unsafe { (*cur).prev };
        }
        return null_mut();
    }
    let k = kind(h);
    let escaped = if block::kind_has_shape(k) {
        shape_escaped(layout(h))
    } else {
        layout(h) == LAYOUT_BIG
    };
    let prefix = if escaped { 2 * HEADER_BYTES } else { HEADER_BYTES };
    let base = unsafe { p.sub(prefix) };
    if !unsafe { has_scoped_meta(base) } {
        return null_mut();
    }
    let meta = unsafe { meta_of(base) };
    let owner = unsafe { (*meta).owner };
    // Never return a detached `Budget` null owner or global-heap sentinel as a scoped depth > 0.
    if owner.is_null() || std::ptr::eq(owner, GLOBAL_HEAP.load(Relaxed)) {
        null_mut()
    } else {
        owner
    }
}

/// Determine the lexical depth of a live block payload pointer `p` (`0` = global /
/// static / `HeapInstance`, `>= 1` = scoped heap).
#[inline]
unsafe fn depth_of_block(p: *const u8) -> u32 {
    let owner = unsafe { owner_of_block(p) };
    if owner.is_null() {
        0
    } else {
        unsafe { (*owner).depth }
    }
}

/// Safe address-membership check for untyped words (`effects.rs` `YIELD_ABORT` /
/// `YIELD_CAPTURE` where `arg` can be an even raw `I64` like `42`!): returns
/// `true` ONLY when `word` is an 8-byte-aligned address that physically resides
/// inside an active scoped allocator strictly above `target_depth`. Never
/// dereferences `word`.
pub(crate) fn is_scoped_block_above(word: i64, target_depth: u32) -> bool {
    if word == 0 || (word & 7) != 0 || !has_active_scoped_heaps() {
        return false;
    }
    let p = (word & !PTR_TAG_MASK) as usize as *const u8;
    let mut cur = CURRENT_ALLOC.with(Cell::get);
    while !cur.is_null() {
        let concrete = unsafe { unwrap_target(cur) };
        if !concrete.is_null() && unsafe { (*concrete).depth } > target_depth {
            if unsafe { (*concrete).contains_any_addr(p) } {
                return true;
            }
        }
        cur = unsafe { (*cur).prev };
    }
    false
}

// ===========================================================================
// `ScopedAllocator` core operations
// ===========================================================================

impl ScopedAllocator {
    fn new_empty(kind: AllocatorKind, depth: u32, budget_bytes: usize) -> Self {
        Self {
            prev: null_mut(),
            depth,
            kind,
            mortal_head: null_mut(),
            used_bytes: AtomicUsize::new(0),
            peak_bytes: AtomicUsize::new(0),
            alloc_count: AtomicUsize::new(0),
            promoted_bytes: AtomicUsize::new(0),
            budget_bytes,
            escape: null_mut(),
            synchronized: false,
            zero_on_free: false,
            lock: AtomicBool::new(false),
            instance: null_mut(),
            session_promoted: FxMap::new(),
        }
    }

    #[inline(always)]
    fn lock_if_sync(&self) {
        if self.synchronized {
            while self
                .lock
                .compare_exchange_weak(false, true, Acquire, Relaxed)
                .is_err()
            {
                std::hint::spin_loop();
            }
        }
    }

    #[inline(always)]
    fn unlock_if_sync(&self) {
        if self.synchronized {
            self.lock.store(false, Release);
        }
    }

    #[inline]
    fn record_alloc(&self, bytes: usize) {
        let now = self.used_bytes.fetch_add(bytes, Relaxed).saturating_add(bytes);
        let mut pk = self.peak_bytes.load(Relaxed);
        while now > pk {
            match self
                .peak_bytes
                .compare_exchange_weak(pk, now, Relaxed, Relaxed)
            {
                Ok(_) => break,
                Err(cur) => pk = cur,
            }
        }
        self.alloc_count.fetch_add(1, Relaxed);
    }

    #[inline]
    fn record_free(&self, bytes: usize) {
        let mut cur = self.used_bytes.load(Relaxed);
        loop {
            let next = cur.saturating_sub(bytes);
            match self
                .used_bytes
                .compare_exchange_weak(cur, next, Relaxed, Relaxed)
            {
                Ok(_) => break,
                Err(actual) => cur = actual,
            }
        }
    }

    #[inline]
    fn check_budget(&self, add: usize) -> bool {
        if self.budget_bytes == 0 {
            return true;
        }
        let cur = self.used_bytes.load(Relaxed);
        cur.saturating_add(add) <= self.budget_bytes
    }

    #[inline(never)]
    unsafe fn fail_oom(&self, wanted_bytes: usize) -> ! {
        if !self.escape.is_null() {
            unsafe { escape::jump_budget_exhausted(self.escape) };
        }
        let cur_used = self.used_bytes.load(Relaxed);
        crate::abi::exhausted(crate::abi::Resource::Heap(
            (cur_used as u64).saturating_add(wanted_bytes as u64),
        ))
    }

    /// Build a concrete [`ScopedAllocator`] from a [`HeapSpec`] word.
    /// Returns `None` on backing allocation failure (e.g. invalid/too-small slab).
    unsafe fn from_spec(
        spec_word: i64,
        depth: u32,
        escape: *mut EscapeFrame,
        allow_immortal: bool,
        force_sync: bool,
    ) -> Option<Self> {
        let raw_spec = unsafe { borrow_heap_spec(spec_word) };
        let flat = unsafe { flatten_spec(raw_spec) };
        let synchronized = flat.synchronized || force_sync;
        let zero_on_free = flat.zero_on_free;
        let limit = flat.limit;

        let mut alloc = match flat.core {
            HeapSpec::Default => {
                if limit > 0 {
                    Self::new_empty(AllocatorKind::Budget { use_system: false }, depth, limit)
                } else {
                    Self::new_empty(AllocatorKind::Global, depth, 0)
                }
            }
            HeapSpec::System => {
                if limit > 0 {
                    Self::new_empty(AllocatorKind::Budget { use_system: true }, depth, limit)
                } else {
                    Self::new_empty(AllocatorKind::System, depth, 0)
                }
            }
            HeapSpec::BumpOver(backing_word) => {
                let bflat = unsafe { flatten_spec(borrow_heap_spec(*backing_word)) };
                let eff_limit = match (limit, bflat.limit) {
                    (0, b) => b,
                    (a, 0) => a,
                    (a, b) => a.min(b),
                };
                let mut a = Self::new_empty(
                    AllocatorKind::Bump {
                        head: null_mut(),
                        current: null_mut(),
                        next_chunk: MIN_BUMP_CHUNK.max(page_size()),
                        served_counted: Vec::new(),
                        immortal_count: 0,
                        immortal_bytes: 0,
                        allow_immortal,
                        use_warm_cache: !synchronized && !zero_on_free && !bflat.zero_on_free,
                    },
                    depth,
                    eff_limit,
                );
                a.zero_on_free = zero_on_free || bflat.zero_on_free;
                a.synchronized = synchronized || bflat.synchronized;
                a.escape = escape;
                return Some(a);
            }
            HeapSpec::Fixed(cap) => {
                if *cap == 0 {
                    return None;
                }
                let ps = page_size().max(4096);
                let map_len = cap.checked_next_multiple_of(ps)?;
                if !crate::heap::try_charge_backing(map_len) {
                    return None;
                }
                let (addr, err) = crate::sys::mmap_anon(map_len);
                if err != 0 || addr == 0 {
                    crate::heap::discharge_backing(map_len);
                    return None;
                }
                let eff_budget = if limit > 0 { limit.min(*cap) } else { *cap };
                Self::new_empty(
                    AllocatorKind::FixedBuffer {
                        base: addr as usize as *mut u8,
                        cap: *cap,
                        map_len,
                        cursor: 0,
                        served_counted: Vec::new(),
                        immortal_count: 0,
                        immortal_bytes: 0,
                        allow_immortal,
                        uncached: false,
                    },
                    depth,
                    eff_budget,
                )
            }
            HeapSpec::FixedOn(slab_word) => {
                let desc = unsafe { read_slab(*slab_word) };
                if desc.base.is_null() || desc.len == 0 {
                    return None;
                }
                let eff_budget = if limit > 0 { limit.min(desc.len) } else { desc.len };
                Self::new_empty(
                    AllocatorKind::FixedBuffer {
                        base: desc.base,
                        cap: desc.len,
                        map_len: 0, // Static / external slab: 0 OS backing charged.
                        cursor: 0,
                        served_counted: Vec::new(),
                        immortal_count: 0,
                        immortal_bytes: 0,
                        allow_immortal,
                        uncached: desc.is_uncached(),
                    },
                    depth,
                    eff_budget,
                )
            }
            HeapSpec::Pool(cap) => {
                if *cap == 0 {
                    return None;
                }
                let pool = FixedPool::create_with_flags(*cap, false, zero_on_free)?;
                let charged = unsafe { (*pool).map_len() };
                if !crate::heap::try_charge_backing(charged) {
                    unsafe { FixedPool::destroy(pool) };
                    return None;
                }
                Self::new_empty(
                    AllocatorKind::Pool {
                        pool,
                        backing_charged: charged,
                    },
                    depth,
                    limit,
                )
            }
            HeapSpec::PoolOn(slab_word) => {
                let desc = unsafe { read_slab(*slab_word) };
                let pool = unsafe {
                    FixedPool::create_in_slab(desc.base, desc.len, desc.is_uncached(), zero_on_free)
                }?;
                Self::new_empty(
                    AllocatorKind::Pool {
                        pool,
                        backing_charged: 0, // Static / external slab: 0 OS backing charged.
                    },
                    depth,
                    limit,
                )
            }
            HeapSpec::FromSlab {
                cap,
                init_state,
                state_class,
                alloc_clo,
                free_clo,
                resize_clo,
            } => {
                if *cap == 0 {
                    return None;
                }
                let ps = page_size().max(4096);
                let map_len = cap.checked_next_multiple_of(ps)?;
                if !crate::heap::try_charge_backing(map_len) {
                    return None;
                }
                let (addr, err) = crate::sys::mmap_anon(map_len);
                if err != 0 || addr == 0 {
                    crate::heap::discharge_backing(map_len);
                    return None;
                }
                let slab_base = addr as usize as *mut u8;
                let Some(bitmap) = (unsafe { SlabBitmap::init(slab_base, map_len, false) }) else {
                    let _ = crate::sys::munmap(addr, map_len);
                    crate::heap::discharge_backing(map_len);
                    return None;
                };
                let view_slab_word = alloc_slab_word(SlabDesc {
                    base: bitmap.usable_base,
                    len: bitmap.usable_bytes,
                    flags: SLAB_FLAG_OWNED_MMAP,
                });
                if *state_class != 0 {
                    unsafe { crate::rc::cinch_dup(*init_state) };
                }
                unsafe {
                    crate::rc::cinch_dup(*alloc_clo);
                    crate::rc::cinch_dup(*free_clo);
                    if *resize_clo != 0 {
                        crate::rc::cinch_dup(*resize_clo);
                    }
                }
                Self::new_empty(
                    AllocatorKind::SlabCustom {
                        slab_backing: slab_base,
                        slab_map_len: map_len,
                        bitmap,
                        view_slab_word,
                        state: *init_state,
                        state_class: *state_class,
                        alloc_clo: *alloc_clo,
                        free_clo: *free_clo,
                        resize_clo: *resize_clo,
                    },
                    depth,
                    limit,
                )
            }
            HeapSpec::FromSlabOn {
                slab,
                init_state,
                state_class,
                alloc_clo,
                free_clo,
                resize_clo,
            } => {
                let desc = unsafe { read_slab(*slab) };
                let bitmap = unsafe { SlabBitmap::init(desc.base, desc.len, desc.is_uncached()) }?;
                let view_slab_word = alloc_slab_word(SlabDesc {
                    base: bitmap.usable_base,
                    len: bitmap.usable_bytes,
                    flags: desc.flags,
                });
                if *state_class != 0 {
                    unsafe { crate::rc::cinch_dup(*init_state) };
                }
                unsafe {
                    crate::rc::cinch_dup(*alloc_clo);
                    crate::rc::cinch_dup(*free_clo);
                    if *resize_clo != 0 {
                        crate::rc::cinch_dup(*resize_clo);
                    }
                }
                Self::new_empty(
                    AllocatorKind::SlabCustom {
                        slab_backing: desc.base,
                        slab_map_len: 0,
                        bitmap,
                        view_slab_word,
                        state: *init_state,
                        state_class: *state_class,
                        alloc_clo: *alloc_clo,
                        free_clo: *free_clo,
                        resize_clo: *resize_clo,
                    },
                    depth,
                    limit,
                )
            }
            HeapSpec::FromRaw {
                alloc_clo,
                free_clo,
                resize_clo,
                realloc_clo,
            } => {
                unsafe {
                    crate::rc::cinch_dup(*alloc_clo);
                    crate::rc::cinch_dup(*free_clo);
                    if *resize_clo != 0 {
                        crate::rc::cinch_dup(*resize_clo);
                    }
                    if *realloc_clo != 0 {
                        crate::rc::cinch_dup(*realloc_clo);
                    }
                }
                Self::new_empty(
                    AllocatorKind::RawCustom {
                        alloc_clo: *alloc_clo,
                        free_clo: *free_clo,
                        resize_clo: *resize_clo,
                        realloc_clo: *realloc_clo,
                    },
                    depth,
                    limit,
                )
            }
            HeapSpec::Limit { .. } | HeapSpec::Synchronized(_) | HeapSpec::ZeroOnFree(_) => {
                unreachable!()
            }
        };
        alloc.synchronized = synchronized;
        alloc.zero_on_free = zero_on_free;
        alloc.escape = escape;
        Some(alloc)
    }

    fn bump_grow(
        head: &mut *mut BumpChunk,
        current: &mut *mut BumpChunk,
        next_chunk: &mut usize,
        use_warm_cache: bool,
        need: usize,
        fallible: bool,
    ) -> bool {
        let ps = page_size().max(4096);
        let Some(wanted) = (*next_chunk)
            .max(need)
            .max(MIN_BUMP_CHUNK)
            .checked_next_multiple_of(ps)
        else {
            return false;
        };
        let (base, cap) = if use_warm_cache && head.is_null() {
            if let Some((cached_base, cached_cap)) = WARM_BUMP.with(|c| c.take(need)) {
                (cached_base, cached_cap)
            } else {
                if fallible {
                    if !crate::heap::try_charge_backing(wanted) {
                        return false;
                    }
                } else {
                    crate::heap::charge_backing(wanted);
                }
                let (addr, err) = crate::sys::mmap_anon(wanted);
                if err != 0 || addr == 0 {
                    crate::heap::discharge_backing(wanted);
                    return false;
                }
                (addr as usize as *mut u8, wanted)
            }
        } else {
            if fallible {
                if !crate::heap::try_charge_backing(wanted) {
                    return false;
                }
            } else {
                crate::heap::charge_backing(wanted);
            }
            let (addr, err) = crate::sys::mmap_anon(wanted);
            if err != 0 || addr == 0 {
                crate::heap::discharge_backing(wanted);
                return false;
            }
            (addr as usize as *mut u8, wanted)
        };
        let chunk = Box::into_raw(Box::new(BumpChunk {
            next: *head,
            base,
            cap,
            used: 0,
        }));
        *head = chunk;
        *current = chunk;
        *next_chunk = cap.saturating_mul(2).min(MAX_BUMP_CHUNK);
        true
    }

    /// Carve `bytes` aligned to `align` (`>= 8`) from `Bump` or `FixedBuffer`
    /// with full checked arithmetic and provenance preservation.
    unsafe fn try_carve_arena(&mut self, bytes: usize, align: usize, fallible: bool) -> Option<*mut u8> {
        let align = align.max(MIN_BLOCK_ALIGN);
        if !align.is_power_of_two() {
            return None;
        }
        match &mut self.kind {
            AllocatorKind::Bump {
                head,
                current,
                next_chunk,
                use_warm_cache,
                ..
            } => {
                let fits_cur = !current.is_null() && unsafe {
                    let base = untag_addr((**current).base as usize);
                    let cur = base.checked_add((**current).used)?;
                    let aligned = cur.checked_next_multiple_of(align)?;
                    aligned.checked_add(bytes)? - base <= (**current).cap
                };
                if !fits_cur {
                    let need = bytes.checked_add(align)?;
                    if !Self::bump_grow(head, current, next_chunk, *use_warm_cache, need, fallible) {
                        return None;
                    }
                }
                let ch = unsafe { &mut **current };
                let base_addr = untag_addr(ch.base as usize);
                let cur_addr = base_addr.checked_add(ch.used)?;
                let aligned_addr = cur_addr.checked_next_multiple_of(align)?;
                let off = aligned_addr - base_addr;
                let end_off = off.checked_add(bytes)?;
                if end_off > ch.cap {
                    return None;
                }
                ch.used = end_off;
                Some(ch.base.wrapping_add(off))
            }
            AllocatorKind::FixedBuffer { base, cap, cursor, .. } => {
                let base_addr = untag_addr(*base as usize);
                let cur_addr = base_addr.checked_add(*cursor)?;
                let aligned_addr = cur_addr.checked_next_multiple_of(align)?;
                let off = aligned_addr - base_addr;
                let end_off = off.checked_add(bytes)?;
                if end_off > *cap {
                    return None;
                }
                *cursor = end_off;
                Some((*base).wrapping_add(off))
            }
            _ => None,
        }
    }

    /// Whether `p` lies inside any `Bump` / `FixedBuffer` chunk (TBI/MTE safe).
    #[inline]
    fn contains_bump_addr(&self, p: *const u8) -> bool {
        let addr = untag_addr(p as usize);
        match &self.kind {
            AllocatorKind::Bump { head, .. } => {
                let mut ch = *head;
                while !ch.is_null() {
                    let base = untag_addr(unsafe { (*ch).base as usize });
                    let used = unsafe { (*ch).used };
                    if addr >= base && addr < base + used {
                        return true;
                    }
                    ch = unsafe { (*ch).next };
                }
                false
            }
            AllocatorKind::FixedBuffer { base, cursor, .. } => {
                let lo = untag_addr(*base as usize);
                addr >= lo && addr < lo + *cursor
            }
            _ => false,
        }
    }

    /// Safe non-dereferencing check whether `p` falls inside ANY memory managed
    /// by this allocator (used by `is_scoped_block_above` for untyped effect args).
    fn contains_any_addr(&self, p: *const u8) -> bool {
        let addr = untag_addr(p as usize);
        match &self.kind {
            AllocatorKind::Global | AllocatorKind::System | AllocatorKind::Delegate { .. } => false,
            AllocatorKind::Bump { .. } | AllocatorKind::FixedBuffer { .. } => {
                self.contains_bump_addr(p)
            }
            AllocatorKind::Pool { pool, .. } => unsafe { (**pool).owns(p) },
            AllocatorKind::SlabCustom { bitmap, .. } => {
                let lo = untag_addr(bitmap.usable_base as usize);
                addr >= lo && addr < lo + bitmap.usable_bytes
            }
            AllocatorKind::Budget { .. }
            | AllocatorKind::Custom { .. }
            | AllocatorKind::RawCustom { .. } => {
                let mut cur = self.mortal_head;
                while !cur.is_null() {
                    let payload = untag_addr(unsafe { payload_of_meta(cur) } as usize);
                    if payload == addr {
                        return true;
                    }
                    cur = unsafe { (*cur).next };
                }
                false
            }
        }
    }

    /// Serve a shaped value block (`KIND_CTOR`, `KIND_CLOSURE`, `KIND_DICT`) from
    /// `Bump` or `FixedBuffer` as `RC_IMMORTAL` (skipping `served_counted` for
    /// pointer-free shapes).
    unsafe fn serve_immortal(
        &mut self,
        total: usize,
        prefix: usize,
        payload: usize,
        has_counted: bool,
    ) -> Option<*mut u8> {
        let allow = match &self.kind {
            AllocatorKind::Bump { allow_immortal, .. }
            | AllocatorKind::FixedBuffer { allow_immortal, .. } => *allow_immortal,
            _ => return None,
        };
        if !allow {
            return None;
        }
        let total = total.max(8).next_multiple_of(8);
        let Some(carve_bytes) = total.checked_add(8) else {
            unsafe { self.fail_oom(total) };
        };
        self.lock_if_sync();
        if !self.check_budget(total) {
            self.unlock_if_sync();
            unsafe { self.fail_oom(total) };
        }
        let Some(raw) = (unsafe { self.try_carve_arena(carve_bytes, 8, false) }) else {
            self.unlock_if_sync();
            unsafe { self.fail_oom(total) };
        };
        unsafe { raw.cast::<u64>().write(payload as u64) };
        let base = raw.wrapping_add(8);
        let p = base.wrapping_add(prefix);
        match &mut self.kind {
            AllocatorKind::Bump {
                served_counted,
                immortal_count,
                immortal_bytes,
                ..
            }
            | AllocatorKind::FixedBuffer {
                served_counted,
                immortal_count,
                immortal_bytes,
                ..
            } => {
                *immortal_count = immortal_count.saturating_add(1);
                *immortal_bytes = immortal_bytes.saturating_add(total);
                if has_counted {
                    served_counted.push(p);
                }
            }
            _ => {}
        }
        self.record_alloc(total);
        self.unlock_if_sync();
        Some(p)
    }

    /// Invoke a user `SlabOps` / `RawOps` / `Custom` hook closure under
    /// `IN_CUSTOM_HOOK` while temporarily restoring the enclosing parent allocator
    /// so any temporary closures/state inside the hook never recurse infinitely.
    unsafe fn invoke_custom_hook<R>(&self, f: impl FnOnce() -> R) -> R {
        let saved_alloc = enter_scoped(self.prev);
        let saved_arena = crate::arena::replace_current(null_mut());
        IN_CUSTOM_HOOK.with(|flag| flag.set(true));
        let out = f();
        IN_CUSTOM_HOOK.with(|flag| flag.set(false));
        crate::arena::replace_current(saved_arena);
        enter_scoped(saved_alloc);
        out
    }

    /// Allocate backing bytes for a mortal header block with inline $O(1)$
    /// [`ScopedBlockMeta`]. Returns `Some((base, charge_live))` (where `base` is
    /// null on OOM iff `fallible == true`), or `None` to fall through to global.
    unsafe fn alloc_mortal_impl(
        &mut self,
        layout: Layout,
        zeroed: bool,
        fallible: bool,
    ) -> Option<(*mut u8, bool)> {
        let size = layout.size();
        let align = layout.align().max(MIN_BLOCK_ALIGN);
        let owner_ptr = self as *mut ScopedAllocator;

        macro_rules! oom {
            () => {
                if fallible {
                    return Some((null_mut(), false));
                } else {
                    unsafe { self.fail_oom(size) };
                }
            };
        }

        match &mut self.kind {
            AllocatorKind::Global => {
                self.record_alloc(size);
                None
            }
            AllocatorKind::System => {
                let Some(raw_total) = raw_total_for(size, align) else {
                    oom!();
                };
                let Ok(sys_layout) = Layout::from_size_align(raw_total, align) else {
                    oom!();
                };
                let raw = unsafe { std::alloc::GlobalAlloc::alloc(&std::alloc::System, sys_layout) };
                if raw.is_null() {
                    oom!();
                }
                self.record_alloc(size);
                let base = unsafe {
                    init_scoped_meta(
                        owner_ptr,
                        raw,
                        raw_total,
                        size,
                        align,
                        crate::heap::RAW_SRC_SYSTEM,
                        true,
                        zeroed,
                        false,
                    )
                };
                Some((base, true))
            }
            AllocatorKind::Delegate { target, .. } => {
                let t = *target;
                if t.is_null() {
                    None
                } else {
                    unsafe { (*t).alloc_mortal_impl(layout, zeroed, fallible) }
                }
            }
            AllocatorKind::Bump { .. } => {
                if !self.check_budget(size) {
                    oom!();
                }
                let Some(raw_total) = raw_total_for(size, align) else {
                    oom!();
                };
                self.lock_if_sync();
                let raw = unsafe { self.try_carve_arena(raw_total, align, fallible) };
                self.unlock_if_sync();
                let Some(raw) = raw else {
                    oom!();
                };
                self.record_alloc(size);
                let base = unsafe {
                    init_scoped_meta(owner_ptr, raw, raw_total, size, align, 0, false, zeroed, false)
                };
                Some((base, false))
            }
            AllocatorKind::FixedBuffer { uncached, .. } => {
                let unc = *uncached;
                if !self.check_budget(size) {
                    oom!();
                }
                let Some(raw_total) = raw_total_for(size, align) else {
                    oom!();
                };
                self.lock_if_sync();
                let raw = unsafe { self.try_carve_arena(raw_total, align, fallible) };
                self.unlock_if_sync();
                let Some(raw) = raw else {
                    oom!();
                };
                self.record_alloc(size);
                let base = unsafe {
                    init_scoped_meta(owner_ptr, raw, raw_total, size, align, 0, false, zeroed, unc)
                };
                Some((base, false))
            }
            AllocatorKind::Pool { pool, .. } => {
                let pool_ptr = *pool;
                if !self.check_budget(size) {
                    oom!();
                }
                let Some(raw_total) = raw_total_for(size, align) else {
                    oom!();
                };
                let raw = unsafe { (*pool_ptr).alloc(raw_total, align, false) };
                if raw.is_null() {
                    oom!();
                }
                self.record_alloc(size);
                let base = unsafe {
                    init_scoped_meta(owner_ptr, raw, raw_total, size, align, 0, false, zeroed, false)
                };
                Some((base, false))
            }
            AllocatorKind::Budget { use_system } => {
                let use_sys = *use_system;
                if !self.check_budget(size) {
                    oom!();
                }
                let Some(raw_total) = raw_total_for(size, align) else {
                    oom!();
                };
                let (raw, src_tag) = if use_sys {
                    let Ok(sys_layout) = Layout::from_size_align(raw_total, align) else {
                        oom!();
                    };
                    (
                        unsafe { std::alloc::GlobalAlloc::alloc(&std::alloc::System, sys_layout) },
                        crate::heap::RAW_SRC_SYSTEM,
                    )
                } else {
                    unsafe { crate::heap::alloc_unaccounted_global_raw(raw_total, align) }
                };
                if raw.is_null() {
                    oom!();
                }
                self.record_alloc(size);
                let base = unsafe {
                    init_scoped_meta(
                        owner_ptr, raw, raw_total, size, align, src_tag, true, zeroed, false,
                    )
                };
                Some((base, true))
            }
            AllocatorKind::Custom { alloc_clo, .. } => {
                let clo = *alloc_clo;
                if IN_CUSTOM_HOOK.with(Cell::get) {
                    return None;
                }
                if !self.check_budget(size) {
                    oom!();
                }
                let Some(raw_total) = raw_total_for(size, align) else {
                    oom!();
                };
                let raw = unsafe {
                    self.invoke_custom_hook(|| {
                        let mut argv = [raw_total as i64, align as i64];
                        apply_args(clo, &mut argv) as usize as *mut u8
                    })
                };
                if raw.is_null() {
                    oom!();
                }
                self.record_alloc(size);
                let base = unsafe {
                    init_scoped_meta(owner_ptr, raw, raw_total, size, align, 0, false, zeroed, false)
                };
                Some((base, false))
            }
            AllocatorKind::SlabCustom { .. } => {
                if IN_CUSTOM_HOOK.with(Cell::get) {
                    return None;
                }
                if !self.check_budget(size) {
                    oom!();
                }
                let Some(raw_total) = raw_total_for(size, align) else {
                    oom!();
                };
                let raw_total = raw_total.next_multiple_of(8);
                let (state_in, state_class, slab_w, alloc_clo, unc) = match &self.kind {
                    AllocatorKind::SlabCustom {
                        state,
                        state_class,
                        view_slab_word,
                        alloc_clo,
                        bitmap,
                        ..
                    } => (*state, *state_class, *view_slab_word, *alloc_clo, bitmap.uncached),
                    _ => unreachable!(),
                };
                let (new_state, maybe_off) = unsafe {
                    self.invoke_custom_hook(|| {
                        if state_class != 0 {
                            crate::rc::cinch_dup(state_in);
                        }
                        crate::rc::cinch_dup(slab_w);
                        let mut argv = [state_in, slab_w, raw_total as i64, align as i64];
                        let pair = apply_args(alloc_clo, &mut argv);
                        let p = pair as usize as *const i64;
                        let st_out = p.read();
                        let opt = p.add(1).read();
                        if state_class != 0 {
                            crate::rc::cinch_dup(st_out);
                        }
                        let off = if opt == 0 || (opt & 1) != 0 {
                            None
                        } else {
                            let op = opt as usize as *const u8;
                            if block::ctor_tag_of(op) == 1 {
                                Some(op.cast::<usize>().read())
                            } else {
                                None
                            }
                        };
                        crate::rc::cinch_drop(pair);
                        (st_out, off)
                    })
                };
                if let AllocatorKind::SlabCustom { state, .. } = &mut self.kind {
                    let old_st = *state;
                    *state = new_state;
                    if state_class != 0 {
                        unsafe { crate::rc::cinch_drop(old_st) };
                    }
                }
                let Some(offset) = maybe_off else {
                    oom!();
                };
                let raw = match &self.kind {
                    AllocatorKind::SlabCustom { bitmap, .. } => {
                        if offset % align != 0 {
                            crate::abi::panic_exit(
                                b"custom slab allocator returned misaligned offset",
                            );
                        }
                        match unsafe { bitmap.mark_occupied(offset, raw_total) } {
                            Ok(true) => bitmap.usable_base.wrapping_add(offset),
                            Ok(false) => crate::abi::panic_exit(
                                b"custom slab allocator returned overlapping range",
                            ),
                            Err(()) => crate::abi::panic_exit(
                                b"custom slab allocator returned out-of-bounds offset",
                            ),
                        }
                    }
                    _ => unreachable!(),
                };
                self.record_alloc(size);
                let base = unsafe {
                    init_scoped_meta(owner_ptr, raw, raw_total, size, align, 0, false, zeroed, unc)
                };
                Some((base, false))
            }
            AllocatorKind::RawCustom { alloc_clo, .. } => {
                let clo = *alloc_clo;
                if IN_CUSTOM_HOOK.with(Cell::get) {
                    return None;
                }
                if !self.check_budget(size) {
                    oom!();
                }
                let Some(raw_total) = raw_total_for(size, align) else {
                    oom!();
                };
                let raw = unsafe {
                    self.invoke_custom_hook(|| {
                        let mut argv = [raw_total as i64, align as i64];
                        apply_args(clo, &mut argv) as usize as *mut u8
                    })
                };
                if raw.is_null() {
                    oom!();
                }
                if untag_addr(raw as usize) % align != 0 {
                    crate::abi::panic_exit(b"custom raw allocator returned misaligned pointer");
                }
                self.record_alloc(size);
                let base = unsafe {
                    init_scoped_meta(owner_ptr, raw, raw_total, size, align, 0, false, zeroed, false)
                };
                Some((base, false))
            }
        }
    }

    /// Attempt to resize a live mortal block (`meta`) in place from `old_size` to
    /// `new_size` (tip resize on `Bump`/`FixedBuffer`, O(1) neighbor absorption on
    /// TLSF `Pool`, or user `resize` hook on `SlabCustom`/`RawCustom`).
    unsafe fn try_resize_mortal(&mut self, meta: *mut ScopedBlockMeta, new_size: usize) -> bool {
        let old_size = (unsafe { (*meta).tagged_size } >> 1) as usize;
        let align = ((unsafe { (*meta).align_and_flags } >> META_ALIGN_SHIFT) as usize)
            .max(MIN_BLOCK_ALIGN);
        let base = unsafe { base_of_meta(meta) };
        let raw_ptr = unsafe { (*meta).raw_ptr };
        let old_raw_total = unsafe { (*meta).raw_total };
        let head_delta = untag_addr(base as usize) - untag_addr(raw_ptr as usize);
        let Some(new_raw_total) = head_delta.checked_add(new_size) else {
            return false;
        };
        let new_raw_total = new_raw_total.next_multiple_of(8);

        if new_size > old_size && !self.check_budget(new_size - old_size) {
            return false;
        }

        let resized = match &mut self.kind {
            AllocatorKind::Bump { current, .. } => {
                let ch_ptr = *current;
                if ch_ptr.is_null() {
                    false
                } else {
                    self.lock_if_sync();
                    let ch = unsafe { &mut *ch_ptr };
                    let ch_base = untag_addr(ch.base as usize);
                    let raw_addr = untag_addr(raw_ptr as usize);
                    let ok = if raw_addr >= ch_base
                        && raw_addr + old_raw_total == ch_base + ch.used
                        && raw_addr - ch_base + new_raw_total <= ch.cap
                    {
                        ch.used = raw_addr - ch_base + new_raw_total;
                        true
                    } else {
                        false
                    };
                    self.unlock_if_sync();
                    ok
                }
            }
            AllocatorKind::FixedBuffer { .. } => {
                self.lock_if_sync();
                let ok = if let AllocatorKind::FixedBuffer {
                    base: fbase,
                    cap,
                    cursor,
                    ..
                } = &mut self.kind
                {
                    let lo = untag_addr(*fbase as usize);
                    let raw_addr = untag_addr(raw_ptr as usize);
                    if raw_addr >= lo
                        && raw_addr + old_raw_total == lo + *cursor
                        && raw_addr - lo + new_raw_total <= *cap
                    {
                        *cursor = raw_addr - lo + new_raw_total;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                self.unlock_if_sync();
                ok
            }
            AllocatorKind::Pool { pool, .. } => unsafe { (**pool).try_resize(raw_ptr, new_raw_total) },
            AllocatorKind::SlabCustom { resize_clo, .. } => {
                if *resize_clo == 0 || IN_CUSTOM_HOOK.with(Cell::get) {
                    false
                } else {
                    let (state_in, state_class, slab_w, rclo, offset) = match &self.kind {
                        AllocatorKind::SlabCustom {
                            state,
                            state_class,
                            view_slab_word,
                            resize_clo,
                            bitmap,
                            ..
                        } => (
                            *state,
                            *state_class,
                            *view_slab_word,
                            *resize_clo,
                            untag_addr(raw_ptr as usize) - untag_addr(bitmap.usable_base as usize),
                        ),
                        _ => unreachable!(),
                    };
                    let (new_state, ok) = unsafe {
                        self.invoke_custom_hook(|| {
                            if state_class != 0 {
                                crate::rc::cinch_dup(state_in);
                            }
                            crate::rc::cinch_dup(slab_w);
                            let mut argv = [
                                state_in,
                                slab_w,
                                offset as i64,
                                old_raw_total as i64,
                                new_raw_total as i64,
                                align as i64,
                            ];
                            let pair = apply_args(rclo, &mut argv);
                            let p = pair as usize as *const i64;
                            let st_out = p.read();
                            let ok_b = p.add(1).read() != 0;
                            if state_class != 0 {
                                crate::rc::cinch_dup(st_out);
                            }
                            crate::rc::cinch_drop(pair);
                            (st_out, ok_b)
                        })
                    };
                    if let AllocatorKind::SlabCustom { state, .. } = &mut self.kind {
                        let old_st = *state;
                        *state = new_state;
                        if state_class != 0 {
                            unsafe { crate::rc::cinch_drop(old_st) };
                        }
                    }
                    if ok {
                        if let AllocatorKind::SlabCustom { bitmap, .. } = &self.kind {
                            if !unsafe { bitmap.resize_range(offset, old_raw_total, new_raw_total) }
                            {
                                crate::abi::panic_exit(
                                    b"custom slab allocator resize overlapped live range",
                                );
                            }
                        }
                    }
                    ok
                }
            }
            AllocatorKind::RawCustom { resize_clo, .. } => {
                if *resize_clo == 0 || IN_CUSTOM_HOOK.with(Cell::get) {
                    false
                } else {
                    let rclo = *resize_clo;
                    unsafe {
                        self.invoke_custom_hook(|| {
                            let mut argv = [
                                raw_ptr as usize as i64,
                                old_raw_total as i64,
                                new_raw_total as i64,
                                align as i64,
                            ];
                            apply_args(rclo, &mut argv) != 0
                        })
                    }
                }
            }
            _ => false,
        };

        if resized {
            unsafe {
                (*meta).raw_total = new_raw_total;
                (*meta).tagged_size = ((new_size as u64) << 1) | 1;
            }
            if new_size > old_size {
                self.record_alloc(new_size - old_size);
            } else {
                self.record_free(old_size - new_size);
            }
        }
        resized
    }

    /// Mark all counted children reachable from this allocator's live blocks atomic.
    unsafe fn mark_mt_contents(&self) {
        match &self.kind {
            AllocatorKind::Bump { served_counted, .. }
            | AllocatorKind::FixedBuffer { served_counted, .. } => {
                for &p in served_counted {
                    let h = unsafe { block::read_header(p) };
                    let scan = unsafe { block::Scan::of(p, h) };
                    let mut at = scan.words();
                    while let Some((slot, _)) = scan.counted_below(at) {
                        at = slot;
                        let child = unsafe { p.cast::<i64>().add(slot).read() };
                        unsafe { crate::rc::cinch_mark_mt(child) };
                    }
                }
            }
            _ => {}
        }
        let mut cur = self.mortal_head;
        while !cur.is_null() {
            let p = unsafe { payload_of_meta(cur) };
            let h = unsafe { block::read_header(p) };
            if header_kind(h) != KIND_FREED {
                unsafe { crate::rc::cinch_mark_mt(p as usize as i64) };
            }
            cur = unsafe { (*cur).next };
        }
    }

    /// Explicit raw allocation (`size`, `align`) returning address or `0` on OOM (legacy `alloc-raw`).
    unsafe fn alloc_raw(&mut self, size: usize, align: usize) -> usize {
        let align = align.max(MIN_BLOCK_ALIGN);
        let size = size.max(1);
        match &mut self.kind {
            AllocatorKind::Delegate { target, .. } => {
                let t = *target;
                if t.is_null() {
                    0
                } else {
                    unsafe { (*t).alloc_raw(size, align) }
                }
            }
            AllocatorKind::Global | AllocatorKind::System | AllocatorKind::Budget { .. } => {
                if !self.check_budget(size) {
                    return 0;
                }
                let Ok(layout) = Layout::from_size_align(size, align) else {
                    return 0;
                };
                let p = unsafe { crate::heap::alloc_raw_system(layout) };
                if !p.is_null() {
                    self.record_alloc(size);
                }
                p as usize
            }
            AllocatorKind::Bump { .. } | AllocatorKind::FixedBuffer { .. } => {
                if !self.check_budget(size) {
                    return 0;
                }
                let Some(p) = (unsafe { self.try_carve_arena(size, align, true) }) else {
                    return 0;
                };
                let unc = matches!(self.kind, AllocatorKind::FixedBuffer { uncached: true, .. });
                unsafe { zero_bytes(p, size, unc) };
                self.record_alloc(size);
                p as usize
            }
            AllocatorKind::Pool { pool, .. } => {
                let pool_ptr = *pool;
                if !self.check_budget(size) {
                    return 0;
                }
                let p = unsafe { (*pool_ptr).alloc(size, align, true) };
                if !p.is_null() {
                    self.record_alloc(size);
                }
                p as usize
            }
            AllocatorKind::Custom { alloc_clo, .. } | AllocatorKind::RawCustom { alloc_clo, .. } => {
                let clo = *alloc_clo;
                let addr = unsafe {
                    self.invoke_custom_hook(|| {
                        let mut argv = [size as i64, align as i64];
                        apply_args(clo, &mut argv) as usize
                    })
                };
                if addr != 0 {
                    unsafe { (addr as *mut u8).write_bytes(0, size) };
                    self.record_alloc(size);
                }
                addr
            }
            AllocatorKind::SlabCustom { .. } => 0,
        }
    }

    /// Explicit raw free (`addr`, `size`, `align`) (legacy `free-raw`).
    unsafe fn free_raw(&mut self, addr: usize, size: usize, align: usize) {
        if addr == 0 {
            return;
        }
        let align = align.max(MIN_BLOCK_ALIGN);
        let size = size.max(1);
        match &mut self.kind {
            AllocatorKind::Delegate { target, .. } => {
                let t = *target;
                if !t.is_null() {
                    unsafe { (*t).free_raw(addr, size, align) };
                }
            }
            AllocatorKind::Global | AllocatorKind::System | AllocatorKind::Budget { .. } => {
                if let Ok(layout) = Layout::from_size_align(size, align) {
                    unsafe { crate::heap::free_raw_system(addr as *mut u8, layout) };
                    self.record_free(size);
                }
            }
            AllocatorKind::Bump { current, .. } => {
                if !current.is_null() {
                    let ch = unsafe { &mut **current };
                    if untag_addr(addr) + size == untag_addr(ch.base as usize) + ch.used {
                        ch.used -= size;
                        self.record_free(size);
                    }
                }
            }
            AllocatorKind::FixedBuffer { base, cursor, .. } => {
                if untag_addr(addr) + size == untag_addr(*base as usize) + *cursor {
                    *cursor -= size;
                    self.record_free(size);
                }
            }
            AllocatorKind::Pool { pool, .. } => {
                let p = addr as *mut u8;
                if unsafe { (**pool).owns(p) } {
                    let freed = unsafe { (**pool).free(p) };
                    self.record_free(freed);
                }
            }
            AllocatorKind::Custom { free_clo, .. } | AllocatorKind::RawCustom { free_clo, .. } => {
                let clo = *free_clo;
                unsafe {
                    self.invoke_custom_hook(|| {
                        let mut argv = [addr as i64, size as i64, align as i64];
                        apply_args(clo, &mut argv);
                    });
                }
                self.record_free(size);
            }
            AllocatorKind::SlabCustom { .. } => {}
        }
    }

    /// Reset a scratch allocator in $O(1)$, capping retained bump chunks at
    /// `retain_cap` bytes (used by `alloc-reset` and `heap/loop`'s 256 KiB cap).
    unsafe fn reset_with_cap(&mut self, retain_cap: usize) {
        let self_ptr = self as *mut ScopedAllocator;
        let debug = crate::heap::rc_debug();
        let zero_free = self.zero_on_free;
        self.session_promoted.clear();
        match &mut self.kind {
            AllocatorKind::Delegate { target, .. } => {
                let t = *target;
                if !t.is_null() {
                    unsafe { (*t).reset_with_cap(retain_cap) };
                }
            }
            AllocatorKind::Bump { .. } => {
                let (list, imm_c, imm_b) = match &mut self.kind {
                    AllocatorKind::Bump {
                        served_counted,
                        immortal_count,
                        immortal_bytes,
                        ..
                    } => (
                        std::mem::take(served_counted),
                        std::mem::replace(immortal_count, 0),
                        std::mem::replace(immortal_bytes, 0),
                    ),
                    _ => (Vec::new(), 0, 0),
                };
                for p in list {
                    let h = unsafe { block::read_header(p) };
                    unsafe { crate::rc::release_children(p, h, debug) };
                }
                crate::heap::fold_arena_blocks(imm_c as u64, imm_b as u64);
                unsafe { release_remaining_mortals(self_ptr) };
                if let AllocatorKind::Bump {
                    head,
                    current,
                    next_chunk,
                    ..
                } = &mut self.kind
                {
                    // Keep at most one chunk whose `cap <= retain_cap`; unmap spikes!
                    let mut kept: *mut BumpChunk = null_mut();
                    let mut ch = *head;
                    while !ch.is_null() {
                        let next = unsafe { (*ch).next };
                        let (base, cap, used) = unsafe { ((*ch).base, (*ch).cap, (*ch).used) };
                        if zero_free && used > 0 {
                            unsafe { scrub_bytes_volatile(base, used) };
                        }
                        if kept.is_null() && cap <= retain_cap.max(page_size()) {
                            unsafe {
                                (*ch).next = null_mut();
                                (*ch).used = 0;
                            }
                            kept = ch;
                        } else {
                            let _ = crate::sys::munmap(base as usize as i64, cap);
                            crate::heap::discharge_backing(cap);
                            drop(unsafe { Box::from_raw(ch) });
                        }
                        ch = next;
                    }
                    *head = kept;
                    *current = kept;
                    *next_chunk = MIN_BUMP_CHUNK.max(page_size());
                }
                self.used_bytes.store(0, Relaxed);
            }
            AllocatorKind::FixedBuffer { .. } => {
                let (list, imm_c, imm_b) = match &mut self.kind {
                    AllocatorKind::FixedBuffer {
                        served_counted,
                        immortal_count,
                        immortal_bytes,
                        ..
                    } => (
                        std::mem::take(served_counted),
                        std::mem::replace(immortal_count, 0),
                        std::mem::replace(immortal_bytes, 0),
                    ),
                    _ => (Vec::new(), 0, 0),
                };
                for p in list {
                    let h = unsafe { block::read_header(p) };
                    unsafe { crate::rc::release_children(p, h, debug) };
                }
                crate::heap::fold_arena_blocks(imm_c as u64, imm_b as u64);
                unsafe { release_remaining_mortals(self_ptr) };
                if let AllocatorKind::FixedBuffer { base, cursor, .. } = &mut self.kind {
                    if zero_free && *cursor > 0 {
                        unsafe { scrub_bytes_volatile(*base, *cursor) };
                    }
                    *cursor = 0;
                }
                self.used_bytes.store(0, Relaxed);
            }
            AllocatorKind::Pool { .. } => {
                unsafe { release_remaining_mortals(self_ptr) };
                if let AllocatorKind::Pool { pool, .. } = &mut self.kind {
                    unsafe { (**pool).reset() };
                }
                self.used_bytes.store(0, Relaxed);
            }
            AllocatorKind::SlabCustom { .. } | AllocatorKind::RawCustom { .. } => {
                unsafe { release_remaining_mortals(self_ptr) };
                self.used_bytes.store(0, Relaxed);
            }
            AllocatorKind::Global
            | AllocatorKind::System
            | AllocatorKind::Budget { .. }
            | AllocatorKind::Custom { .. } => {}
        }
    }

    /// Release all allocations and backing chunks owned by `self` in place (safe
    /// to call during `unwind_to_alloc` and `teardown`; idempotent on double call).
    unsafe fn release_contents_in_place(&mut self, aborted: bool) {
        let self_ptr = self as *mut ScopedAllocator;
        let debug = crate::heap::rc_debug();
        let zero_free = self.zero_on_free;
        self.session_promoted.clear();
        match &mut self.kind {
            AllocatorKind::Bump { .. } => {
                let (list, imm_c, imm_b, use_warm) = match &mut self.kind {
                    AllocatorKind::Bump {
                        served_counted,
                        immortal_count,
                        immortal_bytes,
                        use_warm_cache,
                        ..
                    } => (
                        std::mem::take(served_counted),
                        std::mem::replace(immortal_count, 0),
                        std::mem::replace(immortal_bytes, 0),
                        *use_warm_cache,
                    ),
                    _ => (Vec::new(), 0, 0, false),
                };
                for p in list {
                    let h = unsafe { block::read_header(p) };
                    unsafe { crate::rc::release_children(p, h, debug) };
                }
                crate::heap::fold_arena_blocks(imm_c as u64, imm_b as u64);
                unsafe { release_remaining_mortals(self_ptr) };
                if let AllocatorKind::Bump { head, current, .. } = &mut self.kind {
                    let mut ch = std::mem::replace(head, null_mut());
                    *current = null_mut();
                    while !ch.is_null() {
                        let next = unsafe { (*ch).next };
                        let (base, cap, used) = unsafe { ((*ch).base, (*ch).cap, (*ch).used) };
                        if zero_free && used > 0 {
                            unsafe { scrub_bytes_volatile(base, used) };
                        }
                        let cached = use_warm
                            && !zero_free
                            && WARM_BUMP.try_with(|c| c.put(base, cap)).unwrap_or(false);
                        if !cached {
                            let _ = crate::sys::munmap(base as usize as i64, cap);
                            crate::heap::discharge_backing(cap);
                        }
                        drop(unsafe { Box::from_raw(ch) });
                        ch = next;
                    }
                }
            }
            AllocatorKind::FixedBuffer { .. } => {
                let (list, imm_c, imm_b) = match &mut self.kind {
                    AllocatorKind::FixedBuffer {
                        served_counted,
                        immortal_count,
                        immortal_bytes,
                        ..
                    } => (
                        std::mem::take(served_counted),
                        std::mem::replace(immortal_count, 0),
                        std::mem::replace(immortal_bytes, 0),
                    ),
                    _ => (Vec::new(), 0, 0),
                };
                for p in list {
                    let h = unsafe { block::read_header(p) };
                    unsafe { crate::rc::release_children(p, h, debug) };
                }
                crate::heap::fold_arena_blocks(imm_c as u64, imm_b as u64);
                unsafe { release_remaining_mortals(self_ptr) };
                if let AllocatorKind::FixedBuffer {
                    base,
                    map_len,
                    cursor,
                    ..
                } = &mut self.kind
                {
                    if zero_free && *cursor > 0 && !base.is_null() {
                        unsafe { scrub_bytes_volatile(*base, *cursor) };
                    }
                    let ml = std::mem::replace(map_len, 0);
                    let b = std::mem::replace(base, null_mut());
                    *cursor = 0;
                    if ml > 0 && !b.is_null() {
                        let _ = crate::sys::munmap(b as usize as i64, ml);
                        crate::heap::discharge_backing(ml);
                    }
                }
            }
            AllocatorKind::Pool { .. } => {
                if !aborted {
                    unsafe { release_remaining_mortals(self_ptr) };
                }
                if let AllocatorKind::Pool {
                    pool,
                    backing_charged,
                } = &mut self.kind
                {
                    let p = std::mem::replace(pool, null_mut());
                    let charged = std::mem::replace(backing_charged, 0);
                    if !p.is_null() {
                        unsafe { FixedPool::destroy(p) };
                    }
                    if charged > 0 {
                        crate::heap::discharge_backing(charged);
                    }
                }
            }
            AllocatorKind::Budget { .. } | AllocatorKind::System => {
                // Surviving blocks belong to the process heap: detach `owner`
                // so later `cinch_free` frees them straight to the global backing.
                let mut cur = std::mem::replace(&mut self.mortal_head, null_mut());
                while !cur.is_null() {
                    let next = unsafe { (*cur).next };
                    unsafe {
                        (*cur).owner = null_mut();
                        (*cur).prev = null_mut();
                        (*cur).next = null_mut();
                    }
                    cur = next;
                }
            }
            AllocatorKind::Custom { .. } => {
                unsafe { release_remaining_mortals(self_ptr) };
            }
            AllocatorKind::SlabCustom { .. } => {
                unsafe { release_remaining_mortals(self_ptr) };
                if let AllocatorKind::SlabCustom {
                    slab_backing,
                    slab_map_len,
                    bitmap,
                    view_slab_word,
                    state,
                    state_class,
                    alloc_clo,
                    free_clo,
                    resize_clo,
                } = &mut self.kind
                {
                    if zero_free && bitmap.usable_bytes > 0 && !bitmap.usable_base.is_null() {
                        unsafe { scrub_bytes_volatile(bitmap.usable_base, bitmap.usable_bytes) };
                    }
                    let sw = std::mem::replace(view_slab_word, 0);
                    let st = std::mem::replace(state, 0);
                    let aclo = std::mem::replace(alloc_clo, 0);
                    let fclo = std::mem::replace(free_clo, 0);
                    let rclo = std::mem::replace(resize_clo, 0);
                    let sc = *state_class;
                    unsafe {
                        if sw != 0 {
                            crate::rc::cinch_drop(sw);
                        }
                        if sc != 0 && st != 0 {
                            crate::rc::cinch_drop(st);
                        }
                        if aclo != 0 {
                            crate::rc::cinch_drop(aclo);
                        }
                        if fclo != 0 {
                            crate::rc::cinch_drop(fclo);
                        }
                        if rclo != 0 {
                            crate::rc::cinch_drop(rclo);
                        }
                    }
                    let ml = std::mem::replace(slab_map_len, 0);
                    let b = std::mem::replace(slab_backing, null_mut());
                    if ml > 0 && !b.is_null() {
                        let _ = crate::sys::munmap(b as usize as i64, ml);
                        crate::heap::discharge_backing(ml);
                    }
                }
            }
            AllocatorKind::RawCustom { .. } => {
                unsafe { release_remaining_mortals(self_ptr) };
                if let AllocatorKind::RawCustom {
                    alloc_clo,
                    free_clo,
                    resize_clo,
                    realloc_clo,
                } = &mut self.kind
                {
                    let a = std::mem::replace(alloc_clo, 0);
                    let f = std::mem::replace(free_clo, 0);
                    let r = std::mem::replace(resize_clo, 0);
                    let re = std::mem::replace(realloc_clo, 0);
                    unsafe {
                        if a != 0 {
                            crate::rc::cinch_drop(a);
                        }
                        if f != 0 {
                            crate::rc::cinch_drop(f);
                        }
                        if r != 0 {
                            crate::rc::cinch_drop(r);
                        }
                        if re != 0 {
                            crate::rc::cinch_drop(re);
                        }
                    }
                }
            }
            AllocatorKind::Global | AllocatorKind::Delegate { .. } => {}
        }
    }

    /// Tear down the allocator when its scope exits (normally or via $O(1)$ escape).
    unsafe fn teardown(mut self, aborted: bool) {
        unsafe { self.release_contents_in_place(aborted) };
    }
}

/// Release any mortal blocks still linked in `alloc.mortal_head` in three
/// zero-allocation intrusive passes so parent-before-child graphs never read
/// freed children and `Custom`/`SlabCustom`/`RawCustom` backing memory is
/// returned even under `CINCH_RC_DEBUG=1` quarantine.
unsafe fn release_remaining_mortals(alloc: *mut ScopedAllocator) {
    let head = unsafe { std::mem::replace(&mut (*alloc).mortal_head, null_mut()) };
    if head.is_null() {
        return;
    }
    let debug = crate::heap::rc_debug();

    // Pass 1: mark every still-live block as `RC_IMMORTAL` so Pass 2 releases
    // only edges pointing outside `head`.
    let mut cur = head;
    while !cur.is_null() {
        let p = unsafe { payload_of_meta(cur) };
        let h = unsafe { block::read_header(p) };
        let k = header_kind(h);
        if k != KIND_FREED && rc(h) != RC_IMMORTAL {
            let mark = block::header(RC_IMMORTAL, k, header_layout(h));
            unsafe { block::write_header(p, mark) };
        }
        cur = unsafe { (*cur).next };
    }

    // Pass 2: release external children while all `head` headers remain intact.
    let mut cur = head;
    while !cur.is_null() {
        let p = unsafe { payload_of_meta(cur) };
        let h = unsafe { block::read_header(p) };
        if header_kind(h) != KIND_FREED {
            unsafe { crate::rc::release_children(p, h, debug) };
        }
        cur = unsafe { (*cur).next };
    }

    // Pass 3: shallow-dispose each live block, and under `CINCH_RC_DEBUG=1`
    // return quarantined raw backing buffers to user free hooks.
    let mut cur = head;
    while !cur.is_null() {
        let next = unsafe { (*cur).next };
        unsafe {
            (*cur).prev = null_mut();
            (*cur).next = null_mut();
        }
        let raw_ptr = unsafe { (*cur).raw_ptr };
        let raw_total = unsafe { (*cur).raw_total };
        let align = ((unsafe { (*cur).align_and_flags } >> META_ALIGN_SHIFT) as usize)
            .max(MIN_BLOCK_ALIGN);
        let p = unsafe { payload_of_meta(cur) };
        let base = unsafe { base_of_meta(cur) };
        let h = unsafe { block::read_header(p) };
        if header_kind(h) != KIND_FREED {
            let forced = block::header(1, header_kind(h), header_layout(h));
            unsafe { block::write_header(p, forced) };
            unsafe { crate::rc::dispose_detached(p, forced) };
            if debug {
                remove_overlapping_scoped_base(base);
                unsafe { release_custom_backing_on_debug_teardown(alloc, raw_ptr, raw_total, align) };
            }
        } else {
            remove_overlapping_scoped_base(base);
            unsafe { release_custom_backing_on_debug_teardown(alloc, raw_ptr, raw_total, align) };
        }
        cur = next;
    }
}

unsafe fn release_custom_backing_on_debug_teardown(
    alloc: *mut ScopedAllocator,
    raw_ptr: *mut u8,
    raw_total: usize,
    align: usize,
) {
    match unsafe { &mut (*alloc).kind } {
        AllocatorKind::Custom { free_clo, .. } | AllocatorKind::RawCustom { free_clo, .. } => {
            let clo = *free_clo;
            if clo != 0 {
                unsafe {
                    (*alloc).invoke_custom_hook(|| {
                        let mut argv = [raw_ptr as usize as i64, raw_total as i64, align as i64];
                        apply_args(clo, &mut argv);
                    });
                }
            }
        }
        AllocatorKind::SlabCustom {
            bitmap,
            view_slab_word,
            state,
            state_class,
            free_clo,
            ..
        } => {
            let fclo = *free_clo;
            let sw = *view_slab_word;
            let st_in = *state;
            let sc = *state_class;
            let offset = untag_addr(raw_ptr as usize) - untag_addr(bitmap.usable_base as usize);
            let _ = unsafe { bitmap.mark_free(offset, raw_total) };
            if fclo != 0 {
                let new_st = unsafe {
                    (*alloc).invoke_custom_hook(|| {
                        if sc != 0 {
                            crate::rc::cinch_dup(st_in);
                        }
                        crate::rc::cinch_dup(sw);
                        let mut argv = [
                            st_in,
                            sw,
                            offset as i64,
                            raw_total as i64,
                            align as i64,
                        ];
                        apply_args(fclo, &mut argv)
                    })
                };
                *state = new_st;
                if sc != 0 {
                    unsafe { crate::rc::cinch_drop(st_in) };
                }
            }
        }
        _ => {}
    }
}

// ===========================================================================
// $O(1)$ Hooks called by `block.rs`, `heap.rs`, `slots.rs`, `arrays.rs`, `abi.rs`
// ===========================================================================

/// Try to serve a shaped block from the current thread's scoped `Bump`/`FixedBuffer`.
#[inline(always)]
pub(crate) unsafe fn serve_shaped(
    total: usize,
    prefix: usize,
    payload: usize,
    has_counted: bool,
) -> Option<*mut u8> {
    let cur = current();
    if cur.is_null() {
        return None;
    }
    unsafe { (*cur).serve_immortal(total, prefix, payload, has_counted) }
}

/// Try to serve a shaped block directly from `target` (`@cinch_alloc_ctor_in`).
#[inline(always)]
pub(crate) unsafe fn serve_shaped_in(
    target: *mut ScopedAllocator,
    total: usize,
    prefix: usize,
    payload: usize,
    has_counted: bool,
) -> Option<*mut u8> {
    let concrete = unsafe { unwrap_target(target) };
    if concrete.is_null() {
        return None;
    }
    unsafe { (*concrete).serve_immortal(total, prefix, payload, has_counted) }
}

/// Try to serve a mortal header block from the current thread's scoped allocator.
/// Returns `Some((base, charge_live))` or `None` to fall through to global.
#[inline(always)]
pub(crate) unsafe fn alloc_mortal(layout: Layout, zeroed: bool) -> Option<(*mut u8, bool)> {
    let cur = current();
    if cur.is_null() {
        return None;
    }
    unsafe { (*cur).alloc_mortal_impl(layout, zeroed, false) }
}

/// Directed mortal block allocation in `target`.
#[inline(always)]
pub(crate) unsafe fn alloc_mortal_in(
    target: *mut ScopedAllocator,
    layout: Layout,
    zeroed: bool,
) -> Option<(*mut u8, bool)> {
    let concrete = unsafe { unwrap_target(target) };
    if concrete.is_null() {
        return None;
    }
    unsafe { (*concrete).alloc_mortal_impl(layout, zeroed, false) }
}

/// Fallible directed mortal block allocation in `target` (null `base` on OOM).
#[inline(always)]
pub(crate) unsafe fn try_alloc_mortal_in(
    target: *mut ScopedAllocator,
    layout: Layout,
    zeroed: bool,
) -> Option<(*mut u8, bool)> {
    let concrete = unsafe { unwrap_target(target) };
    if concrete.is_null() {
        return None;
    }
    unsafe { (*concrete).alloc_mortal_impl(layout, zeroed, true) }
}

/// Allocate from the installed `#[global-heap]` (if any).
#[inline]
pub(crate) unsafe fn alloc_global_heap_mortal(
    layout: Layout,
    zeroed: bool,
) -> Option<(*mut u8, bool)> {
    let gh = GLOBAL_HEAP.load(Acquire);
    if gh.is_null() {
        return None;
    }
    unsafe { (*gh).alloc_mortal_impl(layout, zeroed, false) }
}

/// Fallible allocation from the installed `#[global-heap]` (if any).
#[inline]
pub(crate) unsafe fn try_alloc_global_heap_mortal(
    layout: Layout,
    zeroed: bool,
) -> Option<(*mut u8, bool)> {
    let gh = GLOBAL_HEAP.load(Acquire);
    if gh.is_null() {
        return None;
    }
    unsafe { (*gh).alloc_mortal_impl(layout, zeroed, true) }
}

/// Mark a mortal block carrying [`ScopedBlockMeta`] as having an extra 8-byte
/// pre-header word (`ext`), placing its payload at `base + 16`.
#[inline]
pub(crate) unsafe fn note_mortal_ext(base: *mut u8) {
    if unsafe { has_scoped_meta(base) } {
        let meta = unsafe { meta_of(base) };
        unsafe { (*meta).align_and_flags |= META_HAS_EXT_BIT };
    }
}

/// Under `CINCH_RC_DEBUG=1`, update the owning scoped allocator's live-byte
/// counter in $O(1)$ so `used` and `limit` remain exact when blocks quarantine.
#[inline]
pub(crate) unsafe fn note_mortal_debug_free(base: *mut u8) {
    if !unsafe { has_scoped_meta(base) } {
        return;
    }
    let meta = unsafe { meta_of(base) };
    let owner = unsafe { (*meta).owner };
    if owner.is_null() {
        return;
    }
    let size = (unsafe { (*meta).tagged_size } >> 1) as usize;
    match unsafe { &(*owner).kind } {
        AllocatorKind::Pool { .. }
        | AllocatorKind::Budget { .. }
        | AllocatorKind::System
        | AllocatorKind::Custom { .. }
        | AllocatorKind::SlabCustom { .. }
        | AllocatorKind::RawCustom { .. } => {
            unsafe { (*owner).record_free(size) };
        }
        _ => {}
    }
}

/// Free a mortal block carrying [`ScopedBlockMeta`] directly back to its
/// owning [`ScopedAllocator`] in $O(1)$, returning `(block_size, discharge_live)`
/// for `heap.rs` single-layer accounting.
pub(crate) unsafe fn free_scoped_block(base: *mut u8) -> (usize, bool) {
    remove_overlapping_scoped_base(base);
    let meta = unsafe { meta_of(base) };
    let size = (unsafe { (*meta).tagged_size } >> 1) as usize;
    let flags = unsafe { (*meta).align_and_flags };
    let src_tag = (flags & 3) as usize;
    let charge_live = (flags & META_CHARGE_LIVE_BIT) != 0;
    let align = ((flags >> META_ALIGN_SHIFT) as usize).max(MIN_BLOCK_ALIGN);
    let raw_ptr = unsafe { (*meta).raw_ptr };
    let raw_total = unsafe { (*meta).raw_total };
    let owner = unsafe { (*meta).owner };

    if owner.is_null() {
        // Detached `Budget`/`System` block outliving a normal scope exit.
        unsafe { crate::heap::free_unaccounted_global_raw(raw_ptr, raw_total, align, src_tag) };
        return (size, charge_live);
    }

    let inst = unsafe { (*owner).instance };
    let zero_free = unsafe { (*owner).zero_on_free };
    if zero_free && size > 0 {
        unsafe { scrub_bytes_volatile(base, size) };
    }

    unsafe {
        (*owner).lock_if_sync();
        unlink_scoped_meta_locked(owner, meta);
    }

    match unsafe { &mut (*owner).kind } {
        AllocatorKind::Bump { current, .. } => {
            if !current.is_null() {
                let ch = unsafe { &mut **current };
                if untag_addr(raw_ptr as usize) + raw_total
                    == untag_addr(ch.base as usize) + ch.used
                {
                    ch.used -= raw_total;
                    unsafe { (*owner).record_free(size) };
                }
            }
            unsafe { (*owner).unlock_if_sync() };
        }
        AllocatorKind::FixedBuffer {
            base: buf_base,
            cursor,
            ..
        } => {
            if untag_addr(raw_ptr as usize) + raw_total == untag_addr(*buf_base as usize) + *cursor {
                *cursor -= raw_total;
                unsafe { (*owner).record_free(size) };
            }
            unsafe { (*owner).unlock_if_sync() };
        }
        AllocatorKind::Pool { pool, .. } => {
            let pool_ptr = *pool;
            unsafe {
                (*owner).record_free(size);
                (*owner).unlock_if_sync();
                let _ = (*pool_ptr).free(raw_ptr);
            }
        }
        AllocatorKind::Budget { .. } | AllocatorKind::System => {
            unsafe {
                (*owner).record_free(size);
                (*owner).unlock_if_sync();
                crate::heap::free_unaccounted_global_raw(raw_ptr, raw_total, align, src_tag);
            }
        }
        AllocatorKind::Custom { free_clo, .. } | AllocatorKind::RawCustom { free_clo, .. } => {
            let clo = *free_clo;
            unsafe {
                (*owner).record_free(size);
                (*owner).unlock_if_sync();
                (*owner).invoke_custom_hook(|| {
                    let mut argv = [raw_ptr as usize as i64, raw_total as i64, align as i64];
                    apply_args(clo, &mut argv);
                });
            }
        }
        AllocatorKind::SlabCustom { .. } => {
            let (offset, st_in, sc, sw, fclo) = match unsafe { &(*owner).kind } {
                AllocatorKind::SlabCustom {
                    bitmap,
                    view_slab_word,
                    state,
                    state_class,
                    free_clo,
                    ..
                } => {
                    let off =
                        untag_addr(raw_ptr as usize) - untag_addr(bitmap.usable_base as usize);
                    if !unsafe { bitmap.mark_free(off, raw_total) } {
                        unsafe { (*owner).unlock_if_sync() };
                        crate::abi::panic_exit(b"custom slab allocator double-free or corrupt range");
                    }
                    (off, *state, *state_class, *view_slab_word, *free_clo)
                }
                _ => unreachable!(),
            };
            unsafe {
                (*owner).record_free(size);
                (*owner).unlock_if_sync();
            }
            if zero_free {
                unsafe { scrub_bytes_volatile(raw_ptr, raw_total) };
            }
            let new_st = unsafe {
                (*owner).invoke_custom_hook(|| {
                    if sc != 0 {
                        crate::rc::cinch_dup(st_in);
                    }
                    crate::rc::cinch_dup(sw);
                    let mut argv = [st_in, sw, offset as i64, raw_total as i64, align as i64];
                    apply_args(fclo, &mut argv)
                })
            };
            unsafe { (*owner).lock_if_sync() };
            if let AllocatorKind::SlabCustom { state, .. } = unsafe { &mut (*owner).kind } {
                let old_st = *state;
                *state = new_st;
                if sc != 0 {
                    unsafe { crate::rc::cinch_drop(old_st) };
                }
            }
            unsafe { (*owner).unlock_if_sync() };
        }
        AllocatorKind::Global | AllocatorKind::Delegate { .. } => {
            unsafe { (*owner).unlock_if_sync() };
        }
    }

    if !inst.is_null() {
        unsafe { release_heap_instance_ref(inst) };
    }

    (size, charge_live)
}

/// Attempt $O(1)$ in-place tip/TLSF resize of a `KIND_ARRAY` block to hold `new_cap`
/// word slots without moving its address. Updates header/ext size on success.
pub(crate) unsafe fn try_resize_array_in_place(arr: i64, new_cap: usize) -> bool {
    let p = arr as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    if kind(h) != KIND_ARRAY || rc(h) != RC_FRESH {
        return false;
    }
    let Some(new_payload) = new_cap
        .checked_mul(8)
        .and_then(|n| n.checked_add(16))
        .and_then(|n| n.checked_next_multiple_of(8))
    else {
        return false;
    };
    unsafe { try_resize_unshaped_block(p, h, new_payload) }
}

/// Attempt $O(1)$ in-place tip/TLSF resize of an inline `KIND_BYTES` block to
/// hold `new_cap` payload bytes without moving its address.
pub(crate) unsafe fn try_resize_bytes_in_place(bytes_word: i64, new_cap: usize) -> bool {
    let p = bytes_word as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    if kind(h) != KIND_BYTES || rc(h) != RC_FRESH {
        return false;
    }
    let Some(new_payload) = std::mem::size_of::<Bytes>()
        .checked_add(new_cap)
        .and_then(|n| n.checked_next_multiple_of(8))
    else {
        return false;
    };
    unsafe { try_resize_unshaped_block(p, h, new_payload) }
}

unsafe fn try_resize_unshaped_block(p: *mut u8, h: u64, new_payload: usize) -> bool {
    let l = layout(h);
    let has_ext = l == LAYOUT_BIG;
    let new_words = new_payload / 8;
    if !has_ext && new_words >= LAYOUT_BIG as usize {
        // Crossing into `LAYOUT_BIG` requires inserting a pre-header ext word.
        return false;
    }
    let prefix = if has_ext { 2 * HEADER_BYTES } else { HEADER_BYTES };
    let base = unsafe { p.sub(prefix) };
    if !unsafe { has_scoped_meta(base) } {
        return false;
    }
    let meta = unsafe { meta_of(base) };
    let owner = unsafe { (*meta).owner };
    if owner.is_null() {
        return false;
    }
    let Some(new_block_size) = new_payload.checked_add(prefix) else {
        return false;
    };
    if !unsafe { (*owner).try_resize_mortal(meta, new_block_size) } {
        return false;
    }
    if has_ext {
        unsafe { p.cast::<u64>().sub(2).write(new_payload as u64) };
    } else {
        let new_h = block::header(rc(h), kind(h), new_words as u32);
        unsafe { block::write_header(p, new_h) };
    }
    true
}

/// If `p` is an `RC_IMMORTAL` shaped block served from an active scoped `Bump`
/// or `FixedBuffer` allocator on this fiber/thread, return its payload byte count.
pub(crate) fn owns_bump_ptr(p: *const u8) -> Option<usize> {
    if !has_active_scoped_heaps() {
        return None;
    }
    let h = unsafe { block::read_header(p) };
    if rc(h) != RC_IMMORTAL {
        return None;
    }
    let mut cur = CURRENT_ALLOC.with(Cell::get);
    while !cur.is_null() {
        let concrete = unsafe { unwrap_target(cur) };
        if !concrete.is_null() && unsafe { (*concrete).contains_bump_addr(p) } {
            let k = kind(h);
            let prefix = if matches!(k, KIND_CTOR | KIND_DICT | KIND_CLOSURE)
                && shape_escaped(layout(h))
            {
                2 * HEADER_BYTES
            } else {
                HEADER_BYTES
            };
            let pb = unsafe { p.sub(prefix + 8).cast::<u64>().read() as usize };
            return Some(pb);
        }
        cur = unsafe { (*cur).prev };
    }
    None
}

// ===========================================================================
// $O(1)$-stack iterative 25-kind Cheney/worklist graph promotion (`evacuate`)
// ===========================================================================

/// Explicit worklist item for $O(1)$-native-stack iterative graph evacuation.
enum EvacWork {
    /// Scan all counted slots of a shallow-copied shaped block (`CTOR`, `DICT`, `CLOSURE`).
    Shaped {
        src: *const u8,
        dst: *mut u8,
        h: u64,
    },
    /// Promote `MEMO_OWNED_WORD` (and update cached value slot if aliased).
    Memo {
        src: *const u8,
        dst: *mut u8,
    },
    /// Cycle-safe phase 2 of `KIND_KNOT`: promote `value` slot into `dst[1]`.
    Knot {
        src: *const u8,
        dst: *mut u8,
    },
    /// Promote quote code block holes `[CODE_PREFIX_WORDS .. words)`.
    Code {
        src: *const u8,
        dst: *mut u8,
        words: usize,
    },
    /// Promote counted `KIND_ARRAY` elements from `src` into newly allocated `dst`.
    ArrayCopy {
        src_slots: *const i64,
        dst_slots: *mut i64,
        len: usize,
        fmt: i64,
    },
    /// Lowered-horizon `KIND_ARRAY` already at `<= target_depth`: promote deeper
    /// elements in place (dropping displaced mortal references).
    ArrayInPlace {
        slots: *mut i64,
        len: usize,
        fmt: i64,
    },
    /// Promote `KIND_TENSOR` `{ data, shape }`.
    Tensor {
        src: *const u8,
        dst: *mut u8,
    },
    /// Promote `KIND_COLUMNAR` `{ left, right }` (words 3 and 4).
    Columnar {
        src: *const u8,
        dst: *mut u8,
    },
}

/// Core $O(1)$-stack iterative evacuation engine covering all 25 `KIND_*` block
/// kinds exhaustively without recursion or `getrandom`.
struct Evacuator<'a> {
    dst: *mut ScopedAllocator,
    target_depth: u32,
    dying: Option<&'a ScopedAllocator>,
    memo: &'a mut FxMap,
    worklist: Vec<EvacWork>,
    promoted_bytes: usize,
}

impl<'a> Evacuator<'a> {
    fn new(
        dst: *mut ScopedAllocator,
        target_depth: u32,
        dying: Option<&'a ScopedAllocator>,
        memo: &'a mut FxMap,
    ) -> Self {
        Self {
            dst,
            target_depth,
            dying,
            memo,
            worklist: Vec::new(),
            promoted_bytes: 0,
        }
    }

    #[inline]
    fn needs_promotion(&self, raw_word: i64, p: *const u8) -> bool {
        if let Some(src_alloc) = self.dying {
            return src_alloc.owns_root(raw_word);
        }
        // When `target_depth` is specified without a single `dying` scope:
        // promote anything strictly deeper than `target_depth`, OR if `dst` is
        // non-null, anything not already owned by `dst`.
        let d = unsafe { depth_of_block(p) };
        if d > self.target_depth {
            return true;
        }
        if !self.dst.is_null() {
            let owner = unsafe { owner_of_block(p) };
            return !std::ptr::eq(owner, self.dst);
        }
        false
    }

    /// Run `f` with `CURRENT_ALLOC` temporarily switched to `self.dst` and no
    /// active legacy arena, then restore the caller's exact scope state.
    #[inline]
    unsafe fn in_dst<R>(&self, f: impl FnOnce() -> R) -> R {
        let saved_alloc = enter_scoped(self.dst);
        let saved_arena = crate::arena::replace_current(null_mut());
        let out = f();
        crate::arena::replace_current(saved_arena);
        enter_scoped(saved_alloc);
        out
    }

    /// Shallow-promote `word` into `self.dst` (allocating the destination shell
    /// and recording it in `self.memo` BEFORE queuing children on `self.worklist`).
    unsafe fn shallow(&mut self, word: i64, class_code: i64) -> i64 {
        if class_code == 0 || word == 0 || (word & 1) == 1 {
            return word;
        }
        // Untyped word (`class_code == -1`, e.g. `effects.rs` `abort_payload`):
        // never dereference unless address belongs to a live scoped heap above `target_depth`.
        if class_code < 0 && !is_scoped_block_above(word, self.target_depth) {
            return word;
        }
        let tag = word & PTR_TAG_MASK;
        let raw_word = word & !PTR_TAG_MASK;
        if raw_word == 0 {
            return word;
        }
        let addr = untag_addr(raw_word as usize);
        if let Some(copied) = self.memo.get(addr) {
            unsafe { crate::rc::cinch_dup(copied) };
            return copied | tag;
        }
        let p = raw_word as usize as *const u8;
        let h = unsafe { block::read_header(p) };
        let k = kind(h);
        let r = rc(h);

        // XIP Flash / `.rodata` guard: static `RC_IMMORTAL` blocks outside every
        // scratch arena/bump scope are never written to and never copied.
        let arena_pb = crate::arena::owns_ptr(p);
        let bump_pb = owns_bump_ptr(p);
        let is_scratch_immortal = arena_pb.is_some() || bump_pb.is_some();
        if r == RC_IMMORTAL && !is_scratch_immortal {
            return word;
        }

        // Check if block already resides at a safe depth / outside `dying`.
        if !self.needs_promotion(raw_word, p) {
            // Mutable `KIND_ARRAY` (`Slots`/`Var`) escaping to a shallower
            // horizon: lower its horizon and promote deeper elements in place!
            if k == KIND_ARRAY {
                let cur_h = unsafe { crate::arrays::array_horizon(raw_word) };
                let tgt_h = self.target_depth.min(u16::MAX as u32) as u16;
                if cur_h > tgt_h {
                    unsafe { crate::arrays::set_array_horizon(raw_word, tgt_h) };
                    let fmt = unsafe { crate::arrays::format(raw_word) };
                    if crate::arrays::counted(fmt) {
                        let len = unsafe { crate::arrays::cinch_array_len(raw_word) } as usize;
                        let slots = unsafe { crate::arrays::data_ptr(raw_word).cast::<i64>() };
                        self.worklist.push(EvacWork::ArrayInPlace { slots, len, fmt });
                    }
                }
            }
            // Unique destructor identity (`KIND_FINALIZED`): never clone carrier,
            // but promote any deeper counted payload word in place to depth 0.
            if k == KIND_FINALIZED {
                unsafe { self.promote_finalized_payload_in_place(p as *mut u8, h) };
            }
            unsafe { crate::rc::cinch_dup(raw_word) };
            return word;
        }

        // Exhaustive match over ALL 25 live `KIND_*` block kinds (`KIND_NONE..=KIND_FINALIZED`).
        let new_raw = match k {
            KIND_NONE => {
                crate::abi::panic_exit(b"compiler bug: evacuate encountered KIND_NONE block")
            }
            KIND_CTOR | KIND_DICT | KIND_CLOSURE => {
                let l = layout(h);
                let escaped = shape_escaped(l);
                let payload_bytes = match arena_pb
                    .or(bump_pb)
                    .or_else(|| unsafe { block::payload_bytes(p, h) }.map(|(pb, _)| pb))
                {
                    Some(pb) => pb,
                    None => crate::abi::panic_exit(
                        b"compiler bug: evacuate encountered shaped block with unknown size",
                    ),
                };
                let new_p = unsafe {
                    self.in_dst(|| {
                        if escaped {
                            let desc = p.cast::<u64>().sub(2).read() as usize as *const u64;
                            block::allocate_shaped_desc(payload_bytes, k, desc, false)
                        } else {
                            block::allocate_shaped(payload_bytes, k, l, false)
                        }
                    })
                };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes = self.promoted_bytes.saturating_add(payload_bytes);
                unsafe { std::ptr::copy_nonoverlapping(p, new_p, payload_bytes) };
                self.worklist.push(EvacWork::Shaped {
                    src: p,
                    dst: new_p,
                    h,
                });
                new_w
            }
            KIND_MEMO => {
                let payload_bytes = unsafe { block::payload_bytes(p, h) }
                    .map(|(pb, _)| pb)
                    .unwrap_or(24);
                let new_p = unsafe {
                    self.in_dst(|| block::allocate(payload_bytes, KIND_MEMO, RC_FRESH, false))
                };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes = self.promoted_bytes.saturating_add(payload_bytes);
                unsafe { std::ptr::copy_nonoverlapping(p, new_p, payload_bytes) };
                self.worklist.push(EvacWork::Memo { src: p, dst: new_p });
                new_w
            }
            KIND_KNOT => {
                // Cycle-safe two-phase promotion: record destination shell in
                // `self.memo` BEFORE queuing `value` on the iterative worklist.
                let payload_bytes = unsafe { block::payload_bytes(p, h) }
                    .map(|(pb, _)| pb)
                    .unwrap_or(16);
                let new_p = unsafe {
                    self.in_dst(|| block::allocate(payload_bytes, KIND_KNOT, RC_FRESH, false))
                };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes = self.promoted_bytes.saturating_add(payload_bytes);
                unsafe { std::ptr::copy_nonoverlapping(p, new_p, payload_bytes) };
                self.worklist.push(EvacWork::Knot { src: p, dst: new_p });
                new_w
            }
            KIND_NAT => {
                let src_nat = unsafe { &*p.cast::<crate::Nat>() };
                let cloned = src_nat.clone();
                let new_p = unsafe { self.in_dst(|| block::allocate_value(KIND_NAT, RC_FRESH, cloned)) };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes =
                    self.promoted_bytes.saturating_add(std::mem::size_of::<crate::Nat>());
                new_w
            }
            KIND_INT => {
                let src_int = unsafe { &*p.cast::<crate::Int>() };
                let cloned = src_int.clone();
                let new_p = unsafe { self.in_dst(|| block::allocate_value(KIND_INT, RC_FRESH, cloned)) };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes =
                    self.promoted_bytes.saturating_add(std::mem::size_of::<crate::Int>());
                new_w
            }
            KIND_BYTES => {
                let src_bytes = unsafe { &*p.cast::<Bytes>() };
                let slice = src_bytes.as_slice();
                let new_w = unsafe { self.in_dst(|| crate::abi::box_bytes_copy_slice(slice)) };
                self.memo.insert(addr, new_w);
                self.promoted_bytes = self.promoted_bytes.saturating_add(slice.len() + 16);
                new_w
            }
            KIND_BYTES_STATIC | KIND_SYM => {
                // Static `.rodata` / root-pinned interned symbols: depth 0, never copied.
                raw_word
            }
            KIND_CODE => {
                let payload_bytes = unsafe { block::payload_bytes(p, h) }
                    .map(|(pb, _)| pb)
                    .unwrap_or(CODE_PREFIX_WORDS as usize * 8);
                let new_p = unsafe {
                    self.in_dst(|| block::allocate(payload_bytes, KIND_CODE, RC_FRESH, false))
                };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes = self.promoted_bytes.saturating_add(payload_bytes);
                unsafe { std::ptr::copy_nonoverlapping(p, new_p, payload_bytes) };
                self.worklist.push(EvacWork::Code {
                    src: p,
                    dst: new_p,
                    words: payload_bytes / 8,
                });
                new_w
            }
            KIND_BOXED_SCALAR | KIND_RAW => {
                let payload_bytes = unsafe { block::payload_bytes(p, h) }
                    .map(|(pb, _)| pb)
                    .unwrap_or(8);
                let new_p = unsafe {
                    self.in_dst(|| block::allocate(payload_bytes, k, RC_FRESH, false))
                };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes = self.promoted_bytes.saturating_add(payload_bytes);
                unsafe { std::ptr::copy_nonoverlapping(p, new_p, payload_bytes) };
                new_w
            }
            KIND_ARRAY => {
                let fmt = unsafe { crate::arrays::format(raw_word) };
                let len = unsafe { crate::arrays::cinch_array_len(raw_word) };
                let dst_h = self.target_depth.min(u16::MAX as u32) as u16;
                let new_arr = unsafe {
                    crate::arrays::array_alloc_in(Some(self.dst), len, fmt, dst_h, false, false)
                };
                self.memo.insert(addr, new_arr);
                let byte_len = (len as usize) * crate::arrays::elem_width(fmt);
                self.promoted_bytes = self.promoted_bytes.saturating_add(byte_len + 16);
                if !crate::arrays::counted(fmt) {
                    if byte_len > 0 {
                        unsafe {
                            std::ptr::copy_nonoverlapping(
                                crate::arrays::data_ptr(raw_word),
                                crate::arrays::data_ptr(new_arr),
                                byte_len,
                            );
                        }
                    }
                } else {
                    self.worklist.push(EvacWork::ArrayCopy {
                        src_slots: unsafe { crate::arrays::data_ptr(raw_word).cast::<i64>() },
                        dst_slots: unsafe { crate::arrays::data_ptr(new_arr).cast::<i64>() },
                        len: len as usize,
                        fmt,
                    });
                }
                new_arr
            }
            KIND_TENSOR => {
                let new_p = unsafe { self.in_dst(|| block::allocate(16, KIND_TENSOR, RC_FRESH, true)) };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes = self.promoted_bytes.saturating_add(16);
                self.worklist.push(EvacWork::Tensor { src: p, dst: new_p });
                new_w
            }
            KIND_COLUMNAR => {
                let new_p =
                    unsafe { self.in_dst(|| block::allocate(40, KIND_COLUMNAR, RC_FRESH, true)) };
                let new_w = new_p as usize as i64;
                self.memo.insert(addr, new_w);
                self.promoted_bytes = self.promoted_bytes.saturating_add(40);
                // Copy raw header fields `[rows, columns, desc]`; `left` and `right` queued.
                unsafe { std::ptr::copy_nonoverlapping(p, new_p, 24) };
                self.worklist.push(EvacWork::Columnar { src: p, dst: new_p });
                new_w
            }
            KIND_TVAR | KIND_MVAR | KIND_ATOMIC | KIND_RWLOCK | KIND_CHANNEL | KIND_SELECT
            | KIND_BYTES_MAPPED => {
                // Root-pinned depth-0 synchronization identities and file mappings:
                // never duplicated; retain via `cinch_dup`.
                unsafe { crate::rc::cinch_dup(raw_word) };
                raw_word
            }
            KIND_BYTES_VIEW => {
                let view = unsafe { &*p.cast::<ByteView>() };
                let slice = view.bytes.as_slice();
                let owner_w = view.owner;
                let owner_p = owner_w as usize as *const u8;
                let owner_dying = owner_w != 0
                    && (owner_w & 1) == 0
                    && self.needs_promotion(owner_w, owner_p);
                let new_w = if !owner_dying {
                    // Owner outlives destination: $O(1)$ view clone retaining owner!
                    let new_view = unsafe { ByteView::new(slice, owner_w) };
                    let new_p = unsafe {
                        self.in_dst(|| block::allocate_value(KIND_BYTES_VIEW, RC_FRESH, new_view))
                    };
                    self.promoted_bytes =
                        self.promoted_bytes.saturating_add(std::mem::size_of::<ByteView>());
                    new_p as usize as i64
                } else {
                    let owner_addr = untag_addr(owner_w as usize);
                    if let Some(promoted_owner) = self.memo.get(owner_addr) {
                        // Owner ALSO escaped: rebase view onto `promoted_owner`!
                        let po_p = promoted_owner as usize as *const u8;
                        let orig_b = unsafe { &*owner_p.cast::<Bytes>() };
                        let prom_b = unsafe { &*po_p.cast::<Bytes>() };
                        let off = untag_addr(view.bytes.data_ptr() as usize)
                            .saturating_sub(untag_addr(orig_b.data_ptr() as usize));
                        let rebased_ptr = prom_b.data_ptr().wrapping_add(off);
                        let rebased_slice = if slice.is_empty() {
                            &[]
                        } else {
                            unsafe { std::slice::from_raw_parts(rebased_ptr, slice.len()) }
                        };
                        let new_view = unsafe { ByteView::new(rebased_slice, promoted_owner) };
                        let new_p = unsafe {
                            self.in_dst(|| {
                                block::allocate_value(KIND_BYTES_VIEW, RC_FRESH, new_view)
                            })
                        };
                        self.promoted_bytes =
                            self.promoted_bytes.saturating_add(std::mem::size_of::<ByteView>());
                        new_p as usize as i64
                    } else {
                        // Owner is dying and did not escape: compact ONLY `len`
                        // visible bytes into a fresh `KIND_BYTES` block!
                        let compact = unsafe { self.in_dst(|| crate::abi::box_bytes_copy_slice(slice)) };
                        self.promoted_bytes = self.promoted_bytes.saturating_add(slice.len() + 16);
                        compact
                    }
                };
                self.memo.insert(addr, new_w);
                new_w
            }
            KIND_FINALIZED => {
                // Unique destructor identity: NEVER cloned! Promote deeper
                // inner counted payload word in place and `cinch_dup` carrier.
                unsafe { self.promote_finalized_payload_in_place(p as *mut u8, h) };
                unsafe { crate::rc::cinch_dup(raw_word) };
                raw_word
            }
            _ => crate::abi::panic_exit(b"compiler bug: evacuate encountered unknown block kind"),
        };

        new_raw | tag
    }

    /// Promote BOTH counted slots of a root-pinned `KIND_FINALIZED` carrier —
    /// slot 0 (`reclaimer` closure) and slot 1 (`payload` when `(mask & 0b10) != 0`)
    /// — all the way to depth 0 (`null_mut()`) without ever cloning the carrier.
    unsafe fn promote_finalized_payload_in_place(&mut self, p: *mut u8, h: u64) {
        unsafe { promote_finalized_slots_to_depth0(p, h) };
    }

    /// Drain the iterative worklist until every reachable child has been promoted.
    unsafe fn drain(&mut self) {
        while let Some(item) = self.worklist.pop() {
            match item {
                EvacWork::Shaped { src, dst, h } => {
                    let scan = unsafe { block::Scan::of(src, h) };
                    let mut at = scan.words();
                    while let Some((slot, code)) = scan.counted_below(at) {
                        at = slot;
                        let child = unsafe { src.cast::<i64>().add(slot).read() };
                        let ev_child = unsafe { self.shallow(child, code as i64) };
                        unsafe { dst.cast::<i64>().add(slot).write(ev_child) };
                    }
                }
                EvacWork::Memo { src, dst } => {
                    let owned = unsafe { src.cast::<i64>().add(MEMO_OWNED_WORD as usize).read() };
                    let ev_owned = unsafe { self.shallow(owned, SCAN_OBJ as i64) };
                    unsafe {
                        dst.cast::<i64>()
                            .add(MEMO_OWNED_WORD as usize)
                            .write(ev_owned);
                        // If cached value slot (word 2) held the same pointer, keep it in sync.
                        let val_slot = src.cast::<i64>().add(2).read();
                        if val_slot == owned && owned != 0 {
                            dst.cast::<i64>().add(2).write(ev_owned);
                        }
                    }
                }
                EvacWork::Knot { src, dst } => {
                    // Word 0 = state, Word 1 = value (may be immediate or cyclic block ptr).
                    let val = unsafe { src.cast::<i64>().add(1).read() };
                    if val != 0 && (val & 1) == 0 {
                        let ev_val = unsafe { self.shallow(val, SCAN_TOBJ as i64) };
                        unsafe { dst.cast::<i64>().add(1).write(ev_val) };
                    }
                }
                EvacWork::Code { src, dst, words } => {
                    for slot in (CODE_PREFIX_WORDS as usize)..words {
                        let hole = unsafe { src.cast::<i64>().add(slot).read() };
                        let ev_hole = unsafe { self.shallow(hole, SCAN_OBJ as i64) };
                        unsafe { dst.cast::<i64>().add(slot).write(ev_hole) };
                    }
                }
                EvacWork::ArrayCopy {
                    src_slots,
                    dst_slots,
                    len,
                    fmt,
                } => {
                    for i in 0..len {
                        let elem = unsafe { src_slots.add(i).read() };
                        let ev_elem = unsafe { self.shallow(elem, fmt) };
                        unsafe { dst_slots.add(i).write(ev_elem) };
                    }
                }
                EvacWork::ArrayInPlace { slots, len, fmt } => {
                    for i in 0..len {
                        let elem = unsafe { slots.add(i).read() };
                        if elem != 0 && (elem & 1) == 0 {
                            let ep = (elem & !PTR_TAG_MASK) as usize as *const u8;
                            if self.needs_promotion(elem & !PTR_TAG_MASK, ep) {
                                let old_mortal = rc(unsafe { block::read_header(ep) }) != RC_IMMORTAL;
                                let ev_elem = unsafe { self.shallow(elem, fmt) };
                                unsafe { slots.add(i).write(ev_elem) };
                                if old_mortal {
                                    unsafe { crate::rc::cinch_drop(elem) };
                                }
                            }
                        }
                    }
                }
                EvacWork::Tensor { src, dst } => {
                    let data = unsafe { src.cast::<i64>().read() };
                    let shape = unsafe { src.cast::<i64>().add(1).read() };
                    let ev_data = unsafe { self.shallow(data, SCAN_OBJ as i64) };
                    let ev_shape = unsafe { self.shallow(shape, SCAN_OBJ as i64) };
                    unsafe {
                        dst.cast::<i64>().write(ev_data);
                        dst.cast::<i64>().add(1).write(ev_shape);
                    }
                }
                EvacWork::Columnar { src, dst } => {
                    let left = unsafe { src.cast::<i64>().add(3).read() };
                    let right = unsafe { src.cast::<i64>().add(4).read() };
                    let ev_left = unsafe { self.shallow(left, SCAN_OBJ as i64) };
                    let ev_right = unsafe { self.shallow(right, SCAN_OBJ as i64) };
                    unsafe {
                        dst.cast::<i64>().add(3).write(ev_left);
                        dst.cast::<i64>().add(4).write(ev_right);
                    }
                }
            }
        }
    }

    unsafe fn run(&mut self, root: i64, class_code: i64) -> i64 {
        let out = unsafe { self.shallow(root, class_code) };
        unsafe { self.drain() };
        out
    }
}

impl ScopedAllocator {
    /// Whether `word` is a heap block directly owned by this allocator.
    fn owns_root(&self, word: i64) -> bool {
        if word == 0 || (word & 1) == 1 {
            return false;
        }
        if matches!(
            self.kind,
            AllocatorKind::Global
                | AllocatorKind::System
                | AllocatorKind::Budget { .. }
                | AllocatorKind::Delegate { .. }
        ) {
            return false;
        }
        let raw_word = word & !PTR_TAG_MASK;
        if raw_word == 0 {
            return false;
        }
        let p = raw_word as usize as *const u8;
        let h = unsafe { block::read_header(p) };
        if rc(h) == RC_IMMORTAL {
            return self.contains_bump_addr(p);
        }
        let k = kind(h);
        let escaped = if block::kind_has_shape(k) {
            shape_escaped(layout(h))
        } else {
            layout(h) == LAYOUT_BIG
        };
        let prefix = if escaped { 2 * HEADER_BYTES } else { HEADER_BYTES };
        let base = unsafe { p.sub(prefix) };
        if !unsafe { has_scoped_meta(base) } {
            return false;
        }
        let meta = unsafe { meta_of(base) };
        std::ptr::eq(unsafe { (*meta).owner }, self)
    }
}

/// Promote `word` (with `class_code`: `0 = Raw`, `1 = Obj`, `2 = TObj`, `-1 = untyped`)
/// so no block reachable from it resides at depth `> target_depth`, allocating
/// promoted copies into `dst` (`null` = depth 0 global heap). Used by `effects.rs`
/// for `YIELD_ABORT` / `YIELD_CAPTURE` promotion.
pub(crate) unsafe fn evacuate_word_to_depth(
    word: i64,
    class_code: i64,
    target_depth: u32,
    dst: *mut ScopedAllocator,
) -> i64 {
    if class_code == 0 || word == 0 || (word & 1) == 1 {
        return word;
    }
    if class_code < 0 && !is_scoped_block_above(word, target_depth) {
        return word;
    }
    let raw_word = word & !PTR_TAG_MASK;
    if raw_word == 0 {
        return word;
    }
    let p = raw_word as usize as *const u8;
    let h = unsafe { block::read_header(p) };
    let root_is_mortal = rc(h) != RC_IMMORTAL;
    let real_dst = unsafe { unwrap_target(dst) };
    let mut memo = FxMap::new();
    let mut evac = Evacuator::new(real_dst, target_depth, None, &mut memo);
    let copied = unsafe { evac.run(word, class_code) };
    if !real_dst.is_null() && evac.promoted_bytes > 0 {
        unsafe { (*real_dst).promoted_bytes.fetch_add(evac.promoted_bytes, Relaxed) };
    }
    if root_is_mortal {
        unsafe { crate::rc::cinch_drop(word) };
    }
    copied
}

/// Write-barrier promotion for `KIND_ARRAY` / `Slots` stores (`cinch_slots_write_barrier`,
/// `cinch_array_set_inplace`, `cinch_array_set_cow`): consumes `val`, checks
/// `depth(val) > horizon(arr)`, promotes `val` into `horizon(arr)` using a
/// session-wide promotion map (keeping repeated cross-heap writes $O(N)$), and
/// returns the owned word to store.
pub(crate) unsafe fn promote_for_array_store(arr: i64, val: i64, format: i64) -> i64 {
    if val == 0 || (val & 1) == 1 || !has_active_scoped_heaps() {
        return val;
    }
    let raw_val = val & !PTR_TAG_MASK;
    if raw_val == 0 {
        return val;
    }
    let val_p = raw_val as usize as *const u8;
    let val_depth = unsafe { depth_of_block(val_p) };
    let arr_horizon = unsafe { crate::arrays::array_horizon(arr) } as u32;
    if val_depth <= arr_horizon {
        return val;
    }
    let dst = alloc_at_or_below_depth(arr_horizon);
    let val_owner = unsafe { owner_of_block(val_p) };
    let root_is_mortal = rc(unsafe { block::read_header(val_p) }) != RC_IMMORTAL;
    let copied = if !val_owner.is_null() && !unsafe { (*val_owner).synchronized } {
        // Reuse the source scope's session-wide `promoted` map so repeated
        // writes of shared DAGs into an outer container stay $O(N)$, never $O(N^2)$!
        let mut evac = Evacuator::new(
            dst,
            arr_horizon,
            None,
            unsafe { &mut (*val_owner).session_promoted },
        );
        let out = unsafe { evac.run(val, format) };
        if evac.promoted_bytes > 0 {
            unsafe { (*val_owner).promoted_bytes.fetch_add(evac.promoted_bytes, Relaxed) };
        }
        out
    } else {
        let mut memo = FxMap::new();
        let mut evac = Evacuator::new(dst, arr_horizon, None, &mut memo);
        let out = unsafe { evac.run(val, format) };
        if !val_owner.is_null() && evac.promoted_bytes > 0 {
            unsafe { (*val_owner).promoted_bytes.fetch_add(evac.promoted_bytes, Relaxed) };
        }
        out
    };
    if root_is_mortal {
        unsafe { crate::rc::cinch_drop(val) };
    }
    copied
}

/// Promote both slot 0 (`reclaimer`, `SCAN_OBJ`) and slot 1 (`payload`, `SCAN_TOBJ`
/// when `(mask & 0b10) != 0`) of a root-pinned `KIND_FINALIZED` block all the way
/// to depth 0 (`null_mut()`), dropping replaced mortal references cleanly.
unsafe fn promote_finalized_slots_to_depth0(p: *mut u8, h: u64) {
    let mask = block::shape_field_mask(layout(h));
    // Slot 0: reclaimer closure (always counted when bit 0 is set, which is always true).
    if (mask & 0b01) != 0 {
        let slot0 = p.cast::<i64>();
        let old_clo = unsafe { slot0.read() };
        if old_clo != 0 && (old_clo & 1) == 0 {
            let clo_p = (old_clo & !PTR_TAG_MASK) as usize as *const u8;
            if unsafe { depth_of_block(clo_p) } > 0 {
                let promoted =
                    unsafe { evacuate_word_to_depth(old_clo, SCAN_OBJ as i64, 0, null_mut()) };
                unsafe { slot0.write(promoted) };
            }
        }
    }
    // Slot 1: managed payload word (counted iff bit 1 is set).
    if (mask & 0b10) != 0 {
        let slot1 = p.cast::<i64>().add(1);
        let old_val = unsafe { slot1.read() };
        if old_val != 0 && (old_val & 1) == 0 {
            let val_p = (old_val & !PTR_TAG_MASK) as usize as *const u8;
            if unsafe { depth_of_block(val_p) } > 0 {
                let promoted =
                    unsafe { evacuate_word_to_depth(old_val, SCAN_TOBJ as i64, 0, null_mut()) };
                unsafe { slot1.write(promoted) };
            }
        }
    }
}

/// Evacuate `res` out of dying scope `alloc` into `dst` before `alloc` tears down.
unsafe fn evacuate_before_teardown(
    alloc: &mut ScopedAllocator,
    res: i64,
    ret_class: i64,
    dst: *mut ScopedAllocator,
) -> i64 {
    if ret_class == 0 || res == 0 || (res & 1) == 1 {
        return res;
    }
    let raw_res = res & !PTR_TAG_MASK;
    if raw_res == 0 {
        return res;
    }
    let p = raw_res as usize as *const u8;
    let h = unsafe { block::read_header(p) };
    let target_depth = depth_of_alloc(dst);
    let real_dst = unsafe { unwrap_target(dst) };

    // Fast path: if `res` is NOT owned by `alloc`, still check if it's a mutable
    // `KIND_ARRAY` whose horizon exceeds `target_depth` or a root-pinned `KIND_FINALIZED`
    // holding a deeper reclaimer/payload!
    if !alloc.owns_root(res) {
        if kind(h) == KIND_FINALIZED {
            unsafe { promote_finalized_slots_to_depth0(p as *mut u8, h) };
        } else if kind(h) == KIND_ARRAY
            && unsafe { crate::arrays::array_horizon(raw_res) } as u32 > target_depth
        {
            let mut memo = FxMap::new();
            let mut evac = Evacuator::new(real_dst, target_depth, Some(alloc), &mut memo);
            let _ = unsafe { evac.run(res, ret_class) };
            // `evac.run` dupped `res` once; balance that dup since caller already owns `res`.
            unsafe { crate::rc::cinch_drop(res) };
            alloc.promoted_bytes.fetch_add(evac.promoted_bytes, Relaxed);
        }
        return res;
    }
    let root_is_mortal = rc(h) != RC_IMMORTAL;
    let mut memo = FxMap::new();
    let mut evac = Evacuator::new(real_dst, target_depth, Some(alloc), &mut memo);
    let copied = unsafe { evac.run(res, ret_class) };
    alloc.promoted_bytes.fetch_add(evac.promoted_bytes, Relaxed);
    if copied != res && root_is_mortal {
        unsafe { crate::rc::cinch_drop(res) };
    }
    copied
}

// ===========================================================================
// `with_spec_resume` hook for `effects.rs` (`YIELD_CAPTURE` re-entry)
// ===========================================================================

/// Re-enter a fresh scoped heap activation from `spec` during delimited
/// continuation resumption (`effects.rs` `CONT_TAG_REHEAP`).
pub(crate) unsafe fn with_spec_resume(
    spec: i64,
    ret_class: i64,
    body: impl FnOnce() -> i64,
) -> i64 {
    let parent_depth = current_depth();
    let Some(mut alloc) =
        (unsafe { ScopedAllocator::from_spec(spec, parent_depth + 1, null_mut(), true, false) })
    else {
        crate::abi::exhausted(crate::abi::Resource::Heap(0));
    };
    let saved_arena = crate::arena::replace_current(null_mut());
    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;
    let res = body();
    let yielding = effects::cinch_ev_is_yielding();
    if yielding == effects::YIELD_CAPTURE as i64 {
        unsafe { effects::yield_extend_reheap(spec, ret_class) };
        enter_scoped(prev);
        unsafe { alloc.teardown(true) };
        crate::arena::replace_current(saved_arena);
        return 0;
    }
    if yielding == effects::YIELD_ABORT as i64 {
        enter_scoped(prev);
        unsafe { alloc.teardown(true) };
        crate::arena::replace_current(saved_arena);
        return 0;
    }
    let out = unsafe { evacuate_before_teardown(&mut alloc, res, ret_class, prev) };
    enter_scoped(prev);
    unsafe { alloc.teardown(false) };
    crate::arena::replace_current(saved_arena);
    out
}

// ===========================================================================
// Inline compiler barrier & directed-allocation `extern "C"` exports
// ===========================================================================

/// Allocate a `KIND_CTOR` block directly into target heap `handle` (`0` = global
/// depth-0 heap), bypassing `@CINCH_FAST_SOLE_HEAP_V2` and ambient scope.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_ctor_in(handle: usize, size: usize, field: u32) -> *mut u8 {
    let target = handle as *mut ScopedAllocator;
    unsafe { block::allocate_ctor_in(target, size, field) }
}

/// Allocate an escaped `KIND_CTOR` block directly into target heap `handle`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_ctor_desc_in(
    handle: usize,
    size: usize,
    desc: *const u64,
) -> *mut u8 {
    let target = handle as *mut ScopedAllocator;
    unsafe { block::allocate_ctor_desc_in(target, size, desc) }
}

/// Guard for inline Perceus `reset-reuse` when `@CINCH_SCOPED_HEAPS_ACTIVE != 0`:
/// returns `1` iff `ptr` is uniquely owned (`rc == RC_FRESH`, or sole-owned MT
/// `rc == -1` which is lazily demoted to `RC_FRESH` after an `Acquire` fence)
/// AND physically resides in `target_handle` (or the current ambient heap if
/// `target_handle == usize::MAX`).
/// Prevents reusing an outer-depth unique cell to hold an inner-depth child!
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_rc_unique_in_heap(ptr: i64, target_handle: usize) -> i64 {
    if ptr == 0 || (ptr & 1) == 1 {
        return 0;
    }
    let p = (ptr & !PTR_TAG_MASK) as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    let r = rc(h);
    if r != RC_FRESH && r != -1 {
        return 0;
    }
    let target = if target_handle == usize::MAX {
        current()
    } else {
        unsafe { unwrap_target(target_handle as *mut ScopedAllocator) }
    };
    let owner = unsafe { owner_of_block(p) };
    if !std::ptr::eq(owner, target) {
        return 0;
    }
    i64::from(unsafe { crate::rc::is_unique_or_demote(p) })
}

/// Promote `word` (consuming `word`) into destination heap `handle` (`0` = global
/// depth 0) when `word` is not already safely owned by `handle` / shallower.
/// Returns `word` with zero dup/drop overhead when scalar, static, or same-heap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_promote_in(
    handle: usize,
    word: i64,
    class_code: i64,
) -> i64 {
    if class_code == 0 || word == 0 || (word & 1) == 1 {
        return word;
    }
    let raw_word = word & !PTR_TAG_MASK;
    if raw_word == 0 {
        return word;
    }
    let p = raw_word as usize as *const u8;
    let h = unsafe { block::read_header(p) };
    let r = rc(h);
    let target = unsafe { unwrap_target(handle as *mut ScopedAllocator) };
    let target_depth = if target.is_null() {
        0
    } else {
        unsafe { (*target).depth }
    };
    // Static `.rodata` / `KIND_SYM` / `KIND_BYTES_STATIC`: never copied.
    if r == RC_IMMORTAL && crate::arena::owns_ptr(p).is_none() && owns_bump_ptr(p).is_none() {
        return word;
    }
    let owner = unsafe { owner_of_block(p) };
    let block_depth = if owner.is_null() {
        0
    } else {
        unsafe { (*owner).depth }
    };
    // Already in the exact target heap (or global depth 0 targeting global depth 0).
    if std::ptr::eq(owner, target) && block_depth <= target_depth {
        return word;
    }
    let root_is_mortal = r != RC_IMMORTAL;
    let mut memo = FxMap::new();
    let mut evac = Evacuator::new(target, target_depth, None, &mut memo);
    let copied = unsafe { evac.run(word, class_code) };
    if !target.is_null() && evac.promoted_bytes > 0 {
        unsafe { (*target).promoted_bytes.fetch_add(evac.promoted_bytes, Relaxed) };
    }
    if root_is_mortal {
        unsafe { crate::rc::cinch_drop(word) };
    }
    copied
}

// ===========================================================================
// `mem/heap` & `mem/slab` `extern "C"` FFI exports (contract #6 / #19 / #34)
// ===========================================================================

/// Target D-cache / DMA coherence line size in bytes (128 Apple/POWER, 64 x86/ARM/RV, 32 M7).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_heap_cache_line_bytes() -> usize {
    cache_line_bytes()
}

/// Unique depth-0 global heap handle (`0`).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_heap_global_handle() -> usize {
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slab_from_static(ptr: *mut u8, len: usize) -> i64 {
    if len > 0 && ptr.is_null() {
        crate::abi::panic_exit(b"slab/from-static called with null pointer and non-zero length");
    }
    alloc_slab_word(SlabDesc {
        base: ptr,
        len,
        flags: SLAB_FLAG_STATIC,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slab_from_range(ptr: *mut u8, len: usize) -> i64 {
    if len > 0 && ptr.is_null() {
        crate::abi::panic_exit(b"slab/from-range called with null pointer and non-zero length");
    }
    alloc_slab_word(SlabDesc {
        base: ptr,
        len,
        flags: 0,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slab_from_range_uncached(ptr: *mut u8, len: usize) -> i64 {
    if len > 0 && ptr.is_null() {
        crate::abi::panic_exit(
            b"slab/from-range-uncached called with null pointer and non-zero length",
        );
    }
    alloc_slab_word(SlabDesc {
        base: ptr,
        len,
        flags: SLAB_FLAG_UNCACHED,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slab_capacity(slab: i64) -> usize {
    unsafe { read_slab(slab) }.len
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slab_load_usize(slab: i64, byte_offset: usize) -> usize {
    let desc = unsafe { read_slab(slab) };
    let wsize = std::mem::size_of::<usize>();
    if byte_offset % wsize != 0
        || byte_offset
            .checked_add(wsize)
            .is_none_or(|end| end > desc.len)
    {
        crate::abi::panic_exit(b"slab/load-usize offset out of bounds or misaligned");
    }
    let ptr = desc.base.wrapping_add(byte_offset).cast::<usize>();
    if desc.is_uncached() {
        unsafe { ptr.read_volatile() }
    } else {
        unsafe { ptr.read() }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slab_store_usize(
    slab: i64,
    byte_offset: usize,
    val: usize,
) -> i64 {
    let desc = unsafe { read_slab(slab) };
    let wsize = std::mem::size_of::<usize>();
    if byte_offset % wsize != 0
        || byte_offset
            .checked_add(wsize)
            .is_none_or(|end| end > desc.len)
    {
        crate::abi::panic_exit(b"slab/store-usize offset out of bounds or misaligned");
    }
    let ptr = desc.base.wrapping_add(byte_offset).cast::<usize>();
    if desc.is_uncached() {
        unsafe { ptr.write_volatile(val) };
    } else {
        unsafe { ptr.write(val) };
    }
    0
}

// -- Spec builders (all borrow counted args, returning owned `Heap` descriptor) --

#[unsafe(no_mangle)]
pub extern "C" fn cinch_heap_spec_default() -> i64 {
    wrap_heap_spec(HeapSpec::Default)
}

#[unsafe(no_mangle)]
pub extern "C" fn cinch_heap_spec_system() -> i64 {
    wrap_heap_spec(HeapSpec::System)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_bump_over(backing: i64) -> i64 {
    unsafe { crate::rc::cinch_dup(backing) };
    wrap_heap_spec(HeapSpec::BumpOver(backing))
}

#[unsafe(no_mangle)]
pub extern "C" fn cinch_heap_spec_fixed(cap: usize) -> i64 {
    wrap_heap_spec(HeapSpec::Fixed(cap))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_fixed_on(slab: i64) -> i64 {
    unsafe { crate::rc::cinch_dup(slab) };
    wrap_heap_spec(HeapSpec::FixedOn(slab))
}

#[unsafe(no_mangle)]
pub extern "C" fn cinch_heap_spec_pool(cap: usize) -> i64 {
    wrap_heap_spec(HeapSpec::Pool(cap))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_pool_on(slab: i64) -> i64 {
    unsafe { crate::rc::cinch_dup(slab) };
    wrap_heap_spec(HeapSpec::PoolOn(slab))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_limit(max_bytes: usize, inner: i64) -> i64 {
    unsafe { crate::rc::cinch_dup(inner) };
    wrap_heap_spec(HeapSpec::Limit { max_bytes, inner })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_synchronized(inner: i64) -> i64 {
    unsafe { crate::rc::cinch_dup(inner) };
    wrap_heap_spec(HeapSpec::Synchronized(inner))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_zero_on_free(inner: i64) -> i64 {
    unsafe { crate::rc::cinch_dup(inner) };
    wrap_heap_spec(HeapSpec::ZeroOnFree(inner))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_from_slab(
    cap: usize,
    init_state: i64,
    state_class: i64,
    alloc_clo: i64,
    free_clo: i64,
    resize_clo: i64,
) -> i64 {
    let rclo = unsafe { unwrap_opt_closure(resize_clo) };
    if state_class != 0 {
        unsafe { crate::rc::cinch_dup(init_state) };
    }
    unsafe {
        crate::rc::cinch_dup(alloc_clo);
        crate::rc::cinch_dup(free_clo);
        if rclo != 0 {
            crate::rc::cinch_dup(rclo);
        }
    }
    wrap_heap_spec(HeapSpec::FromSlab {
        cap,
        init_state,
        state_class,
        alloc_clo,
        free_clo,
        resize_clo: rclo,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_from_slab_on(
    slab: i64,
    init_state: i64,
    state_class: i64,
    alloc_clo: i64,
    free_clo: i64,
    resize_clo: i64,
) -> i64 {
    let rclo = unsafe { unwrap_opt_closure(resize_clo) };
    unsafe { crate::rc::cinch_dup(slab) };
    if state_class != 0 {
        unsafe { crate::rc::cinch_dup(init_state) };
    }
    unsafe {
        crate::rc::cinch_dup(alloc_clo);
        crate::rc::cinch_dup(free_clo);
        if rclo != 0 {
            crate::rc::cinch_dup(rclo);
        }
    }
    wrap_heap_spec(HeapSpec::FromSlabOn {
        slab,
        init_state,
        state_class,
        alloc_clo,
        free_clo,
        resize_clo: rclo,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_spec_from_raw(
    alloc_clo: i64,
    free_clo: i64,
    resize_clo: i64,
    realloc_clo: i64,
) -> i64 {
    let rclo = unsafe { unwrap_opt_closure(resize_clo) };
    let reclo = unsafe { unwrap_opt_closure(realloc_clo) };
    unsafe {
        crate::rc::cinch_dup(alloc_clo);
        crate::rc::cinch_dup(free_clo);
        if rclo != 0 {
            crate::rc::cinch_dup(rclo);
        }
        if reclo != 0 {
            crate::rc::cinch_dup(reclo);
        }
    }
    wrap_heap_spec(HeapSpec::FromRaw {
        alloc_clo,
        free_clo,
        resize_clo: rclo,
        realloc_clo: reclo,
    })
}

// -- Scope runners, `Instance`, `in-heap`, `loop`, and `#[global-heap]` --

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_with(spec: i64, ret_class: i64, thunk_clo: i64) -> i64 {
    unsafe {
        with_spec_resume(spec, ret_class, || {
            let mut argv = [0i64];
            apply_args(thunk_clo, &mut argv)
        })
    }
}

unsafe extern "C" fn heap_try_trampoline(_frame: *mut EscapeFrame, ctx_ptr: i64) -> i64 {
    let thunk_clo = ctx_ptr;
    let mut argv = [0i64];
    unsafe { apply_args(thunk_clo, &mut argv) }
}

#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_try_with(
    spec: i64,
    ret_class: i64,
    thunk_clo: i64,
    on_ok: i64,
    on_exhausted: i64,
) -> i64 {
    let mut frame = EscapeFrame::zeroed();
    let (ev_head, yielding) = effects::snapshot_for_escape();
    frame.saved_ev_head = ev_head;
    frame.saved_yielding = yielding;

    let parent_depth = current_depth();
    let Some(mut alloc) = (unsafe {
        ScopedAllocator::from_spec(spec, parent_depth + 1, &raw mut frame, true, false)
    }) else {
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    };

    let saved_arena = crate::arena::replace_current(null_mut());
    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;

    let status = unsafe { escape::cinch_escape_call(&raw mut frame, heap_try_trampoline, thunk_clo) };
    let payload = frame.payload;

    if status == STATUS_OK {
        let out = unsafe { evacuate_before_teardown(&mut alloc, payload, ret_class, prev) };
        enter_scoped(prev);
        unsafe { alloc.teardown(false) };
        crate::arena::replace_current(saved_arena);
        let mut argv = [out];
        unsafe { apply_args(on_ok, &mut argv) }
    } else {
        unsafe { release_remaining_mortals(&raw mut alloc) };
        enter_scoped(prev);
        effects::restore_after_escape(frame.saved_ev_head, frame.saved_yielding);
        unsafe { alloc.teardown(true) };
        crate::arena::replace_current(saved_arena);
        let mut argv = [0i64];
        unsafe { apply_args(on_exhausted, &mut argv) }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_measure(
    spec: i64,
    ret_class: i64,
    thunk_clo: i64,
    on_result: i64,
) -> i64 {
    let parent_depth = current_depth();
    let Some(mut alloc) =
        (unsafe { ScopedAllocator::from_spec(spec, parent_depth + 1, null_mut(), true, false) })
    else {
        crate::abi::exhausted(crate::abi::Resource::Heap(0));
    };
    let saved_arena = crate::arena::replace_current(null_mut());
    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;
    let mut argv = [0i64];
    let res = unsafe { apply_args(thunk_clo, &mut argv) };
    let yielding = effects::cinch_ev_is_yielding();
    if yielding != effects::YIELD_NONE as i64 {
        if yielding == effects::YIELD_CAPTURE as i64 {
            unsafe { effects::yield_extend_reheap(spec, ret_class) };
        }
        enter_scoped(prev);
        unsafe { alloc.teardown(true) };
        crate::arena::replace_current(saved_arena);
        return 0;
    }
    let used = alloc.used_bytes.load(Relaxed);
    let peak = alloc.peak_bytes.load(Relaxed);
    let blocks = alloc.alloc_count.load(Relaxed);
    let out = unsafe { evacuate_before_teardown(&mut alloc, res, ret_class, prev) };
    let promoted = alloc.promoted_bytes.load(Relaxed);
    enter_scoped(prev);
    unsafe { alloc.teardown(false) };
    crate::arena::replace_current(saved_arena);
    let mut res_argv = [out, used as i64, peak as i64, blocks as i64, promoted as i64];
    unsafe { apply_args(on_result, &mut res_argv) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_open(
    spec: i64,
    ret_class: i64,
    wrap_clo: i64,
    body_clo: i64,
) -> i64 {
    let parent_depth = current_depth();
    let Some(mut alloc) =
        (unsafe { ScopedAllocator::from_spec(spec, parent_depth + 1, null_mut(), true, false) })
    else {
        crate::abi::exhausted(crate::abi::Resource::Heap(0));
    };
    let handle = (&raw mut alloc) as usize;
    let saved_arena = crate::arena::replace_current(null_mut());
    let mut wrap_argv = [handle as i64];
    let handle_obj = unsafe { apply_args(wrap_clo, &mut wrap_argv) };
    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;
    let mut argv = [handle_obj];
    let res = unsafe { apply_args(body_clo, &mut argv) };
    let yielding = effects::cinch_ev_is_yielding();
    if yielding != effects::YIELD_NONE as i64 {
        enter_scoped(prev);
        unsafe { alloc.teardown(true) };
        crate::arena::replace_current(saved_arena);
        if yielding == effects::YIELD_CAPTURE as i64 {
            crate::abi::panic_exit(
                b"cannot capture continuation across heap/open with live Handle r",
            );
        }
        return 0;
    }
    let out = unsafe { evacuate_before_teardown(&mut alloc, res, ret_class, prev) };
    enter_scoped(prev);
    unsafe { alloc.teardown(false) };
    crate::arena::replace_current(saved_arena);
    out
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_create(spec: i64) -> i64 {
    // Refcounted `HeapInstance` runs at depth 0 with counted (non-immortal)
    // allocations and synchronization enabled so surviving blocks keep the
    // backing slab alive even after every `Instance` handle drops.
    let Some(alloc) = (unsafe { ScopedAllocator::from_spec(spec, 0, null_mut(), false, true) })
    else {
        crate::abi::exhausted(crate::abi::Resource::Heap(0));
    };
    let inst = Box::into_raw(Box::new(HeapInstance {
        total_refs: AtomicUsize::new(1),
        alloc,
    }));
    unsafe { (*inst).alloc.instance = inst };
    unsafe {
        crate::finalized::cinch_finalized_new(HEAP_INSTANCE_RECLAIMER.word(), inst as usize as i64, 0)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_use(
    inst_word: i64,
    _ret_class: i64,
    wrap_clo: i64,
    body_clo: i64,
) -> i64 {
    if inst_word == 0 || (inst_word & 7) != 0 {
        crate::abi::panic_exit(b"compiler bug: corrupt HeapInstance handle");
    }
    let p = inst_word as usize as *const u8;
    if kind(unsafe { block::read_header(p) }) != KIND_FINALIZED {
        crate::abi::panic_exit(b"compiler bug: expected HeapInstance handle");
    }
    let inst = unsafe { *p.cast::<i64>().add(1) } as usize as *mut HeapInstance;
    if inst.is_null() {
        crate::abi::panic_exit(b"compiler bug: null HeapInstance");
    }
    unsafe { (*inst).total_refs.fetch_add(1, Relaxed) };
    let handle = (&raw mut (*inst).alloc) as usize;
    let mut wrap_argv = [handle as i64];
    let handle_obj = unsafe { apply_args(wrap_clo, &mut wrap_argv) };
    let mut argv = [handle_obj];
    let res = unsafe { apply_args(body_clo, &mut argv) };
    unsafe { release_heap_instance_ref(inst) };
    res
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_in(handle: usize, ret_class: i64, thunk_clo: i64) -> i64 {
    let target = unsafe { unwrap_target(handle as *mut ScopedAllocator) };
    let target_depth = if target.is_null() {
        0
    } else {
        unsafe { (*target).depth }
    };
    let prev_depth = current_depth();
    let shallower = target_depth < prev_depth;
    let mut delegate = ScopedAllocator::new_empty(
        AllocatorKind::Delegate {
            target,
            shallower_override: shallower,
        },
        target_depth,
        0,
    );
    let prev = enter_scoped(&raw mut delegate);
    delegate.prev = prev;
    let saved_arena = crate::arena::replace_current(null_mut());
    let mut argv = [0i64];
    let res = unsafe { apply_args(thunk_clo, &mut argv) };
    crate::arena::replace_current(saved_arena);
    enter_scoped(prev);
    // Ensure return value respects `target` depth (especially for shallower overrides
    // such as `heap/in-heap heap/global` inside `with-heap heap/bump` — Fissure #10!).
    if ret_class != 0 && res != 0 && (res & 1) == 0 {
        let out = unsafe { cinch_heap_promote_in(handle, res, ret_class) };
        if shallower {
            unsafe { sanitize_shallower_override_graph(out, target, target_depth) };
        }
        return out;
    }
    res
}

/// Iterative $O(1)$-stack sanitizer for Fissure #10 (`heap/in-heap heap/global`
/// inside `with-heap heap/bump`): walks a block graph allocated at depth `<= target_depth`
/// and promotes any deeper (`> target_depth`) child fields into `target` in place
/// before the deeper enclosing scope can tear down.
unsafe fn sanitize_shallower_override_graph(
    root: i64,
    target: *mut ScopedAllocator,
    target_depth: u32,
) {
    let mut visited = FxSet::new();
    let mut stack: Vec<i64> = vec![root];
    let mut memo = FxMap::new();
    while let Some(w) = stack.pop() {
        if w == 0 || (w & 1) == 1 {
            continue;
        }
        let raw = w & !PTR_TAG_MASK;
        if raw == 0 {
            continue;
        }
        let canon = untag_addr(raw as usize);
        if !visited.insert(canon) {
            continue;
        }
        let p = raw as usize as *mut u8;
        let h = unsafe { block::read_header(p) };
        // Never write into `.rodata`/Flash statics.
        if rc(h) == RC_IMMORTAL && owns_bump_ptr(p).is_none() && crate::arena::owns_ptr(p).is_none()
        {
            continue;
        }
        let scan = unsafe { block::Scan::of(p, h) };
        let mut at = scan.words();
        while let Some((slot, code)) = scan.counted_below(at) {
            at = slot;
            let slot_ptr = p.cast::<i64>().add(slot);
            let child = unsafe { slot_ptr.read() };
            if child == 0 || (child & 1) == 1 {
                continue;
            }
            let c_raw = child & !PTR_TAG_MASK;
            if c_raw == 0 {
                continue;
            }
            let cp = c_raw as usize as *const u8;
            if unsafe { depth_of_block(cp) } > target_depth {
                let c_mortal = rc(unsafe { block::read_header(cp) }) != RC_IMMORTAL;
                let mut evac = Evacuator::new(target, target_depth, None, &mut memo);
                let promoted = unsafe { evac.run(child, code as i64) };
                unsafe { slot_ptr.write(promoted) };
                if c_mortal && promoted != child {
                    unsafe { crate::rc::cinch_drop(child) };
                }
            } else {
                stack.push(child);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_loop(
    spec: i64,
    state_class: i64,
    ret_class: i64,
    init_state: i64,
    step_clo: i64,
) -> i64 {
    let parent_depth = current_depth();
    let Some(mut alloc) =
        (unsafe { ScopedAllocator::from_spec(spec, parent_depth + 1, null_mut(), true, false) })
    else {
        crate::abi::exhausted(crate::abi::Resource::Heap(0));
    };
    let saved_arena = crate::arena::replace_current(null_mut());
    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;

    let mut state = init_state;
    if state_class != 0 {
        unsafe { crate::rc::cinch_dup(state) };
    }

    let result = loop {
        let mut argv = [state];
        let step_val = unsafe { apply_args(step_clo, &mut argv) };
        if effects::cinch_ev_is_yielding() != effects::YIELD_NONE as i64 {
            enter_scoped(prev);
            unsafe { alloc.teardown(true) };
            crate::arena::replace_current(saved_arena);
            return 0;
        }
        let sp = step_val as usize as *const u8;
        let tag = unsafe { block::ctor_tag_of(sp) };
        let payload = unsafe { sp.cast::<i64>().read() };
        if tag == 0 {
            // `Continue s'`: retain payload, promote out of scratch into `prev`,
            // drop `step_val`, reset scratch (capping retained chunk at 256 KiB).
            if state_class != 0 {
                unsafe { crate::rc::cinch_dup(payload) };
            }
            let next_state =
                unsafe { evacuate_before_teardown(&mut alloc, payload, state_class, prev) };
            unsafe { crate::rc::cinch_drop(step_val) };
            unsafe { alloc.reset_with_cap(LOOP_RETAIN_CAP) };
            state = next_state;
        } else {
            // `Done a`: retain payload, promote out of scratch into `prev`, drop `step_val`.
            if ret_class != 0 {
                unsafe { crate::rc::cinch_dup(payload) };
            }
            let out = unsafe { evacuate_before_teardown(&mut alloc, payload, ret_class, prev) };
            unsafe { crate::rc::cinch_drop(step_val) };
            break out;
        }
    };

    enter_scoped(prev);
    unsafe { alloc.teardown(false) };
    crate::arena::replace_current(saved_arena);
    result
}

/// Iteratively promote a process-lifetime block graph retained inside
/// `GLOBAL_HEAP` (`view_slab_word`, `SlabOps`/`RawOps` closures, initial state)
/// from mortal to `RC_IMMORTAL` so `CINCH_LEAK_CHECK=1` reports `leaked=0`.
unsafe fn mark_graph_immortal(root: i64) {
    let mut stack = vec![root];
    while let Some(w) = stack.pop() {
        if w == 0 || (w & 1) == 1 {
            continue;
        }
        let raw = w & !PTR_TAG_MASK;
        if raw == 0 {
            continue;
        }
        let p = raw as usize as *mut u8;
        let h = unsafe { block::read_header(p) };
        if rc(h) == RC_IMMORTAL {
            continue;
        }
        let imm = block::header(RC_IMMORTAL, kind(h), layout(h));
        unsafe { block::write_header(p, imm) };
        crate::heap::account_immortal_promotion();
        let scan = unsafe { block::Scan::of(p, h) };
        let mut at = scan.words();
        while let Some((slot, _)) = scan.counted_below(at) {
            at = slot;
            stack.push(unsafe { p.cast::<i64>().add(slot).read() });
        }
    }
}

/// Install a `Heap` specification as the process's `#[global-heap]` before `main`.
/// Automatically wraps with synchronization and nulls `@CINCH_FAST_SOLE_HEAP_V2`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_heap_install_global(spec: i64) {
    let Some(alloc) = (unsafe { ScopedAllocator::from_spec(spec, 0, null_mut(), false, true) })
    else {
        crate::abi::exhausted(crate::abi::Resource::Heap(0));
    };
    // `GLOBAL_HEAP` outlives `cinch_exit_check`; mark its internal retained
    // metadata blocks (`view_slab_word`, hook closures, initial state) immortal.
    match &alloc.kind {
        AllocatorKind::SlabCustom {
            view_slab_word,
            state,
            state_class,
            alloc_clo,
            free_clo,
            resize_clo,
            ..
        } => unsafe {
            mark_graph_immortal(*view_slab_word);
            if *state_class != 0 {
                mark_graph_immortal(*state);
            }
            mark_graph_immortal(*alloc_clo);
            mark_graph_immortal(*free_clo);
            mark_graph_immortal(*resize_clo);
        },
        AllocatorKind::RawCustom {
            alloc_clo,
            free_clo,
            resize_clo,
            realloc_clo,
        } => unsafe {
            mark_graph_immortal(*alloc_clo);
            mark_graph_immortal(*free_clo);
            mark_graph_immortal(*resize_clo);
            mark_graph_immortal(*realloc_clo);
        },
        AllocatorKind::Custom {
            alloc_clo,
            free_clo,
        } => unsafe {
            mark_graph_immortal(*alloc_clo);
            mark_graph_immortal(*free_clo);
        },
        _ => {}
    }
    let boxed = Box::into_raw(Box::new(alloc));
    let old = GLOBAL_HEAP.swap(boxed, AcqRel);
    crate::heap::activate_global_heap_mode();
    if !old.is_null() {
        let old_box = unsafe { Box::from_raw(old) };
        unsafe { old_box.teardown(false) };
    }
}

// ===========================================================================
// Legacy `extern "C"` ABI exports for `Effect.Allocator` (retained until Wave 3/4)
// ===========================================================================

unsafe extern "C" fn escape_body_trampoline(_frame: *mut EscapeFrame, ctx_ptr: i64) -> i64 {
    let ctx = unsafe { &*(ctx_ptr as usize as *const (i64, i64)) };
    let mut argv = [ctx.1];
    unsafe { apply_args(ctx.0, &mut argv) }
}

#[inline]
unsafe fn drop_escape_cap(cap_obj: i64, aborted: bool) {
    if cap_obj == 0 || (cap_obj & 1) == 1 {
        return;
    }
    if aborted {
        let p = cap_obj as usize as *mut u8;
        let h = unsafe { block::read_header(p) };
        let k = kind(h);
        if k != KIND_FREED && rc(h) != RC_IMMORTAL {
            let forced = block::header(1, k, layout(h));
            unsafe { block::write_header(p, forced) };
            unsafe { crate::rc::cinch_drop(cap_obj) };
        }
    } else {
        unsafe { crate::rc::cinch_drop(cap_obj) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_with_global(wrap_clo: i64, body_clo: i64) -> i64 {
    let mut alloc = ScopedAllocator::new_empty(AllocatorKind::Global, current_depth() + 1, 0);
    let handle = (&raw mut alloc) as usize as i64;
    let saved_arena = crate::arena::replace_current(null_mut());
    let mut wrap_argv = [handle];
    let cap_obj = unsafe { apply_args(wrap_clo, &mut wrap_argv) };
    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;
    let mut argv = [cap_obj];
    let res = unsafe { apply_args(body_clo, &mut argv) };
    enter_scoped(prev);
    unsafe { alloc.teardown(false) };
    crate::arena::replace_current(saved_arena);
    res
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_with_bump(
    ret_class: i64,
    wrap_clo: i64,
    body_clo: i64,
) -> i64 {
    let mut alloc = ScopedAllocator::new_empty(
        AllocatorKind::Bump {
            head: null_mut(),
            current: null_mut(),
            next_chunk: MIN_BUMP_CHUNK.max(page_size()),
            served_counted: Vec::new(),
            immortal_count: 0,
            immortal_bytes: 0,
            allow_immortal: true,
            use_warm_cache: true,
        },
        current_depth() + 1,
        0,
    );
    let handle = (&raw mut alloc) as usize as i64;
    let saved_arena = crate::arena::replace_current(null_mut());
    let mut wrap_argv = [handle];
    let cap_obj = unsafe { apply_args(wrap_clo, &mut wrap_argv) };
    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;
    let mut argv = [cap_obj];
    let res = unsafe { apply_args(body_clo, &mut argv) };
    let out = unsafe { evacuate_before_teardown(&mut alloc, res, ret_class, prev) };
    enter_scoped(prev);
    unsafe { alloc.teardown(false) };
    crate::arena::replace_current(saved_arena);
    out
}

#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_with_fixed_buffer(
    cap: i64,
    ret_class: i64,
    wrap_clo: i64,
    body_clo: i64,
    on_ok: i64,
    on_exhausted: i64,
) -> i64 {
    if cap <= 0 {
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    }
    let cap_usize = cap as usize;
    let ps = page_size().max(4096);
    let Some(map_size) = cap_usize.checked_next_multiple_of(ps) else {
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    };
    if !crate::heap::try_charge_backing(map_size) {
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    }
    let (addr, err) = crate::sys::mmap_anon(map_size);
    if err != 0 || addr == 0 {
        crate::heap::discharge_backing(map_size);
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    }
    let mut frame = EscapeFrame::zeroed();
    let (ev_head, yielding) = effects::snapshot_for_escape();
    frame.saved_ev_head = ev_head;
    frame.saved_yielding = yielding;

    let mut alloc = ScopedAllocator::new_empty(
        AllocatorKind::FixedBuffer {
            base: addr as usize as *mut u8,
            cap: cap_usize,
            map_len: map_size,
            cursor: 0,
            served_counted: Vec::new(),
            immortal_count: 0,
            immortal_bytes: 0,
            allow_immortal: true,
            uncached: false,
        },
        current_depth() + 1,
        cap_usize,
    );
    alloc.escape = &raw mut frame;

    let handle = (&raw mut alloc) as usize as i64;
    let saved_arena = crate::arena::replace_current(null_mut());
    let mut wrap_argv = [handle];
    let cap_obj = unsafe { apply_args(wrap_clo, &mut wrap_argv) };
    unsafe { crate::rc::cinch_dup(cap_obj) };

    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;

    let ctx = (body_clo, cap_obj);
    let status = unsafe {
        escape::cinch_escape_call(
            &raw mut frame,
            escape_body_trampoline,
            (&raw const ctx) as usize as i64,
        )
    };
    let payload = frame.payload;

    if status == STATUS_OK {
        let out = unsafe { evacuate_before_teardown(&mut alloc, payload, ret_class, prev) };
        enter_scoped(prev);
        unsafe { alloc.teardown(false) };
        unsafe { drop_escape_cap(cap_obj, false) };
        crate::arena::replace_current(saved_arena);
        let mut argv = [out];
        unsafe { apply_args(on_ok, &mut argv) }
    } else {
        unsafe { release_remaining_mortals(&raw mut alloc) };
        enter_scoped(prev);
        effects::restore_after_escape(frame.saved_ev_head, frame.saved_yielding);
        unsafe { alloc.teardown(true) };
        unsafe { drop_escape_cap(cap_obj, true) };
        crate::arena::replace_current(saved_arena);
        let mut argv = [0i64];
        unsafe { apply_args(on_exhausted, &mut argv) }
    }
}

#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_with_pool(
    cap: i64,
    ret_class: i64,
    wrap_clo: i64,
    body_clo: i64,
    on_ok: i64,
    on_exhausted: i64,
) -> i64 {
    if cap <= 0 {
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    }
    let Some(pool_ptr) = FixedPool::create(cap as usize) else {
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    };
    let charged = unsafe { (*pool_ptr).map_len() };
    if !crate::heap::try_charge_backing(charged) {
        unsafe { FixedPool::destroy(pool_ptr) };
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    }

    let mut frame = EscapeFrame::zeroed();
    let (ev_head, yielding) = effects::snapshot_for_escape();
    frame.saved_ev_head = ev_head;
    frame.saved_yielding = yielding;

    let mut alloc = ScopedAllocator::new_empty(
        AllocatorKind::Pool {
            pool: pool_ptr,
            backing_charged: charged,
        },
        current_depth() + 1,
        0,
    );
    alloc.escape = &raw mut frame;

    let handle = (&raw mut alloc) as usize as i64;
    let saved_arena = crate::arena::replace_current(null_mut());
    let mut wrap_argv = [handle];
    let cap_obj = unsafe { apply_args(wrap_clo, &mut wrap_argv) };
    unsafe { crate::rc::cinch_dup(cap_obj) };

    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;

    let ctx = (body_clo, cap_obj);
    let status = unsafe {
        escape::cinch_escape_call(
            &raw mut frame,
            escape_body_trampoline,
            (&raw const ctx) as usize as i64,
        )
    };
    let payload = frame.payload;

    if status == STATUS_OK {
        let out = unsafe { evacuate_before_teardown(&mut alloc, payload, ret_class, prev) };
        enter_scoped(prev);
        unsafe { alloc.teardown(false) };
        unsafe { drop_escape_cap(cap_obj, false) };
        crate::arena::replace_current(saved_arena);
        let mut argv = [out];
        unsafe { apply_args(on_ok, &mut argv) }
    } else {
        unsafe { release_remaining_mortals(&raw mut alloc) };
        enter_scoped(prev);
        effects::restore_after_escape(frame.saved_ev_head, frame.saved_yielding);
        unsafe { alloc.teardown(true) };
        unsafe { drop_escape_cap(cap_obj, true) };
        crate::arena::replace_current(saved_arena);
        let mut argv = [0i64];
        unsafe { apply_args(on_exhausted, &mut argv) }
    }
}

#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_with_budget(
    budget: i64,
    wrap_clo: i64,
    body_clo: i64,
    on_ok: i64,
    on_exhausted: i64,
) -> i64 {
    if budget <= 0 {
        let mut argv = [0i64];
        return unsafe { apply_args(on_exhausted, &mut argv) };
    }
    let mut frame = EscapeFrame::zeroed();
    let (ev_head, yielding) = effects::snapshot_for_escape();
    frame.saved_ev_head = ev_head;
    frame.saved_yielding = yielding;

    let mut alloc = ScopedAllocator::new_empty(
        AllocatorKind::Budget { use_system: false },
        current_depth() + 1,
        budget as usize,
    );
    alloc.escape = &raw mut frame;

    let handle = (&raw mut alloc) as usize as i64;
    let saved_arena = crate::arena::replace_current(null_mut());
    let mut wrap_argv = [handle];
    let cap_obj = unsafe { apply_args(wrap_clo, &mut wrap_argv) };
    unsafe { crate::rc::cinch_dup(cap_obj) };

    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;

    let ctx = (body_clo, cap_obj);
    let status = unsafe {
        escape::cinch_escape_call(
            &raw mut frame,
            escape_body_trampoline,
            (&raw const ctx) as usize as i64,
        )
    };
    let payload = frame.payload;

    if status == STATUS_OK {
        enter_scoped(prev);
        unsafe { alloc.teardown(false) };
        unsafe { drop_escape_cap(cap_obj, false) };
        crate::arena::replace_current(saved_arena);
        let mut argv = [payload];
        unsafe { apply_args(on_ok, &mut argv) }
    } else {
        unsafe { release_remaining_mortals(&raw mut alloc) };
        enter_scoped(prev);
        effects::restore_after_escape(frame.saved_ev_head, frame.saved_yielding);
        unsafe { alloc.teardown(true) };
        unsafe { drop_escape_cap(cap_obj, true) };
        crate::arena::replace_current(saved_arena);
        let mut argv = [0i64];
        unsafe { apply_args(on_exhausted, &mut argv) }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_with_custom(
    ret_class: i64,
    alloc_clo: i64,
    free_clo: i64,
    wrap_clo: i64,
    body_clo: i64,
) -> i64 {
    let mut alloc = ScopedAllocator::new_empty(
        AllocatorKind::Custom {
            alloc_clo,
            free_clo,
        },
        current_depth() + 1,
        0,
    );
    let handle = (&raw mut alloc) as usize as i64;
    let saved_arena = crate::arena::replace_current(null_mut());
    let mut wrap_argv = [handle];
    let cap_obj = unsafe { apply_args(wrap_clo, &mut wrap_argv) };
    let prev = enter_scoped(&raw mut alloc);
    alloc.prev = prev;
    let mut argv = [cap_obj];
    let res = unsafe { apply_args(body_clo, &mut argv) };
    let out = unsafe { evacuate_before_teardown(&mut alloc, res, ret_class, prev) };
    enter_scoped(prev);
    unsafe { alloc.teardown(false) };
    crate::arena::replace_current(saved_arena);
    out
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_bytes(h: i64, len_nat: i64) -> i64 {
    let len = unsafe { crate::abi::cinch_nat_to_len(len_nat) };
    let target = unsafe { unwrap_target(h as usize as *mut ScopedAllocator) };
    let target_depth = if target.is_null() {
        0
    } else {
        unsafe { (*target).depth }
    };
    let mut delegate = ScopedAllocator::new_empty(
        AllocatorKind::Delegate {
            target,
            shallower_override: target_depth < current_depth(),
        },
        target_depth,
        0,
    );
    let prev = enter_scoped(&raw mut delegate);
    delegate.prev = prev;
    let saved_arena = crate::arena::replace_current(null_mut());
    let res = unsafe { crate::abi::cinch_bytes_new(len) };
    crate::arena::replace_current(saved_arena);
    enter_scoped(prev);
    res
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_raw(h: i64, size: usize, align: usize) -> usize {
    if h == 0 || align == 0 {
        return 0;
    }
    let target = unsafe { unwrap_target(h as usize as *mut ScopedAllocator) };
    if target.is_null() {
        return 0;
    }
    unsafe { (*target).alloc_raw(size, align) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_free_raw(
    h: i64,
    addr: usize,
    size: usize,
    align: usize,
) -> i64 {
    if h != 0 && addr != 0 && align > 0 {
        let target = unsafe { unwrap_target(h as usize as *mut ScopedAllocator) };
        if !target.is_null() {
            unsafe { (*target).free_raw(addr, size, align) };
        }
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_used(h: i64) -> usize {
    if h == 0 {
        return 0;
    }
    let target = unsafe { unwrap_target(h as usize as *mut ScopedAllocator) };
    if target.is_null() {
        return 0;
    }
    unsafe { (*target).used_bytes.load(Relaxed) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_peak(h: i64) -> usize {
    if h == 0 {
        return 0;
    }
    let target = unsafe { unwrap_target(h as usize as *mut ScopedAllocator) };
    if target.is_null() {
        return 0;
    }
    unsafe { (*target).peak_bytes.load(Relaxed) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_count(h: i64) -> usize {
    if h == 0 {
        return 0;
    }
    let target = unsafe { unwrap_target(h as usize as *mut ScopedAllocator) };
    if target.is_null() {
        return 0;
    }
    unsafe { (*target).alloc_count.load(Relaxed) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_reset(h: i64) -> i64 {
    if h != 0 {
        let target = unsafe { unwrap_target(h as usize as *mut ScopedAllocator) };
        if !target.is_null() {
            unsafe { (*target).reset_with_cap(usize::MAX) };
        }
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_in(h: i64, thunk_clo: i64) -> i64 {
    unsafe { cinch_heap_in(h as usize, 0, thunk_clo) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_cap_evacuate(
    dst_h: i64,
    word: i64,
    class_code: i64,
) -> i64 {
    let dst = unsafe { unwrap_target(dst_h as usize as *mut ScopedAllocator) };
    let target_depth = if dst.is_null() {
        0
    } else {
        unsafe { (*dst).depth }
    };
    let mut memo = FxMap::new();
    let mut evac = Evacuator::new(dst, target_depth, None, &mut memo);
    unsafe { evac.run(word, class_code) }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn make_test_closure(stub: ApplyStub, payload_word: i64) -> i64 {
        let field = block::shape_field(0, 0);
        let p = unsafe { block::allocate_shaped(32, KIND_CLOSURE, field, true) }.cast::<i64>();
        unsafe {
            p.write(stub as usize as i64);
            p.add(1).write(0);
            p.add(2).write(1);
            p.add(3).write(payload_word);
        }
        p as usize as i64
    }

    unsafe extern "C" fn id_wrap_stub(self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
        unsafe { crate::rc::cinch_drop(self_clo) };
        unsafe { *argv }
    }

    #[test]
    fn bump_and_fixed_buffer_actually_house_bytes_arrays_and_slots_with_in_place_cow() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        unsafe extern "C" fn body_stub(self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let h = unsafe { *argv };
            let alloc = unsafe { &*(h as usize as *const ScopedAllocator) };

            let b = unsafe { crate::abi::cinch_bytes_new(256) };
            assert!(alloc.owns_root(b), "KIND_BYTES must reside inside Bump allocator");
            assert!(alloc.contains_bump_addr(b as usize as *const u8));

            let b_unique = unsafe { crate::abi::cinch_bytes_ensure_unique(b) };
            assert_eq!(b_unique, b, "RC_FRESH Bytes in Bump must mutate in place");
            let _ = unsafe { crate::abi::cinch_bytes_set(b_unique, 0, 42) };
            let _ = unsafe { crate::abi::cinch_bytes_set(b_unique, 255, 99) };

            let slots = unsafe { crate::slots::cinch_slots_new(16, 0) };
            assert!(alloc.owns_root(slots), "KIND_ARRAY/Slots must reside inside Bump allocator");
            assert!(alloc.contains_bump_addr(slots as usize as *const u8));
            assert_eq!(unsafe { crate::arrays::array_horizon(slots) }, 1);
            let slots_u = unsafe { crate::slots::cinch_slots_ensure_unique(slots, 0, 8, 8) };
            assert_eq!(slots_u, slots);
            unsafe { crate::rc::cinch_drop(slots_u) };

            b_unique
        }

        unsafe {
            let wrap = make_test_closure(id_wrap_stub, 0);
            let body = make_test_closure(body_stub, 0);
            let evacuated_bytes = cinch_alloc_with_bump(1, wrap, body);
            assert_ne!(evacuated_bytes, 0);
            assert_eq!(crate::abi::cinch_bytes_len(evacuated_bytes), 256);
            assert_eq!(crate::abi::cinch_bytes_get(evacuated_bytes, 0), 42);
            assert_eq!(crate::abi::cinch_bytes_get(evacuated_bytes, 255), 99);
            crate::rc::cinch_drop(evacuated_bytes);
            crate::rc::cinch_drop(wrap);
            crate::rc::cinch_drop(body);
        }
    }

    static TEST_CUSTOM_ALLOCS: AtomicUsize = AtomicUsize::new(0);
    static TEST_CUSTOM_FREES: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "C" fn custom_alloc_stub(self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
        unsafe { crate::rc::cinch_drop(self_clo) };
        let size = unsafe { *argv } as usize;
        let align = (unsafe { *argv.add(1) } as usize).max(8);
        TEST_CUSTOM_ALLOCS.fetch_add(1, Relaxed);
        let layout = Layout::from_size_align(size, align).unwrap();
        unsafe { std::alloc::alloc(layout) as usize as i64 }
    }

    unsafe extern "C" fn custom_free_stub(self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
        unsafe { crate::rc::cinch_drop(self_clo) };
        let ptr = unsafe { *argv } as usize as *mut u8;
        let size = unsafe { *argv.add(1) } as usize;
        let align = (unsafe { *argv.add(2) } as usize).max(8);
        TEST_CUSTOM_FREES.fetch_add(1, Relaxed);
        let layout = Layout::from_size_align(size, align).unwrap();
        unsafe { std::alloc::dealloc(ptr, layout) };
        0
    }

    #[test]
    fn custom_allocator_routes_frees_in_o1_even_across_in_allocator_scope_switches() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        static OUTER_HANDLE: AtomicUsize = AtomicUsize::new(0);
        static INNER_BLOCK_TO_DROP: AtomicUsize = AtomicUsize::new(0);

        unsafe extern "C" fn drop_inside_outer_thunk(
            self_clo: i64,
            _argc: i64,
            _argv: *mut i64,
        ) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let inner_blk = INNER_BLOCK_TO_DROP.swap(0, Relaxed) as i64;
            unsafe { crate::rc::cinch_drop(inner_blk) };
            0
        }

        unsafe extern "C" fn inner_custom_body(
            self_clo: i64,
            _argc: i64,
            _argv: *mut i64,
        ) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let b_cross = unsafe { crate::abi::cinch_bytes_new(128) };
            INNER_BLOCK_TO_DROP.store(b_cross as usize, Relaxed);

            let outer_h = OUTER_HANDLE.load(Relaxed) as i64;
            let thunk = unsafe { make_test_closure(drop_inside_outer_thunk, 0) };
            let _ = unsafe { cinch_alloc_cap_in(outer_h, thunk) };
            unsafe { crate::rc::cinch_drop(thunk) };

            for _ in 0..5_000 {
                let c = unsafe { block::allocate_ctor_fixed::<16>(block::shape_field(1, 0)) };
                unsafe {
                    c.cast::<i64>().write(11);
                    c.cast::<i64>().add(1).write(22);
                    crate::rc::cinch_drop(c as usize as i64);
                }
            }
            42
        }

        unsafe extern "C" fn outer_global_body(
            self_clo: i64,
            _argc: i64,
            argv: *mut i64,
        ) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let outer_h = unsafe { *argv };
            OUTER_HANDLE.store(outer_h as usize, Relaxed);
            let alloc_clo = unsafe { make_test_closure(custom_alloc_stub, 0) };
            let free_clo = unsafe { make_test_closure(custom_free_stub, 0) };
            let wrap = unsafe { make_test_closure(id_wrap_stub, 0) };
            let body = unsafe { make_test_closure(inner_custom_body, 0) };
            let res = unsafe { cinch_alloc_with_custom(0, alloc_clo, free_clo, wrap, body) };
            unsafe {
                crate::rc::cinch_drop(alloc_clo);
                crate::rc::cinch_drop(free_clo);
                crate::rc::cinch_drop(wrap);
                crate::rc::cinch_drop(body);
            }
            res
        }

        TEST_CUSTOM_ALLOCS.store(0, Relaxed);
        TEST_CUSTOM_FREES.store(0, Relaxed);
        unsafe {
            let wrap = make_test_closure(id_wrap_stub, 0);
            let outer_body = make_test_closure(outer_global_body, 0);
            let res = cinch_alloc_with_global(wrap, outer_body);
            assert_eq!(res, 42);
            crate::rc::cinch_drop(wrap);
            crate::rc::cinch_drop(outer_body);
        }
        let allocs = TEST_CUSTOM_ALLOCS.load(Relaxed);
        let frees = TEST_CUSTOM_FREES.load(Relaxed);
        assert!(allocs >= 5_001);
        assert_eq!(allocs, frees);
    }

    #[test]
    fn iterative_evacuation_promotes_50000_element_list_in_o1_stack() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        const N: i64 = 50_000;

        unsafe extern "C" fn build_list_thunk(
            self_clo: i64,
            _argc: i64,
            _argv: *mut i64,
        ) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            // Build a 50,000-element linked list of `Cons(i, tail)` (tag 1, mask 0b10)
            // directly in the bump arena (`RC_IMMORTAL` cells!).
            let nil = unsafe { block::allocate_ctor_fixed::<8>(block::shape_field(0, 0)) };
            let mut list = nil as usize as i64;
            for i in 0..N {
                let cell = unsafe { block::allocate_ctor_fixed::<16>(block::shape_field(1, 0b10)) };
                unsafe {
                    cell.cast::<i64>().write(i);
                    cell.cast::<i64>().add(1).write(list);
                }
                list = cell as usize as i64;
            }
            list
        }

        unsafe {
            let def = cinch_heap_spec_default();
            let bump = cinch_heap_spec_bump_over(def);
            let thunk = make_test_closure(build_list_thunk, 0);
            let promoted = cinch_heap_with(bump, 1, thunk);
            // Walk all 50,000 promoted nodes iteratively to verify values and drop cleanly!
            let mut cur = promoted;
            let mut count = 0i64;
            while block::ctor_tag_of(cur as usize as *const u8) == 1 {
                let head = *(cur as usize as *const i64);
                assert_eq!(head, N - 1 - count);
                cur = *(cur as usize as *const i64).add(1);
                count += 1;
            }
            assert_eq!(count, N);
            crate::rc::cinch_drop(promoted);
            crate::rc::cinch_drop(thunk);
            crate::rc::cinch_drop(bump);
            crate::rc::cinch_drop(def);
        }
    }

    #[test]
    fn exhaustive_25_kind_promotion_handles_views_knots_tensors_columnar_and_finalized() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        static FINALIZER_RUNS: AtomicUsize = AtomicUsize::new(0);

        unsafe extern "C" fn fin_reclaim(self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let payload = unsafe { *argv };
            FINALIZER_RUNS.fetch_add(1, Relaxed);
            unsafe { crate::rc::cinch_drop(payload) };
            0
        }

        unsafe extern "C" fn build_kinds_thunk(
            self_clo: i64,
            _argc: i64,
            _argv: *mut i64,
        ) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };

            // 1. KIND_BYTES_VIEW whose dying owner does NOT escape -> compacts only visible slice!
            let big = unsafe { crate::abi::cinch_bytes_new(1024) };
            for i in 0..10 {
                let _ = unsafe { crate::abi::cinch_bytes_set(big, 500 + i, 65 + i) };
            }
            let big_slice = unsafe { (&*(big as usize as *const Bytes)).as_slice() };
            let view_p = block::allocate_value(
                KIND_BYTES_VIEW,
                RC_FRESH,
                unsafe { ByteView::new(&big_slice[500..510], big) },
            );
            unsafe { crate::rc::cinch_drop(big) }; // View owns last ref to dying `big`!

            // 2. Cycle-safe KIND_KNOT self-cycle (`knot.value = knot`).
            let knot_p = unsafe { block::allocate(16, KIND_KNOT, RC_FRESH, true) }.cast::<i64>();
            let knot_w = knot_p as usize as i64;
            unsafe {
                knot_p.write(2); // forced
                knot_p.add(1).write(knot_w);
            }

            // 3. KIND_TENSOR `{ data, shape }`
            let t_data = unsafe { crate::arrays::array(4, 0) };
            unsafe { crate::arrays::write(t_data, 0, 777) };
            let t_shape = unsafe { crate::arrays::array(1, 0) };
            unsafe { crate::arrays::write(t_shape, 0, 4) };
            let tensor_p = unsafe { block::allocate(16, KIND_TENSOR, RC_FRESH, false) }.cast::<i64>();
            unsafe {
                tensor_p.write(t_data);
                tensor_p.add(1).write(t_shape);
            }

            // 4. KIND_COLUMNAR wrapping a leaf `KIND_ARRAY`
            let col_arr = unsafe { crate::arrays::array(2, 0) };
            unsafe { crate::arrays::write(col_arr, 0, 1234) };
            let col_w = unsafe { crate::arrays::cinch_columnar_column(col_arr) };
            unsafe { crate::rc::cinch_drop(col_arr) };

            // 5. KIND_FINALIZED (root-pinned at depth 0, NEVER duplicated, inner bump payload promoted in place!)
            let inner_bump_bytes = unsafe { crate::abi::cinch_bytes_new(8) };
            let _ = unsafe { crate::abi::cinch_bytes_set(inner_bump_bytes, 0, 0xAB) };
            let reclaimer = unsafe { make_test_closure(fin_reclaim, 0) };
            let fin_w = unsafe { crate::finalized::cinch_finalized_new(reclaimer, inner_bump_bytes, 1) };

            // Pack all 5 into a 5-field constructor (mask 0b11111) inside bump!
            let tup = unsafe { block::allocate_ctor(40, block::shape_field(0, 0b11111), false) }
                .cast::<i64>();
            unsafe {
                tup.write(view_p as usize as i64);
                tup.add(1).write(knot_w);
                tup.add(2).write(tensor_p as usize as i64);
                tup.add(3).write(col_w);
                tup.add(4).write(fin_w);
            }
            tup as usize as i64
        }

        FINALIZER_RUNS.store(0, Relaxed);
        unsafe {
            let def = cinch_heap_spec_default();
            let bump = cinch_heap_spec_bump_over(def);
            let thunk = make_test_closure(build_kinds_thunk, 0);
            let res = cinch_heap_with(bump, 1, thunk);
            let p = res as usize as *const i64;

            // 1. Compacted BYTES_VIEW became a 10-byte KIND_BYTES!
            let ev_view = p.read();
            assert_eq!(kind(block::read_header(ev_view as usize as *const u8)), KIND_BYTES);
            assert_eq!(crate::abi::cinch_bytes_len(ev_view), 10);
            assert_eq!(crate::abi::cinch_bytes_get(ev_view, 0), 65);
            assert_eq!(crate::abi::cinch_bytes_get(ev_view, 9), 74);

            // 2. Self-referential KNOT preserved its cycle!
            let ev_knot = p.add(1).read();
            assert_eq!(kind(block::read_header(ev_knot as usize as *const u8)), KIND_KNOT);
            assert_eq!(*(ev_knot as usize as *const i64).add(1), ev_knot);
            // Break cycle before dropping so leak accounting stays clean.
            *(ev_knot as usize as *mut i64).add(1) = 0;

            // 3. TENSOR preserved data & shape!
            let ev_tensor = p.add(2).read();
            assert_eq!(kind(block::read_header(ev_tensor as usize as *const u8)), KIND_TENSOR);
            let ev_tdata = *(ev_tensor as usize as *const i64);
            assert_eq!(crate::arrays::read(ev_tdata, 0), 777);

            // 4. COLUMNAR preserved leaf array!
            let ev_col = p.add(3).read();
            assert_eq!(kind(block::read_header(ev_col as usize as *const u8)), KIND_COLUMNAR);
            let leaf = crate::arrays::cinch_columnar_array(ev_col);
            assert_eq!(crate::arrays::read(leaf, 0), 1234);
            crate::rc::cinch_drop(leaf);

            // 5. FINALIZED was NEVER cloned, ran 0 times while live, and its inner
            //    payload survived bump teardown intact!
            assert_eq!(FINALIZER_RUNS.load(Relaxed), 0);
            let ev_fin = p.add(4).read();
            let fin_inner = crate::finalized::cinch_finalized_borrow(ev_fin, 1);
            assert_eq!(crate::abi::cinch_bytes_get(fin_inner, 0), 0xAB);
            crate::rc::cinch_drop(fin_inner);

            crate::rc::cinch_drop(res);
            assert_eq!(FINALIZER_RUNS.load(Relaxed), 1, "KIND_FINALIZED destructor must run exactly once");
            crate::rc::cinch_drop(thunk);
            crate::rc::cinch_drop(bump);
            crate::rc::cinch_drop(def);
        }
    }

    #[test]
    fn slab_bitmap_detects_overlap_and_tracks_alloc_free_resize() {
        let mut raw_slab = vec![0u8; 4096];
        let bm = unsafe { SlabBitmap::init(raw_slab.as_mut_ptr(), raw_slab.len(), false) }
            .expect("bitmap init");
        assert!(bm.usable_bytes >= 3800);
        assert_eq!(unsafe { bm.mark_occupied(0, 64) }, Ok(true));
        // Overlapping range MUST be rejected!
        assert_eq!(unsafe { bm.mark_occupied(32, 64) }, Ok(false));
        // Adjacent non-overlapping range succeeds!
        assert_eq!(unsafe { bm.mark_occupied(64, 64) }, Ok(true));
        // Growing [0..64) into occupied [64..128) MUST fail!
        assert!(!unsafe { bm.resize_range(0, 64, 128) });
        // Free [64..128), then growing [0..64) to 128 succeeds!
        assert!(unsafe { bm.mark_free(64, 64) });
        assert!(unsafe { bm.resize_range(0, 64, 128) });
        assert!(unsafe { bm.mark_free(0, 128) });
        // Double-free detected!
        assert!(!unsafe { bm.mark_free(0, 128) });
    }

    #[test]
    fn aligned_dma_bytes_slots_grow_bytes_grow_and_write_barrier_work() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            // 1. Aligned DMA `Bytes`: payload ptr aligned to 128B + tail padded to 128B!
            let dma = crate::abi::cinch_bytes_new_aligned(100, 128);
            assert_ne!(dma, 0);
            let b = &*(dma as usize as *const Bytes);
            assert_eq!(b.len(), 100);
            assert_eq!(untag_addr(b.data_ptr() as usize) % 128, 0);
            let (pb, _) = block::payload_bytes(
                dma as usize as *const u8,
                block::read_header(dma as usize as *const u8),
            )
            .unwrap();
            let data_off = untag_addr(b.data_ptr() as usize) - untag_addr(dma as usize);
            assert!(pb - data_off >= 128, "DMA grant tail must be padded to align (128B)");
            crate::rc::cinch_drop(dma);

            // 2. Fallible `bytes/try-new` and `bytes/try-new-aligned` return 0 on invalid align / overflow!
            assert_eq!(crate::abi::cinch_bytes_try_new_aligned(64, 12), 0);
            assert_eq!(crate::abi::cinch_bytes_try_new(usize::MAX), 0);
            let ok_try = crate::abi::cinch_bytes_try_new_aligned(64, 64);
            assert_ne!(ok_try, 0);
            assert_eq!(untag_addr((&*(ok_try as usize as *const Bytes)).data_ptr() as usize) % 64, 0);
            crate::rc::cinch_drop(ok_try);

            // 3. `slotsGrow` and `bytesGrow` extend in place at Bump tip AND enforce write barrier!
            let outer_slots = crate::slots::cinch_slots_new(4, 1);
            assert_eq!(crate::arrays::array_horizon(outer_slots), 0);

            static OUTER_SLOTS_CELL: AtomicUsize = AtomicUsize::new(0);
            OUTER_SLOTS_CELL.store(outer_slots as usize, Relaxed);

            unsafe extern "C" fn inner_grow_and_barrier(
                self_clo: i64,
                _argc: i64,
                _argv: *mut i64,
            ) -> i64 {
                unsafe { crate::rc::cinch_drop(self_clo) };
                // Allocate `Bytes` at tip of Bump and grow via `bytesGrow(shift=0)` -> IN PLACE!
                let b1 = unsafe { crate::abi::cinch_bytes_new(32) };
                let _ = unsafe { crate::abi::cinch_bytes_set(b1, 0, 0x77) };
                let b2 = unsafe { crate::abi::cinch_bytes_grow(b1, 128, 0) };
                assert_eq!(b2, b1, "bytesGrow at Bump tip must resize in place");
                assert_eq!(unsafe { crate::abi::cinch_bytes_len(b2) }, 128);
                assert_eq!(unsafe { crate::abi::cinch_bytes_get(b2, 0) }, 0x77);

                // Allocate `Slots` at tip of Bump and grow via `slotsGrow` -> IN PLACE!
                let s1 = unsafe { crate::slots::cinch_slots_new(4, 0) };
                let s2 = unsafe { crate::slots::cinch_slots_grow(s1, 16) };
                assert_eq!(s2, s1, "slotsGrow at Bump tip must resize in place");
                assert_eq!(unsafe { crate::arrays::cinch_array_len(s2) }, 16);
                unsafe { crate::rc::cinch_drop(s2) };

                // Store depth-1 `b2` into depth-0 `outer_slots` via `cinch_slots_write_barrier`:
                // barrier MUST promote `b2` to depth 0 so it survives Bump teardown!
                let outer = OUTER_SLOTS_CELL.load(Relaxed) as i64;
                let promoted = unsafe { crate::slots::cinch_slots_write_barrier(outer, b2) };
                assert_ne!(promoted, b2, "write barrier must promote depth-1 value into depth-0 array");
                unsafe { crate::arrays::data_ptr(outer).cast::<i64>().write(promoted) };
                0
            }

            let def = cinch_heap_spec_default();
            let bump = cinch_heap_spec_bump_over(def);
            let thunk = make_test_closure(inner_grow_and_barrier, 0);
            let _ = cinch_heap_with(bump, 0, thunk);

            // Bump has now been torn down & unmapped; promoted element in `outer_slots[0]` MUST survive!
            let survived = crate::arrays::data_ptr(outer_slots).cast::<i64>().read();
            assert_eq!(crate::abi::cinch_bytes_len(survived), 128);
            assert_eq!(crate::abi::cinch_bytes_get(survived, 0), 0x77);

            crate::rc::cinch_drop(outer_slots);
            crate::rc::cinch_drop(thunk);
            crate::rc::cinch_drop(bump);
            crate::rc::cinch_drop(def);
        }
    }

    #[test]
    fn refcounted_heap_instance_stays_alive_until_last_block_drops() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());

        unsafe extern "C" fn alloc_in_inst(self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let handle = unsafe { *argv } as usize;
            // Allocate a `KIND_CTOR` directly into the `HeapInstance` via `cinch_alloc_ctor_in`!
            let ctor = unsafe { cinch_alloc_ctor_in(handle, 16, block::shape_field(2, 0)) };
            unsafe {
                ctor.cast::<i64>().write(111);
                ctor.cast::<i64>().add(1).write(222);
            }
            assert_eq!(unsafe { cinch_rc_unique_in_heap(ctor as usize as i64, handle) }, 1);
            assert_eq!(unsafe { cinch_rc_unique_in_heap(ctor as usize as i64, 0) }, 0);
            ctor as usize as i64
        }

        unsafe {
            let pool_spec = cinch_heap_spec_pool(8192);
            let inst = cinch_heap_create(pool_spec);
            crate::rc::cinch_drop(pool_spec);

            let wrap = make_test_closure(id_wrap_stub, 0);
            let body = make_test_closure(alloc_in_inst, 0);
            let surviving = cinch_heap_use(inst, 1, wrap, body);
            crate::rc::cinch_drop(wrap);
            crate::rc::cinch_drop(body);

            // Drop the `HeapInstance` handle FIRST! The backing TLSF pool MUST
            // stay mapped while `surviving` is still alive (`total_refs == 1`).
            crate::rc::cinch_drop(inst);

            assert_eq!(block::ctor_tag_of(surviving as usize as *const u8), 2);
            assert_eq!(*(surviving as usize as *const i64), 111);
            assert_eq!(*(surviving as usize as *const i64).add(1), 222);

            // Now dropping `surviving` takes `total_refs` `1 -> 0` and unmaps the pool cleanly!
            crate::rc::cinch_drop(surviving);
        }
    }

    #[test]
    fn heap_loop_resets_scratch_and_bounds_spike_memory() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());

        unsafe extern "C" fn loop_step(self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let i = unsafe { *argv };
            // Allocate 64 KiB of scratch garbage per iteration inside bump!
            let trash = unsafe { crate::abi::cinch_bytes_new(65536) };
            unsafe { crate::rc::cinch_drop(trash) };
            if i < 20 {
                // `Continue (i + 1)` -> tag 0, mask 0
                let c = unsafe { block::allocate_ctor_fixed::<8>(block::shape_field(0, 0)) };
                unsafe { c.cast::<i64>().write(i + 1) };
                c as usize as i64
            } else {
                // `Done (i * 10)` -> tag 1, mask 0
                let d = unsafe { block::allocate_ctor_fixed::<8>(block::shape_field(1, 0)) };
                unsafe { d.cast::<i64>().write(i * 10) };
                d as usize as i64
            }
        }

        unsafe {
            let def = cinch_heap_spec_default();
            let bump = cinch_heap_spec_bump_over(def);
            let step = make_test_closure(loop_step, 0);
            let ans = cinch_heap_loop(bump, 0, 0, 0, step);
            assert_eq!(ans, 200);
            crate::rc::cinch_drop(step);
            crate::rc::cinch_drop(bump);
            crate::rc::cinch_drop(def);
        }
    }

    #[test]
    fn scoped_heaps_active_tracks_outer_transitions_and_leak_check_balances() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(CINCH_SCOPED_HEAPS_ACTIVE.load(Acquire), 0);

        unsafe extern "C" fn measure_body(self_clo: i64, _argc: i64, _argv: *mut i64) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            assert_eq!(CINCH_SCOPED_HEAPS_ACTIVE.load(Acquire), 1);
            assert!(crate::small::CINCH_FAST_SOLE_HEAP_V2.load(Acquire).is_null());
            let mut sum = 0i64;
            for i in 0..50 {
                let c = unsafe { block::allocate_ctor_fixed::<16>(block::shape_field(1, 0)) };
                unsafe {
                    c.cast::<i64>().write(i);
                    sum += c.cast::<i64>().read();
                }
            }
            sum
        }

        unsafe extern "C" fn collect_measure(self_clo: i64, _argc: i64, argv: *mut i64) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let val = unsafe { *argv };
            let used = unsafe { *argv.add(1) } as usize;
            let peak = unsafe { *argv.add(2) } as usize;
            let blocks = unsafe { *argv.add(3) } as usize;
            assert!(used > 0 && peak >= used && blocks >= 50);
            val
        }

        unsafe {
            let (hb0, _, imm0, fr0) = crate::heap::block_stats();
            let def = cinch_heap_spec_default();
            let bump = cinch_heap_spec_bump_over(def);
            let body = make_test_closure(measure_body, 0);
            let on_res = make_test_closure(collect_measure, 0);
            let val = cinch_heap_measure(bump, 0, body, on_res);
            assert_eq!(val, (0..50).sum::<i64>());
            assert_eq!(CINCH_SCOPED_HEAPS_ACTIVE.load(Acquire), 0);
            crate::rc::cinch_drop(on_res);
            crate::rc::cinch_drop(body);
            crate::rc::cinch_drop(bump);
            crate::rc::cinch_drop(def);
            let (hb1, _, imm1, fr1) = crate::heap::block_stats();
            let live_delta = (hb1 - hb0).saturating_sub(fr1 - fr0);
            let imm_delta = imm1 - imm0;
            assert_eq!(
                live_delta, imm_delta,
                "bump scope + measure must leave zero leaked header blocks"
            );
        }
    }

    #[test]
    fn shallower_override_heap_in_global_promotes_deeper_bump_fields() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        static INNER_PAYLOAD: AtomicUsize = AtomicUsize::new(0);
        static ESCAPED_GLOBAL_CELL: AtomicUsize = AtomicUsize::new(0);

        unsafe extern "C" fn build_global_ctor_thunk(
            self_clo: i64,
            _argc: i64,
            _argv: *mut i64,
        ) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            assert!(is_shallower_override());
            // Construct a depth-0 `Cons(inner_bump_bytes, Nil)` while inside `heap/in-heap heap/global`.
            let cell = unsafe { block::allocate_ctor_fixed::<16>(block::shape_field(1, 0b01)) };
            let inner_b = INNER_PAYLOAD.load(Relaxed) as i64;
            unsafe {
                crate::rc::cinch_dup(inner_b);
                cell.cast::<i64>().write(inner_b);
                cell.cast::<i64>().add(1).write(0);
            }
            cell as usize as i64
        }

        unsafe extern "C" fn outer_bump_thunk(
            self_clo: i64,
            _argc: i64,
            _argv: *mut i64,
        ) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let b = unsafe { crate::abi::cinch_bytes_new(16) };
            let _ = unsafe { crate::abi::cinch_bytes_set(b, 0, 0xEE) };
            INNER_PAYLOAD.store(b as usize, Relaxed);
            let thunk = unsafe { make_test_closure(build_global_ctor_thunk, 0) };
            let global_cell = unsafe { cinch_heap_in(0, 1, thunk) };
            unsafe {
                crate::rc::cinch_drop(thunk);
                crate::rc::cinch_drop(b);
            }
            ESCAPED_GLOBAL_CELL.store(global_cell as usize, Relaxed);
            0
        }

        unsafe {
            let def = cinch_heap_spec_default();
            let bump = cinch_heap_spec_bump_over(def);
            let thunk = make_test_closure(outer_bump_thunk, 0);
            let _ = cinch_heap_with(bump, 0, thunk);
            // Bump has now torn down; `global_cell`'s field MUST have been promoted!
            let cell = ESCAPED_GLOBAL_CELL.swap(0, Relaxed) as i64;
            let field0 = *(cell as usize as *const i64);
            assert_eq!(crate::abi::cinch_bytes_len(field0), 16);
            assert_eq!(crate::abi::cinch_bytes_get(field0, 0), 0xEE);
            crate::rc::cinch_drop(cell);
            crate::rc::cinch_drop(thunk);
            crate::rc::cinch_drop(bump);
            crate::rc::cinch_drop(def);
        }
    }

    #[test]
    fn rc_debug_poisoning_and_custom_teardown_hold_invariants() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let prev_debug = crate::heap::FORCE_RC_DEBUG.with(|c| c.replace(true));
        TEST_CUSTOM_ALLOCS.store(0, Relaxed);
        TEST_CUSTOM_FREES.store(0, Relaxed);

        unsafe extern "C" fn debug_custom_body(
            self_clo: i64,
            _argc: i64,
            _argv: *mut i64,
        ) -> i64 {
            unsafe { crate::rc::cinch_drop(self_clo) };
            let b = unsafe { crate::abi::cinch_bytes_new(32) };
            unsafe { crate::rc::cinch_drop(b) };
            // Under `CINCH_RC_DEBUG=1`, `b` was poisoned into `KIND_FREED`!
            assert_eq!(kind(unsafe { block::read_header(b as usize as *const u8) }), KIND_FREED);
            99
        }

        unsafe {
            let alloc_clo = make_test_closure(custom_alloc_stub, 0);
            let free_clo = make_test_closure(custom_free_stub, 0);
            let spec = cinch_heap_spec_from_raw(alloc_clo, free_clo, 0, 0);
            let thunk = make_test_closure(debug_custom_body, 0);
            let res = cinch_heap_with(spec, 0, thunk);
            assert_eq!(res, 99);
            crate::rc::cinch_drop(thunk);
            crate::rc::cinch_drop(spec);
            crate::rc::cinch_drop(alloc_clo);
            crate::rc::cinch_drop(free_clo);
        }
        crate::heap::FORCE_RC_DEBUG.with(|c| c.set(prev_debug));
        assert_eq!(
            TEST_CUSTOM_ALLOCS.load(Relaxed),
            TEST_CUSTOM_FREES.load(Relaxed),
            "even quarantined RC_DEBUG blocks must return backing memory on teardown"
        );
    }
}
