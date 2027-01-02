//! Heap accounting and the heap cap.
//!
//! Every heap allocation a compiled program performs is accounted here:
//! generated code allocates through [`crate::abi::cinch_alloc_raw`] /
//! [`crate::abi::cinch_alloc`] and their shaped siblings, which reach
//! [`alloc_block`] through [`crate::block`], and every runtime-side
//! `Box`/`Vec` (the contents of the `Nat`/`Int`/`Bytes` boxes, bignum
//! limbs, byte buffers, handle tables) goes through the Rust global
//! allocator, which this module replaces with a counting allocator,
//! [`Counting`]. Counting at the global allocator rather than at each
//! boxing call site means no runtime allocation can escape the cap.
//!
//! Both paths place memory the same way: a request of at most
//! [`crate::small::MAX_SMALL`] bytes comes from the calling thread's
//! small-object heap ([`crate::small`]); anything larger, or a request
//! the small heap cannot serve, comes from the system allocator. A free
//! goes back to whichever of the two the address belongs to.
//!
//! Accounting is per allocation, in the bytes requested: a block costs
//! its layout's size (a header block: its header, escape word and
//! payload), not the size class or page it sits in, so the counters and
//! the cap mean what they meant over the system allocator alone. A
//! header block's size is a multiple of 8, so a small one fills its size
//! class exactly and its free is accounted from its page's class. The
//! cumulative counters ([`Tally`]) are kept per thread, on its small
//! heap, with no atomic read-modify-write, and summed when read. The
//! live heap is one process-wide counter that threads reserve from in
//! chunks, so a thread allocating and freeing rarely writes it, while
//! the cap and the stats line's `peak` stay exact ([`Live`]).
//!
//! Environment (read once, without allocating, on the first allocation):
//!
//! * `CINCH_ALLOC_STATS=1`: at process exit write
//!   `cinch-alloc: blocks=<n> bytes=<n> peak=<n> header-blocks=<n>
//!   header-bytes=<n> immortal=<n> freed=<n> live=<n>` to stderr.
//!   `blocks`, `bytes` and `peak` cover every allocation (cumulative
//!   blocks and bytes, peak live bytes). The rest count only Cinch value
//!   blocks, the ones with a header word ([`crate::block`]): cumulative
//!   header blocks and their bytes including the header, how many of them
//!   were born immortal (interned `Symbol` cells; static blocks live in the
//!   data section and are never allocated), how many were freed (by
//!   `cinch_free` or the drop machinery of [`crate::rc`]), and how many
//!   are live (`header-blocks - freed`, immortal ones included).
//!   `blocks - header-blocks` is the runtime's own allocations (limbs,
//!   buffer data, handle tables). The line is written by an `atexit`
//!   handler registered on the first allocation, so it also appears after a
//!   `cinch_panic`/`cinch_blackhole` fault and after a heap or thread
//!   `Exhausted` exit (all of which leave through `exit`), but not after a
//!   signal or a stack `Exhausted` exit (which leaves through `_exit`,
//!   [`crate::stack`]).
//! * `CINCH_HEAP_LIMIT=<n>[K|M|G]`: once the live heap (bytes allocated
//!   and not yet freed, whose high-water mark is the stats line's `peak`)
//!   would exceed `n`, exit `Exhausted` ([`crate::abi::EXIT_EXHAUSTED`])
//!   with `cinch: exhausted: heap (<n> bytes)`, where `<n>` is the live
//!   bytes the failing allocation would have brought the heap to. Unset
//!   means [`DEFAULT_HEAP_LIMIT`] (8 GiB); `0` and values above
//!   [`crate::block::HEAP_LIMIT_MAX`] (64 GiB) clamp to
//!   [`crate::block::HEAP_LIMIT_MAX`]. An unparsable value falls back to
//!   the default rather than disabling the cap.
//! * `CINCH_LEAK_CHECK=1` and `CINCH_RC_DEBUG=1`: the diagnostics of
//!   [`crate::rc`].
//! * `CINCH_ALLOC_KINDS=1`: the allocation census of
//!   [`crate::alloc_kinds`], registered from this module's one read of
//!   the environment and written by the same `atexit` handler as the
//!   stats line: one line per block kind and one per size class. It never
//!   changes what is allocated, and the stats line keeps its format.
//!
//! The cap bounds live bytes, not the lifetime total: reclamation frees
//! blocks as they die, so a program whose live heap stays under the cap
//! runs to completion however much it allocates over its life. The
//! memory the process holds is the live heap plus the small heap's
//! partly used and retained pages. A real allocation failure (the system
//! allocator answering null) is the same `Exhausted` exit, never Rust's
//! `handle_alloc_error` abort, so the global allocator never answers
//! null.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::Relaxed};
use std::sync::LazyLock;

use crate::small::{self, Heap};

/// The cap applied when `CINCH_HEAP_LIMIT` is unset: 8 GiB.
pub const DEFAULT_HEAP_LIMIT: u64 = 8 << 30;

/// The counters of one thread (on its small heap), or of the threads
/// that have none ([`UNHOMED`]). The stats line's values are the sums
/// over every tally.
#[repr(C)]
pub(crate) struct Tally {
    /// Bytes this thread has added to [`Live::reserved`] beyond its own
    /// net allocation, spent before it touches the shared counter again
    /// ([`charge`]). Always 0 in [`UNHOMED`]. Kept first at a fixed ABI
    /// offset for `@cinch.typed.alloc.ctor.{8,16,24}`.
    pub(crate) credit: AtomicU64,
    blocks: AtomicU64,
    bytes: AtomicU64,
    header_blocks: AtomicU64,
    header_bytes: AtomicU64,
    immortal: AtomicU64,
    freed: AtomicU64,
}

impl Tally {
    const fn new() -> Self {
        Tally {
            credit: AtomicU64::new(0),
            blocks: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            header_blocks: AtomicU64::new(0),
            header_bytes: AtomicU64::new(0),
            immortal: AtomicU64::new(0),
            freed: AtomicU64::new(0),
        }
    }
}

/// The tally of allocations made by a thread without a small heap (one
/// setting its heap up, or past its teardown). Shared, so its counters
/// take atomic adds.
static UNHOMED: Tally = Tally::new();

/// The tally a thread counts into: its own heap's, written with plain
/// load-and-store pairs because only the heap's owner writes it, or the
/// shared [`UNHOMED`] one.
struct Counter<'a> {
    tally: &'a Tally,
    owned: bool,
}

impl<'a> Counter<'a> {
    #[inline]
    fn of(local: Option<&'a Heap>) -> Self {
        match local {
            Some(h) => Counter { tally: &h.tally, owned: true },
            None => Counter { tally: &UNHOMED, owned: false },
        }
    }

    #[inline]
    fn add(&self, field: fn(&Tally) -> &AtomicU64, n: u64) {
        let c = field(self.tally);
        if self.owned {
            c.store(c.load(Relaxed).wrapping_add(n), Relaxed);
        } else {
            c.fetch_add(n, Relaxed);
        }
    }
}

/// Allocation assertions on one thread must exclude concurrent test traffic.
#[cfg(test)]
pub(crate) fn local_blocks_allocated() -> u64 {
    small::local().expect("test thread heap").tally.blocks.load(Relaxed)
}

/// Net live header blocks (`header_blocks - freed`) on the calling thread's
/// small heap, excluding concurrent test traffic on other threads.
#[cfg(test)]
pub(crate) fn local_live_blocks() -> i64 {
    let t = &small::local().expect("test thread heap").tally;
    t.header_blocks.load(Relaxed).wrapping_sub(t.freed.load(Relaxed)) as i64
}

/// The sum of one counter over every tally.
fn total(field: fn(&Tally) -> &AtomicU64) -> u64 {
    small::heaps().fold(field(&UNHOMED).load(Relaxed), |n, h| n.wrapping_add(field(&h.tally).load(Relaxed)))
}

