//! A per-thread bump arena for constructor cells.
//!
//! A phase of a batch compiler allocates traffic that dies with the phase:
//! constructor cells (`KIND_CTOR`) and closure or dictionary blocks. This
//! module serves those blocks out of chunked bump storage and frees the
//! storage wholesale, with no reference count of any kind on any block it
//! serves.
//!
//! # The mechanism
//!
//! [`cinch_arena_new`] creates an arena, enters it on the calling thread,
//! and returns it as an opaque handle word. While an arena is entered,
//! [`crate::block::allocate_block`] serves `KIND_CTOR`, `KIND_CLOSURE` and
//! `KIND_DICT` blocks from the arena's bump pointer instead of from the
//! size-class allocator. [`cinch_arena_leave`] frees every chunk at once
//! and restores the arena that was entered before it, so arenas nest.
//!
//! An arena is a chain of chunks. Each chunk is one
//! [`crate::heap::alloc_block`] allocation: a [`Chunk`] header (the next
//! chunk, the data area's size) followed by the 8-aligned data area. A
//! block is placed at the bump pointer: its escape word when it has one,
//! then its header, then its payload. The bump pointer moves past the
//! whole grant, so the payload order in a chunk is the allocation order.
//! Chunks are linked to the arena, not into each other's data, so the
//! allocator hands them back in any order at leave.
//!
//! # What a block served from an arena is
//!
//! A full header block with its own kind and layout, so a `case` reads
//! its tag and a projection reads its fields exactly as it reads a heap
//! block. Its header's `rc` is [`RC_IMMORTAL`] (the value a static block
//! carries), which is what makes the whole design work without touching a
//! count path:
//!
//! * `cinch_dup` returns without writing (its immortal arm), and so does
//!   the inlined dup helper of emitted code;
//! * `cinch_drop` returns without releasing (its immortal arm), and the
//!   inlined drop helper's `switch` sends the count `0` straight to its
//!   done label, so `cinch_drop_slow` never sees an arena block;
//! * the release walk and `cinch_frame_release` stop at it, so an outer
//!   block that dies during the phase does not walk into the arena;
//! * mark-on-spawn stops at it, so reading one from another task counts
//!   nothing.
//!
//! A block in an arena may hold words that point at outer heap blocks
//! (they keep their own counts and are freed normally), and its payload
//! is never scanned or released by this module. That is why the arena
//! serves only the kinds whose payload no runtime destructor owns: a
//! boxed `Nat`/`Int` (its `Vec<u32>` limbs), a `Bytes` (its data buffer)
//! and a `Symbol` (already immortal) hold Rust-side resources that only the
//! counted free path drops, so they always come from the heap.
//!
//! # The invariant this module cannot check
//!
//! No word that points into an arena's chunks may be reachable after
//! `cinch_arena_leave`: the chunks are gone. The caller's contract is the
//! scope and nothing else: what the scope returns is a machine scalar or
//! a value of a kind the arena does not serve, and everything the arena
//! served is dead when the scope ends. Two consequences the caller owns:
//!
//! * a value served from an arena must not be stored in a structure that
//!   outlives the scope;
//! * a value served from an arena must not cross a task spawn: a child
//!   thread has its own heap and no arena, so it neither allocates into
//!   the arena nor keeps its chunks alive.
//!
//! # Environment
//!
//! The mechanism is off unless a program asks for it: `CINCH_ARENA=1`
//! makes [`cinch_arena_new`] enter a real arena, and unset (or any other
//! value) makes it return the null handle, so the program's arena scopes
//! are no-ops and every block comes from the counted heap. Off is the
//! default because a new allocation strategy should be asked for, and
//! because it is what makes "the mechanism is present but unused" a
//! measurable arm of the same build.
//!
//! # Statistics
//!
//! [`stats`] returns the blocks and bytes served from arenas since the
//! process started and the chunks and chunk bytes live now. An arena adds
//! its own totals at leave, so the counters are one atomic add per arena,
//! never one per block.

use std::alloc::Layout;
use std::cell::Cell;
use std::sync::atomic::{
    AtomicPtr, AtomicU64, AtomicU8, AtomicUsize,
    Ordering::{AcqRel, Relaxed, Release},
};
use std::sync::Mutex;

use crate::block::RC_IMMORTAL;
use crate::small;

/// The chunk header: the next chunk of the same arena, the data area's
/// capacity and bytes handed out, and the starting index in `Arena::grants`
/// for `O(chunks + log K)` `owns_ptr` evacuation queries. The data area
/// follows at [`CHUNK_HEADER`].
struct Chunk {
    next: *mut Chunk,
    bytes: usize,
    used: usize,
    grants_start: usize,
    grants_end: usize,
}

/// The bytes the chunk header takes before its data area. Five words padded
/// to 40 bytes (multiple of 8), so the data area keeps 8-byte alignment.
const CHUNK_HEADER: usize = std::mem::size_of::<Chunk>();

/// The smallest chunk, and the size the first chunk starts from when the
/// caller asks for less: 64 KiB of constructor cells.
const MIN_CHUNK: usize = 64 << 10;

/// The largest chunk a doubling step asks for. A phase whose live set is
/// larger grows another chunk; the cap only keeps one request from
/// overshooting by a factor of two for no reason.
const MAX_CHUNK: usize = 64 << 20;

/// Total bytes of recycled phase/worker arena chunks kept across requests.
const MAX_POOL_BYTES: usize = 16 << 20;

/// Size buckets for recycled chunks: 64 KiB, 256 KiB, 1 MiB, 4 MiB.
const POOL_BUCKETS: usize = 4;

struct RecycledChunk {
    ptr: *mut Chunk,
    bytes: usize,
}

// SAFETY: recycled chunks are exclusively owned by the pool mutex while idle.
unsafe impl Send for RecycledChunk {}

struct ChunkPool {
    buckets: [Vec<RecycledChunk>; POOL_BUCKETS],
    total_bytes: usize,
}

static CHUNK_POOL: Mutex<ChunkPool> = Mutex::new(ChunkPool {
    buckets: [const { Vec::new() }; POOL_BUCKETS],
    total_bytes: 0,
});

