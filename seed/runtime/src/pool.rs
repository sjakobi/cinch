//! Pre-claimed fixed-capacity pools for proven-bound startup pools,
//! `heap/pool`, `heap/pool-on`, and refcounted `heap/Instance` pools.
//!
//! [`FixedPool`] is an $O(1)$ coalescing **Two-Level Segregated Fit (TLSF)**
//! allocator whose header and segregated free-list matrix live inline inside
//! the pool's own backing region (zero external bootstrap allocations):
//!
//! * Every physical block carries a 16-byte [`TlsfHeader`] immediately before
//!   its 16-byte-aligned payload (`offset 0 = prev_phys`, `offset 8 = size_flags`),
//!   so `FixedPool::block_size(ptr)` reads `*(ptr - 8) & !7` in $O(1)$ on both
//!   32-bit and 64-bit targets, and 16-byte MTE granule alignment is upheld.
//! * Freeing any block immediately coalesces with physically adjacent free
//!   predecessor and successor blocks in $O(1)$, eliminating fragmentation
//!   across mixed allocation sizes.
//! * Over-aligned requests (`align > 16`, e.g. 64/128/4096-byte DMA buffers)
//!   split any leading gap into a preceding free block so the returned payload
//!   still has its [`TlsfHeader`] at `ptr - 16` with full pointer provenance.
//! * [`FixedPool::try_resize`] grows a live block in place in $O(1)$ whenever
//!   the physically following block is free and large enough (or shrinks it,
//!   returning the freed tail to TLSF).
//! * Cross-thread / ISR frees push onto an intrusive lock-free Treiber
//!   `remote_free` stack (`Release`/`Acquire`) without blocking when the pool
//!   lock is contended; the next local operation drains and coalesces them.
//! * Supports `uncached` DMA/Device SRAM (strictly aligned word-by-word
//!   volatile zeroing without `DC ZVA`) and `zero-on-free` volatile scrubbing.

use std::cell::UnsafeCell;
use std::ptr::null_mut;
use std::sync::atomic::{
    compiler_fence, AtomicBool, AtomicPtr, AtomicUsize,
    Ordering::{AcqRel, Acquire, Relaxed, Release, SeqCst},
};

use crate::sys::{page_size, untag_addr};

/// Minimum alignment of every TLSF block and payload (16B: satisfies 8B ABI,
/// 16B SIMD, and ARM64 MTE 16B granule alignment).
pub(crate) const BLOCK_ALIGN: usize = 16;
/// Header size placed before every TLSF block payload.
const HDR_BYTES: usize = 16;
/// Minimum payload size of a TLSF block (fits `FreeLinks` + `RemoteNode`).
const MIN_PAYLOAD: usize = 16;
/// Minimum total physical block size (`HDR_BYTES + MIN_PAYLOAD`).
const MIN_BLOCK: usize = HDR_BYTES + MIN_PAYLOAD;

/// Number of second-level linear subdivisions per power-of-two first-level bin.
const SL_INDEX_LOG2: usize = 3;
const SL_COUNT: usize = 1 << SL_INDEX_LOG2; // 8 subdivisions (<= 12.5% slack)
/// First-level bin count (`fl = 0` covers `16..128` in exact 16B steps;
/// `fl = 1..23` covers `128 B..512 MiB` with `fl = 23, sl = 7` catch-all).
const FL_COUNT: usize = 24;
const SMALL_THRESHOLD: usize = 128; // 1 << 7
const FL_MIN_LOG2: usize = 7;
const NONE_IDX: u32 = u32::MAX;

/// Block `size_flags` low-bit flags.
const FLAG_FREE: u64 = 1 << 0;
const FLAG_PREV_FREE: u64 = 1 << 1;
const FLAG_LAST: u64 = 1 << 2;
const FLAGS_MASK: u64 = 0b111;

/// Minimum usable data capacity of a [`FixedPool`] beyond its inline header.
const MIN_USABLE_BYTES: usize = 64;

/// Strictly aligned word-by-word zeroing safe for non-cacheable Device/DMA
/// memory (never lowers to `memset` / ARM64 `DC ZVA`), or ordinary `write_bytes`
/// for normal cacheable memory.
///
/// # Safety
///
/// `dst` must be valid for `len` writable bytes.
#[inline]
pub(crate) unsafe fn zero_bytes(dst: *mut u8, len: usize, uncached: bool) {
    if len == 0 {
        return;
    }
    if !uncached {
        unsafe { dst.write_bytes(0, len) };
        return;
    }
    let mut p = dst;
    let mut rem = len;
    while rem > 0 && (untag_addr(p as usize) & 7) != 0 {
        unsafe { p.write_volatile(0) };
        p = p.wrapping_add(1);
        rem -= 1;
    }
    while rem >= 8 {
        unsafe { p.cast::<u64>().write_volatile(0) };
        p = p.wrapping_add(8);
        rem -= 8;
    }
    while rem > 0 {
        unsafe { p.write_volatile(0) };
        p = p.wrapping_add(1);
        rem -= 1;
    }
}

/// Volatile scrub that the compiler cannot dead-store-eliminate (`heap/zero-on-free`).
///
/// # Safety
///
/// `dst` must be valid for `len` writable bytes.
#[inline]
pub(crate) unsafe fn scrub_bytes_volatile(dst: *mut u8, len: usize) {
    unsafe { zero_bytes(dst, len, true) };
    compiler_fence(SeqCst);
}

/// 16-byte physical header placed immediately before every TLSF block payload.
/// `size_flags` is fixed at offset 8 (`payload - 8`) on both 32-bit and 64-bit
/// targets so [`FixedPool::block_size`] is always a single 64-bit load.
#[repr(C, align(16))]
struct TlsfHeader {
    prev_phys: *mut TlsfHeader,
    #[cfg(target_pointer_width = "32")]
    _pad: usize,
    size_flags: u64,
}

const _: () = assert!(std::mem::size_of::<TlsfHeader>() == HDR_BYTES);
const _: () = assert!(std::mem::offset_of!(TlsfHeader, size_flags) == 8);

/// Intrusive doubly-linked free-list pointers stored in the first 8 bytes of a
/// free block's payload as 16-byte granule offsets from `FixedPool::data_start`.
#[repr(C)]
struct FreeLinks {
    next_free: u32,
    prev_free: u32,
}

const _: () = assert!(std::mem::size_of::<FreeLinks>() <= MIN_PAYLOAD);