/// The process-wide live-heap counter and its high-water mark, on a cache
/// line of their own.
///
/// `reserved` is the live bytes plus every thread's unspent credit
/// ([`Tally::credit`]), so the live heap is `reserved` minus the credits
/// ([`live_now`]). A thread reserves [`CREDIT`] bytes at a time and
/// allocates from its credit with no shared write; a free adds to its
/// credit and hands back the excess over twice [`CREDIT`]. A thread that
/// only churns (allocates and frees as much) never touches `reserved`,
/// which would otherwise be one contended cache line under every
/// allocation of every task thread.
///
/// The credits never hide the cap. While `reserved` stays under it the
/// live heap does too. The first reservation that takes `reserved` past
/// the cap switches the process to [`EXACT`] mode, in which every
/// allocation and free changes `reserved` by its own size and the
/// credits left are frozen, so the check of the live heap against the
/// cap is exact from then on. `CINCH_ALLOC_STATS=1` runs in exact mode
/// from the start, so `peak` is the exact high-water mark of the live
/// heap; otherwise `peak` is the high-water mark of `reserved`, an upper
/// bound on it.
#[repr(align(128))]
struct Live {
    reserved: AtomicU64,
    peak: AtomicU64,
}

static LIVE: Live = Live {
    reserved: AtomicU64::new(0),
    peak: AtomicU64::new(0),
};

/// Bytes a thread reserves from [`Live::reserved`] at a time.
const CREDIT: u64 = 64 << 10;

/// [`MODE`] before the environment is read.
const UNREAD: u8 = 0;
/// Threads charge their credit ([`Live`]).
const BATCHED: u8 = 1;
/// Every allocation and free changes [`Live::reserved`].
const EXACT: u8 = 2;
static MODE: AtomicU8 = AtomicU8::new(UNREAD);

/// The cap as a bound `reserved` is compared with (`1..=HEAP_LIMIT_MAX`),
/// or 0 before the environment is read.
static LIMIT: AtomicU64 = AtomicU64::new(0);

struct Config {
    /// Active heap limit in bytes, always clamped into `1..=HEAP_LIMIT_MAX`.
    limit: u64,
    /// Whether `CINCH_HEAP_LIMIT` was explicitly configured in the environment.
    explicit_limit: bool,
    /// `CINCH_ALLOC_STATS=1`.
    stats: bool,
    /// `CINCH_RC_DEBUG=1`.
    rc_debug: bool,
    /// `CINCH_LEAK_CHECK=1`.
    leak_check: bool,
}

/// The environment, read through `crate::sys::getenv` so
/// initialisation never allocates (it runs inside the allocator).
static CONFIG: LazyLock<Config> = LazyLock::new(|| {
    let stats = env_bytes(c"CINCH_ALLOC_STATS") == Some(b"1");
    if stats {
        crate::sys::atexit(print_stats);
    }
    if env_bytes(c"CINCH_ALLOC_KINDS") == Some(b"1") {
        crate::alloc_kinds::enable();
        crate::sys::atexit(crate::alloc_kinds::print);
    }
    let limit_env = env_bytes(c"CINCH_HEAP_LIMIT");
    let explicit_limit = limit_env.is_some();
    let limit = configured_limit(limit_env);
    Config {
        limit,
        explicit_limit,
        stats,
        rc_debug: env_bytes(c"CINCH_RC_DEBUG") == Some(b"1"),
        leak_check: env_bytes(c"CINCH_LEAK_CHECK") == Some(b"1"),
    }
});

/// Whether `v` is syntactically `<digits>[K|M|G]` (non-empty ASCII digits
/// with an optional binary unit suffix), even if its value overflows `u64`.
fn is_valid_limit_syntax(v: &[u8]) -> bool {
    let digits = match v.last() {
        Some(b'K' | b'k' | b'M' | b'm' | b'G' | b'g') => &v[..v.len() - 1],
        Some(_) => v,
        None => return false,
    };
    !digits.is_empty() && digits.iter().all(u8::is_ascii_digit)
}

// Keep the default-setting rule testable without launching a generated
// program with its heap guard removed. Reading this setting does not
// change CONFIG or allocate memory.
//
// The cap is always in `1..=HEAP_LIMIT_MAX`: a block's count has a fixed
// 35-bit signed width, and `HEAP_LIMIT_MAX` (64 GiB) keeps every reachable
// count clear of its frame markers (`block_kinds.rs`). `0` and any value
// exceeding `HEAP_LIMIT_MAX` clamp to `HEAP_LIMIT_MAX`.
fn configured_limit(setting: Option<&[u8]>) -> u64 {
    let limit = match setting {
        None => DEFAULT_HEAP_LIMIT,
        Some(value) => match parse_limit(value) {
            Some(0) => crate::block::HEAP_LIMIT_MAX,
            Some(n) => n,
            None if is_valid_limit_syntax(value) => crate::block::HEAP_LIMIT_MAX,
            None => DEFAULT_HEAP_LIMIT,
        },
    };
    limit.min(crate::block::HEAP_LIMIT_MAX)
}

static RC_DEBUG_CACHE: AtomicU8 = AtomicU8::new(0);

#[cold]
#[inline(never)]
fn init_rc_debug_cache() -> bool {
    let val = CONFIG.rc_debug;
    RC_DEBUG_CACHE.store(if val { 2 } else { 1 }, Relaxed);
    val
}

/// Whether `CINCH_RC_DEBUG=1`: freed blocks are poisoned and kept, and the
/// count entry points validate headers ([`crate::rc`]).
#[inline(always)]
pub fn rc_debug() -> bool {
    #[cfg(test)]
    if FORCE_RC_DEBUG.with(std::cell::Cell::get) {
        return true;
    }
    match RC_DEBUG_CACHE.load(Relaxed) {
        1 => false,
        2 => true,
        _ => init_rc_debug_cache(),
    }
}

#[cfg(test)]
thread_local! {
    /// Debug mode for the calling test thread only, so a unit test can
    /// observe poisoning without the environment.
    pub(crate) static FORCE_RC_DEBUG: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether `CINCH_LEAK_CHECK=1` ([`crate::rc::cinch_exit_check`]).
pub fn leak_check() -> bool {
    CONFIG.leak_check
}

/// An environment entry's bytes, or `None` when it is unset. The C
/// string is only the caller's spelling: the read itself is
/// `crate::sys::getenv`, and the answer borrows the environment block,
/// so it allocates nothing.
pub(crate) fn env_bytes(name: &std::ffi::CStr) -> Option<&'static [u8]> {
    crate::sys::getenv(name.to_bytes())
}

/// Parse `<digits>[K|M|G]` (binary multiples, either case); also the
/// `CINCH_STACK_SIZE` syntax (`crate::platform::cinch_run_main`).
pub(crate) fn parse_limit(v: &[u8]) -> Option<u64> {
    let (digits, mult) = match v.last()? {
        b'K' | b'k' => (&v[..v.len() - 1], 1u64 << 10),
        b'M' | b'm' => (&v[..v.len() - 1], 1 << 20),
        b'G' | b'g' => (&v[..v.len() - 1], 1 << 30),
        _ => (v, 1),
    };
    if digits.is_empty() {
        return None;
    }
    let mut n: u64 = 0;
    for &d in digits {
        if !d.is_ascii_digit() {
            return None;
        }
        n = n.checked_mul(10)?.checked_add(u64::from(d - b'0'))?;
    }
    n.checked_mul(mult)
}

/// Add `size` bytes to the live heap, exiting `Exhausted` if that takes
/// it past the cap ([`Live`]). Once an `Exhausted` exit is under way the
/// cap no longer applies: the exit path (stderr writes, `atexit`
/// handlers) may still allocate and must not exit twice.
#[inline]
fn charge(local: Option<&Heap>, size: usize) {
    let size = size as u64;
    if let Some(h) = local {
        if MODE.load(Relaxed) == BATCHED {
            let credit = &h.tally.credit;
            let c = credit.load(Relaxed);
            if c >= size {
                credit.store(c - size, Relaxed);
            } else {
                reserve(credit, size - c);
            }
            return;
        }
    }
    charge_exact(size);
}

