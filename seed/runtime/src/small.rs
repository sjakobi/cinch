//! The small-object allocator: thread-owned pages of segregated size
//! classes, the backing store of every allocation of at most
//! [`MAX_SMALL`] bytes. [`crate::heap`] routes requests here and keeps
//! the accounting; this module only places and recycles memory.
//!
//! # Size classes and pages
//!
//! A request is rounded up to whole 8-byte words, so the [`CLASSES`]
//! classes are 8, 16, 24, ..., 512 bytes. A request for 16-byte
//! alignment is rounded to a multiple of 16 first, and every block of a
//! class whose size is a multiple of 16 is 16-aligned. A Cinch value
//! block (a header word plus whole payload words) therefore lands in the
//! class of exactly its own size. Larger requests and alignments above
//! 16 bytes go to the system allocator.
//!
//! Blocks live in pages of [`PAGE`] bytes, each aligned to its size, so
//! the page of a block is its address with the low bits cleared. A page
//! serves one class at a time. Its first [`PAGE_HEADER`] bytes hold the
//! class, the owning heap, a free list and a bump pointer; the rest is
//! blocks. A fresh page is carved by the bump pointer as blocks are
//! asked for, so its untouched tail never becomes resident.
//!
//! Pages come from one address range reserved, without access, on the
//! first allocation and committed [`COMMIT_CHUNK`] bytes at a time.
//! Whether a pointer belongs to this allocator is a test against that
//! range, so a request that fell back to the system allocator (the range
//! used up, or a thread already past its teardown) is freed back to the
//! system whatever its size. Pages are never returned to the operating
//! system: a page with no live block is cached by its heap (up to
//! [`CACHED_PAGES`]) or put in a shared pool, and reused for any class
//! by any thread.
//!
//! # Thread heaps
//!
//! Every thread allocates from its own [`Heap`]. Per class, the heap
//! keeps a list of the pages that have room; the head is the page the
//! fast path serves, popping its free list or bumping. A page with no
//! room left leaves the list, and comes back when one of its blocks is
//! freed. Frees by the owning thread push onto the page's free list:
//! neither path takes a lock or an atomic read-modify-write.
//!
//! # Frees from other threads
//!
//! Cinch blocks cross threads (a task's result moves to its joiner, and
//! a block shared across tasks dies on whichever thread drops it last).
//! A thread freeing blocks from another heap pushes one block or a short
//! chain onto the owner's remote list with one compare-and-swap. The list is
//! a stack with many pushers and one consumer that takes the whole list
//! at once, which is free of ABA. The owner drains it before taking a
//! new page, freeing each block as its own. A block's page cannot change
//! owner under a remote free: a page is recycled only once every block
//! in it has been freed and drained.
//!
//! A heap outlives its thread. At thread exit the heap drains what it
//! can, gives its empty pages to the pool, and is parked; the next thread
//! to start adopts a parked heap before making a new one, so there are
//! never more heaps than the peak number of live threads. Remote frees
//! keep arriving at a parked heap (a joiner freeing its task's result),
//! and a thread about to grow the range first collects them: it takes
//! the parked heap off the parked list, drains it as its temporary owner,
//! and pools the pages that emptied.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, UnsafeCell};
use std::ptr::null_mut;
#[cfg(not(target_os = "linux"))]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{
    AtomicPtr, AtomicU8, AtomicUsize,
    Ordering::{AcqRel, Acquire, Relaxed, Release},
};

/// The largest request served here; larger ones are the system's.
/// Sized at 512 bytes so 32-way persistent vector nodes (`KIND_ARRAY` of 32
/// words = 280 bytes) and small `ArrayList` buffers stay in the lock-free
/// thread-local slab pages.
pub(crate) const MAX_SMALL: usize = 512;
/// The size classes: every multiple of 8 up to [`MAX_SMALL`].
const CLASSES: usize = MAX_SMALL / 8;
/// Bytes per page, and the alignment of every page.
pub(crate) const PAGE: usize = 64 << 10;
/// Bytes at the start of a page reserved for its [`Page`] header: one
/// 128-byte cache line, and a multiple of 16 so 16-byte classes stay
/// aligned.
const PAGE_HEADER: usize = 128;
/// Bytes of the reserved range made accessible at a time.
const COMMIT_CHUNK: usize = 4 << 20;
/// The range sizes tried at reservation, largest first. The largest is
/// eight times the default heap cap; past the range, small requests fall
/// back to the system allocator.
///
/// A freestanding WebAssembly module reserves by growing linear memory,
/// and a host caps how far it will grow: Node refuses past about 1 GiB
/// (`memory.grow` answers -1), so a 64 GiB reservation fails outright and
/// the allocator has no range at all. The list therefore states what such
/// a host can actually give, and the last entry is small enough that any
/// conforming host grants it.
#[cfg(not(target_os = "unknown"))]
const RESERVATIONS: [usize; 3] = [64 << 30, 16 << 30, 4 << 30];
#[cfg(target_os = "unknown")]
const RESERVATIONS: [usize; 3] = [256 << 20, 64 << 20, 16 << 20];
/// Empty pages a heap keeps for itself before pooling the rest.
const CACHED_PAGES: usize = 8;
/// Maximum number of fresh pages claimed per visit to the shared pool.
const FRESH_PAGES: usize = 4;

const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;

const _: () = assert!(std::mem::size_of::<Page>() <= PAGE_HEADER);
const _: () = assert!(PAGE.is_power_of_two() && COMMIT_CHUNK.is_multiple_of(PAGE));

/// A free block: its first word links to the next free block.
struct Free {
    next: *mut Free,
}

/// Page list membership state, packed into one byte so `free_local` skips
/// `page_freed` on the active head page even when `used` reaches 0.
const STATE_HEAD: u8 = 0;
const STATE_LINKED: u8 = 1;
const STATE_FULL: u8 = 2;

/// A page header. Every field but `heap` and `size` belongs to the
/// owning heap's thread; another thread reads `heap` and `size` only for
/// a block it holds, which keeps the page from being recycled meanwhile.
#[repr(C)]
struct Page {
    /// Freed blocks, most recent first.
    free: *mut Free,
    /// The next block never handed out.
    bump: *mut u8,
    /// The end of the last whole block.
    end: *mut u8,
    /// Blocks handed out and not yet freed back to this page.
    used: u32,
    /// The block size of the class.
    size: u32,
    class: u8,
    /// One of `STATE_HEAD`, `STATE_LINKED`, or `STATE_FULL`.
    state: u8,
    /// The heap that owns the page.
    heap: AtomicPtr<Heap>,
    /// The class list links, or the cache link of an empty page.
    prev: *mut Page,
    next: *mut Page,
}

/// The page every empty class list points at: no free block and no bump
/// room, so the fast path falls through to [`Heap::refill`] without a
/// separate test. It is never written.
struct Sentinel(UnsafeCell<Page>);

// SAFETY: the sentinel is only ever read.
unsafe impl Sync for Sentinel {}

static EMPTY: Sentinel = Sentinel(UnsafeCell::new(Page {
    free: null_mut(),
    bump: null_mut(),
    end: null_mut(),
    used: 0,
    size: 0,
    class: 0,
    state: STATE_HEAD,
    heap: AtomicPtr::new(null_mut()),
    prev: null_mut(),
    next: null_mut(),
}));