fn pool_bucket(bytes: usize) -> Option<usize> {
    if bytes <= 64 << 10 {
        Some(0)
    } else if bytes <= 256 << 10 {
        Some(1)
    } else if bytes <= 1 << 20 {
        Some(2)
    } else if bytes <= 4 << 20 {
        Some(3)
    } else {
        None
    }
}

fn pop_recycled_chunk(need: usize) -> Option<(*mut Chunk, usize)> {
    let start = pool_bucket(need)?;
    let mut pool = CHUNK_POOL.lock().unwrap_or_else(|e| e.into_inner());
    for b in start..POOL_BUCKETS {
        let bucket = &mut pool.buckets[b];
        if let Some(idx) = bucket.iter().rposition(|c| c.bytes >= need) {
            let entry = bucket.swap_remove(idx);
            pool.total_bytes = pool.total_bytes.saturating_sub(entry.bytes);
            return Some((entry.ptr, entry.bytes));
        }
    }
    None
}

fn push_recycled_chunk(ptr: *mut Chunk, bytes: usize) -> bool {
    let Some(b) = pool_bucket(bytes) else {
        return false;
    };
    let mut pool = CHUNK_POOL.lock().unwrap_or_else(|e| e.into_inner());
    if pool.total_bytes.saturating_add(bytes) > MAX_POOL_BYTES {
        return false;
    }
    pool.buckets[b].push(RecycledChunk { ptr, bytes });
    pool.total_bytes += bytes;
    true
}

/// Free every chunk currently sitting in the recycled chunk pool.
#[allow(dead_code)]
pub(crate) fn drain_chunk_pool() {
    let local = small::local();
    let drained: Vec<RecycledChunk> = {
        let mut pool = CHUNK_POOL.lock().unwrap_or_else(|e| e.into_inner());
        pool.total_bytes = 0;
        let mut out = Vec::new();
        for bucket in &mut pool.buckets {
            out.append(bucket);
        }
        out
    };
    for entry in drained {
        if let Some(layout) = chunk_layout(entry.bytes) {
            unsafe { crate::heap::free_block(local, entry.ptr.cast(), || layout) };
        }
    }
}

/// One entered arena. The record lives in one
/// [`crate::heap::alloc_block`] allocation, so the heap cap and the stats
/// line account for it, and it is freed by [`cinch_arena_leave`].
pub struct Arena {
    /// The arena that was current before this one, restored at leave.
    prev: *mut Arena,
    /// The newest chunk, the one teardown walks from.
    head: *mut Chunk,
    /// The chunk the bump pointer is in.
    current: *mut Chunk,
    /// Bytes of `current`'s data area handed out.
    used: usize,
    /// The data area size to ask for when a chunk must grow.
    next: usize,
    /// Blocks served, folded into [`stats`] at leave.
    blocks: u64,
    /// Bytes granted, prefix and payload, folded into [`stats`] at leave.
    bytes: u64,
    /// Payload pointers of served blocks whose layout descriptor contains at
    /// least one counted pointer slot. Pure-scalar blocks (`shape_field_mask == 0`)
    /// skip this list completely so `mark_mt_all_active` and `leave_inner` do
    /// zero per-block header reads or child drops on pointer-free allocations.
    served_counted: Vec<*mut u8>,
    /// Monotonically sorted `(payload_ptr, payload_bytes)` slices per chunk,
    /// dropped wholesale in one `dealloc` at `leave_inner` with zero iteration,
    /// and binary-searched by `owns_ptr` only when `p` falls inside a chunk's
    /// `[data .. data + used)` address range. Skipped when `track_grants` is false.
    grants: Vec<(*mut u8, usize)>,
    /// Prefix of `served_counted` whose heap children have already been marked
    /// atomic (`cinch_mark_mt`) before a parallel publication.
    marked_up_to: usize,
    /// Optional byte budget cap (`0` = unlimited). When nonzero, exceeding
    /// `budget` jumps to `escape` with `STATUS_EXHAUSTED` (or exits `Exhausted`).
    budget: usize,
    /// Optional escape prompt for $O(1)$ abort and budget exhaustion.
    escape: *mut crate::escape::EscapeFrame,
    /// Non-arena heap blocks (`Bytes`, `Nat`, `Int`, etc.) allocated while
    /// this escape-capable arena was active and not yet freed; cleaned up on
    /// an $O(1)$ escape jump so skipped stack frames leak nothing.
    escape_owned: Vec<usize>,
    /// Whether `grants` are recorded for `owns_ptr` evacuation queries.
    track_grants: bool,
    /// Whether chunks are recycled into `CHUNK_POOL` on leave.
    recycle: bool,
    /// Whether this arena called `inc_slow_alloc_hooks()` on entry.
    used_slow_hook: bool,
    /// Next sibling link for the parent arena's lock-free `worker_children` stack.
    sibling: *mut Arena,
    /// Lock-free stack of finished worker sub-arenas whose chunks live until
    /// this parent arena leaves.
    worker_children: AtomicPtr<Arena>,
    /// Worker sub-arenas already drained from `worker_children` by the parent
    /// during `mark_mt_all_active`, awaiting teardown at `leave_inner`.
    retired_workers: Vec<*mut Arena>,
}

const _: () = assert!(CHUNK_HEADER % 8 == 0, "the data area keeps the allocation's alignment");
const _: () = assert!(MIN_CHUNK <= MAX_CHUNK);
const _: () = assert!(std::mem::size_of::<Arena>() % 8 == 0, "the record is a whole number of words");

/// Cumulative blocks and bytes served from arenas, added once per arena
/// at leave.
static SERVED_BLOCKS: AtomicU64 = AtomicU64::new(0);
static SERVED_BYTES: AtomicU64 = AtomicU64::new(0);
/// Chunks, and the bytes of chunk headers, data areas and arena records,
/// live now. A test sees the storage return to its baseline.
static LIVE_CHUNKS: AtomicU64 = AtomicU64::new(0);
static LIVE_CHUNK_BYTES: AtomicU64 = AtomicU64::new(0);

/// [`ENABLED`] before `CINCH_ARENA` is read.
const UNREAD: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;
static ENABLED: AtomicU8 = AtomicU8::new(UNREAD);
static PHASE_ENABLED: AtomicU8 = AtomicU8::new(UNREAD);