/// Reserve `need` bytes beyond a thread's spent credit, and a fresh
/// credit with them; past the cap, switch to exact mode and check.
#[cold]
fn reserve(credit: &AtomicU64, need: u64) {
    let add = need + CREDIT;
    let reserved = LIVE.reserved.fetch_add(add, Relaxed) + add;
    credit.store(CREDIT, Relaxed);
    raise_peak(reserved);
    if reserved > LIMIT.load(Relaxed) {
        // Unspent credit could now carry the live heap past the cap
        // unchecked: hand this thread's back and charge exactly from
        // here on.
        MODE.store(EXACT, Relaxed);
        credit.store(0, Relaxed);
        crate::small::sync_fast_sole_heap();
        let reserved = LIVE.reserved.fetch_sub(CREDIT, Relaxed) - CREDIT;
        check_cap(reserved);
    }
}

/// [`charge`] in exact mode, or for a thread without a heap; the first
/// allocation of the process reads the environment here.
#[cold]
fn charge_exact(size: u64) {
    if MODE.load(Relaxed) == UNREAD {
        let config = &*CONFIG;
        LIMIT.store(config.limit, Relaxed);
        let mode = if config.stats { EXACT } else { BATCHED };
        let _ = MODE.compare_exchange(UNREAD, mode, Relaxed, Relaxed);
    }
    let reserved = LIVE.reserved.fetch_add(size, Relaxed) + size;
    raise_peak(reserved);
    if reserved > LIMIT.load(Relaxed) {
        check_cap(reserved);
    }
}

/// `reserved`, the reservation just made, passed the cap: exit
/// `Exhausted` if the live heap it holds did.
#[cold]
fn check_cap(reserved: u64) {
    if crate::abi::exhausting() {
        return;
    }
    let limit = CONFIG.limit;
    let live = reserved.saturating_sub(credits());
    if live > limit {
        crate::abi::exhausted(crate::abi::Resource::Heap(live));
    }
}

#[inline]
fn raise_peak(v: u64) {
    // Most reservations leave the mark alone; reading it first keeps them
    // from writing its cache line.
    if v > LIVE.peak.load(Relaxed) {
        LIVE.peak.fetch_max(v, Relaxed);
    }
}

/// Every thread's unspent credit.
fn credits() -> u64 {
    small::heaps().fold(0, |n, h| n.wrapping_add(h.tally.credit.load(Relaxed)))
}

/// The live heap: reserved bytes less unspent credit.
fn live_now() -> u64 {
    LIVE.reserved.load(Relaxed).saturating_sub(credits())
}

/// Take `size` freed bytes off the live heap.
#[inline]
fn discharge(local: Option<&Heap>, size: usize) {
    let size = size as u64;
    if let Some(h) = local {
        if MODE.load(Relaxed) == BATCHED {
            let credit = &h.tally.credit;
            let c = credit.load(Relaxed) + size;
            if c <= 2 * CREDIT {
                credit.store(c, Relaxed);
            } else {
                credit.store(CREDIT, Relaxed);
                LIVE.reserved.fetch_sub(c - CREDIT, Relaxed);
            }
            return;
        }
    }
    LIVE.reserved.fetch_sub(size, Relaxed);
}

/// Hand the unspent credit of `tally`, a heap whose thread is exiting,
/// back to the live-heap counter.
pub(crate) fn release_credit(tally: &Tally) {
    let c = tally.credit.load(Relaxed);
    if c != 0 {
        tally.credit.store(0, Relaxed);
        LIVE.reserved.fetch_sub(c, Relaxed);
    }
}

/// Count one allocation of `size` bytes (and, when `header` holds
/// whether it is immortal, one header block), then add it to the live
/// heap: the single accounting point for every heap allocation.
#[inline]
fn account(local: Option<&Heap>, size: usize, header: Option<bool>) {
    record_thread_alloc();
    let count = Counter::of(local);
    count.add(|t| &t.blocks, 1);
    count.add(|t| &t.bytes, size as u64);
    if let Some(immortal) = header {
        count.add(|t| &t.header_blocks, 1);
        count.add(|t| &t.header_bytes, size as u64);
        if immortal {
            count.add(|t| &t.immortal, 1);
        }
    }
    charge(local, size);
}

/// Charge `LIVE.reserved` once when a scoped heap claims a dynamic OS backing
/// chunk or slab (single-layer accounting: sub-carves from that chunk/slab do
/// not double-charge `LIVE.reserved`, and static `.bss` slabs charge 0).
#[inline]
pub(crate) fn charge_backing(bytes: usize) {
    if bytes == 0 {
        return;
    }
    charge(small::local(), bytes);
}

/// Fallible [`charge_backing`]: returns `false` (without exiting `Exhausted`)
/// if adding `bytes` to the live heap would exceed `CINCH_HEAP_LIMIT`.
pub(crate) fn try_charge_backing(bytes: usize) -> bool {
    if bytes == 0 {
        return true;
    }
    let size = bytes as u64;
    if MODE.load(Relaxed) == UNREAD {
        let config = &*CONFIG;
        LIMIT.store(config.limit, Relaxed);
        let mode = if config.stats { EXACT } else { BATCHED };
        let _ = MODE.compare_exchange(UNREAD, mode, Relaxed, Relaxed);
    }
    let limit = LIMIT.load(Relaxed);
    let reserved = LIVE.reserved.fetch_add(size, Relaxed) + size;
    if reserved > limit {
        let live = reserved.saturating_sub(credits());
        if live > limit {
            LIVE.reserved.fetch_sub(size, Relaxed);
            return false;
        }
    }
    raise_peak(reserved);
    true
}

/// Release `bytes` previously charged via [`charge_backing`] / [`try_charge_backing`].
#[inline]
pub(crate) fn discharge_backing(bytes: usize) {
    if bytes == 0 {
        return;
    }
    discharge(small::local(), bytes);
}

/// Account a header block sub-carved from an already-charged backing chunk/slab
/// (or a static `.bss` slab): records block/byte tallies for `CINCH_ALLOC_STATS`
/// and `CINCH_LEAK_CHECK` without double-charging `LIVE.reserved`.
#[inline]
pub(crate) fn account_subcarve_header(local: Option<&Heap>, size: usize) {
    record_thread_alloc();
    let count = Counter::of(local);
    count.add(|t| &t.blocks, 1);
    count.add(|t| &t.bytes, size as u64);
    count.add(|t| &t.header_blocks, 1);
    count.add(|t| &t.header_bytes, size as u64);
}

/// Fold `count` `RC_IMMORTAL` bump-arena blocks (`bytes` total) into
/// `blocks`/`bytes`/`header_blocks`/`header_bytes`/`freed` once at teardown
/// (zero per-block atomic overhead during bump execution, exact stats & leak check).
#[inline]
pub(crate) fn fold_arena_blocks(count: u64, bytes: u64) {
    if count == 0 {
        return;
    }
    let c = Counter::of(small::local());
    c.add(|t| &t.blocks, count);
    c.add(|t| &t.bytes, bytes);
    c.add(|t| &t.header_blocks, count);
    c.add(|t| &t.header_bytes, bytes);
    c.add(|t| &t.freed, count);
}

/// Record that an existing mortal header block was promoted to `RC_IMMORTAL`
/// for process lifetime (e.g. `#[global-heap]`'s internal `Slab` descriptor or
/// retained closures), keeping `CINCH_LEAK_CHECK=1` exact.
#[inline]
pub(crate) fn account_immortal_promotion() {
    Counter::of(small::local()).add(|t| &t.immortal, 1);
}

// ===========================================================================
// Replaceable `#[global-allocator]` / `#[global-heap]` policy hooks
// ===========================================================================

/// Built-in small-object allocator + OS system fallback (default).
const MODE_DEFAULT: u8 = 0;
/// Bypass small-object allocator; route directly to OS `System` under `Counting`.
const MODE_SYSTEM: u8 = 1;
/// Custom user-supplied `#[global-allocator]` hooks (`alloc`, `free`, optional `realloc`).
const MODE_CUSTOM: u8 = 2;
/// Installed `#[global-heap]` (`mem/heap.Heap`) strategy.
const MODE_GLOBAL_HEAP: u8 = 3;