#[inline(always)]
fn empty() -> *mut Page {
    EMPTY.0.get()
}

/// The page of a block this allocator owns.
#[inline(always)]
fn page_of(p: *const u8) -> *mut Page {
    let off = crate::sys::untag_addr(p as usize) & (PAGE - 1);
    p.wrapping_sub(off) as *mut Page
}

/// The remote-free list on a cache line of its own, so pushes from other
/// threads do not disturb the owner's fast path.
#[repr(align(128))]
struct Remote(AtomicPtr<Free>);

/// A private [next, end) range of accessible pages. Keep the reservation
/// within the current commit so a refill never faults on protected memory.
#[derive(Default)]
struct FreshPages(Cell<(usize, usize)>);

impl FreshPages {
    fn claim(&self, next: &mut usize, committed: usize) -> *mut Page {
        let start = *next;
        *next += (committed - start).min(FRESH_PAGES * PAGE);
        self.0.set((start + PAGE, *next));
        start as *mut Page
    }

    /// Only the heap owner advances this range. Its zero initialization
    /// represents an empty batch and no page header is touched in advance.
    fn take(&self) -> *mut Page {
        let (next, end) = self.0.get();
        if next == end {
            return null_mut();
        }
        self.0.set((next + PAGE, end));
        next as *mut Page
    }
}

/// One thread's allocator state ([module docs](self)). The `Cell` fields
/// belong to the thread that owns the heap: its current thread, or the
/// thread collecting it while it is parked. `remote` and `tally` are the
/// only fields other threads touch.
#[repr(C)]
pub(crate) struct Heap {
    /// Per class, the head of the list of pages with room ([`empty`] when
    /// there are none).
    pages: [Cell<*mut Page>; CLASSES],
    /// Empty pages kept for reuse, linked through `next`.
    cache: Cell<*mut Page>,
    cached: Cell<usize>,
    /// The next parked heap, while this one is parked ([`SHARED`]'s lock).
    parked_next: Cell<*mut Heap>,
    /// The next heap ever made, immutable once published in [`HEAPS`].
    all_next: *mut Heap,
    /// The accounting counters of the thread that owns the heap.
    pub(crate) tally: crate::heap::Tally,
    /// Blocks of this heap's pages freed by other threads.
    remote: Remote,
    /// Owned like pages. Zero initializes an unused allocation sampler.
    pub(crate) profile: Cell<crate::otel::Cursor>,
    /// After all fields addressed directly by generated code.
    unused: FreshPages,
    /// Whether the thread currently owning this heap has an active arena.
    /// Zeroed at creation; cleared on adopt so a recycled heap never carries
    /// a stale arena flag across threads.
    pub(crate) in_arena: Cell<bool>,
}

// SAFETY: the `Cell` fields are only touched by the heap's one owner at a
// time (module docs); ownership moves under the `SHARED` lock.
unsafe impl Sync for Heap {}

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(std::mem::offset_of!(Heap, pages) == 0);
    assert!(std::mem::offset_of!(Heap, tally) + std::mem::offset_of!(crate::heap::Tally, credit) == 544);
    assert!(std::mem::offset_of!(Page, free) == 0);
    assert!(std::mem::offset_of!(Page, bump) == 8);
    assert!(std::mem::offset_of!(Page, end) == 16);
    assert!(std::mem::offset_of!(Page, used) == 24);
};

/// The class of a `size`-byte request aligned to `align`, or `None` when
/// the system allocator serves it.
#[inline(always)]
pub(crate) fn class_of(size: usize, align: usize) -> Option<usize> {
    if (size > MAX_SMALL) | (align > 16) {
        return None;
    }
    // `size <= MAX_SMALL` (512) and `align <= 16` (power of two), so rounding
    // up to 16 never overflows or exceeds 512; for `align > 8 && size > 0` it
    // simply sets bit 0 of the 8-byte word class index.
    Some((size.saturating_sub(1) >> 3) | usize::from((align > 8) & (size > 0)))
}

/// Whether `p` is a block of this allocator.
#[inline(always)]
pub(crate) fn owns(p: *const u8) -> bool {
    // A block reaches another thread only through a synchronisation that
    // also publishes the range, so relaxed loads see it; before the range
    // exists both are 0 and nothing is owned.
    crate::sys::untag_addr(p as usize).wrapping_sub(HOT.range_base.load(Relaxed))
        < HOT.range_len.load(Relaxed)
}

/// The size of the class of `p`, a live block of this allocator.
///
/// # Safety
///
/// `p` is a live block this allocator handed out.
#[inline(always)]
pub(crate) unsafe fn block_size(p: *const u8) -> usize {
    unsafe { (*page_of(p)).size as usize }
}

/// The class of `p`, a live block of this allocator.
///
/// # Safety
///
/// As for [`block_size`].
#[inline(always)]
pub(crate) unsafe fn class_at(p: *const u8) -> usize {
    unsafe { (*page_of(p)).class as usize }
}

/// A release walk often frees a whole list built by another worker. Link
/// those dead blocks privately, then publish the chain in one operation.
/// The pending blocks still count as used on their pages, so the owner
/// cannot recycle a page before draining its chain, even if it parks.
#[derive(Default)]
pub(crate) struct RemoteBatch {
    owner: *mut Heap,
    head: *mut Free,
    tail: *mut Free,
    len: usize,
}

impl RemoteBatch {
    // At most 32 KiB of small blocks awaiting publication per walk.
    const LIMIT: usize = 64;

    /// `b` is exclusively ours to free and belongs to `owner`. Both
    /// remain valid until publication. Heaps outlive their threads.
    #[cold]
    #[inline(never)]
    unsafe fn add(&mut self, owner: *mut Heap, b: *mut Free) {
        if self.owner != owner || self.len == Self::LIMIT {
            self.flush();
            self.owner = owner;
            // push_remote writes the tail's link on each CAS attempt.
            self.tail = b;
        } else {
            unsafe { (*b).next = self.head };
        }
        self.head = b;
        self.len += 1;
    }

    fn flush(&mut self) {
        if !self.head.is_null() {
            unsafe { (*self.owner).push_remote(self.head, self.tail) };
            self.head = null_mut();
            self.owner = null_mut();
            self.tail = null_mut();
            self.len = 0;
        }
    }
}

impl Drop for RemoteBatch {
    fn drop(&mut self) {
        self.flush();
    }
}

/// Free `p`, a live block of this allocator. `local` is the calling
/// thread's heap ([`local`]), when it has one.
///
/// # Safety
///
/// `p` is a live block this allocator handed out, not used again.
#[inline(always)]
pub(crate) unsafe fn free(p: *mut u8, local: Option<&Heap>) {
    unsafe { free_in_batch(p, local, None) }
}

/// Snapshot the small-allocator address range for loop-invariant checks inside
/// `release_graph`. `range_base` is immutable once set and `range_len` only
/// grows, so a hit proves ownership; a miss falls back to `small::owns`.
#[inline(always)]
pub(crate) fn range_snapshot() -> (usize, usize) {
    (HOT.range_base.load(Relaxed), HOT.range_len.load(Relaxed))
}