/// Whether arena entry allocates anything. `CINCH_ARENA=1` says yes and
/// the default says no; the read happens on the first
/// [`cinch_arena_new`] and allocates nothing.
fn enabled() -> bool {
    match ENABLED.load(Relaxed) {
        ON => true,
        OFF => false,
        _ => {
            let on = crate::heap::env_bytes(c"CINCH_ARENA") == Some(b"1");
            ENABLED.store(if on { ON } else { OFF }, Relaxed);
            on
        }
    }
}

/// Whether phase arenas are enabled. Default is on; `CINCH_ARENA=0` turns
/// them off so A/B benchmarks can measure the same binary with and without
/// phase arenas.
fn phase_enabled() -> bool {
    match PHASE_ENABLED.load(Relaxed) {
        ON => true,
        OFF => false,
        _ => {
            let off = crate::heap::env_bytes(c"CINCH_ARENA") == Some(b"0");
            PHASE_ENABLED.store(if off { OFF } else { ON }, Relaxed);
            !off
        }
    }
}

/// A snapshot of the arena counters: `(blocks, bytes, live_chunks,
/// live_chunk_bytes)`. `blocks` and `bytes` are cumulative over every
/// arena that has been left; the chunk pair is live now.
pub fn stats() -> (u64, u64, u64, u64) {
    (
        SERVED_BLOCKS.load(Relaxed),
        SERVED_BYTES.load(Relaxed),
        LIVE_CHUNKS.load(Relaxed),
        LIVE_CHUNK_BYTES.load(Relaxed),
    )
}

/// The arena the calling thread has entered, or null.
///
/// The pointer is a thread-local, not a field of the thread's small heap:
/// a heap moves between threads (a thread parks it at exit and a later
/// thread adopts it, [`crate::small`]), so a heap field would carry one
/// thread's arena into another thread's allocations.
///
/// [`ENTERED`] is the fast path: while no thread in the process has an
/// arena (the default, and the disabled arm), the check is
/// one relaxed load of a word no thread writes. Once any arena is
/// entered, every allocation pays the thread-local read and compares the
/// pointed-to arena, which is the mechanism's cost while it operates.
#[inline(always)]
pub(crate) fn current() -> *mut Arena {
    if ENTERED.0.load(Relaxed) == 0 {
        return std::ptr::null_mut();
    }
    CURRENT.with(Cell::get)
}

thread_local! {
    /// The arena the context this thread is running has entered, or
    /// null. The scheduler exchanges it at every switch
    /// ([`replace_current`]), so a task that entered an arena finds it
    /// on whichever thread resumes it, and no other task allocates from
    /// it.
    static CURRENT: Cell<*mut Arena> = const { Cell::new(std::ptr::null_mut()) };
}

/// Make `arena` the calling thread's current arena and answer the one it
/// replaces, without entering or leaving either. [`enter`] is this plus
/// the count of entered arenas; the scheduler uses it bare at a switch,
/// because a task's arena stays entered while the task is switched out
/// ([`ENTERED`] counts the arenas that are entered, running or not).
#[inline]
pub(crate) fn replace_current(arena: *mut Arena) -> *mut Arena {
    let previous = CURRENT.with(|c| c.replace(arena));
    let active = !arena.is_null();
    if let Some(h) = crate::small::local() {
        h.in_arena.set(active);
        crate::small::tls_fast_heap_set(if active {
            std::ptr::null_mut()
        } else {
            h as *const crate::small::Heap as *mut crate::small::Heap
        });
    } else if active {
        crate::small::tls_fast_heap_set(std::ptr::null_mut());
    }
    previous
}

/// Cache-line-aligned count of entered arenas across the process so hot
/// `is_active()` / `current()` reads do not share a line with arena stats.
#[repr(align(64))]
struct AlignedUsize(AtomicUsize);

/// The arenas entered across the process, so a thread can skip the
/// thread-local read while no thread has one.
static ENTERED: AlignedUsize = AlignedUsize(AtomicUsize::new(0));

/// Make `arena` the calling thread's current arena (null leaves), and
/// keep [`ENTERED`] exact.
#[inline]
fn enter(arena: *mut Arena) {
    let previous = replace_current(arena);
    match (previous.is_null(), arena.is_null()) {
        (true, false) => {
            if ENTERED.0.fetch_add(1, AcqRel) == 0 {
                crate::small::sync_fast_sole_heap();
            }
        }
        (false, true) => {
            if ENTERED.0.fetch_sub(1, AcqRel) == 1 {
                crate::small::sync_fast_sole_heap();
            }
        }
        _ => {}
    }
}

/// Fast relaxed check for whether any arena is currently active in the process.
#[inline(always)]
pub(crate) fn is_active() -> bool {
    ENTERED.0.load(Relaxed) != 0
}

/// Return the calling thread's current arena if it is safe to attach worker
/// sub-arenas to it (non-escape and unbounded budget).
#[inline]
pub(crate) fn shareable_parent() -> *mut Arena {
    if ENTERED.0.load(Relaxed) == 0 {
        return std::ptr::null_mut();
    }
    let cur = current();
    if cur.is_null() {
        return std::ptr::null_mut();
    }
    let mut ptr = cur;
    while !ptr.is_null() {
        let a = unsafe { &*ptr };
        if !a.escape.is_null() || a.budget != 0 {
            return std::ptr::null_mut();
        }
        ptr = a.prev;
    }
    cur
}

/// Mark every unmarked heap child reachable from one arena's `served_counted`.
unsafe fn mark_mt_arena_counted(arena: &mut Arena) {
    let len = arena.served_counted.len();
    if arena.marked_up_to < len {
        let start = arena.marked_up_to;
        arena.marked_up_to = len;
        for i in start..len {
            let served = arena.served_counted[i];
            let h = unsafe { crate::block::read_header(served) };
            let scan = unsafe { crate::block::Scan::of(served, h) };
            let mut at = scan.words();
            while let Some((slot, _)) = scan.counted_below(at) {
                at = slot;
                let w = unsafe { served.cast::<i64>().add(slot).read() };
                unsafe { crate::rc::cinch_mark_mt(w) };
            }
        }
    }
}