static GLOBAL_ALLOC_MODE: AtomicU8 = AtomicU8::new(MODE_DEFAULT);
/// Active optional allocation hooks (arena phase, scoped allocator, startup pool,
/// non-default global allocator, alloc_kinds census, thread alloc counters).
/// Zero in the common case so `allocate_ctor_fixed` executes a single check.
static SLOW_ALLOC_HOOKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
// Only the sampler can use the small allocator directly while a hook is
// active. A concurrent census, arena or allocator must still take precedence.
const SAMPLE_ALLOC: usize = 1 << (usize::BITS - 1);

pub(crate) fn sample_allocations(enabled: bool) {
    use std::sync::atomic::Ordering::Release;
    if enabled {
        SLOW_ALLOC_HOOKS.fetch_or(SAMPLE_ALLOC, Release);
    } else {
        SLOW_ALLOC_HOOKS.fetch_and(!SAMPLE_ALLOC, Release);
    }
    crate::small::sync_fast_sole_heap();
}

/// Sticky flag set once any custom/scoped/startup pool has been activated so
/// `free_block` never skips pool ownership checks for blocks allocated before
/// a pool deactivated, while staying zero on the default hot path.
static SLOW_FREE_HOOKS: AtomicU8 = AtomicU8::new(0);
const OWNERSHIP_CHECKS: u8 = 1;
const TRACK_LIFETIMES: u8 = 2;

pub(crate) fn track_lifetimes(enabled: bool) {
    use std::sync::atomic::Ordering::Release;
    if enabled {
        SLOW_FREE_HOOKS.fetch_or(TRACK_LIFETIMES, Release);
    } else {
        SLOW_FREE_HOOKS.fetch_and(!TRACK_LIFETIMES, Release);
    }
}

/// Whether per-thread TLS inline allocation (`CINCH_TLS_FAST_HEAP` +
/// `CINCH_FAST_ALLOC_ENABLED`) is permitted: requires zero active slow hooks,
/// `MODE == BATCHED`, and no `CINCH_ALLOC_STATS`, `CINCH_LEAK_CHECK`,
/// `CINCH_RC_DEBUG`, or explicit `CINCH_HEAP_LIMIT`. Arena entry/exit is
/// tracked per-thread by nulling/restoring `CINCH_TLS_FAST_HEAP` locally in
/// `arena::replace_current`, so other threads remain unaffected.
pub(crate) fn tls_inline_alloc_allowed() -> bool {
    if SLOW_ALLOC_HOOKS.load(Relaxed) != 0 {
        return false;
    }
    let c = &*CONFIG;
    if c.stats || c.leak_check || c.rc_debug || c.explicit_limit {
        return false;
    }
    if MODE.load(Relaxed) == UNREAD {
        LIMIT.store(c.limit, Relaxed);
        let _ = MODE.compare_exchange(UNREAD, BATCHED, Relaxed, Relaxed);
    }
    MODE.load(Relaxed) == BATCHED
}

/// Whether generated code may pop directly from `CINCH_FAST_SOLE_HEAP_V2`:
/// requires [`tls_inline_alloc_allowed`] and no active process-wide arena.
pub(crate) fn inline_alloc_allowed() -> bool {
    !crate::arena::is_active() && tls_inline_alloc_allowed()
}

#[inline(always)]
pub(crate) fn fast_free_enabled() -> bool {
    SLOW_FREE_HOOKS.load(Relaxed) == 0
}

#[inline]
pub(crate) fn inc_slow_alloc_hooks() {
    SLOW_ALLOC_HOOKS.fetch_add(1, std::sync::atomic::Ordering::Release);
    crate::small::sync_fast_sole_heap();
}

#[inline]
pub(crate) fn dec_slow_alloc_hooks() {
    SLOW_ALLOC_HOOKS.fetch_sub(1, std::sync::atomic::Ordering::Release);
    crate::small::sync_fast_sole_heap();
}

#[inline]
pub(crate) fn mark_slow_free_hooks() {
    SLOW_FREE_HOOKS.fetch_or(OWNERSHIP_CHECKS, std::sync::atomic::Ordering::Release);
}

/// Fast path for small header-block allocation when only the optional sampler may be active.
/// Returns `Some(base)` served directly from the thread-local `small::Heap`
/// (already accounted against `Tally` and `CINCH_HEAP_LIMIT`), or `None` to
/// fall back to the general path.
#[inline(always)]
pub(crate) unsafe fn alloc_block_fast_small(total: usize, header: u64) -> Option<*mut u8> {
    let hooks = SLOW_ALLOC_HOOKS.load(Relaxed);
    if hooks & !SAMPLE_ALLOC != 0 {
        return None;
    }
    let local = small::local()?;
    if local.in_arena.get() {
        return None;
    }
    let class = small::class_of(total, 8)?;
    let base = unsafe { local.alloc(class) };
    if base.is_null() {
        return None;
    }
    let count = Counter::of(Some(local));
    count.add(|t| &t.blocks, 1);
    count.add(|t| &t.bytes, total as u64);
    count.add(|t| &t.header_blocks, 1);
    count.add(|t| &t.header_bytes, total as u64);
    charge(Some(local), total);
    if hooks != 0 {
        // The header is still in a register here. Never read uninitialized storage.
        crate::otel::sample_small(&local.profile, total, base.wrapping_add(crate::block::HEADER_BYTES), header);
    }
    Some(base)
}
static CUSTOM_ALLOC_FN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static CUSTOM_FREE_FN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static CUSTOM_REALLOC_FN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

type CustomAllocFn = extern "C" fn(u64, u64) -> u64;
type CustomFreeFn = extern "C" fn(u64, u64, u64) -> i64;
type CustomReallocFn = extern "C" fn(u64, u64, u64, u64) -> u64;

/// Select the OS system allocator directly (under `Counting` accounting),
/// bypassing the small-object allocator (`#[global-allocator("system")]`).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_global_allocator_set_system() {
    let prev = GLOBAL_ALLOC_MODE.swap(MODE_SYSTEM, std::sync::atomic::Ordering::AcqRel);
    if prev == MODE_DEFAULT {
        inc_slow_alloc_hooks();
    }
    mark_slow_free_hooks();
}

/// Install custom global allocator hooks (`alloc`, `free`, optional `realloc`
/// which may be `0`) before user `main` executes (`#[global-allocator("alloc")]` /
/// `#[global-allocator("free")]`).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_global_allocator_install(
    alloc_fn: *const (),
    free_fn: *const (),
    realloc_fn: *const (),
) {
    let alloc_addr = alloc_fn as usize;
    let free_addr = free_fn as usize;
    let realloc_addr = realloc_fn as usize;
    if alloc_addr == 0 || free_addr == 0 {
        crate::abi::panic_exit(b"compiler bug: global allocator requires both alloc and free hooks");
    }
    CUSTOM_ALLOC_FN.store(alloc_addr, std::sync::atomic::Ordering::Release);
    CUSTOM_FREE_FN.store(free_addr, std::sync::atomic::Ordering::Release);
    CUSTOM_REALLOC_FN.store(realloc_addr, std::sync::atomic::Ordering::Release);
    let prev = GLOBAL_ALLOC_MODE.swap(MODE_CUSTOM, std::sync::atomic::Ordering::AcqRel);
    if prev == MODE_DEFAULT {
        inc_slow_alloc_hooks();
    }
    mark_slow_free_hooks();
}

/// Inspect the installed global allocator mode (`0=default`, `1=system`, `2=custom`, `3=pool`).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_global_allocator_mode() -> i64 {
    if crate::pool::startup_configured() {
        return 3;
    }
    i64::from(GLOBAL_ALLOC_MODE.load(std::sync::atomic::Ordering::Acquire))
}

/// Backing source tag stored in the low 2 bits of the global-prefix metadata word.
pub(crate) const RAW_SRC_SYSTEM: usize = 0;
pub(crate) const RAW_SRC_CUSTOM: usize = 1;
pub(crate) const RAW_SRC_STARTUP_POOL: usize = 2;