/// Free `base` on its already-verified small-allocator page, returning the
/// block's class size in bytes for batched accounting at walk completion.
///
/// # Safety
///
/// `base` is a live block owned by this allocator, not used again.
#[inline(always)]
pub(crate) unsafe fn free_small_counted(
    base: *mut u8,
    local_ptr: *const Heap,
    batch: &mut RemoteBatch,
) -> usize {
    let page = page_of(base);
    let size = unsafe { (*page).size as usize };
    let owner = unsafe { (*page).heap.load(Relaxed) };
    if std::ptr::eq(local_ptr, owner) {
        unsafe { (*owner).free_local(page, base.cast()) };
    } else {
        unsafe { batch.add(owner, base.cast()) };
    }
    size
}

/// Like [`free`], but a graph release can collect remote frees until
/// the walk ends. Local blocks always go straight to their own page.
///
/// # Safety
///
/// As for [`free`].
#[inline(always)]
pub(crate) unsafe fn free_in_batch(p: *mut u8, local: Option<&Heap>, batch: Option<&mut RemoteBatch>) {
    let page = page_of(p);
    let owner = unsafe { (*page).heap.load(Relaxed) };
    // Every live page has a non-null `owner`, so one pointer compare handles
    // both `None` and cross-thread ownership.
    let local_ptr = local.map_or(std::ptr::null(), |h| h as *const Heap);
    if std::ptr::eq(local_ptr, owner) {
        unsafe { (*owner).free_local(page, p.cast()) }
    } else if let Some(batch) = batch {
        unsafe { batch.add(owner, p.cast()) }
    } else {
        unsafe { (*owner).push_remote(p.cast(), p.cast()) }
    }
}

impl Heap {
    /// A block of class `class`, or null when no page can be had (the
    /// caller falls back to the system allocator).
    ///
    /// # Safety
    ///
    /// The calling thread owns the heap; `class < CLASSES`.
    #[inline(always)]
    pub(crate) unsafe fn alloc(&self, class: usize) -> *mut u8 {
        debug_assert!(class < CLASSES);
        let page = unsafe { self.pages.get_unchecked(class) }.get();
        unsafe {
            let b = (*page).free;
            if !b.is_null() {
                (*page).free = (*b).next;
                (*page).used += 1;
                return b.cast();
            }
            let b = (*page).bump;
            if b < (*page).end {
                (*page).bump = b.add((class + 1) << 3);
                (*page).used += 1;
                return b;
            }
            self.refill(class)
        }
    }

    /// The slow path of [`Heap::alloc`]: the head page of `class` has no
    /// room. Retire it from the list and serve the next page with room,
    /// then the blocks other threads freed, then a new page.
    #[cold]
    #[inline(never)]
    unsafe fn refill(&self, class: usize) -> *mut u8 {
        let cell = &self.pages[class];
        let head = cell.get();
        if head != empty() {
            unsafe {
                self.unlink(class, head);
                (*head).state = STATE_FULL;
            }
        }
        // Every page behind the head entered the list through a free, so
        // it has a free block.
        if cell.get() == empty() {
            unsafe { self.drain() };
        }
        if cell.get() == empty() {
            let page = self.take_page();
            if page.is_null() {
                return null_mut();
            }
            unsafe { self.format(page, class) };
            cell.set(page);
        }
        unsafe { self.alloc(class) }
    }

    /// Make the empty `page` a page of `class` owned by this heap.
    unsafe fn format(&self, page: *mut Page, class: usize) {
        let size = (class + 1) * 8;
        let data = unsafe { page.cast::<u8>().add(PAGE_HEADER) };
        let blocks = (PAGE - PAGE_HEADER) / size;
        unsafe {
            page.write(Page {
                free: null_mut(),
                bump: data,
                end: data.add(blocks * size),
                used: 0,
                size: size as u32,
                class: class as u8,
                state: STATE_HEAD,
                heap: AtomicPtr::new(self as *const Heap as *mut Heap),
                prev: null_mut(),
                next: null_mut(),
            });
        }
    }

    /// Free `b` into `page`, one of this heap's pages.
    #[inline(always)]
    unsafe fn free_local(&self, page: *mut Page, b: *mut Free) {
        unsafe {
            (*b).next = (*page).free;
            (*page).free = b;
            let used = (*page).used - 1;
            (*page).used = used;
            let state = (*page).state;
            if state != STATE_HEAD && (used == 0 || state == STATE_FULL) {
                self.page_freed(page);
            }
        }
    }

    /// A free just gave room to a full page, or emptied a non-head page: put
    /// the first back on its class list, and recycle the second.
    #[cold]
    #[inline(never)]
    unsafe fn page_freed(&self, page: *mut Page) {
        let class = unsafe { (*page).class } as usize;
        unsafe {
            if (*page).state == STATE_FULL {
                self.link_second(class, page);
            }
            if (*page).used == 0 && (*page).state != STATE_HEAD {
                debug_assert_ne!(self.pages[class].get(), page);
                self.unlink(class, page);
                self.retire(page);
            }
        }
    }

    /// Insert `page` behind the head of its class list, so the page being
    /// allocated from stays current, or make it the head of an empty list.
    unsafe fn link_second(&self, class: usize, page: *mut Page) {
        let head = self.pages[class].get();
        unsafe {
            if head == empty() {
                (*page).prev = null_mut();
                (*page).next = null_mut();
                (*page).state = STATE_HEAD;
                self.pages[class].set(page);
            } else {
                let next = (*head).next;
                (*page).prev = head;
                (*page).next = next;
                (*page).state = STATE_LINKED;
                if !next.is_null() {
                    (*next).prev = page;
                }
                (*head).next = page;
            }
        }
    }

    /// Take `page` off its class list.
    unsafe fn unlink(&self, class: usize, page: *mut Page) {
        unsafe {
            let (prev, next) = ((*page).prev, (*page).next);
            if !next.is_null() {
                (*next).prev = prev;
            }
            if prev.is_null() {
                if next.is_null() {
                    self.pages[class].set(empty());
                } else {
                    (*next).state = STATE_HEAD;
                    self.pages[class].set(next);
                }
            } else {
                (*prev).next = next;
            }
            (*page).prev = null_mut();
            (*page).next = null_mut();
        }
    }

    /// Keep the empty `page` for this heap, or pool it once the cache is
    /// full.
    #[cold]
    #[inline(never)]
    unsafe fn retire(&self, page: *mut Page) {
        if self.cached.get() < CACHED_PAGES {
            unsafe { (*page).next = self.cache.get() };
            self.cache.set(page);
            self.cached.set(self.cached.get() + 1);
        } else {
            SHARED.with(|s| unsafe { s.pool_push(page) });
        }
    }