/// Mark every unmarked heap child (such as `Bytes`, boxed `Nat`/`Int`, or
/// `Array`) reachable from blocks served by the calling thread's active
/// arenas (and any worker sub-arenas attached to them) before publishing work
/// to parallel workers.
///
/// Arena blocks themselves stay [`RC_IMMORTAL`] (zero writes on `dup`/`drop`
/// across all threads), while their non-arena heap leaves become atomically
/// counted once so workers reading those leaves cannot race on plain RCs.
/// Each served block is scanned at most once per arena lifetime.
pub(crate) unsafe fn mark_mt_all_active() {
    if ENTERED.0.load(Relaxed) == 0 || !crate::rc::reclaiming() {
        return;
    }
    let mut ptr = current();
    while !ptr.is_null() {
        let arena = unsafe { &mut *ptr };
        unsafe { mark_mt_arena_counted(arena) };
        let mut child = arena.worker_children.swap(std::ptr::null_mut(), AcqRel);
        let mut pending = Vec::new();
        while !child.is_null() {
            let next = unsafe { (*child).sibling };
            unsafe { (*child).sibling = std::ptr::null_mut() };
            pending.push(child);
            child = next;
        }
        while let Some(sub) = pending.pop() {
            unsafe { mark_mt_arena_counted(&mut *sub) };
            let mut nested = unsafe { (*sub).worker_children.swap(std::ptr::null_mut(), AcqRel) };
            while !nested.is_null() {
                let next = unsafe { (*nested).sibling };
                unsafe { (*nested).sibling = std::ptr::null_mut() };
                pending.push(nested);
                nested = next;
            }
            let sub_retired = unsafe { std::mem::take(&mut (*sub).retired_workers) };
            pending.extend(sub_retired);
            arena.retired_workers.push(sub);
        }
        ptr = arena.prev;
    }
}

/// If `p` is the payload pointer of a block served from any active arena on
/// the calling thread, return its payload byte count (used by `evacuate`).
///
/// Fast-rejects non-arena pointers (heap `Bytes`/`String`, static singletons,
/// already-evacuated cells) in `O(chunks)` range comparisons, and binary-searches
/// the matching chunk's sorted `grants` slice in `O(log K)`.
pub(crate) fn owns_ptr(p: *const u8) -> Option<usize> {
    if ENTERED.0.load(Relaxed) == 0 {
        return None;
    }
    let target = p as usize;
    let mut ptr = current();
    while !ptr.is_null() {
        let arena = unsafe { &*ptr };
        let mut chunk = arena.head;
        while !chunk.is_null() {
            let base = unsafe { data(chunk) } as usize;
            let (used, g_start, g_end) = if chunk == arena.current {
                (arena.used, unsafe { (*chunk).grants_start }, arena.grants.len())
            } else {
                unsafe { ((*chunk).used, (*chunk).grants_start, (*chunk).grants_end) }
            };
            if target >= base && target < base + used {
                let slice = &arena.grants[g_start..g_end];
                if let Ok(idx) = slice.binary_search_by_key(&target, |&(sp, _)| sp as usize) {
                    return Some(slice[idx].1);
                }
                return None;
            }
            chunk = unsafe { (*chunk).next };
        }
        ptr = arena.prev;
    }
    None
}

/// The 8-aligned data area of `chunk`.
#[inline]
unsafe fn data(chunk: *mut Chunk) -> *mut u8 {
    unsafe { chunk.cast::<u8>().add(CHUNK_HEADER) }
}

/// The allocation layout of a chunk whose data area is `bytes` bytes.
fn chunk_layout(bytes: usize) -> Option<Layout> {
    Layout::from_size_align(CHUNK_HEADER.checked_add(bytes)?, 8).ok()
}

/// Allocate and link one chunk of at least `need` bytes, and make it the
/// current chunk. An allocation the heap cap refuses is the heap
/// `Exhausted` exit inside [`crate::heap::alloc_block`], never a null
/// answer.
unsafe fn grow(arena: &mut Arena, need: usize) {
    if !arena.current.is_null() {
        unsafe {
            (*arena.current).used = arena.used;
            if arena.track_grants {
                (*arena.current).grants_end = arena.grants.len();
            }
        }
    }
    let wanted = arena.next.max(need).max(MIN_CHUNK).next_multiple_of(8);
    let g_start = if arena.track_grants { arena.grants.len() } else { 0 };
    let (chunk, actual_bytes) = if arena.recycle {
        if let Some((recycled, cap)) = pop_recycled_chunk(wanted) {
            (recycled, cap)
        } else {
            let Some(layout) = chunk_layout(wanted) else {
                crate::heap::request_too_large(wanted);
            };
            (unsafe { crate::heap::alloc_block(layout, false, false) }.cast::<Chunk>(), wanted)
        }
    } else {
        let Some(layout) = chunk_layout(wanted) else {
            crate::heap::request_too_large(wanted);
        };
        (unsafe { crate::heap::alloc_block(layout, false, false) }.cast::<Chunk>(), wanted)
    };
    let total_size = CHUNK_HEADER + actual_bytes;
    unsafe {
        chunk.write(Chunk {
            next: arena.head,
            bytes: actual_bytes,
            used: 0,
            grants_start: g_start,
            grants_end: g_start,
        });
    }
    arena.head = chunk;
    arena.current = chunk;
    arena.used = 0;
    arena.next = actual_bytes.saturating_mul(2).min(MAX_CHUNK);
    LIVE_CHUNKS.fetch_add(1, Relaxed);
    LIVE_CHUNK_BYTES.fetch_add(total_size as u64, Relaxed);
}

/// Bump-allocate `total` bytes (a block's prefix and payload) in the
/// calling thread's arena, record the served block, and return its payload
/// pointer (the grant's base plus `prefix`), or `None` when the thread has
/// no arena entered. The caller writes the escape word and the header into
/// the grant.
///
/// # Safety
///
/// The caller writes the grant's first bytes before any read of them and
/// never writes past `total`; `total` is the block's whole allocation, and
/// it initialises every payload word it later reads.
/// Number of escape-capable arenas currently active across the process, so
/// non-arena heap allocations and frees skip the thread-local read when none
/// are entered.
static ESCAPE_ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// Enforce an active escape arena's byte budget before allocating a non-arena
/// heap block (`Bytes`, `Nat`, `Int`, etc.).
#[inline]
pub(crate) unsafe fn check_escape_heap_budget(bytes: usize) {
    if ESCAPE_ACTIVE.load(Relaxed) == 0 {
        return;
    }
    let ptr = current();
    if ptr.is_null() {
        return;
    }
    let arena = unsafe { &mut *ptr };
    if arena.budget != 0 && arena.bytes.saturating_add(bytes as u64) > arena.budget as u64 {
        let esc = arena.escape;
        if !esc.is_null() {
            unsafe { crate::escape::jump_budget_exhausted(esc) };
        }
        crate::abi::exhausted(crate::abi::Resource::Heap(arena.bytes.saturating_add(bytes as u64)));
    }
}