/// Read the inline byte size of any non-`small`, non-`startup_pool` header block
/// returned by [`alloc_block`].
///
/// Word at `base - 8` is `(layout_size << 1) | is_scoped_bit`:
/// - `bit 0 == 0`: global prefixed block (`alloc_global_prefixed`)
/// - `bit 0 == 1`: scoped allocator block (`allocator::ScopedBlockMeta`)
///
/// # Safety
///
/// `base` must be a live non-`small`, non-`startup_pool` block returned by [`alloc_block`].
#[inline(always)]
pub(crate) unsafe fn prefixed_block_bytes(base: *const u8) -> usize {
    ((unsafe { base.sub(8).cast::<u64>().read() }) >> 1) as usize
}

#[inline]
unsafe fn call_custom_alloc_nullable(size: usize, align: usize) -> *mut u8 {
    let f_addr = CUSTOM_ALLOC_FN.load(std::sync::atomic::Ordering::Acquire);
    let f: CustomAllocFn = unsafe { std::mem::transmute(f_addr) };
    f(size as u64, align.max(8) as u64) as usize as *mut u8
}

#[inline]
unsafe fn call_custom_alloc(size: usize, align: usize, zeroed: bool) -> *mut u8 {
    let p = granted(unsafe { call_custom_alloc_nullable(size, align) });
    if zeroed {
        unsafe { p.write_bytes(0, size) };
    }
    p
}

#[inline]
unsafe fn call_custom_free(ptr: *mut u8, size: usize, align: usize) {
    let f_addr = CUSTOM_FREE_FN.load(std::sync::atomic::Ordering::Acquire);
    let f: CustomFreeFn = unsafe { std::mem::transmute(f_addr) };
    f(ptr as usize as u64, size as u64, align.max(8) as u64);
}

/// Allocate raw unaccounted backing bytes from the active global backing policy
/// (startup pool, custom global hooks, or OS system allocator), returning
/// `(ptr, RAW_SRC_*)` or `(null, 0)` on exhaustion.
pub(crate) unsafe fn alloc_unaccounted_global_raw(size: usize, align: usize) -> (*mut u8, usize) {
    let align = align.max(8);
    if crate::pool::startup_active() {
        let p = crate::pool::startup_try_alloc(size, align, false);
        return (p, RAW_SRC_STARTUP_POOL);
    }
    if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_CUSTOM {
        let p = unsafe { call_custom_alloc_nullable(size, align) };
        return (p, RAW_SRC_CUSTOM);
    }
    let Ok(layout) = Layout::from_size_align(size, align) else {
        return (std::ptr::null_mut(), RAW_SRC_SYSTEM);
    };
    (unsafe { System.alloc(layout) }, RAW_SRC_SYSTEM)
}

/// Free raw unaccounted backing bytes previously obtained from [`alloc_unaccounted_global_raw`].
pub(crate) unsafe fn free_unaccounted_global_raw(
    raw: *mut u8,
    size: usize,
    align: usize,
    src_tag: usize,
) {
    let align = align.max(8);
    match src_tag {
        RAW_SRC_STARTUP_POOL => {
            let _ = unsafe { crate::pool::startup_free(raw) };
        }
        RAW_SRC_CUSTOM => {
            unsafe { call_custom_free(raw, size, align) };
        }
        _ => {
            if let Ok(layout) = Layout::from_size_align(size, align) {
                unsafe { System.dealloc(raw, layout) };
            }
        }
    }
}

/// Fast default-mode allocation from `local` small heap, falling back to OS system.
#[inline(always)]
unsafe fn place_default(local: Option<&Heap>, layout: Layout, zeroed: bool) -> *mut u8 {
    if let (Some(heap), Some(class)) = (local, small::class_of(layout.size(), layout.align())) {
        let p = unsafe { heap.alloc(class) };
        if !p.is_null() {
            if zeroed {
                unsafe { p.write_bytes(0, layout.size()) };
            }
            return p;
        }
    }
    unsafe { place_system(layout, zeroed) }
}

/// Memory for `layout`, already accounted: startup pool if active, else
/// custom/system global allocator if installed, else small block from `local`,
/// otherwise OS system allocator. Never null.
#[inline(always)]
unsafe fn place(local: Option<&Heap>, layout: Layout, zeroed: bool) -> *mut u8 {
    if crate::pool::startup_active() {
        return crate::pool::startup_alloc(layout.size(), layout.align(), zeroed);
    }
    match GLOBAL_ALLOC_MODE.load(Relaxed) {
        MODE_CUSTOM => return unsafe { call_custom_alloc(layout.size(), layout.align(), zeroed) },
        MODE_SYSTEM => return unsafe { place_system(layout, zeroed) },
        _ => {}
    }
    unsafe { place_default(local, layout, zeroed) }
}

/// [`place`] from the system allocator.
#[inline(never)]
unsafe fn place_system(layout: Layout, zeroed: bool) -> *mut u8 {
    granted(unsafe {
        if zeroed {
            System.alloc_zeroed(layout)
        } else {
            System.alloc(layout)
        }
    })
}

/// Allocate a global non-`small`, non-`startup_pool` block prefixed with two
/// words `[meta_word, size << 1]` immediately before `base` so both
/// `payload_bytes` and `free_block` execute in $O(1)$ with zero side tables.
#[inline(never)]
unsafe fn alloc_global_prefixed(layout: Layout, zeroed: bool) -> *mut u8 {
    let size = layout.size();
    let align = layout.align().max(8);
    let prefix_pad = 16usize.max(align);
    let Some(total) = size.checked_add(prefix_pad) else {
        request_too_large(size);
    };
    let (raw, src_tag) = if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_CUSTOM {
        (unsafe { call_custom_alloc(total, align, false) }, RAW_SRC_CUSTOM)
    } else {
        let Ok(prefixed) = Layout::from_size_align(total, align) else {
            request_too_large(total);
        };
        (unsafe { place_system(prefixed, false) }, RAW_SRC_SYSTEM)
    };
    let base = unsafe { raw.add(prefix_pad) };
    unsafe {
        base.sub(16).cast::<u64>().write(((align as u64) << 2) | (src_tag as u64));
        base.sub(8).cast::<u64>().write((size as u64) << 1);
        if zeroed {
            base.write_bytes(0, size);
        }
    }
    base
}

#[inline]
unsafe fn free_global_prefixed(base: *mut u8) -> usize {
    let size = ((unsafe { base.sub(8).cast::<u64>().read() }) >> 1) as usize;
    let meta_word = unsafe { base.sub(16).cast::<u64>().read() };
    let src_tag = (meta_word & 3) as usize;
    let align = ((meta_word >> 2) as usize).max(8);
    let prefix_pad = 16usize.max(align);
    let total = size + prefix_pad;
    let raw = unsafe { base.sub(prefix_pad) };
    unsafe { free_unaccounted_global_raw(raw, total, align, src_tag) };
    size
}

/// Mark that a custom `#[global-heap]` strategy has been installed, nulling
/// `CINCH_FAST_SOLE_HEAP_V2` and enabling ownership checks on free.
pub(crate) fn activate_global_heap_mode() {
    let prev = GLOBAL_ALLOC_MODE.swap(MODE_GLOBAL_HEAP, std::sync::atomic::Ordering::AcqRel);
    if prev == MODE_DEFAULT {
        inc_slow_alloc_hooks();
    }
    mark_slow_free_hooks();
    crate::small::sync_fast_sole_heap();
}

/// Deactivate `#[global-heap]` mode (used by unit tests restoring default state).
#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn deactivate_global_heap_mode() {
    let prev = GLOBAL_ALLOC_MODE.swap(MODE_DEFAULT, std::sync::atomic::Ordering::AcqRel);
    if prev == MODE_GLOBAL_HEAP {
        dec_slow_alloc_hooks();
    }
    crate::small::sync_fast_sole_heap();
}