/// Intrusive lock-free Treiber stack node stored in the first word of a
/// remotely freed block's payload.
#[repr(C)]
struct RemoteNode {
    next: *mut RemoteNode,
}

const _: () = assert!(std::mem::size_of::<RemoteNode>() <= MIN_PAYLOAD);

impl TlsfHeader {
    #[inline(always)]
    fn size(&self) -> usize {
        (self.size_flags & !FLAGS_MASK) as usize
    }

    #[inline(always)]
    fn is_free(&self) -> bool {
        (self.size_flags & FLAG_FREE) != 0
    }

    #[inline(always)]
    fn is_prev_free(&self) -> bool {
        (self.size_flags & FLAG_PREV_FREE) != 0
    }

    #[inline(always)]
    fn is_last(&self) -> bool {
        (self.size_flags & FLAG_LAST) != 0
    }

    #[inline(always)]
    unsafe fn payload(this: *mut Self) -> *mut u8 {
        this.cast::<u8>().wrapping_add(HDR_BYTES)
    }

    #[inline(always)]
    unsafe fn from_payload(ptr: *mut u8) -> *mut Self {
        ptr.wrapping_sub(HDR_BYTES).cast::<Self>()
    }

    #[inline(always)]
    unsafe fn next_phys(this: *mut Self) -> *mut Self {
        let sz = unsafe { (*this).size() };
        this.cast::<u8>().wrapping_add(HDR_BYTES + sz).cast::<Self>()
    }

    #[inline(always)]
    unsafe fn links(this: *mut Self) -> *mut FreeLinks {
        unsafe { Self::payload(this) }.cast::<FreeLinks>()
    }
}

/// Map a free block's payload size (`>= 16`, multiple of 16) to its `(fl, sl)` bin.
#[inline(always)]
fn mapping_insert(size: usize) -> (usize, usize) {
    if size < SMALL_THRESHOLD {
        let sl = (size >> 4).saturating_sub(1).min(SL_COUNT - 1);
        (0, sl)
    } else {
        let fl_raw = (usize::BITS as usize - 1) - size.leading_zeros() as usize;
        let fl = fl_raw - (FL_MIN_LOG2 - 1);
        if fl >= FL_COUNT {
            (FL_COUNT - 1, SL_COUNT - 1)
        } else {
            let sl = ((size >> (fl_raw - SL_INDEX_LOG2)) ^ SL_COUNT) & (SL_COUNT - 1);
            (fl, sl)
        }
    }
}

/// Map a requested size (`>= 16`, multiple of 16) to the smallest `(fl, sl)` bin
/// whose every entry is guaranteed `>= size` (except catch-all `(FL_COUNT-1, SL_COUNT-1)`).
#[inline(always)]
fn mapping_search(size: usize) -> (usize, usize) {
    if size < SMALL_THRESHOLD {
        let sl = (size >> 4).saturating_sub(1).min(SL_COUNT - 1);
        (0, sl)
    } else {
        let fl_raw = (usize::BITS as usize - 1) - size.leading_zeros() as usize;
        if fl_raw - (FL_MIN_LOG2 - 1) >= FL_COUNT {
            return (FL_COUNT - 1, SL_COUNT - 1);
        }
        let round = (1usize << (fl_raw - SL_INDEX_LOG2)) - 1;
        mapping_insert(size.saturating_add(round))
    }
}

/// Mutable TLSF segregated free-list state, protected by [`FixedPool::lock`].
struct TlsfState {
    fl_bitmap: u32,
    sl_bitmap: [u8; FL_COUNT],
    blocks: [[u32; SL_COUNT]; FL_COUNT],
    live_bytes: usize,
    peak_bytes: usize,
    alloc_count: usize,
}

/// A self-contained fixed-capacity $O(1)$ coalescing TLSF pool whose metadata
/// lives inline inside its backing mapping or static `Slab`.
#[repr(C, align(64))]
pub(crate) struct FixedPool {
    /// Backing mapping base (null when created over a caller-owned `Slab`).
    map_base: *mut u8,
    /// Backing mapping byte length (0 when created over a caller-owned `Slab`).
    map_len: usize,
    /// Start of the usable 16-byte-aligned TLSF data region.
    data_start: *mut u8,
    /// End of the usable TLSF data region (`data_start + capacity`).
    data_end: *mut u8,
    /// Usable TLSF data capacity in bytes.
    capacity: usize,
    /// Non-cacheable Device/DMA slab (word-aligned zeroing, no `DC ZVA`).
    uncached: bool,
    /// Volatile-scrub payloads on free and reset (`heap/zero-on-free`).
    zero_on_free: bool,
    /// Lightweight atomic spinlock (never allocates, safe inside `GlobalAlloc`).
    lock: AtomicBool,
    /// Lock-free Treiber stack for cross-thread / contended / ISR frees.
    remote_free: AtomicPtr<RemoteNode>,
    /// Mutable TLSF allocator state.
    state: UnsafeCell<TlsfState>,
}

// SAFETY: Every mutable access to `state` holds `lock`; `remote_free` is a
// lock-free atomic Treiber stack using `Release`/`Acquire`.
unsafe impl Sync for FixedPool {}
unsafe impl Send for FixedPool {}

impl FixedPool {
    /// Required inline header bytes (rounded to 64B alignment).
    #[inline]
    pub(crate) const fn header_bytes() -> usize {
        std::mem::size_of::<FixedPool>().next_multiple_of(64)
    }

    /// Initialize a [`FixedPool`] inline inside an existing caller-supplied slab
    /// `[slab_base .. slab_base + slab_len)` with zero external allocations.
    /// Returns `None` if the slab is too small to hold the inline header plus at
    /// least one minimum TLSF block.
    ///
    /// # Safety
    ///
    /// `[slab_base .. slab_base + slab_len)` must be valid writable memory for
    /// the lifetime of the returned pool.
    pub(crate) unsafe fn create_in_slab(
        slab_base: *mut u8,
        slab_len: usize,
        uncached: bool,
        zero_on_free: bool,
    ) -> Option<*mut FixedPool> {
        if slab_base.is_null() {
            return None;
        }
        let base_addr = untag_addr(slab_base as usize);
        let pool_addr = base_addr.checked_next_multiple_of(64)?;
        let pool_off = pool_addr - base_addr;
        let hdr_bytes = Self::header_bytes();
        let data_off = pool_off.checked_add(hdr_bytes)?;
        if data_off >= slab_len {
            return None;
        }
        let raw_usable = (slab_len - data_off) & !(BLOCK_ALIGN - 1);
        if raw_usable < MIN_USABLE_BYTES {
            return None;
        }
        let pool_ptr = slab_base.wrapping_add(pool_off).cast::<FixedPool>();
        let data_start = slab_base.wrapping_add(data_off);
        let data_end = data_start.wrapping_add(raw_usable);
        unsafe {
            Self::init_at(
                pool_ptr,
                null_mut(),
                0,
                data_start,
                data_end,
                raw_usable,
                uncached,
                zero_on_free,
            );
        }
        Some(pool_ptr)
    }