/// Record a non-arena mortal heap block allocated inside an active escape arena.
#[inline]
pub(crate) unsafe fn note_escape_heap_alloc(p: *mut u8, bytes: usize) {
    if ESCAPE_ACTIVE.load(Relaxed) == 0 {
        return;
    }
    let ptr = current();
    if ptr.is_null() {
        return;
    }
    let arena = unsafe { &mut *ptr };
    if !arena.escape.is_null() {
        arena.bytes = arena.bytes.saturating_add(bytes as u64);
        arena.escape_owned.push(p as usize);
    }
}

/// Remove a freed heap block from any active escape arena on this thread.
#[inline]
pub(crate) fn note_escape_heap_free(p: *mut u8) {
    if ESCAPE_ACTIVE.load(Relaxed) == 0 {
        return;
    }
    let mut ptr = current();
    let addr = p as usize;
    while !ptr.is_null() {
        let arena = unsafe { &mut *ptr };
        if !arena.escape.is_null() {
            if let Some(idx) = arena.escape_owned.iter().rposition(|&x| x == addr) {
                arena.escape_owned.swap_remove(idx);
                return;
            }
        }
        ptr = arena.prev;
    }
}

#[inline]
pub(crate) unsafe fn serve(total: usize, prefix: usize, has_counted: bool) -> Option<*mut u8> {
    let arena = current();
    if arena.is_null() {
        return None;
    }
    let arena = unsafe { &mut *arena };
    let total = total.max(8).next_multiple_of(8);
    if arena.budget != 0 && arena.bytes.saturating_add(total as u64) > arena.budget as u64 {
        let esc = arena.escape;
        if !esc.is_null() {
            unsafe { crate::escape::jump_budget_exhausted(esc) };
        }
        crate::abi::exhausted(crate::abi::Resource::Heap(arena.bytes.saturating_add(total as u64)));
    }
    if arena.current.is_null() || arena.used + total > unsafe { (*arena.current).bytes } {
        unsafe { grow(arena, total) };
    }
    let base = unsafe { data(arena.current).add(arena.used) };
    arena.used += total;
    arena.blocks += 1;
    arena.bytes += total as u64;
    let payload = unsafe { base.add(prefix) };
    if arena.track_grants {
        arena.grants.push((payload, total.saturating_sub(prefix)));
    }
    if has_counted {
        if arena.served_counted.capacity() == 0 {
            arena.served_counted.reserve(1024);
        }
        arena.served_counted.push(payload);
    }
    Some(payload)
}

/// Fast-path inline bump for small non-escaped shaped blocks (`prefix == HEADER_BYTES`).
/// Returns `None` if this thread has no active arena.
#[inline(always)]
pub(crate) unsafe fn serve_fast(total: usize, prefix: usize, has_counted: bool) -> Option<*mut u8> {
    if ENTERED.0.load(Relaxed) == 0 {
        return None;
    }
    unsafe { serve(total, prefix, has_counted) }
}

/// Create an arena whose first chunk is at least `bytes` bytes, enter it
/// on the calling thread, and return it.
///
/// # Safety
///
/// The caller leaves it on the same thread and frees no word served from
/// it after that (this module's doc comment).
pub unsafe fn new(bytes: usize) -> *mut Arena {
    unsafe { new_with(bytes, 0, std::ptr::null_mut(), true, false, true) }
}

/// Create an escape-capable arena with an optional byte cap `budget` (`0` =
/// unlimited) bound to prompt `escape`.
pub(crate) unsafe fn new_escape(
    bytes: usize,
    budget: usize,
    escape: *mut crate::escape::EscapeFrame,
) -> *mut Arena {
    ESCAPE_ACTIVE.fetch_add(1, Relaxed);
    crate::heap::mark_slow_free_hooks();
    unsafe { new_with(bytes, budget, escape, true, false, true) }
}

/// Create a compiler phase arena (no `grants` tracking, chunk recycling on
/// unless `CINCH_RC_DEBUG=1`, and per-thread `small::Heap.in_arena` routing so
/// entering a phase arena never kicks non-arena threads off
/// `alloc_block_fast_small`).
unsafe fn new_phase(bytes: usize) -> *mut Arena {
    let recycle = !crate::heap::rc_debug();
    unsafe { new_with(bytes, 0, std::ptr::null_mut(), false, recycle, false) }
}

/// RAII guard attaching a lightweight worker sub-arena to a parent arena for
/// the duration of a stolen `parMap` / `parBoth` job.
pub(crate) struct WorkerArenaGuard {
    worker: *mut Arena,
    prev: *mut Arena,
    parent: *mut Arena,
}

impl Drop for WorkerArenaGuard {
    fn drop(&mut self) {
        if self.worker.is_null() {
            return;
        }
        enter(self.prev);
        let empty = unsafe { (*self.worker).head.is_null() && (*self.worker).served_counted.is_empty() && (*self.worker).worker_children.load(Relaxed).is_null() && (*self.worker).retired_workers.is_empty() };
        if empty {
            unsafe { teardown_arena_storage(self.worker, false) };
            return;
        }
        let parent = unsafe { &*self.parent };
        let mut head = parent.worker_children.load(Relaxed);
        loop {
            unsafe { (*self.worker).sibling = head };
            match parent.worker_children.compare_exchange_weak(head, self.worker, Release, Relaxed) {
                Ok(_) => break,
                Err(now) => head = now,
            }
        }
    }
}