/// Allocate directly on the root depth-0 heap (bypassing any active scoped
/// allocator), used for root-pinned kinds (`KIND_SYM`, `KIND_TVAR`, `KIND_MVAR`,
/// `KIND_BYTES_MAPPED`, `KIND_ATOMIC`, `KIND_RWLOCK`, `KIND_CHANNEL`,
/// `KIND_SELECT`, `KIND_FINALIZED`).
#[inline]
pub(crate) unsafe fn alloc_block_root(layout: Layout, immortal: bool, zeroed: bool) -> *mut u8 {
    let local = small::local();
    if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_GLOBAL_HEAP {
        if let Some((p, charge_live)) = unsafe { crate::allocator::alloc_global_heap_mortal(layout, zeroed) } {
            if charge_live {
                account(local, layout.size(), Some(immortal));
            } else {
                account_subcarve_header(local, layout.size());
                if immortal {
                    Counter::of(local).add(|t| &t.immortal, 1);
                }
            }
            return p;
        }
    }
    account(local, layout.size(), Some(immortal));
    if crate::pool::startup_active() {
        return crate::pool::startup_alloc(layout.size(), layout.align(), zeroed);
    }
    if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_DEFAULT {
        if let (Some(heap), Some(class)) = (local, small::class_of(layout.size(), layout.align())) {
            let p = unsafe { heap.alloc(class) };
            if !p.is_null() {
                if zeroed {
                    unsafe { p.write_bytes(0, layout.size()) };
                }
                return p;
            }
        }
    }
    unsafe { alloc_global_prefixed(layout, zeroed) }
}

/// Allocate a header block directly inside `target` (`null` = root depth-0 heap).
#[inline]
pub(crate) unsafe fn alloc_block_in(
    target: *mut crate::allocator::ScopedAllocator,
    layout: Layout,
    zeroed: bool,
) -> *mut u8 {
    if target.is_null() {
        return unsafe { alloc_block_root(layout, false, zeroed) };
    }
    let local = small::local();
    if let Some((p, charge_live)) = unsafe { crate::allocator::alloc_mortal_in(target, layout, zeroed) } {
        if charge_live {
            account(local, layout.size(), Some(false));
        } else {
            account_subcarve_header(local, layout.size());
        }
        return p;
    }
    unsafe { alloc_block_root(layout, false, zeroed) }
}

/// Fallible header-block allocation (returns null on OOM / limit exceeded
/// instead of exiting `Exhausted` or longjmping, for `bytes/try-new` and
/// `slots/try-grow`).
pub(crate) unsafe fn try_alloc_block(
    target: Option<*mut crate::allocator::ScopedAllocator>,
    layout: Layout,
    zeroed: bool,
) -> *mut u8 {
    let local = small::local();
    let eff_target = match target {
        Some(t) => t,
        None => crate::allocator::current(),
    };
    if !eff_target.is_null() {
        if let Some((p, charge_live)) =
            unsafe { crate::allocator::try_alloc_mortal_in(eff_target, layout, zeroed) }
        {
            if p.is_null() {
                return std::ptr::null_mut();
            }
            if charge_live {
                if !try_charge_backing(layout.size()) {
                    let _ = unsafe { crate::allocator::free_scoped_block(p) };
                    return std::ptr::null_mut();
                }
                account_subcarve_header(local, layout.size());
            } else {
                account_subcarve_header(local, layout.size());
            }
            return p;
        }
    }
    if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_GLOBAL_HEAP {
        if let Some((p, charge_live)) =
            unsafe { crate::allocator::try_alloc_global_heap_mortal(layout, zeroed) }
        {
            if p.is_null() {
                return std::ptr::null_mut();
            }
            if charge_live {
                if !try_charge_backing(layout.size()) {
                    let _ = unsafe { crate::allocator::free_scoped_block(p) };
                    return std::ptr::null_mut();
                }
            }
            account_subcarve_header(local, layout.size());
            return p;
        }
    }
    if !try_charge_backing(layout.size()) {
        return std::ptr::null_mut();
    }
    let p = if crate::pool::startup_active() {
        crate::pool::startup_try_alloc(layout.size(), layout.align(), zeroed)
    } else if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_DEFAULT {
        if let (Some(heap), Some(class)) = (local, small::class_of(layout.size(), layout.align())) {
            let sp = unsafe { heap.alloc(class) };
            if !sp.is_null() {
                if zeroed {
                    unsafe { sp.write_bytes(0, layout.size()) };
                }
                sp
            } else {
                unsafe { try_alloc_global_prefixed(layout, zeroed) }
            }
        } else {
            unsafe { try_alloc_global_prefixed(layout, zeroed) }
        }
    } else {
        unsafe { try_alloc_global_prefixed(layout, zeroed) }
    };
    if p.is_null() {
        discharge_backing(layout.size());
        return std::ptr::null_mut();
    }
    account_subcarve_header(local, layout.size());
    p
}

#[inline(never)]
unsafe fn try_alloc_global_prefixed(layout: Layout, zeroed: bool) -> *mut u8 {
    let size = layout.size();
    let align = layout.align().max(8);
    let prefix_pad = 16usize.max(align);
    let Some(total) = size.checked_add(prefix_pad) else {
        return std::ptr::null_mut();
    };
    let (raw, src_tag) = if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_CUSTOM {
        (unsafe { call_custom_alloc_nullable(total, align) }, RAW_SRC_CUSTOM)
    } else {
        let Ok(prefixed) = Layout::from_size_align(total, align) else {
            return std::ptr::null_mut();
        };
        (unsafe { System.alloc(prefixed) }, RAW_SRC_SYSTEM)
    };
    if raw.is_null() {
        return std::ptr::null_mut();
    }
    let base = unsafe { raw.add(prefix_pad) };
    unsafe {
        base.sub(16).cast::<u64>().write(((align as u64) << 2) | (src_tag as u64));
        base.sub(8).cast::<u64>().write((size as u64) << 1);
        if zeroed {
            base.write_bytes(0, size);
        }
    }
    base
}

/// Allocate and account the backing memory of a header block of
/// `layout` (8-byte aligned, a multiple of 8 bytes). It counts as one
/// allocation and one header block, immortal or not. Allocation failure
/// is the heap `Exhausted` exit, so the answer is never null.
///
/// # Safety
///
/// The caller writes every byte it later reads (unless `zeroed`).
#[inline]
pub(crate) unsafe fn alloc_block(layout: Layout, immortal: bool, zeroed: bool) -> *mut u8 {
    let local = small::local();
    if !immortal {
        if let Some((p, charge_live)) = unsafe { crate::allocator::alloc_mortal(layout, zeroed) } {
            if charge_live {
                account(local, layout.size(), Some(false));
            } else {
                account_subcarve_header(local, layout.size());
            }
            return p;
        }
    }
    unsafe { alloc_block_root(layout, immortal, zeroed) }
}

/// Allocate raw zeroed memory from the active global backing allocator (bypassing
/// `small::Heap` so raw buffers never collide with small slab ownership) while
/// still accounting against `CINCH_HEAP_LIMIT` and `CINCH_ALLOC_STATS`.
pub(crate) unsafe fn alloc_raw_system(layout: Layout) -> *mut u8 {
    let local = small::local();
    account(local, layout.size(), None);
    let (p, _) = unsafe { alloc_unaccounted_global_raw(layout.size(), layout.align()) };
    if p.is_null() {
        discharge(local, layout.size());
    } else {
        unsafe { p.write_bytes(0, layout.size()) };
    }
    p
}

/// Free raw memory obtained from [`alloc_raw_system`].
pub(crate) unsafe fn free_raw_system(ptr: *mut u8, layout: Layout) {
    let local = small::local();
    discharge(local, layout.size());
    if crate::pool::startup_owns(ptr) {
        let _ = unsafe { crate::pool::startup_free(ptr) };
    } else if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_CUSTOM {
        unsafe { call_custom_free(ptr, layout.size(), layout.align()) };
    } else {
        unsafe { System.dealloc(ptr, layout) };
    }
}

/// Free the backing memory at `base` of a header block from
/// [`alloc_block`], counting the header block freed.
///
/// # Safety
///
/// `base` is the start of a live block [`alloc_block`] returned, not
/// used again.
#[inline]
pub(crate) fn finish_release_batch(local: Option<&Heap>, blocks: u64, bytes: usize) {
    if blocks != 0 {
        Counter::of(local).add(|t| &t.freed, blocks);
        #[cfg(test)]
        THREAD_FREED.with(|c| c.set(c.get() + blocks));
    }
    if bytes != 0 {
        discharge(local, bytes);
    }
}