    /// An empty page: from this heap's cache or batch, the shared pool, a parked
    /// heap's remote frees, or the fresh range, in that order. Null when
    /// none is left.
    #[cold]
    #[inline(never)]
    fn take_page(&self) -> *mut Page {
        let page = self.cache.get();
        if !page.is_null() {
            self.cache.set(unsafe { (*page).next });
            self.cached.set(self.cached.get() - 1);
            return page;
        }
        let unused = self.unused.take();
        if !unused.is_null() {
            return unused;
        }
        // Before growing the range, recycle what other threads freed into
        // parked heaps. A few collections at most: a heap whose frees
        // keep arriving must not hold the caller up.
        let mut collections = 0;
        loop {
            let collect = collections < 3;
            collections += 1;
            let (page, parked) = SHARED.with(|s| {
                if !s.pool.is_null() {
                    return (s.pool_pop(), None);
                }
                match collect.then(|| unsafe { s.unpark_pending() }).flatten() {
                    Some(h) => (null_mut(), Some(h)),
                    None => (s.fresh(&self.unused), None),
                }
            });
            let Some(parked) = parked else {
                return page;
            };
            unsafe {
                (*parked).tidy();
                SHARED.with(|s| s.park(parked));
            }
        }
    }

    /// Free every block other threads pushed onto the remote list.
    #[cold]
    #[inline(never)]
    unsafe fn drain(&self) {
        let mut b = self.remote.0.swap(null_mut(), Acquire);
        while !b.is_null() {
            unsafe {
                let next = (*b).next;
                self.free_local(page_of(b.cast()), b);
                b = next;
            }
        }
    }

    /// Publish an exclusively held, nonempty chain of this heap's blocks.
    /// Only the tail link changes on retry. On success the owner can
    /// drain and reuse every block immediately.
    #[cold]
    #[inline(never)]
    unsafe fn push_remote(&self, first: *mut Free, tail: *mut Free) {
        let mut head = self.remote.0.load(Relaxed);
        loop {
            unsafe { (*tail).next = head };
            match self.remote.0.compare_exchange_weak(head, first, Release, Relaxed) {
                Ok(_) => return,
                Err(h) => head = h,
            }
        }
    }

    /// Drain the remote list and pool every empty page, the cache
    /// included: the heap is about to be parked, or is parked and being
    /// collected, so nothing will allocate from it soon.
    unsafe fn tidy(&self) {
        unsafe { self.drain() };
        let mut pooled: *mut Page = null_mut();
        for class in 0..CLASSES {
            let head = self.pages[class].get();
            if head != empty() && unsafe { (*head).used } == 0 {
                unsafe {
                    self.unlink(class, head);
                    (*head).next = pooled;
                }
                pooled = head;
            }
        }
        let mut page = self.cache.replace(null_mut());
        self.cached.set(0);
        while !page.is_null() {
            unsafe {
                let next = (*page).next;
                (*page).next = pooled;
                pooled = page;
                page = next;
            }
        }
        // A short-lived worker must not strand the rest of its batch.
        loop {
            let page = self.unused.take();
            if page.is_null() {
                break;
            }
            unsafe { (*page).next = pooled };
            pooled = page;
        }
        if !pooled.is_null() {
            SHARED.with(|s| {
                while !pooled.is_null() {
                    unsafe {
                        let next = (*pooled).next;
                        s.pool_push(pooled);
                        pooled = next;
                    }
                }
            });
        }
    }
}

/// The calling thread's heap: null before its first allocation, then the
/// heap, or one of the markers below.
const STARTING: usize = 1;
const GONE: usize = 2;

thread_local! {
    static CURRENT: Cell<*mut Heap> = const { Cell::new(null_mut()) };
    static TEARDOWN: Teardown = const { Teardown };
}

/// Parks the thread's heap when the thread exits.
struct Teardown;

impl Drop for Teardown {
    fn drop(&mut self) {
        tls_fast_heap_set(null_mut());
        let h = CURRENT.with(|c| c.replace(GONE as *mut Heap));
        if HOT.sole_thread.load(Relaxed) == crate::sys::thread_word() {
            // A later thread may be given this thread's word.
            HOT.sole_thread.store(SOLE_RETIRED, Release);
            disable_fast_sole();
        }
        if h as usize > GONE {
            unsafe {
                crate::heap::release_credit(&(*h).tally);
                (*h).tidy();
                SHARED.with(|s| s.park(h));
            }
        }
    }
}

/// Read-mostly hot globals grouped on their own cache line, isolated from
/// writable statics (`HEAPS`, `SHARED`) so `local()` and `owns()` read one
/// clean cache line with zero false sharing.
///
/// On Linux all threads access the heap through TLS directly. Elsewhere
/// the program's thread ([`crate::platform::cinch_run_main`] claims it
/// with [`claim_sole`]) finds its heap through `sole_thread` and
/// `sole_heap`: a compare of its thread register
/// ([`crate::sys::thread_word`]) with a global word, instead of a
/// thread-local lookup, which on Darwin is a call through the variable's
/// descriptor on every allocation and free. Every other thread, and this
/// one once it tears down, uses [`CURRENT`]. `sole_thread` holds the
/// owner's word or a marker no thread word equals; only the owner can
/// match it, and the owner wrote `sole_heap` before it. The slot is
/// claimed once and never handed on.
#[repr(C, align(128))]
struct HotGlobals {
    sole_thread: AtomicUsize,
    sole_heap: AtomicPtr<Heap>,
    range_base: AtomicUsize,
    range_len: AtomicUsize,
}

static HOT: HotGlobals = HotGlobals {
    sole_thread: AtomicUsize::new(SOLE_UNCLAIMED),
    sole_heap: AtomicPtr::new(null_mut()),
    range_base: AtomicUsize::new(0),
    range_len: AtomicUsize::new(0),
};
const SOLE_UNCLAIMED: usize = 0;
const SOLE_CLAIMING: usize = 2;
const SOLE_RETIRED: usize = 4;

/// Count of OS threads that have initialized a thread-local [`Heap`].
/// Any count above 1 proves multiple OS threads have entered the allocator,
/// even if a foreign C thread allocated before [`claim_sole`] ran.
static STARTED_THREADS: AtomicUsize = AtomicUsize::new(0);

/// Sticky flag (`0` = allowed, `1` = permanently disabled) set once a second
/// thread is about to spawn, starts, or enters a `foreign export` bridge, so
/// [`CINCH_FAST_SOLE_HEAP_V2`] can never be enabled or re-enabled in a
/// multi-threaded or foreign-callback process.
#[unsafe(no_mangle)]
pub static CINCH_FAST_SOLE_DISABLED: AtomicU8 = AtomicU8::new(0);

/// Exported sole-thread heap pointer for legacy Stage 0 / N-1 seed generated
/// code (`@cinch.typed.alloc.ctor.{8,16,24}`). Non-null ONLY while the process
/// is single-threaded in `BATCHED` mode with no active arena, allocation hooks,
/// explicit heap limit, leak check, RC debug, or alloc stats.
#[unsafe(no_mangle)]
pub static CINCH_FAST_SOLE_HEAP_V2: AtomicPtr<Heap> = AtomicPtr::new(null_mut());

/// Global fast-path gate (`1` = allowed, `0` = slow path) read by generated
/// `@cinch.typed.alloc.*` helpers alongside per-thread `CINCH_TLS_FAST_HEAP`.
/// Stays `1` across multi-threaded `parMap` execution on all cores; drops to
/// `0` whenever `SLOW_ALLOC_HOOKS != 0`, `MODE != BATCHED`, or diagnostic modes
/// (`CINCH_ALLOC_STATS`, `CINCH_LEAK_CHECK`, `CINCH_RC_DEBUG`, explicit
/// `CINCH_HEAP_LIMIT`) are active.
#[unsafe(no_mangle)]
pub static CINCH_FAST_ALLOC_ENABLED: AtomicU8 = AtomicU8::new(0);