/// Enter a worker sub-arena attached to `parent` (lazy chunk allocation:
/// allocates its first chunk only if the worker actually allocates a shaped block).
#[inline]
pub(crate) unsafe fn enter_worker_guard(parent: *mut Arena) -> WorkerArenaGuard {
    if parent.is_null() {
        return WorkerArenaGuard {
            worker: std::ptr::null_mut(),
            prev: std::ptr::null_mut(),
            parent: std::ptr::null_mut(),
        };
    }
    let recycle = !crate::heap::rc_debug();
    let worker = unsafe {
        alloc_arena_record(std::ptr::null_mut(), MIN_CHUNK, 0, std::ptr::null_mut(), false, recycle, false, false)
    };
    let prev = current();
    unsafe { (*worker).prev = prev };
    enter(worker);
    WorkerArenaGuard { worker, prev, parent }
}

unsafe fn alloc_arena_record(
    prev: *mut Arena,
    next: usize,
    budget: usize,
    escape: *mut crate::escape::EscapeFrame,
    track_grants: bool,
    recycle: bool,
    used_slow_hook: bool,
    eager_chunk: bool,
) -> *mut Arena {
    let arena = unsafe { crate::heap::alloc_block(Layout::new::<Arena>(), false, true) }.cast::<Arena>();
    LIVE_CHUNKS.fetch_add(1, Relaxed);
    LIVE_CHUNK_BYTES.fetch_add(Layout::new::<Arena>().size() as u64, Relaxed);
    unsafe {
        arena.write(Arena {
            prev,
            head: std::ptr::null_mut(),
            current: std::ptr::null_mut(),
            used: 0,
            next,
            blocks: 0,
            bytes: 0,
            served_counted: Vec::new(),
            grants: Vec::new(),
            marked_up_to: 0,
            budget,
            escape,
            escape_owned: Vec::new(),
            track_grants,
            recycle,
            used_slow_hook,
            sibling: std::ptr::null_mut(),
            worker_children: AtomicPtr::new(std::ptr::null_mut()),
            retired_workers: Vec::new(),
        });
        if eager_chunk {
            grow(&mut *arena, next);
        }
    }
    arena
}

unsafe fn new_with(
    bytes: usize,
    budget: usize,
    escape: *mut crate::escape::EscapeFrame,
    track_grants: bool,
    recycle: bool,
    use_slow_hook: bool,
) -> *mut Arena {
    if use_slow_hook {
        crate::heap::inc_slow_alloc_hooks();
    }
    let target = bytes.max(MIN_CHUNK).next_multiple_of(8).min(MAX_CHUNK);
    let arena = unsafe {
        alloc_arena_record(current(), target, budget, escape, track_grants, recycle, use_slow_hook, true)
    };
    enter(arena);
    arena
}

/// Free every chunk of `arena`, fold its totals into [`stats`], restore
/// the arena entered before it, and free the record.
///
/// # Safety
///
/// `arena` is the calling thread's current arena, from [`new`], and no
/// word it served is reachable afterwards.
pub unsafe fn leave(arena: *mut Arena) {
    unsafe { leave_inner(arena, false) }
}

/// Unwind any nested arenas down to and including `target`. When `aborted` is
/// true (an $O(1)$ escape jump skipped intermediate frames), any still-live
/// non-arena heap blocks recorded in `escape_owned` are also dropped cleanly.
pub(crate) unsafe fn leave_escape_to(target: *mut Arena, aborted: bool) {
    loop {
        let cur = current();
        if cur.is_null() {
            crate::abi::panic_exit(b"compiler bug: escape arena missing from active chain");
        }
        let done = cur == target;
        unsafe { leave_inner(cur, aborted) };
        if done {
            break;
        }
    }
}

/// Release one arena's counted children, chunks (recycling if enabled), and
/// arena record, plus any worker sub-arenas attached to it.
///
/// Runs in two passes so every parent and worker chunk remains mapped while
/// `release_children` walks cross-arena pointers (e.g., a worker sub-arena
/// block holding a reference to a parent-arena block).
unsafe fn teardown_arena_storage(root: *mut Arena, aborted: bool) {
    let local = small::local();
    let debug = crate::heap::rc_debug();
    let mut stack = vec![root];
    let mut all = Vec::new();
    while let Some(arena) = stack.pop() {
        let mut child = unsafe { (*arena).worker_children.swap(std::ptr::null_mut(), AcqRel) };
        while !child.is_null() {
            let next = unsafe { (*child).sibling };
            unsafe { (*child).sibling = std::ptr::null_mut() };
            stack.push(child);
            child = next;
        }
        let retired = unsafe { std::mem::take(&mut (*arena).retired_workers) };
        stack.extend(retired);
        all.push(arena);
    }
    // Pass 1: release counted children and escape-owned heap blocks while all
    // chunks across the parent and every worker sub-arena are still mapped.
    for &arena in &all {
        let is_escape = unsafe { !(*arena).escape.is_null() };
        let _grants = unsafe { std::mem::take(&mut (*arena).grants) };
        let served_list = unsafe { std::mem::take(&mut (*arena).served_counted) };
        for served in served_list {
            let h = unsafe { crate::block::read_header(served) };
            unsafe { crate::rc::release_children(served, h, debug) };
        }
        if aborted && is_escape {
            while let Some(addr) = unsafe { (*arena).escape_owned.pop() } {
                let p = addr as *mut u8;
                let h = unsafe { crate::block::read_header(p) };
                let k = crate::block::header_kind(h);
                if k != crate::block::KIND_FREED && crate::block::rc(h) != RC_IMMORTAL {
                    let forced = crate::block::header(1, k, crate::block::header_layout(h));
                    unsafe { crate::block::write_header(p, forced) };
                    unsafe { crate::rc::cinch_drop(addr as i64) };
                }
            }
        }
    }
    // Pass 2: free or recycle all chunks and drop every arena record.
    for arena in all {
        let recycle = unsafe { (*arena).recycle };
        let record = unsafe { &*arena };
        let mut chunk = record.head;
        while !chunk.is_null() {
            let next = unsafe { (*chunk).next };
            let bytes = unsafe { (*chunk).bytes };
            let total_size = CHUNK_HEADER + bytes;
            if !(recycle && push_recycled_chunk(chunk, bytes)) {
                let layout = chunk_layout(bytes).expect("a chunk size that was allocated");
                unsafe { crate::heap::free_block(local, chunk.cast(), || layout) };
            }
            LIVE_CHUNKS.fetch_sub(1, Relaxed);
            LIVE_CHUNK_BYTES.fetch_sub(total_size as u64, Relaxed);
            chunk = next;
        }
        SERVED_BLOCKS.fetch_add(record.blocks, Relaxed);
        SERVED_BYTES.fetch_add(record.bytes, Relaxed);
        unsafe { std::ptr::drop_in_place(arena) };
        unsafe { crate::heap::free_block(local, arena.cast(), || Layout::new::<Arena>()) };
        LIVE_CHUNKS.fetch_sub(1, Relaxed);
        LIVE_CHUNK_BYTES.fetch_sub(Layout::new::<Arena>().size() as u64, Relaxed);
    }
}