#[inline(always)]
pub(crate) unsafe fn try_free_small_fast(
    local: Option<&Heap>,
    base: *mut u8,
    batch: Option<&mut small::RemoteBatch>,
) -> bool {
    if fast_free_enabled() && small::owns(base) {
        count_freed(local);
        discharge(local, unsafe { small::block_size(base) });
        unsafe { small::free_in_batch(base, local, batch) };
        true
    } else {
        false
    }
}

#[inline(always)]
pub(crate) unsafe fn free_block(local: Option<&Heap>, base: *mut u8, _layout: impl FnOnce() -> Layout) {
    count_freed(local);
    let fast = fast_free_enabled();
    if fast && small::owns(base) {
        discharge(local, unsafe { small::block_size(base) });
        unsafe { small::free(base, local) };
    } else {
        unsafe { free_block_fallback(local, base, fast) };
    }
}

// Keep allocator dispatch off the small-block release path. Every non-`small`,
// non-`startup_pool` block carries an inline O(1) prefix at `base - 8`.
#[inline(never)]
unsafe fn free_block_fallback(local: Option<&Heap>, base: *mut u8, fast: bool) {
    if fast {
        let freed = unsafe { free_global_prefixed(base) };
        discharge(local, freed);
        return;
    }
    if crate::allocator::is_overlapping_scoped_base(base) {
        let (freed, discharge_live) = unsafe { crate::allocator::free_scoped_block(base) };
        if discharge_live {
            discharge(local, freed);
        }
    } else if small::owns(base) {
        discharge(local, unsafe { small::block_size(base) });
        unsafe { small::free(base, local) };
    } else if crate::pool::startup_owns(base) {
        let freed = unsafe { crate::pool::startup_free(base) };
        discharge(local, freed);
    } else {
        let tag_word = unsafe { base.sub(8).cast::<u64>().read() };
        if (tag_word & 1) != 0 {
            let (freed, discharge_live) = unsafe { crate::allocator::free_scoped_block(base) };
            if discharge_live {
                discharge(local, freed);
            }
        } else {
            let freed = unsafe { free_global_prefixed(base) };
            discharge(local, freed);
        }
    }
}

/// The system allocator answered null for an allocation already counted
/// by [`account`]: the `Exhausted` exit, reporting the live bytes the
/// program asked to hold. A failure on the exit path itself leaves at
/// once with the same code.
fn refused() -> ! {
    if crate::abi::exhausting() {
        crate::abi::exhausted_again();
    }
    crate::abi::exhausted(crate::abi::Resource::Heap(live_now()))
}

/// A request of `size` bytes that no allocation can satisfy (its size
/// does not fit an allocation layout): the same `Exhausted` exit, with
/// the live bytes it would have brought the heap to.
pub(crate) fn request_too_large(size: usize) -> ! {
    let n = live_now().saturating_add(size as u64);
    crate::abi::exhausted(crate::abi::Resource::Heap(n))
}

/// Record that a header block was freed without returning its memory (a
/// debug-mode quarantine); [`free_block`] counts the others.
pub fn account_block_free() {
    count_freed(small::local());
}

#[inline]
fn count_freed(local: Option<&Heap>) {
    Counter::of(local).add(|t| &t.freed, 1);
    #[cfg(test)]
    THREAD_FREED.with(|c| c.set(c.get() + 1));
}

pub(crate) static THREAD_COUNTERS_ENABLED: AtomicBool = AtomicBool::new(false);

#[inline]
pub(crate) fn enable_thread_counters() {
    if !THREAD_COUNTERS_ENABLED.swap(true, std::sync::atomic::Ordering::AcqRel) {
        inc_slow_alloc_hooks();
    }
}