#[cfg(any(
    all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
    all(target_os = "macos", any(target_arch = "aarch64", target_arch = "x86_64"))
))]
const HAS_TLS_FAST_HEAP: bool = true;

#[cfg(not(any(
    all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
    all(target_os = "macos", any(target_arch = "aarch64", target_arch = "x86_64"))
)))]
const HAS_TLS_FAST_HEAP: bool = false;

#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
core::arch::global_asm!(
    ".section .tbss,\"awT\",@nobits",
    ".globl CINCH_TLS_FAST_HEAP",
    ".p2align 3",
    ".type CINCH_TLS_FAST_HEAP, @object",
    ".size CINCH_TLS_FAST_HEAP, 8",
    "CINCH_TLS_FAST_HEAP:",
    ".zero 8",
    ".previous",
);

#[cfg(all(target_os = "macos", any(target_arch = "aarch64", target_arch = "x86_64")))]
core::arch::global_asm!(
    ".tbss _CINCH_TLS_FAST_HEAP$tlv$init, 8, 3",
    ".section __DATA,__thread_vars,thread_local_variables",
    ".globl _CINCH_TLS_FAST_HEAP",
    "_CINCH_TLS_FAST_HEAP:",
    ".quad __tlv_bootstrap",
    ".quad 0",
    ".quad _CINCH_TLS_FAST_HEAP$tlv$init",
    ".section __TEXT,__text,regular,pure_instructions",
);

/// Write the calling thread's `CINCH_TLS_FAST_HEAP` slot (pointing at this
/// thread's [`Heap`], or null while in an arena or tearing down).
#[inline(always)]
pub(crate) fn tls_fast_heap_set(p: *mut Heap) {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    unsafe {
        core::arch::asm!(
            "mov {off}, qword ptr [rip + CINCH_TLS_FAST_HEAP@GOTTPOFF]",
            "mov qword ptr fs:[{off}], {val}",
            off = out(reg) _,
            val = in(reg) p,
            options(nostack, preserves_flags),
        );
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    unsafe {
        core::arch::asm!(
            "adrp {off}, :gottprel:CINCH_TLS_FAST_HEAP",
            "ldr {off}, [{off}, :gottprel_lo12:CINCH_TLS_FAST_HEAP]",
            "mrs {tp}, tpidr_el0",
            "str {val}, [{tp}, {off}]",
            off = out(reg) _,
            tp = out(reg) _,
            val = in(reg) p,
            options(nostack, preserves_flags),
        );
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    unsafe {
        let slot: *mut *mut Heap;
        core::arch::asm!(
            "adrp x0, _CINCH_TLS_FAST_HEAP@TLVPPAGE",
            "ldr x0, [x0, _CINCH_TLS_FAST_HEAP@TLVPPAGEOFF]",
            "ldr x8, [x0]",
            "blr x8",
            out("x0") slot,
            clobber_abi("C"),
        );
        slot.write(p);
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    unsafe {
        let slot: *mut *mut Heap;
        core::arch::asm!(
            "mov rax, qword ptr [rip + _CINCH_TLS_FAST_HEAP@TLVP]",
            "call qword ptr [rax]",
            out("rax") slot,
            clobber_abi("C"),
        );
        slot.write(p);
    }
    #[cfg(not(any(
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
        all(target_os = "macos", any(target_arch = "aarch64", target_arch = "x86_64"))
    )))]
    {
        let _ = p;
    }
}

/// Read the calling thread's `CINCH_TLS_FAST_HEAP` slot (for unit tests).
#[cfg(test)]
#[inline(always)]
pub(crate) fn tls_fast_heap_get() -> *mut Heap {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    unsafe {
        let out: *mut Heap;
        core::arch::asm!(
            "mov {off}, qword ptr [rip + CINCH_TLS_FAST_HEAP@GOTTPOFF]",
            "mov {out}, qword ptr fs:[{off}]",
            off = out(reg) _,
            out = out(reg) out,
            options(readonly, nostack, preserves_flags),
        );
        return out;
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    unsafe {
        let out: *mut Heap;
        core::arch::asm!(
            "adrp {off}, :gottprel:CINCH_TLS_FAST_HEAP",
            "ldr {off}, [{off}, :gottprel_lo12:CINCH_TLS_FAST_HEAP]",
            "mrs {tp}, tpidr_el0",
            "ldr {out}, [{tp}, {off}]",
            off = out(reg) _,
            tp = out(reg) _,
            out = out(reg) out,
            options(readonly, nostack, preserves_flags),
        );
        return out;
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    unsafe {
        let slot: *mut *mut Heap;
        core::arch::asm!(
            "adrp x0, _CINCH_TLS_FAST_HEAP@TLVPPAGE",
            "ldr x0, [x0, _CINCH_TLS_FAST_HEAP@TLVPPAGEOFF]",
            "ldr x8, [x0]",
            "blr x8",
            out("x0") slot,
            clobber_abi("C"),
        );
        return slot.read();
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    unsafe {
        let slot: *mut *mut Heap;
        core::arch::asm!(
            "mov rax, qword ptr [rip + _CINCH_TLS_FAST_HEAP@TLVP]",
            "call qword ptr [rax]",
            out("rax") slot,
            clobber_abi("C"),
        );
        return slot.read();
    }
    #[cfg(not(any(
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
        all(target_os = "macos", any(target_arch = "aarch64", target_arch = "x86_64"))
    )))]
    {
        null_mut()
    }
}

/// Permanently disable [`CINCH_FAST_SOLE_HEAP_V2`] before spawning any
/// second thread or entering generated code from a foreign OS thread.
pub(crate) fn disable_fast_sole() {
    CINCH_FAST_SOLE_DISABLED.store(1, Release);
    CINCH_FAST_SOLE_HEAP_V2.store(null_mut(), Release);
}

/// Foreign / C-ABI entry point to permanently disable the single-thread
/// inline allocation fast path ([`CINCH_FAST_SOLE_HEAP_V2`]).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_enter_multithreaded() {
    disable_fast_sole();
}

/// Synchronize [`CINCH_FAST_SOLE_HEAP_V2`] and [`CINCH_FAST_ALLOC_ENABLED`]
/// with the current sole-thread and slow-hook state.
pub(crate) fn sync_fast_sole_heap() {
    let tls_ok = HAS_TLS_FAST_HEAP && crate::heap::tls_inline_alloc_allowed();
    CINCH_FAST_ALLOC_ENABLED.store(u8::from(tls_ok), Release);
    let st = HOT.sole_thread.load(Acquire);
    if CINCH_FAST_SOLE_DISABLED.load(Acquire) == 0
        && STARTED_THREADS.load(Acquire) <= 1
        && st != SOLE_UNCLAIMED
        && st != SOLE_CLAIMING
        && st != SOLE_RETIRED
        && !crate::allocator::has_active_scoped_heaps()
        && crate::heap::inline_alloc_allowed()
    {
        CINCH_FAST_SOLE_HEAP_V2.store(HOT.sole_heap.load(Relaxed), Release);
    } else {
        CINCH_FAST_SOLE_HEAP_V2.store(null_mut(), Release);
    }
}