    /// Allocate a new [`FixedPool`] with at least `capacity_bytes` usable bytes,
    /// placing both the `FixedPool` header and its backing data inside one
    /// anonymous mapping sized to `sys::page_size()` (zero `GlobalAlloc` calls).
    pub(crate) fn create(capacity_bytes: usize) -> Option<*mut FixedPool> {
        Self::create_with_flags(capacity_bytes, false, false)
    }

    /// [`FixedPool::create`] with explicit `uncached` / `zero_on_free` flags.
    pub(crate) fn create_with_flags(
        capacity_bytes: usize,
        uncached: bool,
        zero_on_free: bool,
    ) -> Option<*mut FixedPool> {
        let header_size = Self::header_bytes();
        let usable = capacity_bytes.max(MIN_USABLE_BYTES).checked_next_multiple_of(64)?;
        let ps = page_size().max(4096);
        let total = header_size.checked_add(usable)?.checked_next_multiple_of(ps)?;
        let (addr, err) = crate::sys::mmap_anon(total);
        if err != 0 || addr == 0 {
            return None;
        }
        let map_base = addr as usize as *mut u8;
        let data_start = map_base.wrapping_add(header_size);
        let actual_cap = (total - header_size) & !(BLOCK_ALIGN - 1);
        let data_end = data_start.wrapping_add(actual_cap);
        let pool_ptr = map_base.cast::<FixedPool>();
        unsafe {
            Self::init_at(
                pool_ptr,
                map_base,
                total,
                data_start,
                data_end,
                actual_cap,
                uncached,
                zero_on_free,
            );
        }
        Some(pool_ptr)
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn init_at(
        pool_ptr: *mut FixedPool,
        map_base: *mut u8,
        map_len: usize,
        data_start: *mut u8,
        data_end: *mut u8,
        capacity: usize,
        uncached: bool,
        zero_on_free: bool,
    ) {
        unsafe {
            pool_ptr.write(FixedPool {
                map_base,
                map_len,
                data_start,
                data_end,
                capacity,
                uncached,
                zero_on_free,
                lock: AtomicBool::new(false),
                remote_free: AtomicPtr::new(null_mut()),
                state: UnsafeCell::new(TlsfState {
                    fl_bitmap: 0,
                    sl_bitmap: [0; FL_COUNT],
                    blocks: [[NONE_IDX; SL_COUNT]; FL_COUNT],
                    live_bytes: 0,
                    peak_bytes: 0,
                    alloc_count: 0,
                }),
            });
            (*pool_ptr).init_initial_free_block();
        }
    }

    /// Initialize the entire `[data_start .. data_end)` as a single free block.
    unsafe fn init_initial_free_block(&self) {
        let st = unsafe { &mut *self.state.get() };
        st.fl_bitmap = 0;
        st.sl_bitmap = [0; FL_COUNT];
        st.blocks = [[NONE_IDX; SL_COUNT]; FL_COUNT];
        st.live_bytes = 0;
        let payload_cap = self.capacity.saturating_sub(HDR_BYTES) & !(BLOCK_ALIGN - 1);
        if payload_cap >= MIN_PAYLOAD {
            let first = self.data_start.cast::<TlsfHeader>();
            unsafe {
                first.write(TlsfHeader {
                    prev_phys: null_mut(),
                    #[cfg(target_pointer_width = "32")]
                    _pad: 0,
                    size_flags: (payload_cap as u64) | FLAG_FREE | FLAG_LAST,
                });
                self.insert_free(st, first);
            }
        }
    }

    /// Backing anonymous mapping size (0 for caller-owned `Slab` pools).
    #[inline]
    pub(crate) fn map_len(&self) -> usize {
        self.map_len
    }

    /// Release the pool's anonymous mapping (no-op for caller-owned `Slab` pools
    /// after optional `zero_on_free` scrub).
    ///
    /// # Safety
    ///
    /// No pointer returned by this pool may be dereferenced or freed afterwards.
    pub(crate) unsafe fn destroy(pool: *mut FixedPool) {
        if pool.is_null() {
            return;
        }
        let (map_base, map_len, data_start, capacity, zero_on_free) = unsafe {
            (
                (*pool).map_base,
                (*pool).map_len,
                (*pool).data_start,
                (*pool).capacity,
                (*pool).zero_on_free,
            )
        };
        if zero_on_free && capacity > 0 {
            unsafe { scrub_bytes_volatile(data_start, capacity) };
        }
        if !map_base.is_null() && map_len > 0 {
            let _ = crate::sys::munmap(map_base as usize as i64, map_len);
        }
    }

    #[inline(always)]
    fn try_acquire(&self) -> bool {
        self.lock
            .compare_exchange(false, true, Acquire, Relaxed)
            .is_ok()
    }

    #[inline(always)]
    fn acquire(&self) {
        while self
            .lock
            .compare_exchange_weak(false, true, Acquire, Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
    }

    #[inline(always)]
    fn release(&self) {
        self.lock.store(false, Release);
    }

    #[inline(always)]
    fn ptr_to_idx(&self, blk: *mut TlsfHeader) -> u32 {
        let off = untag_addr(blk as usize) - untag_addr(self.data_start as usize);
        (off >> 4) as u32
    }

    #[inline(always)]
    fn idx_to_ptr(&self, idx: u32) -> *mut TlsfHeader {
        if idx == NONE_IDX {
            null_mut()
        } else {
            self.data_start
                .wrapping_add((idx as usize) << 4)
                .cast::<TlsfHeader>()
        }
    }

    /// Insert free block `blk` at the head of its `(fl, sl)` bin.
    unsafe fn insert_free(&self, st: &mut TlsfState, blk: *mut TlsfHeader) {
        let size = unsafe { (*blk).size() };
        let (fl, sl) = mapping_insert(size);
        let idx = self.ptr_to_idx(blk);
        let head = st.blocks[fl][sl];
        let links = unsafe { TlsfHeader::links(blk) };
        unsafe {
            (*links).next_free = head;
            (*links).prev_free = NONE_IDX;
        }
        if head != NONE_IDX {
            let head_blk = self.idx_to_ptr(head);
            unsafe { (*TlsfHeader::links(head_blk)).prev_free = idx };
        }
        st.blocks[fl][sl] = idx;
        st.fl_bitmap |= 1u32 << fl;
        st.sl_bitmap[fl] |= 1u8 << sl;
    }

    /// Unlink free block `blk` from its `(fl, sl)` bin in $O(1)$.
    unsafe fn remove_free(&self, st: &mut TlsfState, blk: *mut TlsfHeader) {
        let size = unsafe { (*blk).size() };
        let (fl, sl) = mapping_insert(size);
        let links = unsafe { TlsfHeader::links(blk) };
        let prev = unsafe { (*links).prev_free };
        let next = unsafe { (*links).next_free };
        if next != NONE_IDX {
            let next_blk = self.idx_to_ptr(next);
            unsafe { (*TlsfHeader::links(next_blk)).prev_free = prev };
        }
        if prev != NONE_IDX {
            let prev_blk = self.idx_to_ptr(prev);
            unsafe { (*TlsfHeader::links(prev_blk)).next_free = next };
        } else {
            st.blocks[fl][sl] = next;
            if next == NONE_IDX {
                st.sl_bitmap[fl] &= !(1u8 << sl);
                if st.sl_bitmap[fl] == 0 {
                    st.fl_bitmap &= !(1u32 << fl);
                }
            }
        }
    }

    /// Find and unlink a suitable free block of payload `>= want_size` in $O(1)$.
    unsafe fn locate_suitable(&self, st: &mut TlsfState, want_size: usize) -> *mut TlsfHeader {
        let (mut fl, mut sl) = mapping_search(want_size);
        // Handle catch-all top bin (`>= 512 MiB`) if needed.
        if fl == FL_COUNT - 1 && sl == SL_COUNT - 1 {
            let mut idx = st.blocks[fl][sl];
            while idx != NONE_IDX {
                let blk = self.idx_to_ptr(idx);
                if unsafe { (*blk).size() } >= want_size {
                    unsafe { self.remove_free(st, blk) };
                    return blk;
                }
                idx = unsafe { (*TlsfHeader::links(blk)).next_free };
            }
            return null_mut();
        }
        let sl_map = (st.sl_bitmap[fl] as u32) & (!0u32 << sl);
        if sl_map != 0 {
            sl = sl_map.trailing_zeros() as usize;
        } else {
            let fl_map = st.fl_bitmap & (!0u32 << (fl + 1));
            if fl_map == 0 {
                return null_mut();
            }
            fl = fl_map.trailing_zeros() as usize;
            sl = (st.sl_bitmap[fl] as u32).trailing_zeros() as usize;
        }
        let idx = st.blocks[fl][sl];
        if idx == NONE_IDX {
            return null_mut();
        }
        let blk = self.idx_to_ptr(idx);
        // For the catch-all bin reached via higher `fl`, verify size.
        if fl == FL_COUNT - 1 && sl == SL_COUNT - 1 && unsafe { (*blk).size() } < want_size {
            let mut cur = unsafe { (*TlsfHeader::links(blk)).next_free };
            while cur != NONE_IDX {
                let cand = self.idx_to_ptr(cur);
                if unsafe { (*cand).size() } >= want_size {
                    unsafe { self.remove_free(st, cand) };
                    return cand;
                }
                cur = unsafe { (*TlsfHeader::links(cand)).next_free };
            }
            return null_mut();
        }
        unsafe { self.remove_free(st, blk) };
        blk
    }

    /// Split off any trailing space `>= MIN_BLOCK` from `blk` after `used_payload`
    /// and insert the remainder into TLSF (coalescing if physically next is free).
    unsafe fn trim_tail(&self, st: &mut TlsfState, blk: *mut TlsfHeader, used_payload: usize) {
        let cur_size = unsafe { (*blk).size() };
        if cur_size < used_payload + MIN_BLOCK {
            return;
        }
        let rem_payload = cur_size - used_payload - HDR_BYTES;
        let was_last = unsafe { (*blk).is_last() };
        let old_next = if was_last {
            null_mut()
        } else {
            unsafe { TlsfHeader::next_phys(blk) }
        };
        let keep_flags = unsafe { (*blk).size_flags } & FLAG_PREV_FREE;
        unsafe { (*blk).size_flags = (used_payload as u64) | keep_flags };

        let tail = unsafe { TlsfHeader::next_phys(blk) };
        let mut tail_size = rem_payload;
        let mut tail_last = was_last;

        // If the original next block was free, coalesce the split tail into it immediately.
        if !was_last && unsafe { (*old_next).is_free() } {
            unsafe { self.remove_free(st, old_next) };
            tail_size += HDR_BYTES + unsafe { (*old_next).size() };
            tail_last = unsafe { (*old_next).is_last() };
        }

        let tail_flags = FLAG_FREE | if tail_last { FLAG_LAST } else { 0 };
        unsafe {
            tail.write(TlsfHeader {
                prev_phys: blk,
                #[cfg(target_pointer_width = "32")]
                _pad: 0,
                size_flags: (tail_size as u64) | tail_flags,
            });
            if !tail_last {
                let after = TlsfHeader::next_phys(tail);
                (*after).prev_phys = tail;
                (*after).size_flags |= FLAG_PREV_FREE;
            }
            self.insert_free(st, tail);
        }
    }

    /// Free `blk` under `self.lock`, coalescing with adjacent free neighbors in $O(1)$.
    unsafe fn free_locked(&self, st: &mut TlsfState, mut blk: *mut TlsfHeader) -> usize {
        let freed_size = unsafe { (*blk).size() };
        st.live_bytes = st.live_bytes.saturating_sub(freed_size);

        let mut size = freed_size;
        let mut is_last = unsafe { (*blk).is_last() };
        // Capture physical successor BEFORE backward coalescing reassigns `blk = prev`.
        let orig_next = if is_last {
            null_mut()
        } else {
            unsafe { TlsfHeader::next_phys(blk) }
        };

        // Coalesce backward with physically preceding free block.
        if unsafe { (*blk).is_prev_free() } {
            let prev = unsafe { (*blk).prev_phys };
            debug_assert!(!prev.is_null() && unsafe { (*prev).is_free() });
            unsafe { self.remove_free(st, prev) };
            size += HDR_BYTES + unsafe { (*prev).size() };
            blk = prev;
        }

        // Coalesce forward with physically following free block.
        if !orig_next.is_null() && unsafe { (*orig_next).is_free() } {
            unsafe { self.remove_free(st, orig_next) };
            size += HDR_BYTES + unsafe { (*orig_next).size() };
            is_last = unsafe { (*orig_next).is_last() };
        }

        let flags = FLAG_FREE | if is_last { FLAG_LAST } else { 0 };
        unsafe {
            (*blk).size_flags = (size as u64) | flags;
            if !is_last {
                let after = TlsfHeader::next_phys(blk);
                (*after).prev_phys = blk;
                (*after).size_flags |= FLAG_PREV_FREE;
            }
            self.insert_free(st, blk);
        }
        freed_size
    }

    /// Drain all blocks pushed to the lock-free `remote_free` Treiber stack.
    /// Caller must hold `self.lock`.
    unsafe fn drain_remote_locked(&self, st: &mut TlsfState) {
        let mut node = self.remote_free.swap(null_mut(), Acquire);
        while !node.is_null() {
            let next = unsafe { (*node).next };
            let ptr = node.cast::<u8>();
            if self.zero_on_free {
                // First word held `next`; scrub it now (rest was scrubbed on push).
                unsafe { scrub_bytes_volatile(ptr, std::mem::size_of::<RemoteNode>()) };
            }
            let blk = unsafe { TlsfHeader::from_payload(ptr) };
            unsafe { self.free_locked(st, blk) };
            node = next;
        }
    }

    /// Lock-free atomic Treiber push onto `remote_free` (`Release`/`Acquire`).
    /// Safe from any thread or ISR without acquiring `self.lock`.
    pub(crate) unsafe fn push_remote_free(&self, ptr: *mut u8) -> usize {
        let blk = unsafe { TlsfHeader::from_payload(ptr) };
        let freed_size = unsafe { (*blk).size() };
        if self.zero_on_free && freed_size > std::mem::size_of::<RemoteNode>() {
            unsafe {
                scrub_bytes_volatile(
                    ptr.wrapping_add(std::mem::size_of::<RemoteNode>()),
                    freed_size - std::mem::size_of::<RemoteNode>(),
                );
            }
        }
        let node = ptr.cast::<RemoteNode>();
        let mut head = self.remote_free.load(Relaxed);
        loop {
            unsafe { (*node).next = head };
            match self
                .remote_free
                .compare_exchange_weak(head, node, Release, Relaxed)
            {
                Ok(_) => break,
                Err(actual) => head = actual,
            }
        }
        freed_size
    }

    /// Whether `ptr` falls inside this pool's usable allocation range (TBI/MTE safe).
    #[inline(always)]
    pub(crate) fn owns(&self, ptr: *const u8) -> bool {
        let a = untag_addr(ptr as usize);
        let lo = untag_addr(self.data_start as usize) + HDR_BYTES;
        let hi = untag_addr(self.data_end as usize);
        a >= lo && a < hi
    }

    /// The usable payload byte capacity recorded in the header word at `ptr - 8`.
    ///
    /// # Safety
    ///
    /// `ptr` must be a live allocation returned by [`FixedPool::alloc`].
    #[inline(always)]
    pub(crate) unsafe fn block_size(ptr: *const u8) -> usize {
        ((unsafe { ptr.sub(8).cast::<u64>().read() }) & !FLAGS_MASK) as usize
    }

    /// Allocate `size` bytes aligned to `align` (power of two). Returns null
    /// if the fixed pool has no space left (never touches the OS allocator).
    pub(crate) fn alloc(&self, size: usize, align: usize, zeroed: bool) -> *mut u8 {
        if !align.is_power_of_two() && align != 0 {
            return null_mut();
        }
        let align = align.max(BLOCK_ALIGN);
        let Some(want_size) = size.max(MIN_PAYLOAD).checked_next_multiple_of(BLOCK_ALIGN) else {
            return null_mut();
        };

        self.acquire();
        let st = unsafe { &mut *self.state.get() };
        if !self.remote_free.load(Relaxed).is_null() {
            unsafe { self.drain_remote_locked(st) };
        }

        let blk = if align <= BLOCK_ALIGN {
            unsafe { self.locate_suitable(st, want_size) }
        } else {
            // Reserve enough room to split off a `>= MIN_BLOCK` leading gap
            // so the aligned payload still has its `TlsfHeader` at `ptr - 16`.
            let Some(search_size) = want_size
                .checked_add(align)
                .and_then(|n| n.checked_add(MIN_BLOCK))
            else {
                self.release();
                return null_mut();
            };
            let mut found = unsafe { self.locate_suitable(st, search_size) };
            if found.is_null() {
                // Fall back to exact-size search in case an existing block is already aligned.
                let cand = unsafe { self.locate_suitable(st, want_size) };
                if !cand.is_null() {
                    let p_addr = untag_addr(unsafe { TlsfHeader::payload(cand) } as usize);
                    if p_addr % align == 0 {
                        found = cand;
                    } else {
                        unsafe { self.insert_free(st, cand) };
                    }
                }
            }
            if !found.is_null() {
                let p_addr = untag_addr(unsafe { TlsfHeader::payload(found) } as usize);
                if p_addr % align != 0 {
                    // Advance payload by at least `MIN_BLOCK` bytes to an `align` boundary.
                    let aligned_payload = (p_addr + MIN_BLOCK).next_multiple_of(align);
                    let gap = aligned_payload - p_addr;
                    debug_assert!(gap >= MIN_BLOCK && gap % BLOCK_ALIGN == 0);
                    let lead_payload = gap - HDR_BYTES;
                    let orig_size = unsafe { (*found).size() };
                    let orig_last = unsafe { (*found).is_last() };
                    let orig_prev_free = unsafe { (*found).size_flags } & FLAG_PREV_FREE;
                    let new_size = orig_size - gap;

                    // Rewrite `found` as the leading free block.
                    unsafe { (*found).size_flags = (lead_payload as u64) | FLAG_FREE | orig_prev_free };
                    // Initialize `new_blk` right before `aligned_payload` preserving provenance.
                    let new_blk = found.cast::<u8>().wrapping_add(gap).cast::<TlsfHeader>();
                    let new_flags = FLAG_PREV_FREE | if orig_last { FLAG_LAST } else { 0 };
                    unsafe {
                        new_blk.write(TlsfHeader {
                            prev_phys: found,
                            #[cfg(target_pointer_width = "32")]
                            _pad: 0,
                            size_flags: (new_size as u64) | new_flags,
                        });
                        if !orig_last {
                            let after = TlsfHeader::next_phys(new_blk);
                            (*after).prev_phys = new_blk;
                        }
                        self.insert_free(st, found);
                    }
                    found = new_blk;
                }
            }
            found
        };

        if blk.is_null() {
            self.release();
            return null_mut();
        }

        // Mark `blk` allocated, trim any trailing remainder, and clear `FLAG_PREV_FREE` on next.
        unsafe {
            (*blk).size_flags &= !FLAG_FREE;
            self.trim_tail(st, blk, want_size);
            if !(*blk).is_last() {
                let next = TlsfHeader::next_phys(blk);
                (*next).size_flags &= !FLAG_PREV_FREE;
            }
        }

        let granted_size = unsafe { (*blk).size() };
        st.live_bytes = st.live_bytes.saturating_add(granted_size);
        if st.live_bytes > st.peak_bytes {
            st.peak_bytes = st.live_bytes;
        }
        st.alloc_count = st.alloc_count.wrapping_add(1);
        let ptr = unsafe { TlsfHeader::payload(blk) };
        self.release();

        if zeroed {
            unsafe { zero_bytes(ptr, size, self.uncached) };
        }
        ptr
    }

    /// Attempt to resize a live block `ptr` in place to at least `new_size` bytes
    /// in $O(1)$ by absorbing a physically adjacent free successor (or shrinking
    /// and splitting off a free tail). Returns `true` if resized in place.
    ///
    /// # Safety
    ///
    /// `ptr` must be a live allocation returned by [`FixedPool::alloc`] on this pool.
    pub(crate) unsafe fn try_resize(&self, ptr: *mut u8, new_size: usize) -> bool {
        let Some(want_size) = new_size.max(MIN_PAYLOAD).checked_next_multiple_of(BLOCK_ALIGN) else {
            return false;
        };
        let blk = unsafe { TlsfHeader::from_payload(ptr) };

        self.acquire();
        let st = unsafe { &mut *self.state.get() };
        if !self.remote_free.load(Relaxed).is_null() {
            unsafe { self.drain_remote_locked(st) };
        }

        let cur_size = unsafe { (*blk).size() };
        if want_size <= cur_size {
            if cur_size >= want_size + MIN_BLOCK {
                unsafe { self.trim_tail(st, blk, want_size) };
                let after_size = unsafe { (*blk).size() };
                st.live_bytes = st.live_bytes.saturating_sub(cur_size - after_size);
            }
            self.release();
            return true;
        }

        // Grow in place if the physically following block is free and large enough.
        if unsafe { (*blk).is_last() } {
            self.release();
            return false;
        }
        let next = unsafe { TlsfHeader::next_phys(blk) };
        if !unsafe { (*next).is_free() } {
            self.release();
            return false;
        }
        let combined = cur_size + HDR_BYTES + unsafe { (*next).size() };
        if combined < want_size {
            self.release();
            return false;
        }

        unsafe {
            self.remove_free(st, next);
            let next_last = (*next).is_last();
            let prev_free = (*blk).size_flags & FLAG_PREV_FREE;
            let last_flag = if next_last { FLAG_LAST } else { 0 };
            (*blk).size_flags = (combined as u64) | prev_free | last_flag;
            if !next_last {
                let after = TlsfHeader::next_phys(blk);
                (*after).prev_phys = blk;
                (*after).size_flags &= !FLAG_PREV_FREE;
            }
            self.trim_tail(st, blk, want_size);
        }
        let final_size = unsafe { (*blk).size() };
        st.live_bytes = st.live_bytes.saturating_add(final_size - cur_size);
        if st.live_bytes > st.peak_bytes {
            st.peak_bytes = st.live_bytes;
        }
        self.release();
        true
    }

    /// Return `ptr` to this pool, coalescing in $O(1)$ if uncontended or pushing
    /// onto the lock-free `remote_free` Treiber stack if contended.
    ///
    /// # Safety
    ///
    /// `ptr` must be a live allocation returned by [`FixedPool::alloc`] on this pool.
    pub(crate) unsafe fn free(&self, ptr: *mut u8) -> usize {
        if !self.try_acquire() {
            return unsafe { self.push_remote_free(ptr) };
        }
        let blk = unsafe { TlsfHeader::from_payload(ptr) };
        let freed_size = unsafe { (*blk).size() };
        if self.zero_on_free {
            unsafe { scrub_bytes_volatile(ptr, freed_size) };
        }
        let st = unsafe { &mut *self.state.get() };
        if !self.remote_free.load(Relaxed).is_null() {
            unsafe { self.drain_remote_locked(st) };
        }
        let freed = unsafe { self.free_locked(st, blk) };
        self.release();
        freed
    }

    /// Reset all allocations in the pool in $O(1)$ (scrubbing memory when `zero_on_free`).
    pub(crate) fn reset(&self) {
        self.acquire();
        // Drop any pending remote frees (the entire pool is being wiped).
        let _ = self.remote_free.swap(null_mut(), Acquire);
        if self.zero_on_free && self.capacity > 0 {
            unsafe { scrub_bytes_volatile(self.data_start, self.capacity) };
        }
        unsafe { self.init_initial_free_block() };
        self.release();
    }

    /// Snapshot `(live_bytes, peak_bytes, alloc_count, capacity)` after draining
    /// any pending lock-free remote frees.
    pub(crate) fn stats(&self) -> (usize, usize, usize, usize) {
        self.acquire();
        let st = unsafe { &mut *self.state.get() };
        if !self.remote_free.load(Relaxed).is_null() {
            unsafe { self.drain_remote_locked(st) };
        }
        let res = (st.live_bytes, st.peak_bytes, st.alloc_count, self.capacity);
        self.release();
        res
    }
}

// ===========================================================================
// Global proven-bound startup pool (`#[global-allocator("pool")]` / `pool(N)`)
// ===========================================================================

/// Configured startup pool size in bytes (0 = disabled).
static STARTUP_CONFIGURED: AtomicUsize = AtomicUsize::new(0);
/// Whether user `main` is currently executing under the locked startup pool.
static STARTUP_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Pointer to the pre-claimed startup [`FixedPool`].
static STARTUP_POOL: AtomicPtr<FixedPool> = AtomicPtr::new(null_mut());
/// Cumulative allocations served from the startup pool (`AtomicUsize` for 32-bit portability).
static STARTUP_ALLOCS: AtomicUsize = AtomicUsize::new(0);

/// Configure the program's startup pool capacity before `cinch_run_main`
/// launches the user entry point. Pre-claims the backing memory immediately so
/// no OS memory allocation is required once `main` starts.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_startup_pool_configure(bytes: usize) {
    if bytes == 0 {
        return;
    }
    let Some(pool) = FixedPool::create(bytes) else {
        crate::abi::exhausted(crate::abi::Resource::Heap(bytes as u64));
    };
    STARTUP_POOL.store(pool, Release);
    STARTUP_CONFIGURED.store(bytes, Release);
}

/// Lock the pre-claimed startup pool for the user entry point (called inside
/// [`crate::platform::cinch_run_main`] right before `entry()`).
#[inline]
pub(crate) fn activate_startup_pool() {
    if STARTUP_CONFIGURED.load(Acquire) != 0 && !STARTUP_POOL.load(Acquire).is_null() {
        if !STARTUP_ACTIVE.swap(true, AcqRel) {
            crate::heap::inc_slow_alloc_hooks();
            crate::heap::mark_slow_free_hooks();
        }
    }
}

/// Unlock the startup pool after user `entry()` returns so process teardown
/// (`std::thread::join`, leak reporting, `atexit`) can finish cleanly.
#[inline]
pub(crate) fn deactivate_startup_pool() {
    if STARTUP_ACTIVE.swap(false, AcqRel) {
        crate::heap::dec_slow_alloc_hooks();
    }
}

/// Whether the startup pool is currently active and intercepting allocations.
#[inline(always)]
pub(crate) fn startup_active() -> bool {
    STARTUP_ACTIVE.load(Relaxed)
}

/// Whether a startup pool was configured for this process.
#[inline]
pub(crate) fn startup_configured() -> bool {
    !STARTUP_POOL.load(Acquire).is_null()
}

/// Whether `ptr` belongs to the startup pool.
#[inline(always)]
pub(crate) fn startup_owns(ptr: *const u8) -> bool {
    let p = STARTUP_POOL.load(Relaxed);
    if p.is_null() {
        return false;
    }
    unsafe { (*p).owns(ptr) }
}

/// Allocate from the startup pool. Exits `Exhausted` (code 73) if the fixed
/// pool is full—never falls back to the OS allocator.
#[inline]
pub(crate) fn startup_alloc(size: usize, align: usize, zeroed: bool) -> *mut u8 {
    let p = STARTUP_POOL.load(Acquire);
    if p.is_null() {
        if crate::abi::exhausting() {
            crate::abi::exhausted_again();
        }
        crate::abi::exhausted(crate::abi::Resource::Heap(size as u64));
    }
    let res = unsafe { (*p).alloc(size, align, zeroed) };
    if res.is_null() {
        if crate::abi::exhausting() {
            crate::abi::exhausted_again();
        }
        let (live, _, _, _) = unsafe { (*p).stats() };
        crate::abi::exhausted(crate::abi::Resource::Heap(
            (live as u64).saturating_add(size as u64),
        ));
    }
    STARTUP_ALLOCS.fetch_add(1, Relaxed);
    res
}

/// Fallible startup-pool allocation (returns null on exhaustion instead of exiting 73).
pub(crate) fn startup_try_alloc(size: usize, align: usize, zeroed: bool) -> *mut u8 {
    let p = STARTUP_POOL.load(Acquire);
    if p.is_null() {
        return null_mut();
    }
    let res = unsafe { (*p).alloc(size, align, zeroed) };
    if !res.is_null() {
        STARTUP_ALLOCS.fetch_add(1, Relaxed);
    }
    res
}

/// Free a block owned by the startup pool, returning its freed slot size.
///
/// # Safety
///
/// `ptr` must be owned by the startup pool.
#[inline]
pub(crate) unsafe fn startup_free(ptr: *mut u8) -> usize {
    let p = STARTUP_POOL.load(Acquire);
    unsafe { (*p).free(ptr) }
}

/// Startup pool statistics `(live_bytes, peak_bytes, alloc_count, capacity)`.
pub(crate) fn startup_stats() -> Option<(u64, u64, u64, u64)> {
    let p = STARTUP_POOL.load(Acquire);
    if p.is_null() {
        None
    } else {
        let (live, peak, count, cap) = unsafe { (*p).stats() };
        Some((live as u64, peak as u64, count as u64, cap as u64))
    }
}

/// Current live bytes in the startup pool (or 0 if inactive).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_startup_pool_used() -> usize {
    startup_stats().map_or(0, |(live, _, _, _)| live as usize)
}