thread_local! {
    /// Cumulative heap allocations performed on the calling OS thread,
    /// read by `cinch_engine_thread_alloc_count` and reset by
    /// `cinch_engine_thread_counters_reset`.
    static THREAD_ALLOC_COUNT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[inline]
fn record_thread_alloc() {
    if THREAD_COUNTERS_ENABLED.load(Relaxed) {
        let _ = THREAD_ALLOC_COUNT.try_with(|c| c.set(c.get().wrapping_add(1)));
    }
}

/// Cumulative heap allocations performed by the calling OS thread since
/// thread start or the last [`reset_thread_alloc_count`].
pub(crate) fn thread_alloc_count() -> u64 {
    THREAD_ALLOC_COUNT.try_with(std::cell::Cell::get).unwrap_or(0)
}

/// Reset the calling OS thread's heap allocation counter to zero.
pub(crate) fn reset_thread_alloc_count() {
    enable_thread_counters();
    let _ = THREAD_ALLOC_COUNT.try_with(|c| c.set(0));
}

#[cfg(test)]
thread_local! {
    static THREAD_FREED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The header blocks the calling test thread has freed: the global
/// counter also counts the tests running beside it.
#[cfg(test)]
pub(crate) fn thread_freed() -> u64 {
    THREAD_FREED.with(std::cell::Cell::get)
}

/// The header blocks the calling test thread has allocated, and the
/// immortal ones among them: its own tally, so a test beside it cannot
/// disturb the count ([`thread_freed`]'s reason).
#[cfg(test)]
pub(crate) fn thread_header_blocks() -> (u64, u64) {
    match small::local() {
        Some(heap) => (
            heap.tally.header_blocks.load(Relaxed),
            heap.tally.immortal.load(Relaxed),
        ),
        None => (0, 0),
    }
}

/// Held by the unit tests whose allocation volume would disturb a
/// live-bytes measurement running beside them.
#[cfg(test)]
pub(crate) static TEST_HEAVY: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Snapshot `(header_blocks, header_bytes, immortal, freed)`.
pub fn block_stats() -> (u64, u64, u64, u64) {
    (
        total(|t| &t.header_blocks),
        total(|t| &t.header_bytes),
        total(|t| &t.immortal),
        total(|t| &t.freed),
    )
}

/// Header blocks allocated and not freed, immortal ones included.
pub fn live_blocks() -> u64 {
    let (hblocks, _, _, freed) = block_stats();
    hblocks.saturating_sub(freed)
}

/// Snapshot `(blocks, bytes, current, peak)`: `current` is the live heap,
/// `peak` its high-water mark as [`Live`] describes (exact under
/// `CINCH_ALLOC_STATS=1`, an upper bound otherwise).
pub fn stats() -> (u64, u64, u64, u64) {
    (
        total(|t| &t.blocks),
        total(|t| &t.bytes),
        live_now(),
        LIVE.peak.load(Relaxed),
    )
}

extern "C" fn print_stats() {
    let (blocks, bytes, _, peak) = stats();
    let mut line = Line::new();
    line.push(b"cinch-alloc: blocks=");
    line.num(blocks);
    line.push(b" bytes=");
    line.num(bytes);
    line.push(b" peak=");
    line.num(peak);
    let (hblocks, hbytes, immortal, freed) = block_stats();
    line.push(b" header-blocks=");
    line.num(hblocks);
    line.push(b" header-bytes=");
    line.num(hbytes);
    line.push(b" immortal=");
    line.num(immortal);
    line.push(b" freed=");
    line.num(freed);
    line.push(b" live=");
    line.num(hblocks.saturating_sub(freed));
    let (arena_blocks, arena_bytes, _, _) = crate::arena::stats();
    if arena_blocks > 0 {
        line.push(b" arena-blocks=");
        line.num(arena_blocks);
        line.push(b" arena-bytes=");
        line.num(arena_bytes);
    }
    if let Some((pool_used, pool_peak, _, pool_cap)) = crate::pool::startup_stats() {
        line.push(b" pool-used=");
        line.num(pool_used);
        line.push(b" pool-peak=");
        line.num(pool_peak);
        line.push(b" pool-cap=");
        line.num(pool_cap);
    }
    line.push(b"\n");
    line.flush();
}

/// Write the leak check's line, `cinch-leak: live=<n> immortal=<n>
/// leaked=<n>`, to stderr without allocating.
pub(crate) fn write_leak_report(live: u64, immortal: u64, leaked: u64) {
    let mut line = Line::new();
    line.push(b"cinch-leak: live=");
    line.num(live);
    line.push(b" immortal=");
    line.num(immortal);
    line.push(b" leaked=");
    line.num(leaked);
    line.push(b"\n");
    line.flush();
}

/// A fixed stack buffer for the runtime's no-allocation stderr lines (the
/// stats and leak lines, and the `Exhausted` line of
/// [`crate::abi::exhausted`], which runs inside the allocator or a signal
/// handler).
pub(crate) struct Line {
    buf: [u8; 256],
    len: usize,
}

impl Line {
    pub(crate) fn new() -> Self {
        Line {
            buf: [0; 256],
            len: 0,
        }
    }

    pub(crate) fn push(&mut self, s: &[u8]) {
        let n = s.len().min(self.buf.len() - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&s[..n]);
        self.len += n;
    }

    pub(crate) fn num(&mut self, mut v: u64) {
        let mut tmp = [0u8; 20];
        let mut i = tmp.len();
        loop {
            i -= 1;
            tmp[i] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        self.push(&tmp[i..]);
    }

    pub(crate) fn flush(&self) {
        let mut off = 0;
        while off < self.len {
            let (n, _) = crate::sys::write(2, &self.buf[off..self.len]);
            if n <= 0 {
                return;
            }
            off += n as usize;
        }
    }
}

/// The counting global allocator: [`account`] plus the placement shared
/// with header blocks ([`place`]). It never answers null: a refused
/// allocation is the heap `Exhausted` exit ([`refused`]).
pub struct Counting;

/// `p`, or the `Exhausted` exit when the system allocator refused.
#[inline]
fn granted(p: *mut u8) -> *mut u8 {
    if p.is_null() {
        refused();
    }
    p
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let local = small::local();
        account(local, layout.size(), None);
        unsafe { place(local, layout, false) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let local = small::local();
        account(local, layout.size(), None);
        unsafe { place(local, layout, true) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let local = small::local();
        discharge(local, layout.size());
        if small::owns(ptr) {
            unsafe { small::free(ptr, local) }
        } else if crate::pool::startup_owns(ptr) {
            unsafe { crate::pool::startup_free(ptr) };
        } else if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_CUSTOM {
            unsafe { call_custom_free(ptr, layout.size(), layout.align()) };
        } else {
            unsafe { System.dealloc(ptr, layout) }
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let local = small::local();
        discharge(local, layout.size());
        account(local, new_size, None);
        if crate::pool::startup_owns(ptr) {
            let new = unsafe {
                place(
                    local,
                    Layout::from_size_align_unchecked(new_size, layout.align()),
                    false,
                )
            };
            unsafe {
                std::ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
                crate::pool::startup_free(ptr);
            }
            return new;
        }
        if GLOBAL_ALLOC_MODE.load(Relaxed) == MODE_CUSTOM && !small::owns(ptr) {
            let realloc_addr = CUSTOM_REALLOC_FN.load(std::sync::atomic::Ordering::Acquire);
            if realloc_addr != 0 {
                let f: CustomReallocFn = unsafe { std::mem::transmute(realloc_addr) };
                return granted(
                    f(
                        ptr as usize as u64,
                        layout.size() as u64,
                        layout.align().max(8) as u64,
                        new_size as u64,
                    ) as usize as *mut u8,
                );
            }
            let new = unsafe { call_custom_alloc(new_size, layout.align(), false) };
            unsafe {
                std::ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
                call_custom_free(ptr, layout.size(), layout.align());
            }
            return new;
        }
        if !small::owns(ptr) && !crate::pool::startup_active() {
            return granted(unsafe { System.realloc(ptr, layout, new_size) });
        }
        // A small block stays put while its class still fits; otherwise
        // it moves to wherever the new size is placed.
        if small::owns(ptr)
            && !crate::pool::startup_active()
            && small::class_of(new_size, layout.align()) == Some(unsafe { small::class_at(ptr) })
        {
            return ptr;
        }
        let new = unsafe { place(local, Layout::from_size_align_unchecked(new_size, layout.align()), false) };
        unsafe {
            std::ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
            if small::owns(ptr) {
                small::free(ptr, local);
            } else {
                System.dealloc(ptr, layout);
            }
        }
        new
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_invalid_limits_use_the_documented_default() {
        assert_eq!(configured_limit(None), 8 << 30);
        assert_eq!(configured_limit(Some(b"")), 8 << 30);
        assert_eq!(configured_limit(Some(b"invalid")), 8 << 30);
        assert_eq!(configured_limit(Some(b"-1")), 8 << 30);
        assert_eq!(configured_limit(Some(b"12X")), 8 << 30);
        assert_eq!(configured_limit(Some(b"G")), 8 << 30);
        assert_eq!(configured_limit(Some(b"256M")), 256 << 20);
        assert_eq!(configured_limit(Some(b"4G")), 4 << 30);
    }

    #[test]
    fn zero_and_above_max_heap_limits_clamp_to_heap_limit_max() {
        let max = crate::block::HEAP_LIMIT_MAX;
        assert_eq!(max, 64 << 30);
        assert_eq!(configured_limit(Some(b"0")), max);
        assert_eq!(configured_limit(Some(b"0K")), max);
        assert_eq!(configured_limit(Some(b"0M")), max);
        assert_eq!(configured_limit(Some(b"0G")), max);
        assert_eq!(configured_limit(Some(b"64G")), max);
        assert_eq!(configured_limit(Some(b"65G")), max);
        assert_eq!(configured_limit(Some(b"128G")), max);
        assert_eq!(configured_limit(Some(b"1024G")), max);
        assert_eq!(configured_limit(Some(b"99999999999999999999G")), max);
        assert_eq!(configured_limit(Some(b"1")), 1);
    }

    #[test]
    fn limit_suffixes() {
        assert_eq!(parse_limit(b"0"), Some(0));
        assert_eq!(parse_limit(b"123"), Some(123));
        assert_eq!(parse_limit(b"64M"), Some(64 << 20));
        assert_eq!(parse_limit(b"2g"), Some(2 << 30));
        assert_eq!(parse_limit(b"4K"), Some(4096));
        assert_eq!(parse_limit(b"G"), None);
        assert_eq!(parse_limit(b"1x"), None);
        assert_eq!(parse_limit(b""), None);
    }

    #[test]
    fn allocations_are_counted() {
        let (b0, n0, _, _) = stats();
        let v = std::hint::black_box(vec![0u8; 4096]);
        let (b1, n1, _, peak) = stats();
        assert!(b1 > b0);
        assert!(n1 >= n0 + 4096);
        assert!(peak >= 4096);
        drop(v);
    }

    #[test]
    fn inline_credit_accounting_never_underflows_live_reserved() {
        let local = small::local().expect("small heap available");
        // Ensure MODE is initialized.
        charge(Some(local), 24);
        discharge(Some(local), 24);
        // Simulate 200,000 inline-allocated + runtime-freed cycles (4.8 MiB total,
        // far exceeding CREDIT = 64 KiB) using the exact protocol emitted by
        // `@cinch.typed.alloc.ctor.{8,16,24}`: decrement `credit` when `credit >= 24`,
        // otherwise fall back to `charge`.
        for _ in 0..200_000 {
            let cr = local.tally.credit.load(Relaxed);
            if MODE.load(Relaxed) == BATCHED && cr >= 24 {
                local.tally.credit.store(cr - 24, Relaxed);
            } else {
                charge(Some(local), 24);
            }
            discharge(Some(local), 24);
        }
        // `LIVE.reserved` must remain well below 1 GiB (never wrapped to ~u64::MAX).
        let reserved = LIVE.reserved.load(Relaxed);
        assert!(reserved < (1 << 30), "LIVE.reserved underflowed or grew unexpectedly: {reserved}");
    }
}