unsafe fn leave_inner(arena: *mut Arena, aborted: bool) {
    let is_escape = unsafe { !(*arena).escape.is_null() };
    let used_slow_hook = unsafe { (*arena).used_slow_hook };
    if used_slow_hook {
        crate::heap::dec_slow_alloc_hooks();
    }
    let prev = unsafe { (*arena).prev };
    unsafe { teardown_arena_storage(arena, aborted) };
    enter(prev);
    if is_escape {
        ESCAPE_ACTIVE.fetch_sub(1, Relaxed);
    }
}

/// Enter a fresh arena whose first chunk is at least `bytes` bytes and
/// return its handle, or 0 unless `CINCH_ARENA=1` (every scope is then a
/// no-op and every block a heap block). A negative size is a
/// compiler-bug trap.
///
/// The handle is a machine word, never a block: generated code holds it
/// in an `I64` and emits no count operation for it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_arena_new(bytes: i64) -> i64 {
    if bytes < 0 {
        crate::abi::panic_exit(b"compiler bug: cinch_arena_new called with a negative size");
    }
    if !enabled() {
        return 0;
    }
    unsafe { new_phase(bytes as usize) as usize as i64 }
}

/// Always enter a fresh phase arena (regardless of `CINCH_ARENA`), returning
/// its handle. Used by compiler batch phases whose only escaping value is a
/// scalar exit code or heap `Bytes`, giving parallel workers `RC_IMMORTAL`
/// zero-contention reads over shared AST/type/IR tables.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_arena_enter_phase(bytes: i64) -> i64 {
    if bytes < 0 {
        crate::abi::panic_exit(b"compiler bug: cinch_arena_enter_phase called with a negative size");
    }
    if !phase_enabled() {
        return 0;
    }
    unsafe { new_phase(bytes as usize) as usize as i64 }
}

/// Leave and free the arena `handle` names, restoring the arena entered
/// before it, and return 0. The null handle (a disabled arena) is a
/// no-op. Leaving an arena that is not the current one is a compiler bug:
/// nesting is a stack discipline.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_arena_leave(handle: i64) -> i64 {
    if handle == 0 {
        return 0;
    }
    let arena = handle as usize as *mut Arena;
    if current() != arena {
        crate::abi::panic_exit(b"compiler bug: an arena was left out of order");
    }
    unsafe { leave(arena) };
    0
}

/// Leave a phase arena entered with [`cinch_arena_enter_phase`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_arena_exit_phase(handle: i64) -> i64 {
    unsafe { cinch_arena_leave(handle) }
}