/// Give the calling thread the sole heap's fast path, if no thread has
/// had it.
pub(crate) fn claim_sole() {
    // Generated code still uses CINCH_FAST_SOLE_HEAP_V2 on Linux,
    // independently of the direct TLS lookup in local().
    let word = crate::sys::thread_word();
    if word == crate::sys::NO_THREAD_WORD {
        return;
    }
    let Some(h) = local() else {
        return;
    };
    if HOT
        .sole_thread
        .compare_exchange(SOLE_UNCLAIMED, SOLE_CLAIMING, AcqRel, Relaxed)
        .is_ok()
    {
        HOT.sole_heap.store(h as *const Heap as *mut Heap, Release);
        HOT.sole_thread.store(word, Release);
        if STARTED_THREADS.load(Acquire) > 1 || CINCH_FAST_SOLE_DISABLED.load(Acquire) != 0 {
            disable_fast_sole();
        } else {
            sync_fast_sole_heap();
        }
    }
}

/// The calling thread's heap, made or adopted on its first call. `None`
/// while the heap is being made (an allocation the setup itself makes)
/// and once the thread is past its teardown: those requests go to the
/// system allocator.
#[inline(always)]
pub(crate) fn local() -> Option<&'static Heap> {
    // On Linux the linker can relax this TLS access to a direct load.
    // All workers get the same fast path, including a thief executing
    // a range of allocation-heavy jobs.
    if !cfg!(target_os = "linux") && crate::sys::thread_word() == HOT.sole_thread.load(Relaxed) {
        return Some(unsafe { &*HOT.sole_heap.load(Relaxed) });
    }
    local_current()
}

/// Keep TLS out of the sole-thread fast path on targets using it.
#[cfg_attr(not(target_os = "linux"), cold)]
#[cfg_attr(not(target_os = "linux"), inline(never))]
#[cfg_attr(target_os = "linux", inline(always))]
fn local_current() -> Option<&'static Heap> {
    let h = CURRENT.with(Cell::get);
    if h as usize > GONE {
        return Some(unsafe { &*h });
    }
    if h.is_null() {
        return start();
    }
    None
}

#[cold]
fn start() -> Option<&'static Heap> {
    // Defense in depth: if any other thread has already initialized a heap or
    // claimed sole ownership, the process is multi-threaded, so permanently
    // disable the single-threaded inline alloc fast path.
    let prior_threads = STARTED_THREADS.fetch_add(1, AcqRel);
    let st = HOT.sole_thread.load(Acquire);
    if prior_threads >= 1
        || (st != SOLE_UNCLAIMED
            && st != SOLE_CLAIMING
            && st != SOLE_RETIRED
            && st != crate::sys::thread_word())
    {
        disable_fast_sole();
    }
    CURRENT.with(|c| c.set(STARTING as *mut Heap));
    // Register the teardown first: registering may allocate, and those
    // allocations see STARTING. A thread already tearing down cannot
    // register one, and allocates from the system from then on.
    if TEARDOWN.try_with(|_| ()).is_err() {
        CURRENT.with(|c| c.set(GONE as *mut Heap));
        return None;
    }
    let mut h = SHARED.with(|s| s.adopt());
    if h.is_null() {
        h = create();
    }
    CURRENT.with(|c| c.set(if h.is_null() { GONE as *mut Heap } else { h }));
    if !h.is_null() {
        tls_fast_heap_set(h);
        sync_fast_sole_heap();
        Some(unsafe { &*h })
    } else {
        None
    }
}

/// A new heap, registered in [`HEAPS`]; null when the system refuses it.
fn create() -> *mut Heap {
    let layout = Layout::new::<Heap>();
    // Zeroed memory is a valid heap: null pointers, zero counts and
    // counters. Heap metadata is not counted in the live heap.
    let h = unsafe { System.alloc_zeroed(layout) }.cast::<Heap>();
    if h.is_null() {
        return h;
    }
    for cell in unsafe { &(*h).pages } {
        cell.set(empty());
    }
    let mut head = HEAPS.load(Relaxed);
    loop {
        unsafe { (*h).all_next = head };
        match HEAPS.compare_exchange_weak(head, h, Release, Relaxed) {
            Ok(_) => return h,
            Err(now) => head = now,
        }
    }
}

/// Every heap ever made, parked ones included, newest first.
pub(crate) fn heaps() -> impl Iterator<Item = &'static Heap> {
    let mut h = HEAPS.load(Acquire);
    std::iter::from_fn(move || {
        let cur = unsafe { h.as_ref() }?;
        h = cur.all_next;
        Some(cur)
    })
}

static HEAPS: AtomicPtr<Heap> = AtomicPtr::new(null_mut());

/// The state threads share: the reserved range, the page pool and the
/// parked heaps. Every use is short and allocation-free.
struct Shared {
    /// The range, once reserved: `[base, limit)`, carved up to `next`,
    /// accessible up to `committed`.
    base: usize,
    limit: usize,
    next: usize,
    committed: usize,
    /// Whether the reservation was attempted (it may have failed).
    reserved: bool,
    /// Empty pages, linked through `next`.
    pool: *mut Page,
    /// Parked heaps, linked through `parked_next`.
    parked: *mut Heap,
}

// SAFETY: the raw pointers name pages and heaps that any thread may use
// once it holds the lock.
unsafe impl Send for Shared {}

static SHARED: Locked<Shared> = Locked::new(Shared {
    base: 0,
    limit: 0,
    next: 0,
    committed: 0,
    reserved: false,
    pool: null_mut(),
    parked: null_mut(),
});

impl Shared {
    unsafe fn pool_push(&mut self, page: *mut Page) {
        unsafe { (*page).next = self.pool };
        self.pool = page;
    }

    fn pool_pop(&mut self) -> *mut Page {
        let page = self.pool;
        self.pool = unsafe { (*page).next };
        page
    }

    fn park(&mut self, h: *mut Heap) {
        unsafe { (*h).parked_next.set(self.parked) };
        self.parked = h;
    }

    /// A parked heap for a starting thread, or null.
    fn adopt(&mut self) -> *mut Heap {
        let h = self.parked;
        if !h.is_null() {
            self.parked = unsafe { (*h).parked_next.get() };
            unsafe { (*h).in_arena.set(false) };
        }
        h
    }

    /// Unpark a heap with remote frees waiting, for the caller to collect
    /// and park again.
    unsafe fn unpark_pending(&mut self) -> Option<*mut Heap> {
        let mut link: *mut *mut Heap = &mut self.parked;
        unsafe {
            while !(*link).is_null() {
                let h = *link;
                if !(*h).remote.0.load(Relaxed).is_null() {
                    *link = (*h).parked_next.get();
                    return Some(h);
                }
                link = (*h).parked_next.as_ptr();
            }
        }
        None
    }