/// Peak live bytes in the startup pool (or 0 if inactive).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_startup_pool_peak() -> usize {
    startup_stats().map_or(0, |(_, peak, _, _)| peak as usize)
}

/// Total usable capacity of the startup pool (or 0 if inactive).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_startup_pool_capacity() -> usize {
    startup_stats().map_or(0, |(_, _, _, cap)| cap as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_pool_alloc_free_reuse_and_exhaustion() {
        let pool_ptr = FixedPool::create(4096).expect("create pool");
        let pool = unsafe { &*pool_ptr };
        let mut ptrs = Vec::new();
        for _ in 0..40 {
            let p = pool.alloc(24, 8, true);
            assert!(!p.is_null());
            assert!(pool.owns(p));
            assert_eq!(p as usize % BLOCK_ALIGN, 0);
            assert!(unsafe { FixedPool::block_size(p) } >= 24);
            ptrs.push(p);
        }
        let (live_before, peak_before, count, _) = pool.stats();
        assert!(live_before >= 40 * 24);
        assert_eq!(peak_before, live_before);
        assert_eq!(count, 40);

        for p in ptrs {
            unsafe { pool.free(p) };
        }
        let (live_after, _, _, _) = pool.stats();
        assert_eq!(live_after, 0);

        // Exhaustion returns null cleanly.
        let mut drained = Vec::new();
        loop {
            let p = pool.alloc(128, 16, false);
            if p.is_null() {
                break;
            }
            drained.push(p);
        }
        assert!(!drained.is_empty());
        assert!(pool.alloc(128, 16, false).is_null());
        for p in drained {
            unsafe { pool.free(p) };
        }
        assert_eq!(pool.stats().0, 0);

        unsafe { FixedPool::destroy(pool_ptr) };
    }

    #[test]
    fn tlsf_coalesces_adjacent_blocks_for_large_allocation() {
        let pool_ptr = FixedPool::create(8192).expect("create pool");
        let pool = unsafe { &*pool_ptr };
        // Fragment the pool with 64 small 64-byte blocks.
        let mut smalls = Vec::new();
        for i in 0..64u8 {
            let p = pool.alloc(64, 16, false);
            assert!(!p.is_null());
            unsafe { p.write_bytes(i, 64) };
            smalls.push(p);
        }
        // Free in checkerboard order (evens first, then odds) to test both
        // forward and backward physical coalescing.
        for i in (0..smalls.len()).step_by(2) {
            unsafe { pool.free(smalls[i]) };
        }
        for i in (1..smalls.len()).step_by(2) {
            unsafe { pool.free(smalls[i]) };
        }
        assert_eq!(pool.stats().0, 0);

        // A single 4096-byte allocation must now succeed because all 64 small
        // blocks coalesced back into one contiguous free block!
        let big = pool.alloc(4096, 64, true);
        assert!(!big.is_null(), "TLSF must coalesce freed small blocks into a 4 KiB block");
        assert_eq!(big as usize % 64, 0, "over-aligned block must be 64-byte aligned");
        assert!(unsafe { FixedPool::block_size(big) } >= 4096);
        unsafe { pool.free(big) };
        assert_eq!(pool.stats().0, 0);
        unsafe { FixedPool::destroy(pool_ptr) };
    }

    #[test]
    fn tlsf_inline_slab_metadata_zero_bootstrap_allocs_and_try_resize() {
        // Static stack/heap slab representing `.bss` or bare-metal SRAM.
        let mut backing = vec![0u8; 8192];
        let pool_ptr = unsafe {
            FixedPool::create_in_slab(backing.as_mut_ptr(), backing.len(), true, true)
        }
        .expect("create_in_slab");
        let pool = unsafe { &*pool_ptr };
        assert_eq!(pool.map_len(), 0);

        let a = pool.alloc(64, 16, true);
        let b = pool.alloc(64, 16, false);
        assert!(!a.is_null() && !b.is_null());
        unsafe { a.write_bytes(0x5A, 64) };
        unsafe { b.write_bytes(0xA5, 64) };

        // Cannot grow `a` past `b` while `b` is live.
        assert!(!unsafe { pool.try_resize(a, 128) });

        // Free `b` (also tests volatile scrub on free!).
        unsafe { pool.free(b) };
        // Now `a` MUST grow in place into `b`'s freed space!
        assert!(unsafe { pool.try_resize(a, 256) });
        assert!(unsafe { FixedPool::block_size(a) } >= 256);
        // Existing contents of `a` remain intact.
        let slice = unsafe { std::slice::from_raw_parts(a, 64) };
        assert!(slice.iter().all(|&x| x == 0x5A));

        // Shrink `a` back down to 64 bytes and verify tail is returned.
        assert!(unsafe { pool.try_resize(a, 64) });
        assert_eq!(unsafe { FixedPool::block_size(a) }, 64);

        // Free `a` and verify volatile zero-on-free scrubbed its payload!
        unsafe { pool.free(a) };
        let scrubbed = unsafe { std::slice::from_raw_parts(a.add(8), 56) };
        assert!(scrubbed.iter().all(|&x| x == 0), "zero-on-free must scrub payload");

        unsafe { FixedPool::destroy(pool_ptr) };
    }

    #[test]
    fn tlsf_lock_free_remote_free_drains_and_coalesces() {
        let pool_ptr = FixedPool::create(16384).expect("create pool");
        let pool = unsafe { &*pool_ptr };
        let mut ptrs = Vec::new();
        for _ in 0..32 {
            let p = pool.alloc(128, 16, true);
            assert!(!p.is_null());
            ptrs.push(p as usize);
        }
        // Push all blocks through the lock-free Treiber `remote_free` path from another thread.
        let pool_addr = pool_ptr as usize;
        std::thread::spawn(move || {
            let pool = unsafe { &*(pool_addr as *const FixedPool) };
            for addr in ptrs {
                unsafe { pool.push_remote_free(addr as *mut u8) };
            }
        })
        .join()
        .unwrap();

        // Next stats/alloc drains and coalesces all remote frees.
        let (live, _, _, _) = pool.stats();
        assert_eq!(live, 0);
        let big = pool.alloc(8192, 128, true);
        assert!(!big.is_null());
        assert_eq!(big as usize % 128, 0);
        unsafe { pool.free(big) };
        unsafe { FixedPool::destroy(pool_ptr) };
    }

    #[test]
    fn tlsf_three_way_middle_block_coalescing() {
        // Allocate 3 blocks [A, B, C] spanning nearly the entire pool, free A
        // then C (leaving B sandwiched between two free neighbors), then free B,
        // and verify a single allocation of A + B + C succeeds cleanly!
        let mut backing = vec![0u8; 4096];
        let pool_ptr =
            unsafe { FixedPool::create_in_slab(backing.as_mut_ptr(), backing.len(), false, false) }
                .expect("create_in_slab");
        let pool = unsafe { &*pool_ptr };
        let (_, _, _, cap) = pool.stats();
        let part = ((cap - 256) / 3) & !(BLOCK_ALIGN - 1);
        assert!(part >= 256);

        let a = pool.alloc(part, 16, false);
        let b = pool.alloc(part, 16, false);
        let c = pool.alloc(part, 16, false);
        assert!(!a.is_null() && !b.is_null() && !c.is_null());

        unsafe {
            pool.free(a);
            pool.free(c);
            pool.free(b);
        }
        assert_eq!(pool.stats().0, 0);

        let whole = pool.alloc(part * 3, 16, true);
        assert!(
            !whole.is_null(),
            "freeing middle block B between free A and free C must 3-way coalesce into A+B+C"
        );
        unsafe { pool.free(whole) };
        assert_eq!(pool.stats().0, 0);
        unsafe { FixedPool::destroy(pool_ptr) };
    }
}