/// The header a served block gets: its own kind and layout, and
/// [`RC_IMMORTAL`] as its count ([`crate::block::allocate_block`] writes
/// it into the grant).
pub(crate) const fn arena_header(kind: u8, layout: u32) -> u64 {
    crate::block::header(RC_IMMORTAL, kind, layout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::test_shapes::{field_of, CONS_T};
    use crate::block::{allocate_ctor, ctor_tag_of, header_kind, header_layout, read_header, KIND_CTOR};

    /// The arena counters are process-wide, so a test that asserts their
    /// baseline must not run beside another arena.
    static ARENA_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn an_arena_serves_constructor_cells_from_its_chunks() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let _alone = ARENA_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let (header0, immortal0) = crate::heap::thread_header_blocks();
        let freed0 = crate::heap::thread_freed();
        let (blocks0, bytes0, chunks0, chunk_bytes0) = stats();
        crate::block::install_test_layouts();
        const N: usize = 4096;
        // `Cons` over an `Obj` head: two counted words, so teardown's scan
        // has a child to find.
        let desc = CONS_T;
        // A heap cell built before the arena. The first served cell below
        // owns it, and only the arena's teardown can return it.
        let child = unsafe { allocate_ctor(16, field_of(desc), false) }.cast::<i64>();
        unsafe { child.write(0) };
        unsafe { child.add(1).write(0) };
        let arena = unsafe { new(0) };
        assert_eq!(current(), arena, "new enters the arena on this thread");
        let mut words = Vec::with_capacity(N);
        for i in 0..N {
            let p = unsafe { allocate_ctor(16, field_of(desc), false) }.cast::<i64>();
            unsafe { p.write((i as i64) << 1 | 1) };
            unsafe { p.add(1).write(if i == 0 { child as usize as i64 } else { 0 }) };
            let h = unsafe { read_header(p.cast()) };
            assert_eq!(crate::block::rc(h), RC_IMMORTAL, "an arena block is uncounted");
            assert_eq!(header_kind(h), KIND_CTOR);
            assert_eq!(header_layout(h), field_of(desc));
            assert_eq!(unsafe { ctor_tag_of(p.cast()) }, crate::block::shape_field_tag(field_of(desc)));
            // dup and drop write nothing: the header word is unchanged.
            unsafe { crate::rc::cinch_dup(p as usize as i64) };
            assert_eq!(unsafe { read_header(p.cast()) }, h, "a dup writes no count");
            unsafe { crate::rc::cinch_drop(p as usize as i64) };
            assert_eq!(unsafe { read_header(p.cast()) }, h, "a drop is a no-op");
            words.push(p as usize as i64);
        }
        let (header1, immortal1) = crate::heap::thread_header_blocks();
        assert_eq!(immortal1, immortal0, "an arena block is never born on the heap");
        let (_, _, chunks1, chunk_bytes1) = stats();
        let chunk_delta = chunks1 - chunks0;
        assert!(chunk_delta >= 2, "the arena grew chunks");
        assert!(chunk_bytes1 > chunk_bytes0, "the chunks are live storage");
        assert_eq!(
            header1 - header0,
            chunk_delta + 1,
            "the general allocator sees the record, the chunks and the one child cell, not the {N} served cells"
        );
        let before_leave = crate::heap::thread_freed();
        unsafe { leave(arena) };
        assert_eq!(
            crate::heap::thread_freed() - before_leave,
            chunk_delta + 1,
            "leave frees the chunks, the record, and the heap cell a served cell owned"
        );
        assert!(current().is_null(), "leave restores the previous (none) arena");
        let (blocks2, bytes2, chunks2, chunk_bytes2) = stats();
        assert_eq!(blocks2 - blocks0, N as u64, "every cell counts once in the arena");
        assert!(bytes2 - bytes0 >= N as u64 * 24, "a cell costs its header and payload");
        assert_eq!(chunks2, chunks0, "every chunk is back");
        assert_eq!(chunk_bytes2, chunk_bytes0, "the chunk storage returns to its baseline");
        assert_eq!(
            crate::heap::thread_freed() - freed0,
            chunk_delta + 1,
            "the whole teardown is the record, its chunks, and one released child"
        );
        assert!(words.iter().all(|w| *w != 0));
    }

    #[test]
    fn arenas_nest() {
        let _alone = ARENA_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let outer = unsafe { new(4096) };
        let inner = unsafe { new(4096) };
        assert_eq!(current(), inner);
        unsafe { leave(inner) };
        assert_eq!(current(), outer, "leaving the inner one restores the outer one");
        unsafe { leave(outer) };
        assert!(current().is_null());
    }

    #[test]
    fn pointer_free_cells_skip_counted_teardown_and_remain_evacuable() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let _alone = ARENA_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        crate::block::install_test_layouts();
        let scalar_field = field_of(crate::block::test_shapes::NIL);
        let arena = unsafe { new(0) };
        let mut ptrs = Vec::with_capacity(512);
        for i in 0..512usize {
            let p = unsafe { allocate_ctor(24, scalar_field, false) };
            unsafe {
                p.cast::<u64>().write(i as u64);
                p.cast::<u64>().add(1).write((i * 3) as u64);
                p.cast::<u64>().add(2).write((i * 7) as u64);
            }
            ptrs.push(p);
        }
        assert_eq!(
            unsafe { (*arena).served_counted.len() },
            0,
            "pointer-free constructor blocks must not be queued for child-release teardown"
        );
        for &p in &ptrs {
            assert_eq!(owns_ptr(p), Some(24), "evacuate still resolves exact payload byte count");
        }
        assert_eq!(owns_ptr(std::ptr::dangling()), None);
        unsafe { leave(arena) };
    }

    #[test]
    fn worker_sub_arenas_attach_and_teardown_cleanly() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let _alone = ARENA_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        drain_chunk_pool();
        let (_, _, chunks0, chunk_bytes0) = stats();
        crate::block::install_test_layouts();
        let desc = CONS_T;
        let parent = unsafe { new_phase(0) };
        let parent_addr = parent as usize;
        assert_eq!(shareable_parent(), parent);

        let handles: Vec<_> = (0..4)
            .map(|tid| {
                std::thread::spawn(move || {
                    let guard = unsafe { enter_worker_guard(parent_addr as *mut Arena) };
                    let mut out = Vec::new();
                    for i in 0..256usize {
                        let p = unsafe { allocate_ctor(16, field_of(desc), false) }.cast::<i64>();
                        unsafe {
                            p.write(((tid * 1000 + i) as i64) << 1 | 1);
                            p.add(1).write(0);
                        }
                        assert_eq!(crate::block::rc(unsafe { read_header(p.cast()) }), RC_IMMORTAL);
                        out.push(p as usize);
                    }
                    drop(guard);
                    out
                })
            })
            .collect();
        let mut all = Vec::new();
        for h in handles {
            all.extend(h.join().unwrap());
        }
        // All 1024 blocks allocated by workers remain valid and immortal until parent leaves.
        for addr in all {
            assert_eq!(crate::block::rc(unsafe { read_header(addr as *const u8) }), RC_IMMORTAL);
        }
        // Simulate a subsequent parMap marking worker children before exit.
        unsafe { mark_mt_all_active() };
        unsafe { leave(parent) };
        assert!(current().is_null());
        let (_, _, chunks_end, chunk_bytes_end) = stats();
        assert_eq!(chunks_end, chunks0, "all parent and worker chunks accounted for");
        assert_eq!(chunk_bytes_end, chunk_bytes0);
        drain_chunk_pool();
    }

    #[test]
    fn worker_sub_arena_referencing_parent_arena_teardown_under_rc_debug() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let _alone = ARENA_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));
        struct ResetDebug;
        impl Drop for ResetDebug {
            fn drop(&mut self) {
                crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
            }
        }
        let _reset = ResetDebug;
        drain_chunk_pool();
        let (_, _, chunks0, chunk_bytes0) = stats();
        crate::block::install_test_layouts();
        let desc = CONS_T;
        let parent = unsafe { new_phase(0) };
        assert!(!unsafe { (*parent).recycle }, "phase arenas disable recycling under rc_debug");
        let parent_addr = parent as usize;
        // Allocate a counted constructor cell in the parent arena.
        let parent_cell = unsafe { allocate_ctor(16, field_of(desc), false) }.cast::<i64>();
        unsafe {
            parent_cell.write(42i64 << 1 | 1);
            parent_cell.add(1).write(0);
        }
        let parent_cell_word = parent_cell as usize as i64;
        // Allocate a mortal heap Bytes child that the worker cell will also hold.
        let mortal_child = unsafe { crate::block::allocate(16, crate::block::KIND_BYTES, 1, true) };
        let mortal_word = mortal_child as usize as i64;

        let handle = std::thread::spawn(move || {
            let guard = unsafe { enter_worker_guard(parent_addr as *mut Arena) };
            let worker_cell = unsafe { allocate_ctor(16, field_of(desc), false) }.cast::<i64>();
            unsafe {
                worker_cell.write(parent_cell_word);
                worker_cell.add(1).write(mortal_word);
            }
            drop(guard);
        });
        handle.join().unwrap();

        unsafe { leave(parent) };
        assert!(current().is_null());
        let (_, _, chunks_end, chunk_bytes_end) = stats();
        assert_eq!(chunks_end, chunks0, "all parent and worker chunks freed under rc_debug");
        assert_eq!(chunk_bytes_end, chunk_bytes0);
        drain_chunk_pool();
    }
}