    /// A page from the unused part of the range, reserving the range on
    /// first use and committing it a chunk at a time. Null when the range
    /// is used up or cannot be had.
    fn fresh(&mut self, unused: &FreshPages) -> *mut Page {
        if !self.reserved {
            self.reserved = true;
            self.reserve();
        }
        if self.limit - self.next < PAGE {
            return null_mut();
        }
        if self.next == self.committed {
            let chunk = COMMIT_CHUNK.min(self.limit - self.committed);
            if crate::sys::mprotect(self.committed as i64, chunk, PROT_READ | PROT_WRITE).0 != 0 {
                return null_mut();
            }
            self.committed += chunk;
        }
        unused.claim(&mut self.next, self.committed)
    }

    fn reserve(&mut self) {
        for size in RESERVATIONS {
            let (addr, _) = crate::sys::mmap_reserve(size + PAGE);
            if addr == -1 {
                continue;
            }
            let base = (addr as usize + PAGE - 1) & !(PAGE - 1);
            self.base = base;
            self.limit = base + size;
            self.next = base;
            self.committed = base;
            HOT.range_base.store(crate::sys::untag_addr(base), Release);
            HOT.range_len.store(size, Release);
            return;
        }
    }
}

/// Only the shared page pool needs this lock. The Linux standard library
/// uses an inline futex mutex, so a waiter can park without allocating or
/// repeatedly yielding when a page commit stalls. Other targets can use
/// allocating mutex implementations and must keep the spin lock below.
#[cfg(target_os = "linux")]
struct Locked<T>(std::sync::Mutex<T>);

#[cfg(target_os = "linux")]
impl<T> Locked<T> {
    const fn new(value: T) -> Self {
        Self(std::sync::Mutex::new(value))
    }

    fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = self.0.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut *guard)
    }
}

/// A spin lock: the allocator cannot use a lock that might allocate, and
/// every critical section here is a few pointer moves (or, rarely, one
/// `mmap`/`mprotect`).
#[cfg(not(target_os = "linux"))]
struct Locked<T> {
    held: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: the value is only reached through `with`, under the lock.
#[cfg(not(target_os = "linux"))]
unsafe impl<T: Send> Sync for Locked<T> {}

#[cfg(not(target_os = "linux"))]
impl<T> Locked<T> {
    const fn new(value: T) -> Self {
        Locked { held: AtomicBool::new(false), value: UnsafeCell::new(value) }
    }

    /// Run `f` on the value under the lock. `f` must not panic or take
    /// the lock again.
    fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut spins = 0u32;
        while self.held.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
            spins += 1;
            if spins < 100 {
                std::hint::spin_loop();
            } else {
                std::thread::yield_now();
            }
        }
        let r = f(unsafe { &mut *self.value.get() });
        self.held.store(false, Release);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Allocate from the calling thread's heap, as the global allocator
    /// does for a small request.
    fn take(size: usize) -> *mut u8 {
        let class = class_of(size, 8).expect("small size");
        let p = unsafe { local().expect("thread heap").alloc(class) };
        assert!(!p.is_null() && owns(p), "a small block from the range");
        p
    }

    fn give(p: *mut u8) {
        unsafe { free(p, local()) }
    }

    #[test]
    fn fresh_page_batches_are_disjoint_and_stop_at_the_commit_boundary() {
        // Model the last full batch and one short batch with page offsets.
        // No memory at these addresses is read or written.
        let a = FreshPages::default();
        let b = FreshPages::default();
        let mut next = PAGE;
        let committed = (1 + FRESH_PAGES + 2) * PAGE;
        assert!(a.take().is_null());
        assert_eq!(a.claim(&mut next, committed) as usize, PAGE);
        assert_eq!(b.claim(&mut next, committed) as usize, (1 + FRESH_PAGES) * PAGE);
        assert_eq!(next, committed);
        assert_eq!(b.take() as usize, committed - PAGE);
        assert!(b.take().is_null());
        for i in 2..=FRESH_PAGES {
            assert_eq!(a.take() as usize, i * PAGE);
        }
        assert!(a.take().is_null());
    }

    #[test]
    fn classes_round_to_words_and_large_requests_fall_through() {
        assert_eq!(class_of(1, 8), Some(0));
        assert_eq!(class_of(8, 8), Some(0));
        assert_eq!(class_of(24, 8), Some(2));
        assert_eq!(class_of(24, 16), Some(3));
        assert_eq!(class_of(256, 8), Some(31));
        assert_eq!(class_of(280, 8), Some(34));
        assert_eq!(class_of(512, 8), Some(CLASSES - 1));
        assert_eq!(class_of(513, 8), None);
        assert_eq!(class_of(16, 32), None);
        // Exhaustively verify branchless `class_of` against the reference formula.
        for align in [1usize, 2, 4, 8, 16, 32, 64] {
            for size in 0..=560 {
                let want = if align > 16 {
                    None
                } else {
                    let rounded = if align > 8 { (size + 15) & !15 } else { size };
                    if rounded > MAX_SMALL {
                        None
                    } else {
                        Some(rounded.max(1).div_ceil(8) - 1)
                    }
                };
                assert_eq!(class_of(size, align), want, "size={size} align={align}");
            }
        }
    }

    #[test]
    fn blocks_are_distinct_aligned_and_sized_by_class() {
        for size in (8..=MAX_SMALL).step_by(8) {
            let blocks: Vec<*mut u8> = (0..300).map(|_| take(size)).collect();
            for (i, &p) in blocks.iter().enumerate() {
                assert_eq!(p as usize % 8, 0);
                assert_eq!(unsafe { block_size(p) }, size);
                unsafe { p.write_bytes(i as u8, size) };
            }
            for (i, &p) in blocks.iter().enumerate() {
                let bytes = unsafe { std::slice::from_raw_parts(p, size) };
                assert!(bytes.iter().all(|&b| b == i as u8), "block {i} of class {size} overlapped");
            }
            blocks.into_iter().for_each(give);
        }
        let p = unsafe { local().unwrap().alloc(class_of(48, 16).unwrap()) };
        assert_eq!(p as usize % 16, 0);
        give(p);
    }

    #[test]
    fn a_freed_block_is_reused_by_the_next_request() {
        let a = take(40);
        give(a);
        let b = take(40);
        assert_eq!(a, b);
        give(b);
    }

    #[test]
    fn blocks_freed_on_another_thread_return_to_the_owner() {
        // Every other block of many pages is freed elsewhere, so no page
        // empties into the shared pool: the owner reuses them all once its
        // current page's untouched tail is used up.
        let n = 20_000;
        let blocks: Vec<usize> = (0..n).map(|_| take(72) as usize).collect();
        let (kept, freed): (Vec<_>, Vec<_>) = blocks.chunks(2).map(|c| (c[0], c[1])).unzip();
        let theirs: std::collections::HashSet<usize> = freed.iter().copied().collect();
        std::thread::spawn(move || {
            for p in freed {
                give(p as *mut u8);
            }
        })
        .join()
        .unwrap();
        let again: Vec<*mut u8> = (0..n / 2).map(|_| take(72)).collect();
        let reused = again.iter().filter(|&&p| theirs.contains(&(p as usize))).count();
        assert!(reused >= n / 2 - 2 * PAGE / 72, "only {reused} of {} remote frees were reused", n / 2);
        again.into_iter().for_each(give);
        kept.into_iter().for_each(|p| give(p as *mut u8));
    }

    #[test]
    fn remote_batches_flush_on_capacity_owner_change_and_drop() {
        // Model just the remote stacks. As in create(), zero is a valid
        // empty heap. No page allocation or drain uses these test heaps.
        let mut a: Heap = unsafe { std::mem::zeroed() };
        let mut b: Heap = unsafe { std::mem::zeroed() };
        let owner_a = &raw mut a;
        let owner_b = &raw mut b;
        const N: usize = RemoteBatch::LIMIT;
        let mut blocks = [const { Free { next: null_mut() } }; N + 3];
        let ptr = blocks.as_mut_ptr();
        let mut batch = RemoteBatch::default();
        unsafe {
            for i in 0..N {
                batch.add(owner_a, ptr.add(i));
            }
            assert!(a.remote.0.load(Acquire).is_null());
            batch.add(owner_a, ptr.add(N));
            assert_eq!(a.remote.0.load(Acquire), ptr.add(N - 1));
            batch.add(owner_b, ptr.add(N + 1));
            assert_eq!(a.remote.0.load(Acquire), ptr.add(N));
            batch.add(owner_b, ptr.add(N + 2));
            assert!(b.remote.0.load(Acquire).is_null());
            drop(batch);
            // The one-block second publication must preserve the older
            // chain. No block can occur twice or under the wrong owner.
            for (heap, range) in [(&a, 0..N + 1), (&b, N + 1..N + 3)] {
                let mut next = heap.remote.0.swap(null_mut(), Acquire);
                for i in range.rev() {
                    assert_eq!(next, ptr.add(i));
                    next = (*next).next;
                }
                assert!(next.is_null());
            }
        }
    }

    #[test]
    fn concurrent_cross_thread_frees_keep_every_block_intact() {
        // Each thread allocates, stamps and hands blocks to the next
        // thread, which checks the stamp and frees them.
        let threads = 6;
        let rounds = 200;
        let per = 500;
        let (txs, rxs): (Vec<_>, Vec<_>) = (0..threads).map(|_| std::sync::mpsc::channel::<Vec<usize>>()).unzip();
        let mut rxs: Vec<Option<_>> = rxs.into_iter().map(Some).collect();
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let tx = txs[(t + 1) % threads].clone();
                let rx = rxs[t].take().unwrap();
                std::thread::spawn(move || {
                    for r in 0..rounds {
                        let size = 8 * (1 + (t + r) % CLASSES);
                        let batch: Vec<usize> = (0..per)
                            .map(|i| {
                                let p = take(size);
                                unsafe { p.cast::<u64>().write((t * 1_000_000 + i) as u64) };
                                p as usize
                            })
                            .collect();
                        tx.send(batch).unwrap();
                        let got = rx.recv().unwrap();
                        let from = (t + threads - 1) % threads;
                        let mut pending = RemoteBatch::default();
                        for (i, p) in got.into_iter().enumerate() {
                            assert_eq!(unsafe { (p as *const u64).read() }, (from * 1_000_000 + i) as u64);
                            if r % 2 == 0 {
                                give(p as *mut u8);
                            } else {
                                unsafe { free_in_batch(p as *mut u8, local(), Some(&mut pending)) };
                            }
                        }
                    }
                })
            })
            .collect();
        drop(txs);
        for h in handles {
            h.join().unwrap();
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn page_abi_offsets_and_empty_sentinel_match_inline_bump_ir() {
        // Must match `@cinch.typed.alloc.ctor.{8,16,24}` in compiler/cinch/runtime-ir/post-pass.cinch
        // and seed/src/codegen.rs (`typed_alloc_ctor_helpers_ir`).
        assert_eq!(std::mem::offset_of!(Heap, pages), 0);
        assert_eq!(
            std::mem::offset_of!(Heap, tally) + std::mem::offset_of!(crate::heap::Tally, credit),
            544
        );
        assert_eq!(std::mem::offset_of!(Page, free), 0);
        assert_eq!(std::mem::offset_of!(Page, bump), 8);
        assert_eq!(std::mem::offset_of!(Page, end), 16);
        assert_eq!(std::mem::offset_of!(Page, used), 24);

        let emp = empty();
        unsafe {
            assert!((*emp).free.is_null());
            assert!((*emp).bump.is_null());
            assert!((*emp).end.is_null());
            assert!((*emp).bump >= (*emp).end);
            assert_eq!((*emp).used, 0);
        }

        // Fill an entire 64 KiB page for class 2 (24B: 8B hdr + 16B payload) + rollover onto next page.
        let blocks_per_page = (PAGE - PAGE_HEADER) / 24;
        let ptrs: Vec<*mut u8> = (0..(blocks_per_page + 10)).map(|_| take(24)).collect();
        assert_eq!(ptrs.len(), blocks_per_page + 10);
        for p in ptrs {
            give(p);
        }
    }

    #[test]
    fn enter_multithreaded_permanently_disables_fast_sole_heap() {
        cinch_enter_multithreaded();
        assert_eq!(CINCH_FAST_SOLE_DISABLED.load(Acquire), 1);
        assert!(CINCH_FAST_SOLE_HEAP_V2.load(Acquire).is_null());
        sync_fast_sole_heap();
        assert!(
            CINCH_FAST_SOLE_HEAP_V2.load(Acquire).is_null(),
            "sync_fast_sole_heap must never re-enable CINCH_FAST_SOLE_HEAP_V2 once disabled"
        );
    }

    #[test]
    fn tls_fast_heap_is_per_thread_and_clears_locally_on_arena_entry() {
        if !HAS_TLS_FAST_HEAP {
            return;
        }
        let main_h = local().expect("main thread heap") as *const Heap as *mut Heap;
        let main_h_addr = main_h as usize;
        assert_eq!(tls_fast_heap_get(), main_h);

        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let b2 = barrier.clone();
        let worker = std::thread::spawn(move || {
            let worker_h = local().expect("worker thread heap") as *const Heap as *mut Heap;
            assert_eq!(tls_fast_heap_get(), worker_h);
            assert_ne!(worker_h as usize, main_h_addr);
            // Wait while main enters a phase arena: worker's TLS fast heap MUST stay intact!
            b2.wait();
            assert_eq!(
                tls_fast_heap_get(),
                worker_h,
                "another thread entering an arena must not clear this thread's CINCH_TLS_FAST_HEAP"
            );
            b2.wait();
            // Entering a phase arena on the worker clears ONLY the worker's TLS slot,
            // and leaving restores it cleanly.
            let arena = unsafe { crate::arena::cinch_arena_enter_phase(4096) };
            assert!(tls_fast_heap_get().is_null());
            unsafe { crate::arena::cinch_arena_exit_phase(arena) };
            assert_eq!(tls_fast_heap_get(), worker_h);
        });

        let main_arena = unsafe { crate::arena::cinch_arena_enter_phase(4096) };
        assert!(tls_fast_heap_get().is_null());
        barrier.wait();
        barrier.wait();
        unsafe { crate::arena::cinch_arena_exit_phase(main_arena) };
        assert_eq!(tls_fast_heap_get(), main_h);
        worker.join().expect("worker thread must succeed");
    }
}
