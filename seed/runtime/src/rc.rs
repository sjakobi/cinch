//! Reference counts: the count entry points, the release of dead blocks,
//! and the marking of blocks shared across tasks (design/reclamation.md
//! sections 3, 7, 8 and 9).
//!
//! A block word is any word that is neither 0 nor an immediate (low bit
//! 1). [`cinch_dup`] and [`cinch_drop`] ignore every other word and every
//! block that is never counted (`rc == 0`: statics, interned `Symbol` cells;
//! `rc == RC_FRAME`: a block in an activation's stack frame), so a `TObj`
//! or nullable `Obj` word can be passed as it is. Generated code inlines
//! the same fast paths and calls [`cinch_drop_slow`] only when a count is
//! about to reach zero.
//!
//! # Frame blocks
//!
//! `seed/src/stack.rs` lowers a block that cannot escape its
//! activation to an `alloca` with the header count [`block::RC_FRAME`]
//! (`block_kinds.rs`). A frame block is never counted and never freed, and
//! its payload is released exactly once by [`cinch_frame_release`]:
//!
//! 1. the first of the three paths into it sets [`block::RC_FRAME_RELEASED`]
//!    in the header *before* dropping a child, so the payload's counted
//!    words are dropped exactly once even though no count says which drop
//!    is the last. The paths are the binder's static death (code
//!    generation's own field-by-field release, which marks the block too),
//!    a callee that took the block as an owned parameter and drops it, and
//!    a parent frame block whose release walks the payload it was stored
//!    in;
//! 2. [`cinch_drop`] on a frame block calls the release, [`cinch_dup`] is a
//!    no-op (a frame dup is a second static reference), `cinch_free` and
//!    the release walk leave the block alone, [`cinch_mark_mt`] stops at
//!    it, and the inline fast paths route both markers to
//!    [`cinch_frame_release`] instead of counting;
//! 3. [`cinch_drop_slow`] traps on a frame block under `CINCH_RC_DEBUG=1`
//!    (a compiler bug: the debug paths go through [`cinch_drop`]), and in
//!    a release build it releases the payload rather than handing stack
//!    memory to the allocator.
//!
//! The two markers are the two largest counts the field can hold, which
//! no heap block can reach; the payload's kind, layout and descriptor are
//! untouched by the release, so a released block still reads its tag and
//! its map.
//!
//! # Counts shared across tasks (Reversible Biased Perceus)
//!
//! ## Signed-RC state machine
//!
//! Every heap block carries a 35-bit two's-complement reference count in the
//! low bits of its 64-bit header (`RC_SHIFT == 0`, followed by 5-bit `kind`
//! and 24-bit `layout`):
//!
//! - `rc > 0` (`1 .. RC_FRAME_RELEASED - 1`): **single-threaded (ST)** count,
//!   owned exclusively by one thread. Mutated with plain non-atomic stores
//!   after a `load atomic monotonic` header read (which compiles to a single
//!   ordinary `mov`/`ldr` on x86-64/ARM64 while remaining race-free if the
//!   block is actually MT).
//! - `rc == 0` (`RC_IMMORTAL`): **persistent / static / arena** block. Never
//!   counted and never freed.
//! - `rc < 0` (`-n`, `RC_MIN .. -1`): **multi-threaded (MT)** atomic count of
//!   `n` references, shared across threads. `rc == -1` is the **sole-owned MT**
//!   state (exactly one owning reference remains in the entire process).
//! - `RC_FRAME` / `RC_FRAME_RELEASED`: stack-allocated frame blocks (see above).
//!
//! ## Asymmetric closure invariant (`MT -> ST` forbidden; `ST -> MT` allowed)
//!
//! [`cinch_mark_mt`] negates the count of every mortal ST block reachable from
//! a shared root before another thread can observe it, establishing the
//! **asymmetric closure invariant**:
//!
//! - **Forbidden (`MT -> ST`):** No MT block (`rc < 0`) may ever point to a
//!   mortal ST block (`rc > 0`). Every mortal child reachable from an MT block
//!   is itself MT (`rc < 0`).
//! - **Allowed (`ST -> MT`):** An ST block (`rc > 0`) may freely point to MT
//!   children (`rc < 0`).
//!
//! Because `ST -> MT` is permitted, **lazy O(1) sole-ownership demotion
//! (`-1 -> +1`) requires zero reverse graph walk**: demoting a sole-owned
//! parent from `-1` back to `+1` can never create an `MT -> ST` edge (zero
//! parents point to it!), and any MT children remain `< 0` until they
//! themselves become sole-owned (`rc == -1`) and heal lazily on contact.
//!
//! ## Owned-vs-borrowed soundness boundary
//!
//! Lazy `-1 -> +1` demotion is sound **if and only if the caller holds an
//! owned reference** (1 unit of `|rc|`):
//!
//! - **`is_unique` ([`cinch_is_unique`], [`is_unique_or_demote`], and inline
//!   `@cinch.typed.rc.unique` / `@cinch.rc.unique`)** and **`drop`
//!   ([`cinch_drop`], [`cinch_drop_mt`], [`release_graph`], inline drop
//!   helpers)**: the caller holds an *owned* reference. Observing `rc == -1`
//!   proves `|-1| - 1 = 0` other owning references exist anywhere in the
//!   universe—no other thread, no parent block, and no shared container holds
//!   an owning reference, so zero borrowed references can exist on any other
//!   thread either. Demoting `-1 -> +1` (restoring FBIP in-place reuse in
//!   `is_unique`, or skipping `atomicrmw add` on final `drop`) is 100%
//!   data-race-free and preserves `MT -> ST` forbidden.
//! - **`dup` / `dup.n` ([`cinch_dup`], [`cinch_dup_mt`], inline dup helpers)**:
//!   MUST NOT demote `-1 -> +2`! A caller may invoke `dup` on a *borrowed*
//!   projection of a `rc == -1` child owned solely by an MT-shared `rc == -2`
//!   parent (or inside `RwLock::read`, `MVar::read`, `CustomWaker::wake`, or
//!   `par_map`). Two threads can concurrently call `dup(child)` while
//!   `rc(child) == -1`, and the MT parent still points to `child`; demoting
//!   there would both lose concurrent increments and violate `MT -> ST`
//!   forbidden. All negative counts in `dup` therefore stay atomic
//!   (`fetch_sub(1, Relaxed)`).
//!
//! ## C11 / RC11 acquire-release proof obligation
//!
//! The count occupies the low `RC_BITS` (35 bits) in two's complement. An
//! atomic dup subtracts 1 (`fetch_sub(1, Relaxed)`), which never borrows from
//! `kind`. An atomic drop adds 1 (`fetch_add(1, Release)`), which carries into
//! `kind` only on the `-1 -> 0` transition; the winning thread repairs `kind`
//! and `layout` from `old`.
//!
//! Because *every* mutation of a negative header is an atomic read-modify-write
//! (`fetch_sub` or `fetch_add`, never a plain store), all negative-RC updates
//! form a single uninterrupted C++20 `[intro.races]/14` **release sequence**
//! headed by every prior thread's `Release` drop. Consequently, when a sole
//! owner observes `rc == -1` via `load atomic monotonic` (`Ordering::Relaxed`)
//! and executes `fence(Ordering::Acquire)`, C++20 `[atomics.fences]/2`
//! guarantees that `fence(Acquire)` **synchronizes-with every prior thread's
//! `Release` decrement** (and any prior spawn/channel/join happens-before).
//! All prior reads and writes by other threads therefore happen-before the
//! subsequent plain store `rc = +1`, in-place FBIP mutation, non-atomic ST RC
//! updates, or deallocation.
//!
//! ## O(1) exclusive leaf move transfer ([`cinch_mark_mt_move`])
//!
//! When a caller performs an *exclusive move* across a synchronizing handoff
//! (such as sending on a channel where the sender relinquishes its reference
//! and the channel never duplicates the stored value), a block with
//! `rc == +1` AND zero counted pointer children (`is_leaf_block`, `n_ptrs == 0`,
//! e.g. `Bytes`, `Nat`, `Int`, flat scalar records/closures) can transfer in
//! O(1) with zero header write and zero graph walk, remaining `rc == +1` (ST)
//! on the receiving thread.
//!
//! **Soundness boundary:**
//! 1. A `rc == +1` container with counted pointer children (`n_ptrs > 0`) MUST
//!    NOT skip child walking, because its children may still be aliased
//!    (`rc >= 2`) on the sending thread.
//! 2. Non-exclusive [`cinch_mark_mt`] MUST still negate `rc == +1 -> -1` even
//!    on leaves, because shared containers (`MVar`, `RwLock`, `CustomWaker`,
//!    `TVar`) may subsequently duplicate the stored leaf concurrently.
//!
//! # Release
//!
//! [`cinch_drop_slow`] frees a block whose last reference is being
//! dropped, and with it every block that reference kept alive. The walk
//! is iterative and needs no memory beyond the dead blocks themselves, so
//! a million-cell list is released in constant native stack. It is a
//! pointer-reversal traversal: a dead block's count field is no longer a
//! count, so it holds the block's resume cursor (the next slot to visit),
//! and the slot through which the walk descended into a dying child holds
//! the link back to the block's own parent. The header's kind and layout
//! stay intact, which is what the scan of the block needs when the walk
//! returns to it; a full pointer would not fit beside them in the header.
//!
//! Each block's counted slots ([`crate::block::Scan`]) are visited in
//! reverse slot order (D390: destruction runs in reverse), and a block is
//! freed after all of its children. A child whose count is above one is
//! decremented; a child at one dies and is descended into. An atomic
//! child is decremented atomically and dies when this walk took its last
//! reference: whichever thread drops a shared block last frees it. The
//! payload a runtime box owns outside its block (a bignum's limbs, a heap
//! buffer's data) is released with it.
//!
//! # Marking
//!
//! [`cinch_mark_mt`] uses a fixed local stack, then pointer reversal
//! over live blocks. A block's count must survive the walk (it only
//! changes sign), so there is no header field for a resume cursor.
//! The slot through which the walk descended holds the parent
//! link tagged with [`MARK_LINK`] in its low three bits, a pattern no
//! scanned slot otherwise holds (a block word has its low three bits
//! clear, an immediate its low bit set). Returning to a block, the walk
//! restores the child's word and resumes below it. A small second
//! stack records the slot for wide blocks alone, so even below a long
//! list spine a nested array normally takes linear time. Narrow blocks
//! and wide blocks beyond that stack scan down from the top for the
//! tag, at worst `w^2 / 2` extra reads for `w` counted words.
//! A block is marked when the walk first reaches it,
//! before its children, so a shared child or a cycle through a scanned
//! slot is visited once.
//!
//! # Diagnostics
//!
//! * `CINCH_RC_DEBUG=1`: a freed block is poisoned and quarantined
//!   ([`crate::block::free`]), and every count operation checks that the
//!   header belongs to a live block, so a use after free or a corrupt
//!   word traps instead of reading reused memory. These traps (and the
//!   ones below on an invalid kind or a count of the wrong sign) fire only
//!   on a compiler or runtime bug: design/no-faults.md's compiler-bug
//!   traps, not program faults.
//! * `CINCH_LEAK_CHECK=1`: [`cinch_exit_check`], which the generated
//!   entry glue calls after `main` returns, reports the live header
//!   blocks that are not immortal and turns a nonzero count into exit
//!   code [`crate::abi::EXIT_LEAK`].

use std::sync::atomic::{fence, AtomicBool, Ordering};

use crate::block::{self, Scan, SCAN_OBJ, SCAN_RAW};

/// The low bits of a slot [`cinch_mark_mt`] reversed: the parent link,
/// a block address or 0, with this tag in its low three bits (`0b110`).
/// Even pointer tags `0`, `2`, and `4` are available for pointer-tagged
/// `TObj` sums (Tier 1), so `6` (`0b110`) never collides with any live slot.
const MARK_LINK: i64 = 6;

/// Low-bit pointer tag mask (`0b110`) for 8-byte-aligned heap blocks
/// stored in `TObj` words (tags `0`, `2`, and `4`).
const PTR_TAG_MASK: i64 = 6;

/// Strip low pointer tag bits (`0b110`) from a `TObj` block word.
#[inline]
fn untag_block(word: i64) -> i64 {
    word & !PTR_TAG_MASK
}

/// Local stack capacity for [`cinch_mark_mt`]'s fast path before spilling
/// deeper subtrees to O(1)-stack pointer reversal.
const MARK_STACK: usize = 256;

// Keep return cursors for wide blocks even when a deep spine has
// exhausted the ordinary mark stack.
const WIDE_MARK_STACK: usize = 8;
const NARROW_WORDS: usize = 16;

/// Low `RC_BITS` mask for in-place header count updates (`RC_SHIFT == 0`
/// is asserted in `block_kinds.rs`).
const RC_MASK: u64 = (1u64 << block::RC_BITS) - 1;
const _: () = assert!(block::RC_SHIFT == 0);
const _: () = assert!(block::RC_FRAME_RELEASED == block::RC_FRAME - 1);

/// Replace only the low `RC_BITS` count field of header `h`, preserving
/// `kind` and `layout`.
#[inline(always)]
const fn with_rc(h: u64, rc: i64) -> u64 {
    (h & !RC_MASK) | ((rc as u64) & RC_MASK)
}

/// Whether the block at `p` with header `h` is a valid live block with zero
/// counted slots (no children to scan or release).
///
/// Returns `false` for any non-live kind (`KIND_NONE` or `> KIND_LAST`),
/// so corrupt headers fall through to `corrupt()`.
#[inline(always)]
unsafe fn is_leaf_block(p: *const u8, h: u64) -> bool {
    let k = block::kind(h);
    if block::kind_has_shape(k) {
        let l = block::layout(h);
        !block::shape_escaped(l) && block::shape_field_mask(l) == 0
    } else if k == block::KIND_ARRAY {
        let entry = unsafe { p.cast::<u64>().read() } & crate::arrays::ARRAY_FORMAT_MASK;
        entry == SCAN_RAW || entry > block::SCAN_TOBJ
    } else {
        matches!(
            k,
            block::KIND_KNOT
                | block::KIND_NAT
                | block::KIND_INT
                | block::KIND_BYTES
                | block::KIND_BYTES_STATIC
                | block::KIND_SYM
                | block::KIND_BOXED_SCALAR
                | block::KIND_RAW
                | block::KIND_MVAR
                | block::KIND_BYTES_MAPPED
                | block::KIND_ATOMIC
                | block::KIND_RWLOCK
                | block::KIND_CHANNEL
                | block::KIND_SELECT
        )
    }
}

/// Whether the program counts references ([`cinch_reclaim_enable`]).
static RECLAIM: AtomicBool = AtomicBool::new(false);

/// Record that the running program counts references (it was compiled
/// with `TargetProfile::reclaim`). The code generator's global
/// constructor calls it before any generated code runs. Without it the
/// program owns no counts, so the runtime never marks a task body and
/// never drops a task result: every block leaks, as the program expects.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_reclaim_enable() {
    // Relaxed suffices: the constructor runs before `main`, and every
    // thread that reads the flag is spawned after it.
    RECLAIM.store(true, Ordering::Relaxed);
}

/// Whether the program counts references ([`cinch_reclaim_enable`]).
pub fn reclaiming() -> bool {
    RECLAIM.load(Ordering::Relaxed)
}

/// Whether `word` is a block pointer (possibly pointer-tagged in bits 1..2)
/// rather than 0 or an immediate (bit 0 set).
#[inline]
fn is_block_word(word: i64) -> bool {
    word & 1 == 0 && untag_block(word) != 0
}

/// Whether `kind` is the kind of a live block.
#[inline]
fn live_kind(kind: u8) -> bool {
    (block::KIND_CTOR..=block::KIND_LAST).contains(&kind)
}

/// The compiler-bug trap of a count operation on a header no live block
/// has.
fn corrupt() -> ! {
    crate::abi::panic_exit(b"compiler bug: reference count operation on a freed or corrupt block")
}

/// Debug mode's header validation of the block at `word`.
#[inline]
fn check(word: i64, h: u64) {
    if word & 7 != 0 || !live_kind(block::kind(h)) {
        corrupt();
    }
}

/// Test whether the caller holds the sole owning reference to the heap block
/// at `p`, lazily demoting a sole-owned MT block (`rc == -1`) back to
/// single-threaded (`rc == +1`) in O(1) with zero atomic RMW.
///
/// # Safety
///
/// `p` is the payload pointer of a live block whose **owned** reference the
/// caller holds (NEVER a borrowed projection from an MT-shared parent or
/// container). Because the caller owns 1 reference and `|-1| == 1`, zero other
/// owners, parents, or borrows can exist anywhere in the process; `fence(Acquire)`
/// synchronizes with every prior thread's `Release` decrement in the RMW release
/// sequence before the plain store restores `rc = +1` (preserving `kind` and
/// `layout`) and before any subsequent FBIP in-place mutation.
#[inline]
pub(crate) unsafe fn is_unique_or_demote(p: *mut u8) -> bool {
    let h = unsafe { block::read_header(p) };
    match block::rc(h) {
        block::RC_FRESH => true,
        -1 => {
            fence(Ordering::Acquire);
            let demoted = with_rc(h, block::RC_FRESH);
            debug_assert_eq!(
                demoted,
                block::header(block::RC_FRESH, block::kind(h), block::layout(h))
            );
            unsafe { block::write_header(p, demoted) };
            true
        }
        _ => false,
    }
}

/// Test whether `word` is a uniquely owned heap block (`rc == +1`, or
/// sole-owned MT `rc == -1` which is lazily demoted to `+1` in O(1) after an
/// `Acquire` fence). Returns `1` if unique and `0` otherwise.
///
/// # Safety
///
/// `word` is 0, an immediate, or a live block word whose **owned** reference
/// the caller holds (never a borrowed projection of a shared parent).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_is_unique(word: i64) -> i64 {
    if !is_block_word(word) {
        return 0;
    }
    let raw = untag_block(word);
    let p = raw as usize as *mut u8;
    if crate::heap::rc_debug() {
        let h = unsafe { block::read_header(p) };
        check(raw, h);
    }
    i64::from(unsafe { is_unique_or_demote(p) })
}

/// Add one reference to the block behind `word`. Immediates, 0 and
/// immortal blocks are ignored.
///
/// All negative counts (including `-1`) take [`dup_atomic`] (`fetch_sub(1,
/// Relaxed)`): `dup` may be called on a *borrowed* projection of a `rc == -1`
/// child held inside an MT-shared `rc == -2` parent (or inside `RwLock::read`,
/// `MVar::read`, `CustomWaker::wake`, or `par_map`), so demoting `-1 -> +2`
/// here would race with concurrent `dup`s and violate the `MT -> ST` forbidden
/// closure invariant.
///
/// # Safety
///
/// `word` is 0, an immediate, or a live block word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_dup(word: i64) {
    if !is_block_word(word) {
        return;
    }
    let raw = untag_block(word);
    let p = raw as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    if crate::heap::rc_debug() {
        check(raw, h);
    }
    match block::rc(h) {
        // Static blocks and frame blocks are never counted, released or
        // not: a dup of a frame block is a second static reference, and the
        // count field is not a count to change.
        block::RC_IMMORTAL | block::RC_FRAME | block::RC_FRAME_RELEASED => {}
        // No overflow check: the heap cap keeps every count below `RC_MAX`
        // (block_kinds.rs), and `RC_SHIFT == 0` so adding 1 changes only rc.
        n if n > 0 => {
            let next = h.wrapping_add(1);
            debug_assert_eq!(next, block::header(n + 1, block::kind(h), block::layout(h)));
            unsafe { block::write_header(p, next) };
        }
        // All MT counts (`<= -1`), including `-1`, MUST stay atomic (see doc above).
        _ => unsafe { dup_atomic(p) },
    }
}

/// Drop one reference to the block behind `word`, releasing it (and what
/// only it kept alive) when that was the last. Immediates, 0 and immortal
/// blocks are ignored.
///
/// When `rc == -1`, the caller consumes the *sole* remaining owning reference
/// (`|-1| - 1 = 0` other owners, parents, or borrows anywhere). Rather than
/// issuing an `atomicrmw add`, we pair with prior `Release` decrements via
/// `fence(Acquire)`, restore `RC_FRESH` (`+1`, preserving `kind` and `layout`),
/// and enter [`release`] directly with zero atomic RMW.
///
/// # Safety
///
/// `word` is 0, an immediate, or a live block word whose **owned** reference
/// the caller owns and does not use again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_drop(word: i64) {
    if !is_block_word(word) {
        return;
    }
    let raw = untag_block(word);
    let p = raw as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    let debug = crate::heap::rc_debug();
    if debug {
        check(raw, h);
    }
    match block::rc(h) {
        // A static block is never counted and never freed: the process
        // owns it. A frame block is released once (`cinch_frame_release`)
        // and never freed: the activation's frame owns its memory.
        block::RC_IMMORTAL | block::RC_FRAME_RELEASED => {}
        block::RC_FRAME => unsafe { cinch_frame_release(raw) },
        block::RC_FRESH => unsafe { release(p, h, debug) },
        n if n > 1 => {
            let next = h.wrapping_sub(1);
            debug_assert_eq!(next, block::header(n - 1, block::kind(h), block::layout(h)));
            unsafe { block::write_header(p, next) };
        }
        // Sole-owned MT block (`rc == -1`): skip `atomicrmw add`, acquire prior
        // Release drops, restore `+1` preserving kind/layout, and release directly.
        -1 => {
            fence(Ordering::Acquire);
            let restored = with_rc(h, block::RC_FRESH);
            debug_assert_eq!(
                restored,
                block::header(block::RC_FRESH, block::kind(h), block::layout(h))
            );
            unsafe { block::write_header(p, restored) };
            unsafe { release(p, restored, debug) };
        }
        _ => unsafe { drop_atomic(p, debug) },
    }
}


/// Release the block behind `word`, whose count is one: the reference
/// being dropped is its last. This is the zero-crossing path of an
/// inlined drop.
///
/// A frame block never has a count, so the inline fast paths route it to
/// [`cinch_frame_release`] instead of here. The check stays because this
/// path ends in the allocator, and freeing memory a frame owns would be
/// the worst failure the runtime can have: a frame block that arrives
/// here during the run releases its payload and returns.
///
/// # Safety
///
/// `word` is a live mortal block word with `rc == 1` whose reference the
/// caller owns and does not use again, or a frame block word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_drop_slow(word: i64) {
    if !is_block_word(word) {
        corrupt();
    }
    let raw = untag_block(word);
    let p = raw as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    let debug = crate::heap::rc_debug();
    if debug {
        check(raw, h);
    }
    match block::rc(h) {
        // A frame block under `CINCH_RC_DEBUG=1` is a compiler bug: the
        // debug paths call `cinch_drop`, which releases a frame payload
        // without a count, so this path should never see one.
        block::RC_FRAME | block::RC_FRAME_RELEASED if debug => corrupt(),
        block::RC_FRAME => unsafe { cinch_frame_release(raw) },
        block::RC_FRAME_RELEASED => {}
        block::RC_FRESH => unsafe { release(p, h, debug) },
        _ => corrupt(),
    }
}

/// Release the payload of the frame block behind `word` exactly once:
/// drop each counted child in reverse payload order, then leave the block
/// marked [`block::RC_FRAME_RELEASED`]. The block itself is not freed and
/// the allocator is not touched: its memory is the activation's frame.
///
/// # The exactly-once rule
///
/// A frame block has no count that could make one of its drops the last,
/// so the release is owned by the first path that reaches it: the
/// binder's static death, a callee that took the block as an owned
/// parameter and drops it, or a parent frame block whose own release
/// walks the payload it was stored in. The marker in the header is what
/// makes that safe: it is set *before* the children are dropped, so every
/// later path (a second release of the same reference, a child cycle back
/// into this block, a parent that still holds the word) finds the payload
/// already released and returns. The invariant is therefore not "one
/// path releases" but "the children are dropped exactly once on every
/// path", which the marker enforces without any count.
///
/// Consequences the compiler relies on:
///
/// - Two live references to one frame block are admissible only when its
///   payload holds no counted word (`seed/src/stack.rs`'s duplicated
///   rule): a second reference that outlives the release would read
///   dropped children, and no count can tell the two references apart.
/// - A released block keeps its kind, its layout and its payload words,
///   so a `case` over it after the release still reads a tag. That is a
///   program the ownership discipline cannot produce; the debug check
///   below states it.
///
/// # Safety
///
/// `word` is a frame block word whose payload the caller's activation
/// owns (the header is still readable, and the payload words are live
/// until the frame returns).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_frame_release(word: i64) {
    if !is_block_word(word) {
        if crate::heap::rc_debug() {
            corrupt();
        }
        return;
    }
    let raw = untag_block(word);
    let p = raw as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    let n = block::rc(h);
    if n == block::RC_FRAME_RELEASED {
        // The marker: the payload's children have been dropped already.
        return;
    }
    let debug = crate::heap::rc_debug();
    if debug {
        check(raw, h);
        // A frame release of a heap block is a compiler bug: the block's
        // count is live and `cinch_drop` owns its release.
        if n != block::RC_FRAME {
            corrupt();
        }
    }
    if n != block::RC_FRAME {
        return;
    }
    // Mark first: a child that points back here, or a second path into
    // this block while the walk is in progress, then finds the payload
    // released instead of dropping its children twice.
    let released = h.wrapping_sub(1);
    debug_assert_eq!(
        released,
        block::header(block::RC_FRAME_RELEASED, block::kind(h), block::layout(h))
    );
    unsafe { block::write_header(p, released) };
    unsafe { release_children(p, h, debug) };
}

/// Drop every counted child of the block at `p` whose header is `h`, and
/// leave the block itself untouched: no header write, no free.
///
/// This is the teardown of a block whose memory belongs to someone else:
/// a frame block's release ([`cinch_frame_release`]) and an arena's
/// `cinch_arena_leave` (`crate::arena`) both need the payload's references
/// returned and nothing else. A child that is itself a frame or arena
/// block takes its own path and answers nothing.
///
/// # Safety
///
/// `p` is the payload pointer of a live block of a kind whose map the
/// layout table describes, and its payload words are readable.
pub(crate) unsafe fn release_children(p: *mut u8, h: u64, debug: bool) {
    let scan = unsafe { Scan::of(p, h) };
    let mut at = scan.words();
    while let Some((slot, code)) = scan.counted_below(at) {
        at = slot;
        let w = unsafe { p.cast::<i64>().add(slot).read() };
        if debug && code == SCAN_OBJ && w & 1 != 0 {
            // An `Obj` slot never holds an immediate.
            corrupt();
        }
        // A child that is itself a frame or arena block takes the same
        // path: its own payload is dropped (once), and nothing is freed.
        unsafe { cinch_drop(w) };
    }
}

/// Add one reference to the block behind `word`, whose count is atomic
/// (negative). This is the shared path of an inlined dup.
///
/// # Safety
///
/// `word` is a live block word with a negative count.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_dup_mt(word: i64) {
    let raw = untag_block(word);
    let p = raw as usize as *mut u8;
    if crate::heap::rc_debug() {
        let h = unsafe { block::read_header(p) };
        check(raw, h);
        if block::rc(h) >= 0 {
            corrupt();
        }
    }
    unsafe { dup_atomic(p) }
}

/// Drop one reference to the block behind `word`, whose count is atomic
/// (negative), releasing it when this was the last reference on any
/// thread. This is the shared path of an inlined drop.
///
/// When `rc == -1`, the caller consumes the sole remaining owning reference
/// (`|-1| - 1 = 0` other owners anywhere): skip `atomicrmw add`, pair with
/// prior `Release` drops via `fence(Acquire)`, restore `+1`, and release.
///
/// # Safety
///
/// `word` is a live block word with a negative count whose **owned** reference
/// the caller owns and does not use again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_drop_mt(word: i64) {
    let raw = untag_block(word);
    let p = raw as usize as *mut u8;
    let debug = crate::heap::rc_debug();
    let h = unsafe { block::read_header(p) };
    let rc = block::rc(h);
    if debug {
        check(raw, h);
        if rc >= 0 {
            corrupt();
        }
    }
    if rc == -1 {
        fence(Ordering::Acquire);
        let restored = with_rc(h, block::RC_FRESH);
        debug_assert_eq!(
            restored,
            block::header(block::RC_FRESH, block::kind(h), block::layout(h))
        );
        unsafe { block::write_header(p, restored) };
        unsafe { release(p, restored, debug) };
        return;
    }
    unsafe { drop_atomic(p, debug) }
}

thread_local! {
    /// Cumulative atomic reference-count operations performed on the
    /// calling OS thread (incremented only on the slow negative-RC branch
    /// so the single-threaded fast path executes zero extra instructions).
    static THREAD_ATOMIC_RC_COUNT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[inline]
fn record_atomic_rc() {
    if crate::heap::THREAD_COUNTERS_ENABLED.load(Ordering::Relaxed) {
        let _ = THREAD_ATOMIC_RC_COUNT.try_with(|c| c.set(c.get().wrapping_add(1)));
    }
}

/// Cumulative atomic reference-count operations performed by the calling
/// OS thread since thread start or the last [`reset_thread_atomic_rc_count`].
pub(crate) fn thread_atomic_rc_count() -> u64 {
    THREAD_ATOMIC_RC_COUNT.try_with(std::cell::Cell::get).unwrap_or(0)
}

/// Reset the calling OS thread's atomic RC operation counter to zero.
pub(crate) fn reset_thread_atomic_rc_count() {
    crate::heap::enable_thread_counters();
    let _ = THREAD_ATOMIC_RC_COUNT.try_with(|c| c.set(0));
}

#[cold]
#[inline(never)]
fn atomic_rc_overflow() -> ! {
    crate::abi::panic_exit(b"runtime fault: atomic reference count overflow")
}

/// One more reference to the atomic block `p`: the count `-n` becomes
/// `-(n + 1)`, one less in the whole word (module docs).
///
/// Guards against wrapping `RC_MIN` (`-2^34`) into `RC_FRAME` (`+2^34 - 1`):
/// once a shared block reaches [`block::RC_ATOMIC_OVERFLOW`] (`-2^33`, ~8.59B
/// concurrent references), trapping leaves `2^33` decrements of headroom so no
/// concurrent thread can wrap into `RC_FRAME` and trigger [`cinch_frame_release`].
///
/// # Safety
///
/// `p` is a live block with a negative count, one of whose references the
/// caller holds.
#[inline]
unsafe fn dup_atomic(p: *mut u8) {
    record_atomic_rc();
    let hdr = unsafe { p.sub(block::HEADER_BYTES).cast::<u64>() };
    let old = unsafe { crate::sys::atomic::fetch_sub_u64(hdr, 1, Ordering::Relaxed) };
    if block::rc(old) <= block::RC_ATOMIC_OVERFLOW {
        atomic_rc_overflow();
    }
}

/// One reference fewer to the atomic block `p`, releasing it when this
/// was the last.
///
/// # Safety
///
/// `p` is a live block with a negative count; the caller owns one of its
/// references and does not use it again.
#[inline]
unsafe fn drop_atomic(p: *mut u8, debug: bool) {
    if let Some(h) = unsafe { take_atomic(p) } {
        unsafe { release(p, h, debug) }
    }
}

/// Drop one reference to the atomic block `p` and return its restored
/// `RC_FRESH` header when this was the last reference. When it returns
/// `Some`, this thread owns `p` alone and its header in memory is a count
/// of one again, as [`release`] expects of a dying block.
///
/// # Safety
///
/// As for [`drop_atomic`].
#[inline]
unsafe fn take_atomic(p: *mut u8) -> Option<u64> {
    record_atomic_rc();
    let hdr = unsafe { p.sub(block::HEADER_BYTES).cast::<u64>() };
    let old = unsafe { crate::sys::atomic::fetch_add_u64(hdr, 1, Ordering::Release) };
    if block::rc(old) != -1 {
        return None;
    }
    // Every other thread's last use of `p` was released by its own
    // decrement; acquire them before reading or freeing the block.
    fence(Ordering::Acquire);
    // The add carried out of the count into the kind; restore the header
    // from the value before it.
    let restored = with_rc(old, block::RC_FRESH);
    debug_assert_eq!(
        restored,
        block::header(block::RC_FRESH, block::kind(old), block::layout(old))
    );
    unsafe { block::write_header(p, restored) };
    Some(restored)
}

/// Prepare `word` for an **exclusive cross-thread move transfer** (e.g.,
/// channel send where the sender relinquishes its reference and the channel
/// never duplicates the stored value).
///
/// # O(1) zero-write, zero-walk fast path for unique leaves
///
/// If `word` is a uniquely owned (`rc == +1`) leaf block (`is_leaf_block`,
/// `n_ptrs == 0` — e.g. `Bytes`, `Nat`, `Int`, flat scalar records/closures),
/// this function returns immediately in O(1) without negating `rc` or walking
/// anything: the block remains single-threaded (`rc == +1`) across the
/// caller's synchronizing handoff (such as a mutex unlock -> lock).
///
/// # Soundness boundary
///
/// 1. **Aliased leaves (`rc >= 2`):** Another reference still lives on the
///    sending thread, so we fall through to [`cinch_mark_mt`] (`+n -> -n`).
/// 2. **Non-leaf containers (`rc == +1`, `n_ptrs > 0`):** Even though the
///    outer container is uniquely owned, its counted children may still be
///    aliased (`rc >= 2`) on the sending thread! We MUST fall through to
///    [`cinch_mark_mt`] so every reachable mortal child is marked atomic.
/// 3. **Non-exclusive containers (`MVar`, `RwLock`, `CustomWaker`, `TVar`):**
///    Callers that may later duplicate a stored value from multiple threads
///    MUST call [`cinch_mark_mt`], NEVER `cinch_mark_mt_move`.
///
/// # Safety
///
/// `word` is 0, an immediate, or a live block word whose **owned** reference
/// is being moved exclusively to a single future owner via a synchronizing
/// handoff, and every unmarked block reachable from it is currently reachable
/// from this thread only.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_mark_mt_move(word: i64) {
    if !is_block_word(word) {
        return;
    }
    let raw = untag_block(word);
    let p = raw as usize as *const u8;
    let h = unsafe { block::read_header(p) };
    if crate::heap::rc_debug() {
        check(raw, h);
    }
    if block::rc(h) == block::RC_FRESH && unsafe { is_leaf_block(p, h) } {
        return;
    }
    unsafe { cinch_mark_mt(word) };
}

/// Make every mortal block reachable from `word` atomically counted: the
/// mark on spawn of design/reclamation.md section 8. The task runtime
/// calls it on a body closure before the body's thread exists, and the
/// thread's creation publishes the marks to it. The walk stops at
/// immortal blocks, which are never counted, and at blocks already
/// marked, whose reachable blocks are all marked already (module docs).
///
/// Unlike [`cinch_mark_mt_move`], this function ALWAYS negates `rc == +1`
/// leaves to `-1` because callers (`MVar`, `RwLock`, `CustomWaker`, `TVar`,
/// `view_force`) may subsequently duplicate the stored leaf across threads.
///
/// Uses a fixed 64-entry local stack for the common depth <= 64 case
/// (zero heap slot mutation and O(1) returns without rescanning), with
/// tail-descent on a node's last counted slot and inline skipping of leaf
/// blocks. Any subtree deeper than 64 spills seamlessly to
/// [`mark_mt_pointer_reversal`], keeping total native stack usage O(1).
///
/// # Safety
///
/// `word` is 0, an immediate, or a live block word, and every block
/// reachable from it that is not marked is reachable from this thread
/// only.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_mark_mt(word: i64) {
    if !is_block_word(word) {
        return;
    }
    let root = untag_block(word);
    let Some(mut h) = (unsafe { claim(root) }) else {
        return;
    };
    let mut cur = root as usize as *mut u8;
    if unsafe { is_leaf_block(cur, h) } {
        return;
    }
    let mut stack = [std::mem::MaybeUninit::<(*mut u8, usize)>::uninit(); MARK_STACK];
    let mut sp: usize = 0;
    // Lazy heap overflow stack so deep non-cons graphs stay read-only
    // and O(1) per pop; pointer reversal remains strictly as an OOM fallback.
    let mut overflow: Vec<(*mut u8, usize)> = Vec::new();
    // The next slot of `cur` to visit (0 on a fresh visit). Scanning
    // low-to-high lets `Cons(head, tail)` visit `head` first and
    // tail-descend on `tail` in O(1) stack depth without spilling.
    let mut resume: usize = 0;
    loop {
        let scan = unsafe { Scan::of(cur, h) };
        let mut next = resume;
        resume = 0;
        let mut child: Option<(*mut u8, u64, usize)> = None;
        while let Some((at, _)) = scan.counted_from(next) {
            next = at + 1;
            let w = unsafe { cur.cast::<i64>().add(at).read() };
            if is_block_word(w) {
                let cw = untag_block(w);
                if let Some(ch) = unsafe { claim(cw) } {
                    let c = cw as usize as *mut u8;
                    if unsafe { is_leaf_block(c, ch) } {
                        continue;
                    }
                    child = Some((c, ch, next));
                    break;
                }
            }
        }
        if let Some((c, ch, after)) = child {
            if scan.counted_from(after).is_none() {
                // `at` is the last counted slot of `cur`: tail-descend
                // without consuming a stack entry.
                cur = c;
                h = ch;
                continue;
            }
            if sp < MARK_STACK {
                stack[sp].write((cur, after));
                sp += 1;
                cur = c;
                h = ch;
                continue;
            }
            if overflow.try_reserve(1).is_ok() {
                overflow.push((cur, after));
                cur = c;
                h = ch;
                continue;
            }
            // Out of memory for the overflow stack: mark the subtree
            // rooted at `c` using strictly O(1)-stack pointer reversal.
            unsafe { mark_mt_pointer_reversal(c, ch) };
            resume = after;
            continue;
        }
        let (parent, after) = if let Some(entry) = overflow.pop() {
            entry
        } else if sp == 0 {
            return;
        } else {
            sp -= 1;
            // SAFETY: `stack[0..sp]` was written before `sp` was incremented.
            unsafe { stack[sp].assume_init() }
        };
        cur = parent;
        h = unsafe { block::read_header(cur) };
        resume = after;
    }
}

/// O(1)-stack pointer-reversal fallback for [`cinch_mark_mt`] when
/// traversal depth exceeds [`MARK_STACK`]. `root` has already been
/// claimed (its count is negated) and is not a leaf block.
///
/// # Safety
///
/// `root` is a live, already-claimed non-leaf block with header `h`, and
/// every unmarked block reachable from it is reachable from this thread
/// only.
#[inline(never)]
unsafe fn mark_mt_pointer_reversal(root: *mut u8, mut h: u64) {
    let mut cur = root;
    let mut parent: *mut u8 = std::ptr::null_mut();
    let mut wide_slots = [0usize; WIDE_MARK_STACK];
    let mut wide_depth = 0usize;
    // The slots of `cur` still to visit, or `None` on a fresh visit.
    let mut resume: Option<usize> = None;
    loop {
        let scan = unsafe { Scan::of(cur, h) };
        let mut next = resume.take().unwrap_or_else(|| scan.words());
        let mut child: Option<(*mut u8, u64)> = None;
        while let Some((at, _)) = scan.counted_below(next) {
            next = at;
            let slot = unsafe { cur.cast::<i64>().add(at) };
            let w = unsafe { slot.read() };
            if !is_block_word(w) {
                continue;
            }
            if (w & PTR_TAG_MASK) != 0 {
                // Pointer-tagged `TObj` child (tag 2 or 4): recurse on the
                // untagged pointer without overwriting the slot's tag bits.
                unsafe { cinch_mark_mt(untag_block(w)) };
                continue;
            }
            if let Some(ch) = unsafe { claim(w) } {
                let c = w as usize as *mut u8;
                if unsafe { is_leaf_block(c, ch) } {
                    continue;
                }
                // Count every pending wide parent, including overflow.
                // Its word count is unchanged when we unwind the link.
                if scan.words() > NARROW_WORDS {
                    if let Some(cursor) = wide_slots.get_mut(wide_depth) {
                        *cursor = at;
                    }
                    wide_depth += 1;
                }
                unsafe { slot.write(parent as usize as i64 | MARK_LINK) };
                child = Some((c, ch));
                break;
            }
        }
        if let Some((c, ch)) = child {
            parent = cur;
            cur = c;
            h = ch;
            continue;
        }
        if parent.is_null() {
            return;
        }
        // Return to the parent: restore the reversed slot to the block
        // just finished and resume below it.
        let done = cur;
        cur = parent;
        h = unsafe { block::read_header(cur) };
        let pscan = unsafe { Scan::of(cur, h) };
        let mut at = pscan.words();
        if at > NARROW_WORDS {
            wide_depth -= 1;
            if let Some(cursor) = wide_slots.get(wide_depth) {
                // counted_below is exclusive. Start on the link itself.
                at = *cursor + 1;
            }
        }
        let link = loop {
            let Some((slot, _)) = pscan.counted_below(at) else {
                corrupt();
            };
            at = slot;
            let w = unsafe { cur.cast::<i64>().add(at).read() };
            if w & 7 == MARK_LINK {
                break w;
            }
        };
        unsafe { cur.cast::<i64>().add(at).write(done as usize as i64) };
        parent = (link & !7) as usize as *mut u8;
        resume = Some(at);
    }
}

/// [`cinch_mark_mt`] of an array block in time linear in its length:
/// claim the array, then mark each counted element as its own root. The
/// general walk would pay for every return to the array by rescanning its
/// slots from the top (module docs, Marking), which is quadratic in the
/// element count. The marked set ends the same.
///
/// # Safety
///
/// As for [`cinch_mark_mt`]; `word` is 0 or an array block word.
pub(crate) unsafe fn mark_mt_array(word: i64) {
    if !is_block_word(word) {
        return;
    }
    let Some(h) = (unsafe { claim(word) }) else {
        return;
    };
    let p = word as usize as *const u8;
    if unsafe { is_leaf_block(p, h) } {
        return;
    }
    let scan = unsafe { Scan::of(p, h) };
    let mut at = scan.words();
    while let Some((slot, _)) = scan.counted_below(at) {
        at = slot;
        unsafe { cinch_mark_mt(p.cast::<i64>().add(slot).read()) };
    }
}

/// Mark the block behind the block word `word` when it is mortal and not
/// marked yet: negate its count. Returns `Some(marked_header)` when it
/// was marked now so that its children still need visiting, or `None`
/// when already marked, immortal, or a frame block.
///
/// # Safety
///
/// `word` is a live block word; when its count is positive, only this
/// thread can reach it.
#[inline]
unsafe fn claim(word: i64) -> Option<u64> {
    let p = word as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    if crate::heap::rc_debug() {
        check(word, h);
    } else if !live_kind(block::kind(h)) {
        corrupt();
    }
    let n = block::rc(h);
    if n <= 0 || matches!(n, block::RC_FRAME | block::RC_FRAME_RELEASED) {
        // Immortal (a static, an interned cell) or a frame block: neither
        // is counted, so a task body that reaches one never marks it. A
        // released frame block's field is its marker, not a count to negate.
        return None;
    }
    #[cfg(test)]
    if block::kind(h) == block::KIND_ARRAY {
        crate::cycle::retire_array(p as usize);
    }
    let marked = with_rc(h, -n);
    debug_assert_eq!(marked, block::header(-n, block::kind(h), block::layout(h)));
    unsafe { block::write_header(p, marked) };
    Some(marked)
}

/// Whether payload word `slot` of the constructor block behind `word` is
/// counted: its pointer map scans it (`Obj` or `TObj`).
///
/// # Safety
///
/// `word` is a live constructor block word with more than `slot` fields.
pub(crate) unsafe fn field_counted(word: i64, slot: usize) -> bool {
    let p = word as usize as *const u8;
    unsafe { Scan::of(p, block::read_header(p)) }.code(slot) != SCAN_RAW
}

/// Move field `slot` out of the owned constructor block behind `word`
/// and drop the block: the caller receives the field's reference. A
/// unique block gives its field up without count traffic; a shared one
/// keeps its own, so the field is dupped first.
///
/// # Safety
///
/// `word` is a live constructor block word with more than `slot` fields,
/// whose reference the caller owns and does not use again.
pub(crate) unsafe fn take_field(word: i64, slot: usize) -> i64 {
    let p = word as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    if crate::heap::rc_debug() {
        check(word, h);
    }
    let at = unsafe { p.cast::<i64>().add(slot) };
    let field = unsafe { at.read() };
    if unsafe { is_unique_or_demote(p) } {
        // Only the caller can reach the block (either `rc == +1` or lazily
        // demoted `-1 -> +1` after `fence(Acquire)`): the slot gives its
        // reference up, and 0 is a word the release skips.
        let fresh_h = with_rc(h, block::RC_FRESH);
        unsafe {
            at.write(0);
            release(p, fresh_h, crate::heap::rc_debug());
        }
    } else {
        if unsafe { field_counted(word, slot) } {
            unsafe { cinch_dup(field) };
        }
        unsafe { cinch_drop(word) };
    }
    field
}

/// Release `root` (header `h`) and every block only it kept alive, children
/// before parents, slots in reverse order.
///
/// Leaf blocks (zero counted slots) dispose immediately without entering
/// the pointer-reversal loop.
///
/// # Safety
///
/// `root` is a live mortal block whose header is `h` and whose last
/// reference the caller holds.
#[inline]
unsafe fn release(root: *mut u8, h: u64, debug: bool) {
    let local = crate::small::local();
    if block::kind(h) == block::KIND_FINALIZED || unsafe { is_leaf_block(root, h) } {
        unsafe { dispose_fast(root, h, debug, local, None) };
        return;
    }
    unsafe { release_graph(root, h, debug, local) };
}

struct ReleaseBatch<'a> {
    local: Option<&'a crate::small::Heap>,
    blocks: u64,
    bytes: usize,
}

impl Drop for ReleaseBatch<'_> {
    #[inline]
    fn drop(&mut self) {
        crate::heap::finish_release_batch(self.local, self.blocks, self.bytes);
    }
}

/// Local stack capacity for [`release_graph`]'s fast path before spilling
/// deeper subtrees to O(1)-stack pointer reversal.
const RELEASE_STACK: usize = 64;

#[inline(always)]
#[allow(clippy::too_many_arguments)]
unsafe fn dispose_inline_shaped_block(
    p: *mut u8,
    h: u64,
    debug: bool,
    local: Option<&crate::small::Heap>,
    local_ptr: *const crate::small::Heap,
    fast_free: bool,
    range_base: usize,
    range_len: usize,
    batch: &mut crate::small::RemoteBatch,
    stats: &mut ReleaseBatch<'_>,
) {
    if fast_free {
        let base = unsafe { p.sub(block::HEADER_BYTES) };
        if (base as usize).wrapping_sub(range_base) < range_len {
            let sz = unsafe { crate::small::free_small_counted(base, local_ptr, batch) };
            stats.blocks += 1;
            stats.bytes += sz;
            return;
        }
    }
    unsafe { dispose(p, h, debug, local) };
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
unsafe fn dispose_graph_block(
    p: *mut u8,
    h: u64,
    debug: bool,
    local: Option<&crate::small::Heap>,
    local_ptr: *const crate::small::Heap,
    fast_free: bool,
    range_base: usize,
    range_len: usize,
    batch: &mut crate::small::RemoteBatch,
    stats: &mut ReleaseBatch<'_>,
) {
    if fast_free && unsafe { crate::abi::can_free_directly(p, h) } {
        let base = unsafe { p.sub(block::HEADER_BYTES) };
        if (base as usize).wrapping_sub(range_base) < range_len {
            let sz = unsafe { crate::small::free_small_counted(base, local_ptr, batch) };
            stats.blocks += 1;
            stats.bytes += sz;
            return;
        }
    }
    unsafe { dispose(p, h, debug, local) };
}

/// The iterative release (module docs) for a non-leaf block `root` whose
/// header is `h`: free `root` and every block only it kept alive, children
/// before parents, slots in reverse order.
///
/// Uses a fixed 64-entry L1-hot local stack for inline-shaped parents (zero
/// pointer-reversal writes/re-reads/re-masks for depth <= 64) with seamless
/// O(1)-stack pointer-reversal fallback beyond depth 64 or across non-inline
/// blocks. Leaf children are disposed inline without parking `cur`.
///
/// # Safety
///
/// `root` is a live mortal block whose header is `h` and whose last
/// reference the caller holds; `debug` and `local` are cached from the
/// calling thread.
#[inline(never)]
unsafe fn release_graph(
    root: *mut u8,
    mut h: u64,
    debug: bool,
    local: Option<&crate::small::Heap>,
) {
    if !live_kind(block::kind(h)) {
        corrupt();
    }
    // Batch only the return of dead small blocks to other heaps and the
    // per-walk freed-block/byte tally. Counts, finalizers and local reuse
    // retain the walk's normal order.
    let fast_free = !debug && !recording_disposal_order() && crate::heap::fast_free_enabled();
    let tail_free = !debug && !recording_disposal_order();
    let forward = release_forward(tail_free);
    let (range_base, range_len) = crate::small::range_snapshot();
    let local_ptr = local.map_or(std::ptr::null(), |hp| hp as *const crate::small::Heap);
    let mut batch = crate::small::RemoteBatch::default();
    let mut stats = ReleaseBatch {
        local,
        blocks: 0,
        bytes: 0,
    };
    let mut stack = [std::mem::MaybeUninit::<(*mut u8, u64, u64)>::uninit(); RELEASE_STACK];
    let mut sp: usize = 0;
    let mut cur = root;
    let mut cur_mask = unsafe { block::inline_tobj_mask(cur, h) };
    let mut parent: *mut u8 = std::ptr::null_mut();
    // The slots of `cur` still to visit (non-inline path only), or `None` on a fresh visit.
    let mut resume: Option<usize> = None;
    'outer: loop {
        if let Some(mut mask) = cur_mask {
            // Fast path for inline shaped blocks (`CTOR`, `CLOSURE`, `DICT`
            // with `!shape_escaped`): walk the 1-bit counted-slot mask directly
            // without SWAR `counted_codes` expansion. When no finalizers exist,
            // scan low-to-high so recursive tails (`Cons.tail`, `JObj.rest`,
            // `JArr.rest`, `UArg.rest`) visit LAST with `mask == 0` and trigger
            // tail-free descent on 100% of spine cells.
            while mask != 0 {
                let at = if forward {
                    let tz = mask.trailing_zeros() as usize;
                    mask &= mask - 1;
                    tz
                } else {
                    let lz = 63 - mask.leading_zeros() as usize;
                    mask ^= 1u64 << lz;
                    lz
                };
                let slot = unsafe { cur.cast::<i64>().add(at) };
                let w = unsafe { slot.read() };
                if !is_block_word(w) {
                    continue;
                }
                let c_raw = untag_block(w);
                let c = c_raw as usize as *mut u8;
                let ch = unsafe { block::read_header(c) };
                if debug {
                    check(c_raw, ch);
                }
                let dying = match block::rc(ch) {
                    block::RC_IMMORTAL | block::RC_FRAME | block::RC_FRAME_RELEASED => None,
                    block::RC_FRESH => Some(ch),
                    n if n > 1 => {
                        let dec = ch.wrapping_sub(1);
                        debug_assert_eq!(
                            dec,
                            block::header(n - 1, block::kind(ch), block::layout(ch))
                        );
                        unsafe { block::write_header(c, dec) };
                        None
                    }
                    // Sole-owned MT child: dying `cur` holds the last ref; skip
                    // `atomicrmw add`, acquire prior Release drops, restore `+1`.
                    -1 => {
                        fence(Ordering::Acquire);
                        let restored = with_rc(ch, block::RC_FRESH);
                        unsafe { block::write_header(c, restored) };
                        Some(restored)
                    }
                    _ => unsafe { take_atomic(c) },
                };
                if let Some(ch) = dying {
                    if let Some(cm) = unsafe { block::inline_tobj_mask(c, ch) } {
                        if cm == 0 {
                            unsafe {
                                dispose_inline_shaped_block(
                                    c, ch, debug, local, local_ptr, fast_free, range_base,
                                    range_len, &mut batch, &mut stats,
                                )
                            };
                            continue;
                        }
                        if tail_free && mask == 0 {
                            unsafe {
                                dispose_inline_shaped_block(
                                    cur, h, debug, local, local_ptr, fast_free, range_base,
                                    range_len, &mut batch, &mut stats,
                                )
                            };
                            cur = c;
                            h = ch;
                            cur_mask = Some(cm);
                            continue 'outer;
                        }
                        if parent.is_null() && sp < RELEASE_STACK {
                            stack[sp].write((cur, h, mask));
                            sp += 1;
                            cur = c;
                            h = ch;
                            cur_mask = Some(cm);
                            continue 'outer;
                        }
                        let parked = with_rc(h, at as i64);
                        debug_assert_eq!(
                            parked,
                            block::header(at as i64, block::kind(h), block::layout(h))
                        );
                        unsafe {
                            block::write_header(cur, parked);
                            slot.write(parent as usize as i64);
                        }
                        parent = cur;
                        cur = c;
                        h = ch;
                        cur_mask = Some(cm);
                        continue 'outer;
                    }
                    if block::kind(ch) == block::KIND_FINALIZED || unsafe { is_leaf_block(c, ch) } {
                        unsafe {
                            dispose_graph_block(
                                c, ch, debug, local, local_ptr, fast_free, range_base, range_len,
                                &mut batch, &mut stats,
                            )
                        };
                        continue;
                    }
                    if !live_kind(block::kind(ch)) {
                        corrupt();
                    }
                    if tail_free && mask == 0 {
                        unsafe {
                            dispose_inline_shaped_block(
                                cur, h, debug, local, local_ptr, fast_free, range_base, range_len,
                                &mut batch, &mut stats,
                            )
                        };
                        cur = c;
                        h = ch;
                        cur_mask = None;
                        resume = None;
                        continue 'outer;
                    }
                    if parent.is_null() && sp < RELEASE_STACK {
                        stack[sp].write((cur, h, mask));
                        sp += 1;
                        cur = c;
                        h = ch;
                        cur_mask = None;
                        resume = None;
                        continue 'outer;
                    }
                    let parked = with_rc(h, at as i64);
                    debug_assert_eq!(
                        parked,
                        block::header(at as i64, block::kind(h), block::layout(h))
                    );
                    unsafe {
                        block::write_header(cur, parked);
                        slot.write(parent as usize as i64);
                    }
                    parent = cur;
                    cur = c;
                    h = ch;
                    cur_mask = None;
                    resume = None;
                    continue 'outer;
                }
            }
            unsafe {
                dispose_inline_shaped_block(
                    cur, h, debug, local, local_ptr, fast_free, range_base, range_len, &mut batch,
                    &mut stats,
                )
            };
        } else {
            let scan = unsafe { Scan::of(cur, h) };
            let mut next = resume.take().unwrap_or_else(|| scan.words());
            while let Some((at, code)) = scan.counted_below(next) {
                next = at;
                let slot = unsafe { cur.cast::<i64>().add(at) };
                let w = unsafe { slot.read() };
                if !is_block_word(w) {
                    // An `Obj` slot never holds an immediate.
                    if debug && code == SCAN_OBJ && w & 1 != 0 {
                        corrupt();
                    }
                    continue;
                }
                if debug && code == SCAN_OBJ && w & PTR_TAG_MASK != 0 {
                    // An `Obj` slot never holds a pointer-tagged `TObj`.
                    corrupt();
                }
                let c_raw = untag_block(w);
                let c = c_raw as usize as *mut u8;
                let ch = unsafe { block::read_header(c) };
                if debug {
                    check(c_raw, ch);
                }
                let dying = match block::rc(ch) {
                    block::RC_IMMORTAL => None,
                    // A frame block is never freed by a release: its activation
                    // owns the memory, and `cinch_frame_release` owns its
                    // payload. The walk leaves both markers alone rather than
                    // decrementing one, which is not a count.
                    block::RC_FRAME | block::RC_FRAME_RELEASED => None,
                    block::RC_FRESH => Some(ch),
                    n if n > 1 => {
                        let dec = ch.wrapping_sub(1);
                        debug_assert_eq!(
                            dec,
                            block::header(n - 1, block::kind(ch), block::layout(ch))
                        );
                        unsafe { block::write_header(c, dec) };
                        None
                    }
                    // Sole-owned MT child: dying `cur` holds the last ref; skip
                    // `atomicrmw add`, acquire prior Release drops, restore `+1`.
                    -1 => {
                        fence(Ordering::Acquire);
                        let restored = with_rc(ch, block::RC_FRESH);
                        unsafe { block::write_header(c, restored) };
                        Some(restored)
                    }
                    // Shared with other threads: whichever drop takes the last
                    // reference frees it, here or there.
                    _ => unsafe { take_atomic(c) },
                };
                if let Some(ch) = dying {
                    let child_mask = unsafe { block::inline_tobj_mask(c, ch) };
                    if child_mask == Some(0) {
                        unsafe {
                            dispose_inline_shaped_block(
                                c, ch, debug, local, local_ptr, fast_free, range_base, range_len,
                                &mut batch, &mut stats,
                            )
                        };
                        continue;
                    }
                    if child_mask.is_none() {
                        if block::kind(ch) == block::KIND_FINALIZED || unsafe { is_leaf_block(c, ch) } {
                            // Leaf child: dispose directly without parking `cur`.
                            unsafe {
                                dispose_graph_block(
                                    c, ch, debug, local, local_ptr, fast_free, range_base,
                                    range_len, &mut batch, &mut stats,
                                )
                            };
                            continue;
                        }
                        if !live_kind(block::kind(ch)) {
                            corrupt();
                        }
                    }
                    // Tail-free: when `cur` has no remaining counted fields below
                    // `at`, dispose `cur` immediately and descend into `c` without
                    // parking `cur` or writing `parent` (single forward pass on
                    // lists and right-leaning spines). Disabled under `RC_DEBUG`
                    // and when test-only disposal-order logging (`freed_by`) is active.
                    if tail_free && scan.counted_below(at).is_none() {
                        unsafe {
                            dispose_graph_block(
                                cur, h, debug, local, local_ptr, fast_free, range_base, range_len,
                                &mut batch, &mut stats,
                            )
                        };
                        cur = c;
                        h = ch;
                        cur_mask = child_mask;
                        resume = None;
                        continue 'outer;
                    }
                    // `c` dies and may have children: park `cur` (its cursor in
                    // its count field, its parent in the vacated slot) and descend.
                    let parked = with_rc(h, at as i64);
                    debug_assert_eq!(
                        parked,
                        block::header(at as i64, block::kind(h), block::layout(h))
                    );
                    unsafe {
                        block::write_header(cur, parked);
                        slot.write(parent as usize as i64);
                    }
                    parent = cur;
                    cur = c;
                    h = ch;
                    cur_mask = child_mask;
                    resume = None;
                    continue 'outer;
                }
            }
            unsafe {
                dispose_graph_block(
                    cur, h, debug, local, local_ptr, fast_free, range_base, range_len, &mut batch,
                    &mut stats,
                )
            };
        }
        if !parent.is_null() {
            // Return to the pointer-reversed parent: its cursor names the slot
            // holding its own parent link. Restore a mortal count immediately
            // because parking at slot `0` stores `0` (`RC_IMMORTAL`) in the
            // count field, which would otherwise mislead `block::payload_bytes`
            // when freeing a non-`small` (e.g. `#[global-heap]` / custom-heap)
            // shaped block under `RC_DEBUG`.
            cur = parent;
            h = unsafe { block::read_header(cur) };
            let at = block::rc(h) as usize;
            parent = unsafe { cur.cast::<i64>().add(at).read() } as usize as *mut u8;
            h = with_rc(h, block::RC_FRESH);
            unsafe { block::write_header(cur, h) };
            if let Some(mut m) = unsafe { block::inline_tobj_mask(cur, h) } {
                if forward {
                    if at + 1 < 64 {
                        m &= !((1u64 << (at + 1)) - 1);
                    } else {
                        m = 0;
                    }
                } else if at < 64 {
                    m &= (1u64 << at) - 1;
                }
                cur_mask = Some(m);
            } else {
                cur_mask = None;
                resume = Some(at);
            }
        } else if sp > 0 {
            sp -= 1;
            // SAFETY: `stack[0..sp]` was written before `sp` was incremented.
            let (p_cur, p_h, p_mask) = unsafe { stack[sp].assume_init() };
            cur = p_cur;
            h = p_h;
            cur_mask = Some(p_mask);
        } else {
            return;
        }
    }
}

/// Keep allocator and destructor dispatch out of the scan loop. Inlining
/// duplicates both at every leaf and tail-descent site.
///
/// Free the dead block `p` (header `h`, its kind intact) after releasing
/// what its runtime box owns outside the block.
///
/// # Safety
///
/// `p` is a dead heap block whose children have been released; `debug`
/// and `local` are as [`block::free_in`] takes them.
#[inline(always)]
unsafe fn dispose_fast(
    p: *mut u8,
    h: u64,
    debug: bool,
    local: Option<&crate::small::Heap>,
    batch: Option<&mut crate::small::RemoteBatch>,
) {
    if !debug
        && !recording_disposal_order()
        && unsafe { crate::abi::can_free_directly(p, h) }
        && unsafe { crate::heap::try_free_small_fast(local, p.sub(block::HEADER_BYTES), batch) }
    {
        return;
    }
    unsafe { dispose(p, h, debug, local) };
}

#[inline(never)]
unsafe fn dispose(p: *mut u8, h: u64, debug: bool, local: Option<&crate::small::Heap>) {
    #[cfg(test)]
    FREE_LOG.with(|log| {
        if let Some(v) = log.borrow_mut().as_mut() {
            v.push(p as usize);
        }
    });
    if block::kind(h) == block::KIND_FINALIZED {
        unsafe { crate::finalized::finalize_block(p, h) };
    }
    unsafe {
        crate::abi::drop_box_payload(p, block::kind(h));
        block::free_in(p, h, debug, local);
    }
}

/// Dispose an unreachable block after every counted pointer edge was detached.
///
/// # Safety
/// The block has no external owner, no later access is possible, and its original
/// header is intact; outgoing live edges have already been released exactly once.
pub(crate) unsafe fn dispose_detached(p: *mut u8, h: u64) {
    unsafe { dispose(p, h, crate::heap::rc_debug(), crate::small::local()) };
}

#[cfg(test)]
thread_local! {
    /// The blocks this thread's releases freed, in order, while a test
    /// records them.
    static FREE_LOG: std::cell::RefCell<Option<Vec<usize>>> = const { std::cell::RefCell::new(None) };
    /// Optional per-thread override for `release_graph` low-to-high traversal
    /// so unit tests exercise both forward and reverse modes deterministically.
    static FORCE_RELEASE_FORWARD: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
#[inline(always)]
fn recording_disposal_order() -> bool {
    FREE_LOG.with(|cell| cell.borrow().is_some())
}

#[cfg(not(test))]
#[inline(always)]
const fn recording_disposal_order() -> bool {
    false
}

#[inline(always)]
fn release_forward(tail_free: bool) -> bool {
    #[cfg(test)]
    if let Some(forced) = FORCE_RELEASE_FORWARD.with(std::cell::Cell::get) {
        return forced;
    }
    tail_free && !crate::finalized::has_finalizers()
}

// ===========================================================================
// Read-only graph pin pool (`cinch_pin_pool_*`)
// ===========================================================================

/// High-byte handle tags distinguishing encoded [`PinPool`] handles (pin mode
/// vs protect mode) from GPU device context IDs (`>= 1`), error codes (`-1..-64`),
/// and `0`.
const PIN_POOL_MAGIC_MASK: u64 = 0xFF00_0000_0000_0000;
const PIN_POOL_MAGIC_TAG: u64 = 0xA500_0000_0000_0000;
const PIN_POOL_PROTECT_TAG: u64 = 0xA600_0000_0000_0000;

/// Maximum initial `Vec` capacity accepted from `cap_hint` in [`cinch_pin_pool_new`].
const PIN_POOL_MAX_HINT: usize = 1 << 20;

/// Cached `CINCH_PIN_POOL` toggle: `0` unread, `1` enabled (default), `2` disabled (`=0`).
static PIN_POOL_ENABLED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

#[inline]
fn pin_pool_enabled() -> bool {
    match PIN_POOL_ENABLED.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let off = crate::heap::env_bytes(c"CINCH_PIN_POOL") == Some(b"0");
            PIN_POOL_ENABLED.store(if off { 2 } else { 1 }, Ordering::Relaxed);
            !off
        }
    }
}

/// Fast open-addressing power-of-2 pointer set (linear probing, `0` = empty)
/// with a 64-bit 2-bit Bloom filter so misses in [`cinch_pin_graph`] exit in
/// ~1-2 instructions without touching the backing table or SipHash.
struct PtrSet {
    bloom: u64,
    slots: Vec<usize>,
    len: usize,
}

impl PtrSet {
    const INITIAL_CAP: usize = 256;

    #[inline]
    const fn new() -> Self {
        Self {
            bloom: 0,
            slots: Vec::new(),
            len: 0,
        }
    }

    #[inline(always)]
    fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    fn mix(addr: usize) -> u64 {
        ((addr as u64) >> 3).wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }

    #[inline(always)]
    fn bloom_bits(h: u64) -> u64 {
        (1u64 << (h >> 58)) | (1u64 << ((h >> 52) & 63))
    }

    #[inline(always)]
    fn contains(&self, addr: usize) -> bool {
        if self.len == 0 {
            return false;
        }
        let h = Self::mix(addr);
        let b = Self::bloom_bits(h);
        if (self.bloom & b) != b {
            return false;
        }
        let mask = self.slots.len() - 1;
        let mut i = (h >> 32) as usize & mask;
        loop {
            let s = unsafe { *self.slots.get_unchecked(i) };
            if s == addr {
                return true;
            }
            if s == 0 {
                return false;
            }
            i = (i + 1) & mask;
        }
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self) {
        let new_cap = if self.slots.is_empty() {
            Self::INITIAL_CAP
        } else {
            self.slots.len() * 2
        };
        let mut next = vec![0usize; new_cap];
        let mask = new_cap - 1;
        for &addr in &self.slots {
            if addr != 0 {
                let mut i = (Self::mix(addr) >> 32) as usize & mask;
                while next[i] != 0 {
                    i = (i + 1) & mask;
                }
                next[i] = addr;
            }
        }
        self.slots = next;
    }

    #[inline(always)]
    fn insert(&mut self, addr: usize) -> bool {
        debug_assert_ne!(addr, 0);
        if (self.len + 1) * 2 > self.slots.len() {
            self.grow();
        }
        let h = Self::mix(addr);
        let mask = self.slots.len() - 1;
        let mut i = (h >> 32) as usize & mask;
        loop {
            let slot = unsafe { self.slots.get_unchecked_mut(i) };
            if *slot == addr {
                return false;
            }
            if *slot == 0 {
                *slot = addr;
                self.len += 1;
                self.bloom |= Self::bloom_bits(h);
                return true;
            }
            i = (i + 1) & mask;
        }
    }
}

/// Session- or request-scoped owner of immutable heap graphs pinned to `RC_IMMORTAL` (`0`).
///
/// Pinned blocks become zero-write no-ops for `cinch_dup`, `cinch_drop`, and
/// `cinch_mark_mt` across all threads, eliminating cross-core `lock xadd`
/// contention on long-lived read-only graphs while preserving exact
/// `CINCH_LEAK_CHECK=1` (`leaked=0`) and `CINCH_RC_DEBUG=1` soundness when
/// [`cinch_pin_pool_destroy`] runs after all references have ended.
struct PinPool {
    /// Every mortal heap block whose header `rc` was transitioned to `RC_IMMORTAL`
    /// by this pool (each block recorded exactly once).
    blocks: Vec<*mut u8>,
    /// Counted references owned by pinned blocks pointing to non-pinnable
    /// (mutable, synchronization, finalized, or protected) mortal blocks. Each
    /// edge is recorded once and released via `cinch_drop` at [`cinch_pin_pool_destroy`].
    unpinned_refs: Vec<i64>,
    /// Optional set of caller-owned mortal block addresses (e.g. `TargetProfile`,
    /// `CompileTuning`, `ServeObjectRequest`) that must NEVER be pinned into a
    /// shorter-lived per-request pool; treated identically to non-pinnable kinds.
    protected: PtrSet,
    /// Reusable DFS worklist across [`cinch_pin_pool_protect`] and
    /// [`cinch_pin_graph`] calls to avoid per-call scratch Vec alloc/free.
    worklist: Vec<(*mut u8, u64)>,
}

#[inline]
fn encode_pin_pool(ptr: *mut PinPool) -> i64 {
    let addr = ptr as usize as u64;
    if (addr & PIN_POOL_MAGIC_MASK) != 0 {
        crate::abi::panic_exit(b"compiler bug: pin pool pointer collides with handle tag");
    }
    (addr | PIN_POOL_MAGIC_TAG) as i64
}

/// Whether `handle` is an encoded [`PinPool`] handle created by [`cinch_pin_pool_new`].
#[inline(always)]
pub(crate) fn is_pin_pool_handle(handle: i64) -> bool {
    ((handle as u64) & PIN_POOL_MAGIC_MASK) == PIN_POOL_MAGIC_TAG
}

/// Whether `handle` is an encoded protect-mode [`PinPool`] handle created by
/// [`cinch_pin_pool_protect_handle`].
#[inline(always)]
pub(crate) fn is_pin_protect_handle(handle: i64) -> bool {
    ((handle as u64) & PIN_POOL_MAGIC_MASK) == PIN_POOL_PROTECT_TAG
}

#[inline]
fn decode_pin_pool(handle: i64) -> *mut PinPool {
    if handle == 0 {
        return std::ptr::null_mut();
    }
    if is_pin_pool_handle(handle) || is_pin_protect_handle(handle) {
        ((handle as u64) & !PIN_POOL_MAGIC_MASK) as usize as *mut PinPool
    } else if handle > 0 {
        handle as usize as *mut PinPool
    } else {
        std::ptr::null_mut()
    }
}

/// Whether blocks of kind `k` are immutable and safe to pin as `RC_IMMORTAL`.
///
/// Mutable cells (`KIND_MEMO`, `KIND_KNOT`, `KIND_TVAR`), synchronization
/// primitives (`KIND_MVAR`, `KIND_ATOMIC`, `KIND_RWLOCK`, `KIND_CHANNEL`,
/// `KIND_SELECT`), and finalized boxes (`KIND_FINALIZED`) stay on normal RC.
#[inline(always)]
fn is_pinnable_kind(k: u8) -> bool {
    matches!(
        k,
        block::KIND_CTOR
            | block::KIND_CLOSURE
            | block::KIND_DICT
            | block::KIND_NAT
            | block::KIND_INT
            | block::KIND_BYTES
            | block::KIND_CODE
            | block::KIND_BOXED_SCALAR
            | block::KIND_RAW
            | block::KIND_ARRAY
            | block::KIND_TENSOR
            | block::KIND_COLUMNAR
            | block::KIND_BYTES_MAPPED
            | block::KIND_BYTES_VIEW
    )
}

/// Create a new read-only graph pin pool with optional initial block capacity
/// hint `cap_hint`. Returns an opaque handle (or `0` when `CINCH_PIN_POOL=0`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_pin_pool_new(cap_hint: i64) -> i64 {
    if !pin_pool_enabled() {
        return 0;
    }
    let cap = if cap_hint <= 0 {
        0
    } else {
        (cap_hint as usize).min(PIN_POOL_MAX_HINT)
    };
    let pool = Box::new(PinPool {
        blocks: Vec::with_capacity(cap),
        unpinned_refs: Vec::new(),
        protected: PtrSet::new(),
        worklist: Vec::new(),
    });
    encode_pin_pool(Box::into_raw(pool))
}

/// Convert a live [`cinch_pin_pool_new`] handle into its protect-mode handle
/// for [`cinch_device_upload_array`] dispatch (`0` stays `0`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_pin_pool_protect_handle(pool: i64) -> i64 {
    if pool == 0 {
        return 0;
    }
    let ptr = decode_pin_pool(pool);
    if ptr.is_null() {
        return 0;
    }
    ((ptr as usize as u64) | PIN_POOL_PROTECT_TAG) as i64
}

/// IO sequencing barrier for polymorphic pin/protect calls (`serve-object.cinch`),
/// returning `count` unchanged so pure-expression simplification cannot elide
/// or reorder pinning past [`cinch_pin_pool_destroy`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_pin_pool_commit(_pool: i64, count: i64) -> i64 {
    count
}

/// Record every mortal heap block reachable from `root` in `pool`'s protected
/// set so subsequent [`cinch_pin_graph`] calls leave those blocks on normal RC
/// (recording any edges from pinned parents in `unpinned_refs`). Skips
/// `RC_IMMORTAL` blocks in O(1). Returns the number of newly protected blocks.
///
/// # Safety
///
/// `pool` is `0` or a live pin pool handle, and `root` is `0`, an immediate,
/// or a live block word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_pin_pool_protect(pool: i64, root: i64) -> i64 {
    let pool_ptr = decode_pin_pool(pool);
    if pool_ptr.is_null() || !is_block_word(root) {
        return 0;
    }
    let pool = unsafe { &mut *pool_ptr };
    let debug = crate::heap::rc_debug();
    pool.worklist.clear();
    let mut count: i64 = 0;

    #[inline(always)]
    unsafe fn mark_protected(
        protected: &mut PtrSet,
        worklist: &mut Vec<(*mut u8, u64)>,
        count: &mut i64,
        word: i64,
        debug: bool,
    ) {
        if !is_block_word(word) {
            return;
        }
        let raw = untag_block(word);
        let p = raw as usize as *mut u8;
        let h = unsafe { block::read_header(p) };
        if debug {
            check(raw, h);
        } else if !live_kind(block::kind(h)) {
            corrupt();
        }
        let rc = block::rc(h);
        if rc == block::RC_IMMORTAL || rc == block::RC_FRAME || rc == block::RC_FRAME_RELEASED {
            return;
        }
        if !protected.insert(p as usize) {
            return;
        }
        *count += 1;
        if let Some(m) = unsafe { block::inline_tobj_mask(p, h) } {
            if m != 0 {
                worklist.push((p, h));
            }
        } else if !unsafe { is_leaf_block(p, h) } {
            worklist.push((p, h));
        }
    }

    let protected = &mut pool.protected;
    let worklist = &mut pool.worklist;
    unsafe { mark_protected(protected, worklist, &mut count, root, debug) };
    while let Some((cur, ch)) = worklist.pop() {
        if let Some(mut mask) = unsafe { block::inline_tobj_mask(cur, ch) } {
            while mask != 0 {
                let at = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let w = unsafe { cur.cast::<i64>().add(at).read() };
                unsafe { mark_protected(protected, worklist, &mut count, w, debug) };
            }
        } else {
            let scan = unsafe { Scan::of(cur, ch) };
            let mut next = 0usize;
            while let Some((at, _)) = scan.counted_from(next) {
                next = at + 1;
                let w = unsafe { cur.cast::<i64>().add(at).read() };
                unsafe { mark_protected(protected, worklist, &mut count, w, debug) };
            }
        }
    }
    count
}

/// Iteratively walk every reachable mortal immutable heap block from `root`
/// (positive OR negative RC), transition its header `rc` to `RC_IMMORTAL` (`0`)
/// preserving `kind` and `layout`, record it once in `pool`, and return the
/// number of newly pinned blocks.
///
/// # Safety
///
/// * `pool` is `0` or a live handle returned by [`cinch_pin_pool_new`] and not
///   yet passed to [`cinch_pin_pool_destroy`].
/// * `root` is `0`, an immediate, or a live block word.
/// * No other thread is concurrently mutating headers of blocks reachable from
///   `root`, and no value that outlives [`cinch_pin_pool_destroy`] may retain
///   a reference to any block pinned into `pool`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_pin_graph(pool: i64, root: i64) -> i64 {
    let pool_ptr = decode_pin_pool(pool);
    if pool_ptr.is_null() || !is_block_word(root) {
        return 0;
    }
    let pool = unsafe { &mut *pool_ptr };
    let debug = crate::heap::rc_debug();
    let has_protected = !pool.protected.is_empty();
    pool.worklist.clear();
    let mut pinned: i64 = 0;

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    unsafe fn visit_word(
        blocks: &mut Vec<*mut u8>,
        unpinned_refs: &mut Vec<i64>,
        protected: &PtrSet,
        worklist: &mut Vec<(*mut u8, u64)>,
        pinned: &mut i64,
        word: i64,
        from_pinned_parent: bool,
        has_protected: bool,
        debug: bool,
    ) {
        if !is_block_word(word) {
            return;
        }
        let raw = untag_block(word);
        let p = raw as usize as *mut u8;
        let h = unsafe { block::read_header(p) };
        if debug {
            check(raw, h);
        } else if !live_kind(block::kind(h)) {
            corrupt();
        }
        let rc = block::rc(h);
        if rc == block::RC_IMMORTAL || rc == block::RC_FRAME || rc == block::RC_FRAME_RELEASED {
            return;
        }
        let k = block::kind(h);
        if !is_pinnable_kind(k) || (has_protected && protected.contains(p as usize)) {
            if from_pinned_parent {
                unpinned_refs.push(raw);
            }
            return;
        }
        #[cfg(test)]
        if k == block::KIND_ARRAY {
            crate::cycle::retire_array(p as usize);
        }
        let pinned_h = with_rc(h, block::RC_IMMORTAL);
        debug_assert_eq!(pinned_h, block::header(block::RC_IMMORTAL, k, block::layout(h)));
        unsafe { block::write_header(p, pinned_h) };
        blocks.push(p);
        *pinned += 1;
        if let Some(m) = unsafe { block::inline_tobj_mask(p, pinned_h) } {
            if m != 0 {
                worklist.push((p, pinned_h));
            }
        } else if !unsafe { is_leaf_block(p, pinned_h) } {
            worklist.push((p, pinned_h));
        }
    }

    let blocks = &mut pool.blocks;
    let unpinned_refs = &mut pool.unpinned_refs;
    let protected = &pool.protected;
    let worklist = &mut pool.worklist;
    unsafe {
        visit_word(
            blocks,
            unpinned_refs,
            protected,
            worklist,
            &mut pinned,
            root,
            false,
            has_protected,
            debug,
        )
    };
    while let Some((cur, ch)) = worklist.pop() {
        if let Some(mut mask) = unsafe { block::inline_tobj_mask(cur, ch) } {
            while mask != 0 {
                let at = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let w = unsafe { cur.cast::<i64>().add(at).read() };
                unsafe {
                    visit_word(
                        blocks,
                        unpinned_refs,
                        protected,
                        worklist,
                        &mut pinned,
                        w,
                        true,
                        has_protected,
                        debug,
                    )
                };
            }
        } else {
            let scan = unsafe { Scan::of(cur, ch) };
            let mut next = 0usize;
            while let Some((at, _)) = scan.counted_from(next) {
                next = at + 1;
                let w = unsafe { cur.cast::<i64>().add(at).read() };
                unsafe {
                    visit_word(
                        blocks,
                        unpinned_refs,
                        protected,
                        worklist,
                        &mut pinned,
                        w,
                        true,
                        has_protected,
                        debug,
                    )
                };
            }
        }
    }
    if pinned > 0 {
        std::sync::atomic::fence(Ordering::Release);
    }
    pinned
}

/// Pin every counted element of `arr` (`KIND_ARRAY`) into `pool`, leaving `arr`
/// itself mortal so the caller's temporary wrapper array is freed immediately.
///
/// # Safety
///
/// `pool` is a valid pin pool handle (or `0`) and `arr` is a live `KIND_ARRAY`
/// word.
pub(crate) unsafe fn pin_array_elements(pool: i64, arr: i64) -> i64 {
    if pool == 0 || !is_block_word(arr) {
        return 0;
    }
    let raw = untag_block(arr);
    let p = raw as usize as *const u8;
    let h = unsafe { block::read_header(p) };
    if block::kind(h) != block::KIND_ARRAY {
        return 0;
    }
    let scan = unsafe { Scan::of(p, h) };
    let mut total: i64 = 0;
    let mut next = 0usize;
    while let Some((at, _)) = scan.counted_from(next) {
        next = at + 1;
        let elem = unsafe { p.cast::<i64>().add(at).read() };
        total = total.wrapping_add(unsafe { cinch_pin_graph(pool, elem) });
    }
    total
}

/// Protect every counted element of `arr` (`KIND_ARRAY`) in `pool` so
/// subsequent [`cinch_pin_graph`] calls leave those subgraphs on normal RC.
///
/// # Safety
///
/// `pool` is a valid protect-mode pin pool handle (or `0`) and `arr` is a live
/// `KIND_ARRAY` word.
pub(crate) unsafe fn protect_array_elements(pool: i64, arr: i64) -> i64 {
    if pool == 0 || !is_block_word(arr) {
        return 0;
    }
    let raw = untag_block(arr);
    let p = raw as usize as *const u8;
    let h = unsafe { block::read_header(p) };
    if block::kind(h) != block::KIND_ARRAY {
        return 0;
    }
    let scan = unsafe { Scan::of(p, h) };
    let mut total: i64 = 0;
    let mut next = 0usize;
    while let Some((at, _)) = scan.counted_from(next) {
        next = at + 1;
        let elem = unsafe { p.cast::<i64>().add(at).read() };
        total = total.wrapping_add(unsafe { cinch_pin_pool_protect(pool, elem) });
    }
    total
}

/// Destroy `pool`, releasing every recorded reference to non-pinnable mortal
/// children and shallowly freeing every pinned block (including external
/// Rust-owned payloads for `BYTES`, `BYTES_MAPPED`, `NAT`, `INT`) so
/// `LIVE_BLOCKS` returns cleanly to zero and `CINCH_RC_DEBUG=1` poisons each
/// freed block. Returns the number of pinned blocks freed.
///
/// # Safety
///
/// * `pool` is `0` or a live handle returned by [`cinch_pin_pool_new`] that
///   has not yet been destroyed.
/// * Every reference to any block pinned in `pool` is dead and will never be
///   dereferenced or dropped after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_pin_pool_destroy(pool: i64) -> i64 {
    let pool_ptr = decode_pin_pool(pool);
    if pool_ptr.is_null() {
        return 0;
    }
    let pool = unsafe { Box::from_raw(pool_ptr) };
    // Drop non-pinnable child references FIRST while pinned blocks are still
    // intact (e.g., in case a finalized/memo/mvar child drops a pinned block).
    for w in pool.unpinned_refs {
        unsafe { cinch_drop(w) };
    }
    let debug = crate::heap::rc_debug();
    let local = crate::small::local();
    let fast_free = !debug && !recording_disposal_order() && crate::heap::fast_free_enabled();
    let (range_base, range_len) = crate::small::range_snapshot();
    let local_ptr = local.map_or(std::ptr::null(), |hp| hp as *const crate::small::Heap);
    let mut batch = crate::small::RemoteBatch::default();
    let mut stats = ReleaseBatch {
        local,
        blocks: 0,
        bytes: 0,
    };
    let freed = pool.blocks.len() as i64;
    for p in pool.blocks.into_iter().rev() {
        let h = unsafe { block::read_header(p) };
        let k = block::kind(h);
        if fast_free
            && ((block::kind_has_shape(k) && !block::shape_escaped(block::layout(h)))
                || (k == block::KIND_BYTES_VIEW && block::layout(h) != block::LAYOUT_BIG)
                || (k == block::KIND_BYTES
                    && block::layout(h) != block::LAYOUT_BIG
                    && unsafe { (*p.cast::<crate::bytes::Bytes>()).is_inline() }))
        {
            let base = unsafe { p.sub(block::HEADER_BYTES) };
            if (base as usize).wrapping_sub(range_base) < range_len {
                let sz = unsafe { crate::small::free_small_counted(base, local_ptr, &mut batch) };
                stats.blocks += 1;
                stats.bytes += sz;
                continue;
            }
        }
        let live_h = with_rc(h, block::RC_FRESH);
        if !block::kind_has_shape(k) {
            unsafe { crate::abi::drop_box_payload(p, k) };
        }
        unsafe { block::free_in(p, live_h, debug, local) };
    }
    freed
}

/// The leak check at program exit: under `CINCH_LEAK_CHECK=1`, write
/// `cinch-leak: live=<n> immortal=<n> leaked=<n>` to stderr, where
/// `leaked` is the live header blocks that are not immortal, and return
/// [`crate::abi::EXIT_LEAK`] when it is not zero. Otherwise `code`, the
/// program's own exit word, is returned unchanged. The generated entry
/// glue calls it after `main` returns, so a fault keeps its own exit code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_exit_check(code: i64) -> i64 {
    if !crate::heap::leak_check() {
        return code;
    }
    crate::arena::drain_chunk_pool();
    let (_, _, immortal, _) = crate::heap::block_stats();
    let live = crate::heap::live_blocks();
    let leaked = live.saturating_sub(immortal);
    crate::heap::write_leak_report(live, immortal, leaked);
    if leaked == 0 {
        code
    } else {
        i64::from(crate::abi::EXIT_LEAK)
    }
}

/// Force a `KIND_MEMO` (`delay`) cell inside the heap that owns `cell`
/// (`owner(memo_cell)`), preventing a depth-0 memo cell forced inside a
/// depth-1 `with-heap heap/bump` from caching a depth-1 pointer inside depth 0.
///
/// Mirrors the state machine of `__cinch_demand` / `@cinch.typed.memo.demand`:
/// * `state == 0`: transitions to `1`, moves the thunk out of word 1, switches
///   `CURRENT_ALLOC` to `owner(cell)` via [`crate::allocator::with_memo_owner`],
///   invokes `thunk(0)`, stores the cached result (and owned word when
///   `counted != 0` and non-immediate), transitions to `2`, and returns the
///   value word (borrowed; caller dups if counted).
/// * `state == 2`: returns the cached value word in word 2.
/// * `state == 1` or corrupt: traps with [`crate::abi::cinch_blackhole`].
///
/// # Safety
///
/// `cell` must be a live `KIND_MEMO` block word (24-byte payload).
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_memo_force(cell: i64, counted: i64) -> i64 {
    if !is_block_word(cell) {
        crate::abi::cinch_blackhole();
    }
    let raw = untag_block(cell);
    let p = raw as usize as *mut i64;
    let state = unsafe { p.add(0).read() };
    match state {
        2 => unsafe { p.add(2).read() },
        0 => {
            let thunk = unsafe { p.add(1).read() };
            if thunk == 0 {
                crate::abi::cinch_blackhole();
            }
            unsafe {
                p.add(0).write(1);
                p.add(1).write(0);
            }
            let v = crate::allocator::with_memo_owner(p.cast::<u8>(), || unsafe {
                crate::task::apply_closure(thunk, 0)
            });
            if crate::effects::cinch_ev_is_yielding() != 0 {
                return 0;
            }
            let owned = if counted != 0 && (v & 1) == 0 { v } else { 0 };
            unsafe {
                p.add(1).write(owned);
                p.add(2).write(v);
                p.add(0).write(2);
            }
            v
        }
        _ => crate::abi::cinch_blackhole(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::test_shapes::*;
    use crate::block::{allocate_described, read_header, KIND_CLOSURE, KIND_CTOR, KIND_DICT};

    /// A constructor block of description `description` (a test shape)
    /// holding `fields`.
    fn ctor(description: u64, fields: &[i64]) -> i64 {
        let p = unsafe { allocate_described(fields.len() * 8, KIND_CTOR, description, false) }.cast::<i64>();
        for (i, f) in fields.iter().enumerate() {
            unsafe { p.add(i).write(*f) };
        }
        p as usize as i64
    }

    fn rc_of(word: i64) -> i64 {
        block::rc(unsafe { read_header(word as usize as *const u8) })
    }

    /// Run `f` recording the blocks its releases free on this thread.
    fn freed_by(f: impl FnOnce()) -> Vec<usize> {
        FREE_LOG.with(|l| *l.borrow_mut() = Some(Vec::new()));
        f();
        FREE_LOG.with(|l| l.borrow_mut().take().unwrap())
    }

    /// A static immortal block, like the code generator's `.blk`.
    fn immortal_nil() -> i64 {
        static IMMORTAL_NIL: [u64; 2] = [block::static_header(block::KIND_CTOR, field_of(NIL)), 0];
        IMMORTAL_NIL.as_ptr().wrapping_add(1) as usize as i64
    }

    #[test]
    fn a_million_cell_list_releases_in_constant_stack() {
        const N: usize = 1_000_000;
        // The list is 24 MB: keep the live-bytes measurement of
        // `abi::tests` from seeing it.
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        // A small stack: any recursion per cell would overflow it.
        let handle = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let mut xs = immortal_nil();
                for i in 0..N {
                    xs = ctor(CONS_T, &[((i as i64) << 1) | 1, xs]);
                }
                let freed = freed_by(|| unsafe { cinch_drop(xs) });
                freed.len()
            })
            .expect("spawn");
        assert_eq!(handle.join().expect("release thread"), N);
    }

    #[test]
    fn releasing_remote_inline_bytes_keeps_a_shared_leaf_alive() {
        // Several full remote batches and a partial one after the owner exits.
        const N: u64 = 257;
        let (root, retained) = std::thread::spawn(|| {
            let retained = crate::abi::box_bytes_copy_slice(b"keep");
            unsafe { cinch_dup(retained) };
            let mut list = ctor(CONS_O, &[retained, immortal_nil()]);
            for _ in 1..N {
                let leaf = crate::abi::box_bytes_copy_slice(b"drop");
                list = ctor(CONS_O, &[leaf, list]);
            }
            (list, retained)
        })
        .join()
        .unwrap();

        let before = crate::heap::thread_freed();
        unsafe { cinch_drop(root) };
        assert_eq!(crate::heap::thread_freed() - before, 2 * N - 1);
        assert_eq!(rc_of(retained), 1);
        assert_eq!(unsafe { crate::abi::as_bytes(retained) }.as_slice(), b"keep");
        unsafe { cinch_drop(retained) };
        assert_eq!(crate::heap::thread_freed() - before, 2 * N);
    }

    #[test]
    fn shared_substructure_is_freed_exactly_once() {
        let shared = ctor(CONS_T, &[(7 << 1) | 1, immortal_nil()]);
        let a = ctor(PAIR_RO, &[123, shared]);
        unsafe { cinch_dup(shared) };
        let b = ctor(PAIR_RO, &[456, shared]);
        assert_eq!(rc_of(shared), 2);
        let first = freed_by(|| unsafe { cinch_drop(a) });
        assert_eq!(first, vec![a as usize], "the shared tail survives the first owner");
        assert_eq!(rc_of(shared), 1);
        let second = freed_by(|| unsafe { cinch_drop(b) });
        assert_eq!(second, vec![shared as usize, b as usize]);
    }

    #[test]
    fn releasing_a_constructor_runs_the_destructor_of_a_shared_array_element_once() {
        cinch_reclaim_enable();
        let value = unsafe { crate::abi::cinch_bytes_new(4) };
        let format = block::SCAN_OBJ as i64;
        let cell = unsafe { crate::mvar::cinch_mvar_new(value, format, 1) };
        let array = unsafe { crate::arrays::cinch_array_replicate(2, cell, format) };
        unsafe { cinch_drop(cell) };
        let parent = ctor(PAIR_RO, &[0, array]);

        // Only the MVar destructor can release the byte buffer it owns.
        let mut freed = freed_by(|| unsafe { cinch_drop(parent) });
        let mut expected = [parent, array, cell, value].map(|w| w as usize);
        freed.sort_unstable();
        expected.sort_unstable();
        assert_eq!(freed, expected);
    }

    #[test]
    fn children_are_released_in_reverse_slot_order_before_their_parent() {
        let leaves: Vec<i64> = (0..4).map(|_| ctor(NIL, &[])).collect();
        // The third child has its own child, freed before it.
        let inner = ctor(CONS_O, &[ctor(NIL, &[]), immortal_nil()]);
        let grand = unsafe { (inner as usize as *const i64).read() };
        let quad = ctor(QUAD, &[leaves[0], leaves[1], inner, leaves[3]]);
        let order = freed_by(|| unsafe { cinch_drop(quad) });
        let want: Vec<usize> = [leaves[3], grand, inner, leaves[1], leaves[0], quad].iter().map(|w| *w as usize).collect();
        assert_eq!(order, want);
        // `leaves[2]` was never referenced: release one by itself.
        assert_eq!(freed_by(|| unsafe { cinch_drop(leaves[2]) }), vec![leaves[2] as usize]);
    }

    #[test]
    fn tobj_immediates_are_skipped_and_boxed_numbers_freed() {
        let digits = b"340282366920938463463374607431768211456";
        let big = unsafe { crate::abi::cinch_nat_from_decimal(digits.as_ptr(), digits.len()) };
        assert!(is_block_word(big));
        let small = crate::abi::cinch_nat_from_i64(41);
        assert!(!is_block_word(small));
        let tail = ctor(CONS_T, &[small, immortal_nil()]);
        let xs = ctor(CONS_T, &[big, tail]);
        let freed = freed_by(|| unsafe { cinch_drop(xs) });
        assert_eq!(freed, vec![tail as usize, big as usize, xs as usize]);
    }

    #[test]
    fn raw_slots_are_never_touched() {
        // An even raw word that is not a block: dereferencing it would
        // crash.
        let xs = ctor(PAIR_RO, &[0x10, immortal_nil()]);
        assert_eq!(freed_by(|| unsafe { cinch_drop(xs) }), vec![xs as usize]);
    }

    #[test]
    fn counts_above_one_only_decrement() {
        let xs = ctor(CONS_T, &[3, immortal_nil()]);
        unsafe {
            cinch_dup(xs);
            cinch_dup(xs);
        }
        assert_eq!(rc_of(xs), 3);
        assert!(freed_by(|| unsafe { cinch_drop(xs) }).is_empty());
        assert!(freed_by(|| unsafe { cinch_drop(xs) }).is_empty());
        assert_eq!(rc_of(xs), 1);
        assert_eq!(freed_by(|| unsafe { cinch_drop_slow(xs) }), vec![xs as usize]);
        // Immediates, null and immortal blocks are ignored.
        unsafe {
            cinch_dup(0);
            cinch_drop(0);
            cinch_dup(0x2b);
            cinch_drop(0x2b);
            cinch_dup(immortal_nil());
            cinch_drop(immortal_nil());
        }
        assert_eq!(rc_of(immortal_nil()), 0);
    }

    #[test]
    fn closures_scan_their_filled_slots_by_shape() {
        crate::block::install_test_layouts();
        let obj = ctor(NIL, &[]);
        let boxed = crate::abi::cinch_int_from_i64(i64::MIN);
        // Two of three parameters filled: the raw third slot is not there.
        let clo = unsafe { allocate_described(5 * 8, KIND_CLOSURE, CLOSURE_OTR, false) }.cast::<i64>();
        unsafe {
            clo.write(0x1000);
            clo.add(1).write(3);
            clo.add(2).write(2);
            clo.add(3).write(obj);
            clo.add(4).write(boxed);
        }
        let w = clo as usize as i64;
        let freed = freed_by(|| unsafe { cinch_drop(w) });
        assert_eq!(freed, vec![boxed as usize, obj as usize, w as usize]);
    }

    #[test]
    fn dictionaries_scan_closure_methods_but_not_value_methods() {
        crate::block::install_test_layouts();
        let method = ctor(NIL, &[]);
        let dict = unsafe { allocate_described(3 * 8, KIND_DICT, DICT_OR, false) }.cast::<i64>();
        unsafe {
            dict.write(2);
            dict.add(1).write(method);
            dict.add(2).write(0x40);
        }
        let w = dict as usize as i64;
        assert_eq!(freed_by(|| unsafe { cinch_drop(w) }), vec![method as usize, w as usize]);
    }

    #[test]
    fn wide_constructors_read_their_map_extension() {
        let mut fields = Vec::new();
        let mut want = Vec::new();
        for w in 0..WIDE_WORDS {
            match wide_code(w) {
                block::SCAN_OBJ => {
                    let c = ctor(NIL, &[]);
                    want.push(c as usize);
                    fields.push(c);
                }
                block::SCAN_TOBJ => fields.push(((w as i64) << 1) | 1),
                // An even raw word: touching it would crash.
                _ => fields.push(0x10),
            }
        }
        let wide = ctor(wide(), &fields);
        want.reverse();
        want.push(wide as usize);
        assert_eq!(freed_by(|| unsafe { cinch_drop(wide) }), want);
    }

    #[test]
    fn memo_cells_scan_the_owned_slot_and_skip_the_untyped_value() {
        let thunk = ctor(NIL, &[]);
        let cell = unsafe { crate::abi::cinch_alloc(24, i64::from(block::KIND_MEMO)) };
        let p = cell as usize as *mut i64;
        unsafe {
            p.write(0);
            p.add(1).write(thunk);
            p.add(2).write(0x10);
        }
        assert_eq!(freed_by(|| unsafe { cinch_drop(cell) }), vec![thunk as usize, cell as usize]);

        let value = ctor(NIL, &[]);
        let cell = unsafe { crate::abi::cinch_alloc(24, i64::from(block::KIND_MEMO)) };
        let p = cell as usize as *mut i64;
        unsafe {
            p.write(2);
            p.add(1).write(value);
            p.add(2).write(value);
        }
        assert_eq!(freed_by(|| unsafe { cinch_drop(cell) }), vec![value as usize, cell as usize]);
    }

    #[test]
    fn debug_mode_poisons_and_quarantines_freed_blocks() {
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));
        let xs = ctor(CONS_T, &[5, immortal_nil()]);
        unsafe { cinch_drop(xs) };
        let h = unsafe { read_header(xs as usize as *const u8) };
        assert_eq!(block::kind(h), block::KIND_FREED);
        let p = xs as usize as *const u64;
        assert_eq!(unsafe { [p.read(), p.add(1).read()] }, [block::POISON; 2]);
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
    }

    #[test]
    fn an_empty_mask_scans_nothing() {
        // No counted field: the words are raw, and touching one would crash.
        let w = ctor(crate::block::inline_description(crate::block::shape_field(2, 0)), &[0x10, 0x20]);
        assert_eq!(freed_by(|| unsafe { cinch_drop(w) }), vec![w as usize]);
    }

    /// The first `n` payload words of the block behind `w`.
    fn words_of(w: i64, n: usize) -> Vec<i64> {
        (0..n).map(|i| unsafe { (w as usize as *const i64).add(i).read() }).collect()
    }

    #[test]
    fn concurrent_counts_on_one_marked_block_end_exact_and_free_once() {
        // Eight threads hammer one marked cell, each round four
        // read-modify-writes of the same header word, through both the
        // generic and the `_mt` entry points, under the debug checks (a
        // count that reached zero early would free the cell, and the next
        // operation on it would trap). 8 x 200,000 rounds is 6.4 million
        // contended updates of one cache line: a plain load and store in
        // place of the atomics loses updates within the first few
        // thousand, so a wrong count shows in every run.
        const THREADS: usize = 8;
        const ROUNDS: usize = 200_000;
        let leaf = ctor(NIL, &[]);
        let xs = ctor(CONS_O, &[leaf, immortal_nil()]);
        unsafe { cinch_mark_mt(xs) };
        assert_eq!((rc_of(xs), rc_of(leaf)), (-1, -1));
        let race = |last: bool| -> Vec<usize> {
            // One reference per thread, taken before the threads start,
            // as a spawn hands its body over.
            for _ in 0..THREADS {
                unsafe { cinch_dup(xs) };
            }
            let start = std::sync::Arc::new(std::sync::Barrier::new(THREADS + 1));
            let threads: Vec<_> = (0..THREADS)
                .map(|t| {
                    let start = std::sync::Arc::clone(&start);
                    std::thread::spawn(move || {
                        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));
                        start.wait();
                        for r in 0..ROUNDS {
                            unsafe {
                                if (r + t) % 2 == 0 {
                                    cinch_dup(xs);
                                    cinch_dup(xs);
                                    cinch_drop(xs);
                                    cinch_drop(xs);
                                } else {
                                    cinch_dup_mt(xs);
                                    cinch_drop_mt(xs);
                                    cinch_dup_mt(xs);
                                    cinch_drop_mt(xs);
                                }
                            }
                        }
                        freed_by(|| unsafe { cinch_drop(xs) })
                    })
                })
                .collect();
            crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));
            start.wait();
            // The last round also drops this thread's own reference while
            // the others still run, so any of the nine may free the cell.
            let mut freed = if last { freed_by(|| unsafe { cinch_drop(xs) }) } else { Vec::new() };
            for t in threads {
                freed.extend(t.join().expect("count thread"));
            }
            crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
            freed
        };
        // Every thread's operations balance: the count ends exactly where
        // it started and nothing is freed.
        assert!(race(false).is_empty());
        assert_eq!((rc_of(xs), rc_of(leaf)), (-1, -1));
        // Whichever thread drops last frees the cell and its child, once.
        let mut freed = race(true);
        freed.sort_unstable();
        let mut want = vec![xs as usize, leaf as usize];
        want.sort_unstable();
        assert_eq!(freed, want);
        for w in [xs, leaf] {
            assert_eq!(block::kind(unsafe { read_header(w as usize as *const u8) }), block::KIND_FREED);
        }
    }

    #[test]
    fn marking_stops_at_immortal_blocks() {
        // An immortal block (count 0) holding a mortal one, so the walk
        // could reach the mortal block only through it.
        let behind = ctor(NIL, &[]);
        let mut cell = [block::static_header(block::KIND_CTOR, field_of(CONS_O)), behind as u64, immortal_nil() as u64];
        let imm = cell.as_mut_ptr().wrapping_add(1) as usize as i64;
        let xs = ctor(CONS_O, &[imm, immortal_nil()]);
        unsafe { cinch_mark_mt(xs) };
        assert_eq!(rc_of(xs), -1);
        assert_eq!((rc_of(imm), rc_of(immortal_nil())), (0, 0));
        assert_eq!(rc_of(behind), 1, "the walk does not pass through an immortal block");
        // An immortal root, an immediate and 0 mark nothing.
        unsafe {
            cinch_mark_mt(imm);
            cinch_mark_mt(0x2b);
            cinch_mark_mt(0);
        }
        assert_eq!(rc_of(behind), 1);
        assert_eq!(words_of(xs, 2), vec![imm, immortal_nil()]);
        assert_eq!(freed_by(|| unsafe { cinch_drop(xs) }), vec![xs as usize]);
        assert_eq!(freed_by(|| unsafe { cinch_drop(behind) }), vec![behind as usize]);
    }

    #[test]
    fn a_marked_subgraph_mixes_with_unmarked_blocks() {
        // `body` stands for a task body: marking it marks `shared`.
        let tail = ctor(CONS_T, &[(1 << 1) | 1, immortal_nil()]);
        let shared = ctor(CONS_T, &[(2 << 1) | 1, tail]);
        let body = ctor(CONS_O, &[shared, immortal_nil()]);
        unsafe { cinch_mark_mt(body) };
        assert_eq!((rc_of(body), rc_of(shared), rc_of(tail)), (-1, -1, -1));
        // Blocks built after the spawn are unmarked, and point into it.
        unsafe { cinch_dup(shared) };
        let plain = ctor(PAIR_RO, &[7, shared]);
        unsafe { cinch_dup(shared) };
        let leaf = ctor(NIL, &[]);
        let last = ctor(NIL, &[]);
        let fresh = ctor(QUAD, &[leaf, shared, immortal_nil(), last]);
        assert_eq!((rc_of(plain), rc_of(fresh), rc_of(shared)), (1, 1, -3));
        // An unmarked block releases with plain counts and decrements its
        // marked child atomically.
        assert_eq!(freed_by(|| unsafe { cinch_drop(plain) }), vec![plain as usize]);
        assert_eq!(rc_of(shared), -2);
        // A second spawn marks what is new and stops at the marked
        // subgraph, whose count is not negated twice; every reversed slot
        // is back as it was.
        let root = ctor(CONS_O, &[fresh, immortal_nil()]);
        let before = words_of(fresh, 4);
        unsafe { cinch_mark_mt(root) };
        assert_eq!(words_of(fresh, 4), before);
        assert_eq!(words_of(root, 2), vec![fresh, immortal_nil()]);
        assert_eq!((rc_of(root), rc_of(fresh), rc_of(leaf), rc_of(last)), (-1, -1, -1, -1));
        assert_eq!((rc_of(shared), rc_of(tail)), (-2, -1));
        // The first body dies alone: `shared` is still held.
        assert_eq!(freed_by(|| unsafe { cinch_drop_mt(body) }), vec![body as usize]);
        assert_eq!(rc_of(shared), -1);
        // The second takes everything left, children in reverse slot
        // order before their parents, atomic counts reaching zero as they
        // go.
        let order = freed_by(|| unsafe { cinch_drop(root) });
        let want: Vec<usize> = [last, tail, shared, leaf, fresh, root].iter().map(|w| *w as usize).collect();
        assert_eq!(order, want);
    }

    #[test]
    fn marking_visits_a_shared_child_once_and_reads_closures_by_shape() {
        crate::block::install_test_layouts();
        let shared = ctor(NIL, &[]);
        unsafe { cinch_dup(shared) };
        let other = ctor(NIL, &[]);
        let boxed = crate::abi::cinch_int_from_i64(i64::MIN);
        // Three filled parameters `(Obj, TObj, Raw)`: the raw word is an
        // even non-pointer that must not be read as a block.
        let clo = unsafe { allocate_described(6 * 8, KIND_CLOSURE, CLOSURE_OTR, false) }.cast::<i64>();
        unsafe {
            clo.write(0x1000);
            clo.add(1).write(3);
            clo.add(2).write(3);
            clo.add(3).write(other);
            clo.add(4).write(boxed);
            clo.add(5).write(0x10);
        }
        let clo = clo as usize as i64;
        let quad = ctor(QUAD, &[shared, clo, shared, immortal_nil()]);
        let before = words_of(clo, 6);
        unsafe { cinch_mark_mt(quad) };
        assert_eq!(words_of(clo, 6), before);
        assert_eq!(words_of(quad, 4), vec![shared, clo, shared, immortal_nil()]);
        assert_eq!(rc_of(shared), -2, "a shared child is marked once");
        assert_eq!((rc_of(quad), rc_of(clo), rc_of(other), rc_of(boxed)), (-1, -1, -1, -1));
        let order = freed_by(|| unsafe { cinch_drop(quad) });
        let want: Vec<usize> = [boxed, other, clo, shared, quad].iter().map(|w| *w as usize).collect();
        assert_eq!(order, want);
    }

    #[test]
    fn a_million_cell_list_marks_in_constant_stack_and_keeps_its_words() {
        const N: usize = 1_000_000;
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let handle = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let mut xs = immortal_nil();
                for i in 0..N {
                    xs = ctor(CONS_T, &[((i as i64) << 1) | 1, xs]);
                }
                unsafe { cinch_mark_mt(xs) };
                // Every cell is marked once and the spine is intact.
                let (mut cell, mut i) = (xs, N);
                while cell != immortal_nil() {
                    i -= 1;
                    assert_eq!(rc_of(cell), -1);
                    let w = words_of(cell, 2);
                    assert_eq!(w[0], ((i as i64) << 1) | 1);
                    cell = w[1];
                }
                assert_eq!(i, 0);
                // A marked list releases through the atomic path.
                freed_by(|| unsafe { cinch_drop(xs) }).len()
            })
            .expect("spawn");
        assert_eq!(handle.join().expect("mark thread"), N);
    }
    /// A frame slot: the header word, then the payload, aligned the way
    /// `seed/src/codegen.rs` aligns one.
    #[repr(align(16))]
    struct Slot([u64; 8]);

    /// A frame block whose payload words are `payload` and whose header
    /// layout is `layout`.
    fn frame_slot(layout: u32, payload: &[i64]) -> Slot {
        let mut slot = Slot([0; 8]);
        slot.0[0] = block::header(block::RC_FRAME, block::KIND_CTOR, layout);
        for (i, w) in payload.iter().enumerate() {
            slot.0[1 + i] = *w as u64;
        }
        slot
    }

    /// The block word of a frame slot's payload.
    fn word_of(slot: &Slot) -> i64 {
        slot.0[1..].as_ptr() as usize as i64
    }

    #[test]
    fn a_frame_block_is_released_once_and_never_freed() {
        crate::block::install_test_layouts();
        let child = ctor(NIL, &[]);
        let slot = frame_slot(field_of(CONS_O), &[child, 0]);
        let w = word_of(&slot);
        unsafe {
            cinch_dup(w);
            cinch_dup(w);
        }
        assert_eq!(rc_of(w), block::RC_FRAME, "a frame block is never counted");
        // The first drop releases the payload: the child dies, the frame
        // block itself stays (its memory is the activation's) and its header
        // says the payload is released.
        assert_eq!(freed_by(|| unsafe { cinch_drop(w) }), vec![child as usize]);
        assert_eq!(rc_of(w), block::RC_FRAME_RELEASED, "the marker is the header's count field");
        // A second drop finds the marker: no second release of the payload
        // and no free of the block.
        assert!(freed_by(|| unsafe { cinch_drop(w) }).is_empty());
        assert_eq!(rc_of(w), block::RC_FRAME_RELEASED);
        // The direct entry point is the same rule, from either state.
        assert!(freed_by(|| unsafe { cinch_frame_release(w) }).is_empty());
        // `cinch_free` is the raw release of a drop specialisation; a frame
        // block never goes through it to the allocator.
        unsafe { crate::abi::cinch_free(w) };
        assert_eq!(rc_of(w), block::RC_FRAME_RELEASED);
        // A spawn's mark stops at a frame block instead of negating it,
        // released or not.
        unsafe { cinch_mark_mt(w) };
        assert_eq!(rc_of(w), block::RC_FRAME_RELEASED);
        // The kind and layout survive the marker, so a case still reads the
        // tag and the payload's map still describes the payload.
        let p = w as usize as *const u8;
        let h = unsafe { block::read_header(p) };
        assert_eq!((block::kind(h), block::layout(h)), (block::KIND_CTOR, field_of(CONS_O)));
        assert_eq!(unsafe { crate::block::ctor_tag_of(p) }, block::shape_field_tag(field_of(CONS_O)));
    }

    #[test]
    fn a_frame_release_walks_every_counted_child_in_reverse() {
        crate::block::install_test_layouts();
        // `QUAD` has four counted words, so the walk has an order to get
        // wrong: reverse payload order.
        let (a, b, c, d) = (ctor(NIL, &[]), ctor(NIL, &[]), ctor(NIL, &[]), ctor(NIL, &[]));
        let slot = frame_slot(field_of(QUAD), &[a, b, c, d]);
        let w = word_of(&slot);
        let freed = freed_by(|| unsafe { cinch_frame_release(w) });
        assert_eq!(freed, vec![d as usize, c as usize, b as usize, a as usize]);
        assert_eq!(rc_of(w), block::RC_FRAME_RELEASED);
    }

    #[test]
    fn a_frame_block_stored_in_a_frame_block_is_released_once() {
        crate::block::install_test_layouts();
        // The parent is a frame block of `{raw; obj}`, the store the pass
        // admits once the parent is itself frame-bound. The parent's release
        // drops the child, whose own release drops its payload, and neither
        // block is freed.
        let leaf = ctor(NIL, &[]);
        let inner = frame_slot(field_of(CONS_O), &[leaf, 0]);
        let inner_w = word_of(&inner);
        let outer = frame_slot(field_of(PAIR_RO), &[0, inner_w]);
        let outer_w = word_of(&outer);
        let freed = freed_by(|| unsafe { cinch_frame_release(outer_w) });
        assert_eq!(freed, vec![leaf as usize]);
        assert_eq!(rc_of(outer_w), block::RC_FRAME_RELEASED);
        assert_eq!(rc_of(inner_w), block::RC_FRAME_RELEASED);
        assert!(!freed.contains(&(inner_w as usize)) && !freed.contains(&(outer_w as usize)));
    }

    #[test]
    fn a_frame_block_child_survives_a_heap_parent_release() {
        crate::block::install_test_layouts();
        let child = ctor(NIL, &[]);
        let slot = frame_slot(field_of(CONS_O), &[child, 0]);
        let w = word_of(&slot);
        // A heap cell holding the frame block: releasing the parent leaves
        // the frame block (and its payload) to the activation, because the
        // heap block can outlive the frame. The pass refuses that store.
        let parent = ctor(CONS_O, &[w, immortal_nil()]);
        let freed = freed_by(|| {
            unsafe { cinch_drop(parent) };
        });
        assert_eq!(freed, vec![parent as usize]);
        assert_eq!(rc_of(w), block::RC_FRAME);
        assert_eq!(rc_of(child), 1);
    }

    #[test]
    fn a_frame_block_never_reaches_the_allocator_through_a_release() {
        crate::block::install_test_layouts();
        let child = ctor(NIL, &[]);
        let slot = frame_slot(field_of(CONS_O), &[child, 0]);
        let w = word_of(&slot);
        // `cinch_drop_slow` ends in the allocator for a heap block; a frame
        // block that arrives there (a module with no frame arm, so a
        // compiler bug) releases the payload and returns instead of freeing
        // memory the stack owns.
        assert_eq!(freed_by(|| unsafe { cinch_drop_slow(w) }), vec![child as usize]);
        assert_eq!(rc_of(w), block::RC_FRAME_RELEASED);
        assert!(freed_by(|| unsafe { cinch_drop_slow(w) }).is_empty());
    }

    #[test]
    fn mark_mt_restores_wide_slots_across_both_stack_limits() {
        // The narrow spine fills the normal stack. Inside the spill,
        // mix narrow and wide parents and exceed the wide cursor stack.
        let mut root = ctor(CONS_O, &[immortal_nil(), immortal_nil()]);
        let mut nodes = vec![root];
        let mut wide_nodes = Vec::new();
        for i in 0..WIDE_MARK_STACK + 3 {
            let mut fields = vec![immortal_nil(); WIDE_WORDS as usize];
            let sibling = ctor(CONS_O, &[immortal_nil(), immortal_nil()]);
            fields[0] = sibling;
            fields[3 + i % 4 * 3] = root;
            fields[2] = MARK_LINK; // Raw data must never be treated as a link.
            let parent = ctor(wide(), &fields);
            wide_nodes.push((parent, fields));
            root = ctor(CONS_O, &[immortal_nil(), parent]);
            nodes.extend([sibling, parent, root]);
        }
        for _ in 0..MARK_STACK + 2 {
            root = ctor(CONS_O, &[immortal_nil(), root]);
            nodes.push(root);
        }
        unsafe { cinch_mark_mt(root) };
        for (parent, fields) in wide_nodes {
            assert_eq!(words_of(parent, fields.len()), fields);
        }
        for &node in &nodes {
            assert_eq!(rc_of(node), -1);
        }
        assert_eq!(freed_by(|| unsafe { cinch_drop(root) }).len(), nodes.len());
    }

    #[test]
    fn mark_mt_handles_wide_nodes_deep_lists_and_rc_debug() {
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));

        // 1. Wide constructor (40 words, escaped descriptor, 16+ counted fields)
        //    mixing leaf children, subtrees, immediates, and raw slots.
        let mut fields = Vec::new();
        let mut counted_nodes = Vec::new();
        let mut expected_freed = Vec::new();
        for w in 0..WIDE_WORDS {
            match wide_code(w) {
                block::SCAN_OBJ => {
                    let leaf = ctor(NIL, &[]);
                    let inner = ctor(CONS_O, &[leaf, immortal_nil()]);
                    counted_nodes.push(leaf);
                    counted_nodes.push(inner);
                    expected_freed.push((leaf, inner));
                    fields.push(inner);
                }
                block::SCAN_TOBJ => {
                    if w % 2 == 0 {
                        let b = unsafe { crate::abi::cinch_bytes_new(8) };
                        counted_nodes.push(b);
                        expected_freed.push((b, 0));
                        fields.push(b);
                    } else {
                        fields.push(((w as i64) << 1) | 1);
                    }
                }
                _ => fields.push(0x10),
            }
        }
        let wide_root = ctor(wide(), &fields);
        let before_words = words_of(wide_root, WIDE_WORDS as usize);
        unsafe { cinch_mark_mt(wide_root) };
        assert_eq!(words_of(wide_root, WIDE_WORDS as usize), before_words);
        assert_eq!(rc_of(wide_root), -1);
        for &n in &counted_nodes {
            assert_eq!(rc_of(n), -1);
        }
        let freed = freed_by(|| unsafe { cinch_drop(wide_root) });
        assert_eq!(freed.len(), counted_nodes.len() + 1);
        assert_eq!(*freed.last().unwrap(), wide_root as usize);

        // 2. Deep list (>100,000 cells) on a small 256 KiB stack, verifying
        //    the hybrid stack -> pointer-reversal spill under RC debug mode.
        const DEEP_N: usize = 100_000;
        let handle = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));
                let mut xs = immortal_nil();
                let mut leaves = Vec::with_capacity(16);
                for i in 0..DEEP_N {
                    let head = if i % 1000 == 0 {
                        let lf = ctor(NIL, &[]);
                        if leaves.len() < 16 {
                            leaves.push(lf);
                        }
                        lf
                    } else {
                        ((i as i64) << 1) | 1
                    };
                    xs = ctor(CONS_T, &[head, xs]);
                }
                unsafe { cinch_mark_mt(xs) };
                for &lf in &leaves {
                    assert_eq!(rc_of(lf), -1);
                }
                let mut cell = xs;
                let mut seen = 0usize;
                while cell != immortal_nil() {
                    assert_eq!(rc_of(cell), -1);
                    cell = words_of(cell, 2)[1];
                    seen += 1;
                }
                assert_eq!(seen, DEEP_N);
                let freed = freed_by(|| unsafe { cinch_drop(xs) }).len();
                crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
                freed
            })
            .expect("spawn deep mark thread");
        let expected_cells = DEEP_N + (DEEP_N / 1000);
        assert_eq!(handle.join().expect("deep mark thread"), expected_cells);

        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
    }

    #[test]
    fn tagged_pointer_rc_and_mark_mt_preserve_tags_and_free_cleanly() {
        crate::block::install_test_layouts();
        // Two mortal children stored with low pointer tags 2 and 4 inside a
        // TObj-scanned container block (`CONS_T`: [TObj, Obj]).
        let c2 = ctor(NIL, &[]);
        let c4 = ctor(NIL, &[]);
        let t2 = c2 | 2;
        let t4 = c4 | 4;
        // Dup and drop through tagged pointers act on the underlying block.
        unsafe { cinch_dup(t2) };
        assert_eq!(rc_of(c2), 2);
        unsafe { cinch_drop(t2) };
        assert_eq!(rc_of(c2), 1);

        let inner = ctor(CONS_T, &[t4, immortal_nil()]);
        let outer = ctor(CONS_T, &[t2, inner]);
        // `cinch_mark_mt` must mark both tagged children atomic while
        // preserving their exact tag bits (`2` and `4`) in the container slots.
        unsafe { cinch_mark_mt(outer) };
        assert_eq!(rc_of(outer), -1);
        assert_eq!(rc_of(inner), -1);
        assert_eq!(rc_of(c2), -1);
        assert_eq!(rc_of(c4), -1);
        let read_slot = |w: i64, idx: usize| unsafe { (w as usize as *const i64).add(idx).read() };
        assert_eq!(read_slot(outer, 0), t2, "tag 2 preserved across cinch_mark_mt");
        assert_eq!(read_slot(inner, 0), t4, "tag 4 preserved across cinch_mark_mt");

        // Releasing the root drops and frees every tagged child cleanly.
        let freed = freed_by(|| unsafe { cinch_drop(outer) });
        assert!(freed.contains(&(c2 as usize)));
        assert!(freed.contains(&(c4 as usize)));
        assert!(freed.contains(&(inner as usize)));
        assert!(freed.contains(&(outer as usize)));
    }

    #[test]
    fn atomic_rc_near_overflow_boundary_counts_cleanly_without_rc_frame_wrap() {
        crate::block::install_test_layouts();
        // 1. In-process boundary verification just above `RC_ATOMIC_OVERFLOW`:
        //    `RC_ATOMIC_OVERFLOW + 2` -> `RC_ATOMIC_OVERFLOW + 1` -> `RC_ATOMIC_OVERFLOW`
        //    succeeds without trapping or touching `kind`/`layout`, and subsequent drops
        //    step back cleanly without ever hitting `cinch_frame_release`.
        let child = ctor(NIL, &[]);
        let w = ctor(CONS_O, &[child, immortal_nil()]);
        let p = w as usize as *mut u8;
        let orig_h = unsafe { read_header(p) };
        let (orig_kind, orig_layout) = (block::kind(orig_h), block::layout(orig_h));
        unsafe {
            block::write_header(
                p,
                block::header(block::RC_ATOMIC_OVERFLOW + 2, orig_kind, orig_layout),
            );
            cinch_dup(w);
            assert_eq!(rc_of(w), block::RC_ATOMIC_OVERFLOW + 1);
            cinch_dup_mt(w);
            assert_eq!(rc_of(w), block::RC_ATOMIC_OVERFLOW);
            let h_at_bound = read_header(p);
            assert_eq!((block::kind(h_at_bound), block::layout(h_at_bound)), (orig_kind, orig_layout));
            assert_ne!(rc_of(w), block::RC_FRAME);
            assert_ne!(rc_of(w), block::RC_FRAME_RELEASED);

            // Dropping does not release `child` or treat `w` as a frame block.
            assert!(freed_by(|| cinch_drop(w)).is_empty());
            assert_eq!(rc_of(w), block::RC_ATOMIC_OVERFLOW + 1);
            assert!(freed_by(|| cinch_drop_mt(w)).is_empty());
            assert_eq!(rc_of(w), block::RC_ATOMIC_OVERFLOW + 2);
            assert_eq!(rc_of(child), 1, "child must remain untouched and live");

            // Restore to -1 and drop cleanly so test allocations balance.
            block::write_header(p, block::header(-1, orig_kind, orig_layout));
        }
        let freed = freed_by(|| unsafe { cinch_drop(w) });
        assert_eq!(freed, vec![child as usize, w as usize]);

        // 2. Single-thread positive overflow saturation at `RC_FRAME_RELEASED` (`2^34 - 2`):
        let pos_child = ctor(NIL, &[]);
        let pos_w = ctor(CONS_O, &[pos_child, immortal_nil()]);
        let pos_p = pos_w as usize as *mut u8;
        let pos_h = unsafe { read_header(pos_p) };
        unsafe {
            block::write_header(
                pos_p,
                block::header(block::RC_FRAME_RELEASED - 1, block::kind(pos_h), block::layout(pos_h)),
            );
            cinch_dup(pos_w);
            assert_eq!(rc_of(pos_w), block::RC_FRAME_RELEASED);
            // Sticky once saturated: neither dup, drop, nor mark_mt wraps to RC_FRAME.
            cinch_dup(pos_w);
            assert_eq!(rc_of(pos_w), block::RC_FRAME_RELEASED);
            assert!(freed_by(|| cinch_drop(pos_w)).is_empty());
            assert_eq!(rc_of(pos_w), block::RC_FRAME_RELEASED);
            cinch_mark_mt(pos_w);
            assert_eq!(rc_of(pos_w), block::RC_FRAME_RELEASED);
            assert_eq!(rc_of(pos_child), 1);
            // Restore to RC_FRESH and release cleanly.
            block::write_header(
                pos_p,
                block::header(block::RC_FRESH, block::kind(pos_h), block::layout(pos_h)),
            );
            cinch_drop(pos_w);
        }
    }

    #[test]
    fn mark_mt_deep_cons_list_marks_heads_and_tail() {
        const LEN: usize = 600;
        let mut heads = Vec::with_capacity(LEN);
        let mut cells = Vec::with_capacity(LEN);
        let mut tail = immortal_nil();
        for _ in 0..LEN {
            let inner = ctor(CONS_O, &[immortal_nil(), immortal_nil()]);
            let cell = ctor(CONS_O, &[inner, tail]);
            heads.push(inner);
            cells.push(cell);
            tail = cell;
        }
        let root = tail;
        unsafe { cinch_mark_mt(root) };
        for (&inner, &cell) in heads.iter().zip(cells.iter()) {
            assert_eq!(rc_of(inner), -1, "cons head must be marked atomic");
            assert_eq!(rc_of(cell), -1, "cons cell must be marked atomic");
        }
        let freed = freed_by(|| unsafe { cinch_drop_mt(root) });
        assert_eq!(freed.len(), LEN * 2);
    }

    #[test]
    fn mark_mt_deep_left_nested_tree_uses_overflow_stack() {
        const DEPTH: usize = 1000;
        let mut nodes = Vec::with_capacity(DEPTH);
        let mut cur = immortal_nil();
        for _ in 0..DEPTH {
            // Put the deep chain in slot 0 so slot 1 is still pending,
            // forcing `cinch_mark_mt` past `MARK_STACK` onto `overflow`.
            let sibling = ctor(CONS_O, &[immortal_nil(), immortal_nil()]);
            let parent = ctor(CONS_O, &[cur, sibling]);
            nodes.push(sibling);
            nodes.push(parent);
            cur = parent;
        }
        unsafe { cinch_mark_mt(cur) };
        for &n in &nodes {
            assert_eq!(rc_of(n), -1, "every node must be marked atomic");
        }
        let freed = freed_by(|| unsafe { cinch_drop_mt(cur) });
        assert_eq!(freed.len(), DEPTH * 2);
    }

    #[test]
    fn mark_mt_pointer_reversal_fallback_direct() {
        const DEPTH: usize = 80;
        let mut nodes = Vec::with_capacity(DEPTH + WIDE_MARK_STACK + 4);
        let mut cur = immortal_nil();
        for i in 0..DEPTH {
            let n = if i % 10 == 0 {
                // Include wide nodes (> NARROW_WORDS) to exercise `wide_slots`
                let mut fields = vec![immortal_nil(); WIDE_MARK_STACK + 3];
                fields[WIDE_MARK_STACK + 1] = cur;
                let wide = unsafe {
                    let p = block::allocate_ctor_desc(
                        (WIDE_MARK_STACK + 3) * 8,
                        {
                            let mut d = vec![0u64; 3];
                            d[block::DESC_TAG_WORD] = 0;
                            d[block::DESC_WORDS_WORD] = (WIDE_MARK_STACK + 3) as u64;
                            d[block::DESC_MASK_WORD] = (1u64 << (WIDE_MARK_STACK + 3)) - 1;
                            Box::leak(d.into_boxed_slice()).as_ptr()
                        },
                        false,
                    );
                    for (slot, &val) in fields.iter().enumerate() {
                        p.cast::<i64>().add(slot).write(val);
                    }
                    p as usize as i64
                };
                wide
            } else {
                let sib = ctor(CONS_O, &[immortal_nil(), immortal_nil()]);
                nodes.push(sib);
                ctor(CONS_O, &[cur, sib])
            };
            nodes.push(n);
            cur = n;
        }
        let h = unsafe { claim(cur).expect("root must be claimable") };
        unsafe { mark_mt_pointer_reversal(cur as usize as *mut u8, h) };
        for &n in &nodes {
            assert_eq!(rc_of(n), -1, "pointer-reversal fallback must mark all reachable nodes");
        }
        let freed = freed_by(|| unsafe { cinch_drop_mt(cur) });
        assert_eq!(freed.len(), nodes.len());
    }

    #[test]
    fn pin_pool_dag_array_bytes_nat_int_and_live_blocks_zero() {
        let base_live = crate::heap::local_live_blocks();
        let pool = unsafe { cinch_pin_pool_new(64) };
        assert_ne!(pool, 0);
        assert!(is_pin_pool_handle(pool));

        // Build a rich shared DAG covering CTOR, ARRAY (counted + raw), BYTES
        // (inline + external heap), BYTES_VIEW, NAT bignum, INT bignum,
        // BOXED_SCALAR, RAW, CLOSURE, DICT, negative-RC marked node, and a
        // non-pinnable KIND_KNOT child that must remain mortal and not leak.
        let big_nat = unsafe {
            crate::abi::cinch_nat_add(
                crate::abi::cinch_nat_from_i64(i64::MAX),
                crate::abi::cinch_nat_from_i64(1),
            )
        };
        assert!(is_block_word(big_nat), "big_nat must be heap-boxed KIND_NAT");
        let min_int = crate::abi::cinch_int_from_i64(i64::MIN);
        let big_int = unsafe {
            crate::abi::cinch_int_sub(min_int, crate::abi::cinch_int_from_i64(1))
        };
        unsafe { cinch_drop(min_int) };
        assert!(is_block_word(big_int), "big_int must be heap-boxed KIND_INT");

        // External-backing Bytes (> inline threshold) + BytesView pointing to it.
        let ext_bytes = {
            let b = crate::bytes::Bytes::from(vec![0x42u8; 256]);
            block::allocate_value(block::KIND_BYTES, block::RC_FRESH, b) as usize as i64
        };
        let bytes_view = unsafe {
            let slice = std::slice::from_raw_parts((*((ext_bytes as usize) as *const crate::bytes::Bytes)).data, 16);
            let view = crate::bytes::ByteView::new(slice, ext_bytes);
            block::allocate_value(block::KIND_BYTES_VIEW, block::RC_FRESH, view) as usize as i64
        };
        // Inline-backing Bytes.
        let inline_bytes = unsafe { crate::abi::cinch_bytes_new(crate::abi::cinch_nat_from_i64(8)) };

        // KIND_BOXED_SCALAR and KIND_RAW.
        let boxed_scalar = unsafe { block::allocate(8, block::KIND_BOXED_SCALAR, block::RC_FRESH, true) as usize as i64 };
        let raw_blk = unsafe { block::allocate(16, block::KIND_RAW, block::RC_FRESH, true) as usize as i64 };

        // Raw packed array + counted SCAN_TOBJ array sharing big_nat & big_int.
        let raw_arr = unsafe { crate::arrays::array(4, block::SCAN_RAW as i64) };
        let obj_arr = unsafe { crate::arrays::array(4, block::SCAN_TOBJ as i64) };
        unsafe {
            cinch_dup(big_nat);
            cinch_dup(big_int);
            cinch_dup(bytes_view);
            cinch_dup(inline_bytes);
            crate::arrays::write(obj_arr, 0, big_nat);
            crate::arrays::write(obj_arr, 1, big_int);
            crate::arrays::write(obj_arr, 2, bytes_view);
            crate::arrays::write(obj_arr, 3, inline_bytes);
        }

        // Shared leaf with a non-pinnable KIND_KNOT child (must stay mortal!).
        let knot = unsafe { block::allocate(16, block::KIND_KNOT, block::RC_FRESH, true) as usize as i64 };
        // Already-marked negative-RC subtree.
        let marked_leaf = ctor(NIL, &[]);
        unsafe { cinch_mark_mt(marked_leaf) };
        assert_eq!(rc_of(marked_leaf), -1);

        let shared_quad = ctor(QUAD, &[obj_arr, raw_arr, boxed_scalar, raw_blk]);
        let closure = unsafe {
            let p = block::allocate_described(4 * 8, KIND_CLOSURE, CLOSURE_OTR, false).cast::<i64>();
            p.add(0).write(0); // code
            p.add(1).write(3); // arity
            p.add(2).write(1); // nfilled = 1
            cinch_dup(shared_quad);
            p.add(3).write(shared_quad);
            p as usize as i64
        };
        let dict = unsafe {
            let p = block::allocate_described(3 * 8, KIND_DICT, DICT_OR, false).cast::<i64>();
            p.add(0).write(2);
            cinch_dup(closure);
            p.add(1).write(closure);
            p.add(2).write(0);
            p as usize as i64
        };

        // Diamond DAG: both left and right reference `shared_quad` & `knot`!
        unsafe {
            cinch_dup(shared_quad);
            cinch_dup(knot);
        }
        let left = ctor(QUAD, &[shared_quad, dict, knot, marked_leaf]);
        let right = ctor(QUAD, &[shared_quad, closure, knot, immortal_nil()]);
        let root = ctor(CONS_O, &[left, right]);

        // Release our local extra references to children now owned by the DAG
        // (big_nat, big_int, bytes_view, inline_bytes, ext_bytes).
        unsafe {
            cinch_drop(big_nat);
            cinch_drop(big_int);
            cinch_drop(bytes_view);
            cinch_drop(inline_bytes);
            cinch_drop(ext_bytes);
        }

        let pinned_first = unsafe { cinch_pin_graph(pool, root) };
        assert!(pinned_first >= 15, "expected all immutable blocks pinned, got {pinned_first}");
        // Idempotent: second pin visits 0 blocks because root is already RC_IMMORTAL.
        assert_eq!(unsafe { cinch_pin_graph(pool, root) }, 0);

        // Every immutable block is now RC_IMMORTAL (`0`), while `knot` stayed mortal (`rc == 2`).
        for &w in &[
            root, left, right, shared_quad, obj_arr, raw_arr, big_nat, big_int, ext_bytes,
            bytes_view, inline_bytes, boxed_scalar, raw_blk, closure, dict, marked_leaf,
        ] {
            assert_eq!(rc_of(w), block::RC_IMMORTAL, "expected pinned block to be RC_IMMORTAL");
        }
        assert_eq!(rc_of(knot), 2, "non-pinnable KIND_KNOT must stay on normal RC");

        // dup/drop/mark_mt on pinned root are no-ops.
        unsafe {
            cinch_dup(root);
            cinch_drop(root);
            cinch_mark_mt(root);
        }
        assert_eq!(rc_of(root), block::RC_IMMORTAL);

        let freed = unsafe { cinch_pin_pool_destroy(pool) };
        assert_eq!(freed, pinned_first);
        assert_eq!(
            crate::heap::local_live_blocks(),
            base_live,
            "pin_pool_destroy must return local live blocks to exact baseline (leaked=0)"
        );
    }

    #[test]
    fn sole_owned_mt_is_unique_demotes_to_st_preserving_kind_and_layout() {
        crate::block::install_test_layouts();
        reset_thread_atomic_rc_count();
        let child = ctor(NIL, &[]);
        let w = ctor(CONS_O, &[child, immortal_nil()]);
        let p = w as usize as *const u8;
        let orig_h = unsafe { read_header(p) };
        let (orig_kind, orig_layout) = (block::kind(orig_h), block::layout(orig_h));

        // Mark MT (`-1`) then share (`-2`): `cinch_is_unique` must return 0 and NOT demote.
        unsafe { cinch_mark_mt(w) };
        assert_eq!((rc_of(w), rc_of(child)), (-1, -1));
        unsafe { cinch_dup(w) };
        assert_eq!(rc_of(w), -2);
        assert_eq!(unsafe { cinch_is_unique(w) }, 0);
        assert_eq!(rc_of(w), -2);

        // Drop back to sole-owned MT (`-1`): `cinch_is_unique` demotes `-1 -> +1`
        // in O(1) with zero atomic RMW, preserving exact `kind` and `layout`.
        unsafe { cinch_drop(w) };
        assert_eq!(rc_of(w), -1);
        reset_thread_atomic_rc_count();
        assert_eq!(unsafe { cinch_is_unique(w) }, 1);
        assert_eq!(thread_atomic_rc_count(), 0, "demotion must not issue an atomic RMW");
        let demoted_h = unsafe { read_header(p) };
        assert_eq!(block::rc(demoted_h), block::RC_FRESH);
        assert_eq!(
            (block::kind(demoted_h), block::layout(demoted_h)),
            (orig_kind, orig_layout),
            "kind and layout/tag bits must be strictly preserved across -1 -> +1 demotion"
        );
        // Asymmetric closure (`ST -> MT` allowed): child stays `-1` without reverse walk.
        assert_eq!(rc_of(child), -1);

        // Subsequent ST dup/drop on demoted parent use zero atomic RMWs.
        unsafe {
            cinch_dup(w);
            assert_eq!(rc_of(w), 2);
            cinch_drop(w);
            assert_eq!(rc_of(w), 1);
        }
        assert_eq!(thread_atomic_rc_count(), 0);

        // Re-marking an ST parent pointing to an already-MT child stops at the child.
        unsafe { cinch_mark_mt(w) };
        assert_eq!((rc_of(w), rc_of(child)), (-1, -1));

        // Dropping the parent frees parent and child cleanly with 0 atomic RMWs.
        reset_thread_atomic_rc_count();
        let freed = freed_by(|| unsafe { cinch_drop(w) });
        assert_eq!(freed, vec![child as usize, w as usize]);
        assert_eq!(
            thread_atomic_rc_count(),
            0,
            "dropping sole-owned -1 parent and -1 child must use zero atomic RMWs"
        );
    }

    #[test]
    fn pin_pool_concurrent_4_threads_zero_atomic_rc() {
        let base_live = crate::heap::local_live_blocks();
        let pool = unsafe { cinch_pin_pool_new(32) };
        assert_ne!(pool, 0);

        let s = unsafe { crate::abi::cinch_bytes_new(crate::abi::cinch_nat_from_i64(24)) };
        let leaf = ctor(NIL, &[]);
        let arr = unsafe { crate::arrays::array(2, block::SCAN_TOBJ as i64) };
        unsafe {
            cinch_dup(s);
            cinch_dup(leaf);
            crate::arrays::write(arr, 0, s);
            crate::arrays::write(arr, 1, leaf);
        }
        let root = ctor(CONS_O, &[arr, s]);
        unsafe { cinch_drop(leaf) };

        let pinned = unsafe { cinch_pin_graph(pool, root) };
        assert_eq!(pinned, 4);

        let barrier = std::sync::Arc::new(std::sync::Barrier::new(4));
        let mut handles = Vec::new();
        for _ in 0..4 {
            let b = barrier.clone();
            handles.push(std::thread::spawn(move || {
                reset_thread_atomic_rc_count();
                b.wait();
                for _ in 0..10_000 {
                    unsafe {
                        cinch_dup(root);
                        cinch_dup(arr);
                        cinch_dup(s);
                        cinch_mark_mt(root);
                        cinch_drop(s);
                        cinch_drop(arr);
                        cinch_drop(root);
                    }
                }
                assert_eq!(
                    thread_atomic_rc_count(),
                    0,
                    "pinned graph must perform zero atomic RC ops across 4 threads"
                );
            }));
        }
        for h in handles {
            h.join().expect("worker thread must succeed");
        }

        assert_eq!(unsafe { cinch_pin_pool_destroy(pool) }, pinned);
        assert_eq!(crate::heap::local_live_blocks(), base_live);
    }

    #[test]
    fn pin_pool_rc_debug_poison_and_clean_destroy() {
        let base_live = crate::heap::local_live_blocks();
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));
        let pool = unsafe { cinch_pin_pool_new(8) };
        let leaf = ctor(NIL, &[]);
        let s = unsafe { crate::abi::cinch_bytes_new(crate::abi::cinch_nat_from_i64(16)) };
        let root = ctor(CONS_O, &[leaf, s]);

        let pinned = unsafe { cinch_pin_graph(pool, root) };
        assert_eq!(pinned, 3);
        unsafe {
            cinch_dup(root);
            cinch_drop(root);
        }
        let freed = unsafe { cinch_pin_pool_destroy(pool) };
        assert_eq!(freed, 3);

        // Under RC_DEBUG, every destroyed block must be poisoned with KIND_FREED + POISON.
        for &w in &[root, leaf, s] {
            let p = w as usize as *const u8;
            let h = unsafe { block::read_header(p) };
            assert_eq!(block::kind(h), block::KIND_FREED);
            assert_eq!(unsafe { p.cast::<u64>().read() }, block::POISON);
        }
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
        assert_eq!(crate::heap::local_live_blocks(), base_live);
    }

    #[test]
    fn pin_pool_array_bridge_pins_elements_not_wrapper() {
        let base_live = crate::heap::local_live_blocks();
        let pool = unsafe { cinch_pin_pool_new(8) };
        let leaf = ctor(NIL, &[]);
        let root = ctor(CONS_O, &[leaf, immortal_nil()]);

        // Simulate `serve-object.cinch`: box `root` in a 1-element Array and call
        // `cinch_device_upload_array(pool, arr)`.
        let arr = unsafe { crate::arrays::cinch_array_replicate(1, root, block::SCAN_OBJ as i64) };
        assert_eq!(rc_of(root), 2);
        let pinned = unsafe { crate::metal::cinch_device_upload_array(pool, arr) };
        assert_eq!(pinned, 2, "must pin root + leaf, NOT the wrapper array");
        assert_eq!(rc_of(root), block::RC_IMMORTAL);
        assert_eq!(rc_of(leaf), block::RC_IMMORTAL);
        assert_eq!(rc_of(arr), block::RC_FRESH, "wrapper array must stay mortal");

        // Drop wrapper array immediately; its drop of `root` is a no-op and `arr` frees.
        unsafe { cinch_drop(arr) };
        assert_eq!(unsafe { cinch_pin_pool_destroy(pool) }, 2);
        assert_eq!(crate::heap::local_live_blocks(), base_live);
    }

    #[test]
    fn release_graph_deep_list_and_tree_reverse_order() {
        // Depth > RELEASE_STACK (64) exercises BOTH the L1-hot stack and
        // seamless pointer-reversal spillover, preserving exact D390 reverse order.
        const DEPTH: usize = 128;
        let mut heads = Vec::with_capacity(DEPTH);
        let mut cons = Vec::with_capacity(DEPTH);
        let mut cur = immortal_nil();
        for _ in 0..DEPTH {
            let h = ctor(CONS_O, &[ctor(NIL, &[]), ctor(NIL, &[])]);
            let c = ctor(CONS_O, &[h, cur]);
            heads.push(h);
            cons.push(c);
            cur = c;
        }
        let freed = freed_by(|| unsafe { cinch_drop(cur) });
        // Each depth has 1 cons + 1 head + 2 NIL leaves = 4 blocks.
        assert_eq!(freed.len(), DEPTH * 4);
        // Reverse order: tail (cons[0], deepest) is freed before cons[DEPTH - 1] (root).
        let pos_deep = freed.iter().position(|&a| a == cons[0] as usize).unwrap();
        let pos_root = freed.iter().position(|&a| a == cons[DEPTH - 1] as usize).unwrap();
        assert!(pos_deep < pos_root, "deepest tail must be freed before root in reverse order");
        assert_eq!(*freed.last().unwrap(), cons[DEPTH - 1] as usize);

        // Also exercise the non-recording fast path (`fast_free` + `tail_free`) with depth > 64.
        let base_live = crate::heap::local_live_blocks();
        let mut cur2 = immortal_nil();
        for _ in 0..DEPTH {
            let h = ctor(CONS_O, &[ctor(NIL, &[]), ctor(NIL, &[])]);
            cur2 = ctor(CONS_O, &[h, cur2]);
        }
        unsafe { cinch_drop(cur2) };
        assert_eq!(crate::heap::local_live_blocks(), base_live);
    }

    #[test]
    fn release_graph_forward_and_reverse_modes_handle_deep_spines_and_trees() {
        const DEPTH: usize = 128;

        // 1. Forward mode (`forward = true`): tail-free on deep right-leaning Cons list
        //    AND pointer-reversal spillover (> RELEASE_STACK=64) on a deep left-leaning tree!
        let base_live = crate::heap::local_live_blocks();
        FORCE_RELEASE_FORWARD.with(|f| f.set(Some(true)));

        // Right-leaning Cons spine of depth 1000 (slot 0 = compound head, slot 1 = tail).
        let mut list = immortal_nil();
        for _ in 0..1000 {
            let head = ctor(CONS_O, &[ctor(NIL, &[]), ctor(NIL, &[])]);
            list = ctor(CONS_O, &[head, list]);
        }
        unsafe { cinch_drop(list) };
        assert_eq!(
            crate::heap::local_live_blocks(),
            base_live,
            "forward mode must release 1000-cell list with zero leaks"
        );

        // Deep left-leaning tree of depth 128 (slot 0 = deep left subtree, slot 1 = compound right):
        // forces > RELEASE_STACK=64 pointer-reversal parking at slot 0, then unwinds to slot 1!
        let mut tree = immortal_nil();
        for _ in 0..DEPTH {
            let right_branch = ctor(CONS_O, &[ctor(NIL, &[]), ctor(NIL, &[])]);
            tree = ctor(CONS_O, &[tree, right_branch]);
        }
        unsafe { cinch_drop(tree) };
        assert_eq!(
            crate::heap::local_live_blocks(),
            base_live,
            "forward mode pointer-reversal unwind must visit slots > at with zero leaks"
        );

        // 2. Reverse mode (`forward = false`): exact D390 reverse slot order preserved.
        FORCE_RELEASE_FORWARD.with(|f| f.set(Some(false)));
        let mut cons = Vec::with_capacity(DEPTH);
        let mut cur = immortal_nil();
        for _ in 0..DEPTH {
            let head = ctor(CONS_O, &[ctor(NIL, &[]), ctor(NIL, &[])]);
            let c = ctor(CONS_O, &[head, cur]);
            cons.push(c);
            cur = c;
        }
        let freed = freed_by(|| unsafe { cinch_drop(cur) });
        FORCE_RELEASE_FORWARD.with(|f| f.set(None));
        assert_eq!(freed.len(), DEPTH * 4);
        assert_eq!(*freed.last().unwrap(), cons[DEPTH - 1] as usize);
        assert_eq!(crate::heap::local_live_blocks(), base_live);
    }

    #[test]
    fn pin_pool_protect_excludes_caller_owned_subgraphs_cleanly() {
        let base_live = crate::heap::local_live_blocks();
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));

        // Caller-owned values (analogous to `base.base-profile` + `req.req-name`)
        let profile_leaf = unsafe { crate::abi::cinch_bytes_new(crate::abi::cinch_nat_from_i64(16)) };
        let profile = ctor(CONS_O, &[profile_leaf, immortal_nil()]);
        let req_name = unsafe { crate::abi::cinch_bytes_new(crate::abi::cinch_nat_from_i64(12)) };

        // Session-pinned base graph (already RC_IMMORTAL)
        let session_pool = unsafe { cinch_pin_pool_new(8) };
        let session_data = ctor(CONS_O, &[ctor(NIL, &[]), immortal_nil()]);
        assert_eq!(unsafe { cinch_pin_graph(session_pool, session_data) }, 2);

        // Per-request pool protecting `profile` and `req_name` via the array bridge
        let req_pool = unsafe { cinch_pin_pool_new(16) };
        let protect_h = unsafe { cinch_pin_pool_protect_handle(req_pool) };
        assert!(is_pin_protect_handle(protect_h));
        let prot_arr1 = unsafe { crate::arrays::cinch_array_replicate(1, profile, block::SCAN_OBJ as i64) };
        let prot_arr2 = unsafe { crate::arrays::cinch_array_replicate(1, req_name, block::SCAN_OBJ as i64) };
        assert_eq!(unsafe { crate::metal::cinch_device_upload_array(protect_h, prot_arr1) }, 2);
        assert_eq!(unsafe { crate::metal::cinch_device_upload_array(protect_h, prot_arr2) }, 1);
        unsafe {
            cinch_drop(prot_arr1);
            cinch_drop(prot_arr2);
        }

        // Request-scoped `checked` graph referencing:
        // - fresh request nodes
        // - session-pinned `session_data` (already RC_IMMORTAL)
        // - protected `profile` and `req_name` (must NOT be pinned!)
        unsafe {
            cinch_dup(profile);
            cinch_dup(req_name);
        }
        let req_leaf = ctor(NIL, &[]);
        let checked = ctor(QUAD, &[req_leaf, session_data, profile, req_name]);

        let pinned_req = unsafe { cinch_pin_graph(req_pool, checked) };
        assert_eq!(pinned_req, 2, "must pin ONLY checked + req_leaf, not session/protected blocks");
        assert_eq!(rc_of(checked), block::RC_IMMORTAL);
        assert_eq!(rc_of(req_leaf), block::RC_IMMORTAL);
        assert_eq!(rc_of(profile), 2, "protected profile must stay mortal with exact RC");
        assert_eq!(rc_of(profile_leaf), 1, "protected child must stay mortal");
        assert_eq!(rc_of(req_name), 2, "protected req_name must stay mortal with exact RC");

        // Destroy per-request pool while `profile`, `req_name`, and `session_data` are still alive!
        assert_eq!(unsafe { cinch_pin_pool_destroy(req_pool) }, 2);

        // Protected values must still be 100% live with RC restored to 1 (NOT poisoned!).
        assert_eq!(rc_of(profile), 1);
        assert_eq!(rc_of(profile_leaf), 1);
        assert_eq!(rc_of(req_name), 1);
        assert_eq!(rc_of(session_data), block::RC_IMMORTAL);

        // Clean up caller-owned values and session pool -> exact 0 leaked!
        unsafe {
            cinch_drop(profile);
            cinch_drop(req_name);
            assert_eq!(cinch_pin_pool_destroy(session_pool), 2);
        }
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
        assert_eq!(crate::heap::local_live_blocks(), base_live);
    }

    #[test]
    fn ptr_set_grows_dedups_and_matches_exact_membership() {
        let mut set = PtrSet::new();
        assert!(set.is_empty());
        assert!(!set.contains(0x1000));

        // Insert 600 aligned addresses (> INITIAL_CAP=256, forcing multiple grows).
        for i in 1..=600usize {
            let addr = 0x10_0000 + i * 16;
            assert!(set.insert(addr), "first insert of {addr:#x} must succeed");
            assert!(!set.insert(addr), "duplicate insert of {addr:#x} must return false");
        }
        assert!(!set.is_empty());
        assert_eq!(set.len, 600);
        for i in 1..=600usize {
            let present = 0x10_0000 + i * 16;
            let absent = present + 8;
            assert!(set.contains(present), "expected {present:#x} in PtrSet");
            assert!(!set.contains(absent), "did not expect {absent:#x} in PtrSet");
        }
    }

    #[test]
    fn memo_force_inside_bump_heap_evaluates_in_birth_heap_without_poisoning() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        crate::block::install_test_layouts();
        let before = crate::heap::live_blocks();

        // Thunk `(\_ -> Cons(777, Nil))`: must allocate in the memo cell's birth heap (depth 0),
        // even when forced inside a depth-1 `heap/bump`.
        unsafe extern "C" fn memo_thunk_apply(self_clo: i64, _argc: i64, _argv: *mut i64) -> i64 {
            assert_eq!(
                crate::allocator::current_depth(),
                0,
                "KIND_MEMO thunk must evaluate in its birth heap (depth 0), not the caller's bump heap"
            );
            let nil = immortal_nil();
            let val = ctor(CONS_T, &[((777i64) << 1) | 1, nil]);
            unsafe { cinch_drop(self_clo) };
            val
        }

        // Thunk run inside depth-1 bump heap that forces the depth-0 memo cell.
        unsafe extern "C" fn bump_forcer_apply(self_clo: i64, _argc: i64, _argv: *mut i64) -> i64 {
            let cell = unsafe { *(self_clo as usize as *const i64).add(3) };
            assert_eq!(crate::allocator::current_depth(), 1);
            let forced = unsafe { cinch_memo_force(cell, 1) };
            // Depth must be restored to 1 after forcing!
            assert_eq!(crate::allocator::current_depth(), 1);
            // Verify cached value right away.
            let head = unsafe { *(forced as usize as *const i64) };
            assert_eq!(head, ((777i64) << 1) | 1);
            unsafe { cinch_drop(self_clo) };
            head
        }

        unsafe {
            // Allocate depth-0 KIND_MEMO cell and its thunk at depth 0.
            let thunk = block::allocate_shaped(3 * 8, KIND_CLOSURE, block::shape_field(0, 0), false).cast::<i64>();
            thunk.add(0).write(memo_thunk_apply as *const () as usize as i64);
            thunk.add(1).write(1);
            thunk.add(2).write(0);
            let cell = crate::abi::cinch_alloc(24, i64::from(block::KIND_MEMO));
            let cell_p = cell as usize as *mut i64;
            cell_p.add(0).write(0); // state = unevaluated
            cell_p.add(1).write(thunk as usize as i64);
            cell_p.add(2).write(0);

            // Force the depth-0 memo cell from inside a depth-1 bump heap.
            let forcer = block::allocate_shaped(4 * 8, KIND_CLOSURE, block::shape_field(0, 0), false).cast::<i64>();
            forcer.add(0).write(bump_forcer_apply as *const () as usize as i64);
            forcer.add(1).write(1);
            forcer.add(2).write(1);
            forcer.add(3).write(cell);

            let default_spec = crate::allocator::cinch_heap_spec_default();
            let bump_spec = crate::allocator::cinch_heap_spec_bump_over(default_spec);
            let r = crate::allocator::cinch_heap_with(
                bump_spec,
                block::SCAN_RAW as i64,
                forcer as usize as i64,
            );
            assert_eq!(r, ((777i64) << 1) | 1);
            cinch_drop(forcer as usize as i64);
            cinch_drop(bump_spec);
            cinch_drop(default_spec);

            // Depth-1 bump heap is now torn down! Re-forcing the depth-0 memo cell
            // must return the live depth-0 cached block with intact payload and RC_FRESH.
            let cached = cinch_memo_force(cell, 1);
            assert_eq!(rc_of(cached), block::RC_FRESH);
            assert_eq!(*(cached as usize as *const i64), ((777i64) << 1) | 1);

            cinch_drop(cell);
        }

        assert_eq!(
            crate::heap::live_blocks(),
            before,
            "zero blocks leaked after depth-0 memo forcing inside depth-1 bump heap"
        );
    }

    #[test]
    fn sole_owned_mt_drop_demotes_with_zero_atomic_rmw_and_handles_rc_debug() {
        crate::block::install_test_layouts();
        for rc_debug in [false, true] {
            crate::heap::FORCE_RC_DEBUG.with(|d| d.set(rc_debug));
            let leaf = ctor(NIL, &[]);
            let w = ctor(CONS_O, &[leaf, immortal_nil()]);
            unsafe { cinch_mark_mt(w) };
            assert_eq!((rc_of(w), rc_of(leaf)), (-1, -1));

            reset_thread_atomic_rc_count();
            let freed = freed_by(|| unsafe { cinch_drop(w) });
            assert_eq!(freed, vec![leaf as usize, w as usize]);
            assert_eq!(thread_atomic_rc_count(), 0);
            if rc_debug {
                assert_eq!(block::kind(unsafe { read_header(w as usize as *const u8) }), block::KIND_FREED);
                assert_eq!(block::kind(unsafe { read_header(leaf as usize as *const u8) }), block::KIND_FREED);
            }

            // Same through `cinch_drop_mt` directly.
            let w2 = ctor(NIL, &[]);
            unsafe { cinch_mark_mt(w2) };
            assert_eq!(rc_of(w2), -1);
            reset_thread_atomic_rc_count();
            let freed2 = freed_by(|| unsafe { cinch_drop_mt(w2) });
            assert_eq!(freed2, vec![w2 as usize]);
            assert_eq!(thread_atomic_rc_count(), 0);
        }
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
    }

    #[test]
    fn mark_mt_move_skips_unique_leaf_but_marks_aliased_leaf_and_containers() {
        crate::block::install_test_layouts();

        // 1. Unique leaf (`rc == +1`, `n_ptrs == 0`): stays `+1` (O(1) zero-write move).
        let bytes = unsafe { crate::abi::cinch_bytes_new(16) };
        let scalar_ctor = ctor(NIL, &[]);
        unsafe {
            cinch_mark_mt_move(bytes);
            cinch_mark_mt_move(scalar_ctor);
        }
        assert_eq!(rc_of(bytes), 1, "unique Bytes leaf must remain ST (+1) on exclusive move");
        assert_eq!(rc_of(scalar_ctor), 1, "unique scalar ctor leaf must remain ST (+1) on exclusive move");

        // 2. Aliased leaf (`rc == +2`, `n_ptrs == 0`): MUST be marked MT (`-2`)!
        let aliased_leaf = unsafe { crate::abi::cinch_bytes_new(16) };
        unsafe {
            cinch_dup(aliased_leaf);
            assert_eq!(rc_of(aliased_leaf), 2);
            cinch_mark_mt_move(aliased_leaf);
        }
        assert_eq!(rc_of(aliased_leaf), -2, "aliased leaf must be marked MT (-2)");

        // 3. Unique container (`rc == +1`, `n_ptrs > 0`) holding an aliased child (`rc == +2`):
        //    MUST walk and mark BOTH container and aliased child!
        let shared_child = ctor(NIL, &[]);
        unsafe { cinch_dup(shared_child) }; // sender keeps one ref -> rc = 2
        let container = ctor(CONS_O, &[shared_child, immortal_nil()]);
        assert_eq!((rc_of(container), rc_of(shared_child)), (1, 2));
        unsafe { cinch_mark_mt_move(container) };
        assert_eq!(rc_of(container), -1, "non-leaf container must be marked MT (-1)");
        assert_eq!(
            rc_of(shared_child),
            -2,
            "aliased child inside rc == +1 container MUST be marked MT (-2)"
        );

        // Clean up all allocations.
        unsafe {
            cinch_drop(bytes);
            cinch_drop(scalar_ctor);
            cinch_drop(aliased_leaf);
            cinch_drop(aliased_leaf);
            cinch_drop(container);
            cinch_drop(shared_child);
        }
    }

    #[test]
    fn concurrent_borrowed_child_dup_and_sole_ownership_demotion_stress() {
        // Exercises BOTH:
        // 1. Concurrent borrowed `cinch_dup(child)` while `parent` is `-N` and `child`
        //    starts at `-1` (proving `cinch_dup` stays race-free and never demotes `-1 -> +2`).
        // 2. Full join back to sole owner, where `cinch_is_unique` lazily demotes
        //    `parent` `-1 -> +1` and then `take_field` / `cinch_is_unique` lazily heals
        //    `child` `-1 -> +1`, followed by clean debug-verified disposal.
        const THREADS: usize = 8;
        const ROUNDS: usize = 25_000;
        let child = ctor(NIL, &[]);
        let parent = ctor(CONS_O, &[child, immortal_nil()]);
        unsafe { cinch_mark_mt(parent) };
        assert_eq!((rc_of(parent), rc_of(child)), (-1, -1));

        for _ in 0..THREADS {
            unsafe { cinch_dup(parent) };
        }
        assert_eq!((rc_of(parent), rc_of(child)), (-(THREADS as i64 + 1), -1));

        let barrier = std::sync::Arc::new(std::sync::Barrier::new(THREADS));
        let handles: Vec<_> = (0..THREADS)
            .map(|_| {
                let barrier = std::sync::Arc::clone(&barrier);
                std::thread::spawn(move || {
                    crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));
                    barrier.wait();
                    for _ in 0..ROUNDS {
                        // Borrow `child` from shared MT `parent` and dup/drop it concurrently
                        // while `rc(child)` repeatedly crosses `-1 <-> -2..`.
                        let c = unsafe { (parent as usize as *const i64).read() };
                        unsafe {
                            cinch_dup(c);
                            cinch_drop(c);
                        }
                    }
                    unsafe { cinch_drop(parent) };
                    crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
                })
            })
            .collect();

        for h in handles {
            h.join().expect("worker thread");
        }

        // All worker threads have joined; main thread is now sole owner of `parent` (`-1`),
        // and `child` is still `-1` (`MT`).
        assert_eq!((rc_of(parent), rc_of(child)), (-1, -1));
        assert_eq!(unsafe { cinch_is_unique(parent) }, 1);
        assert_eq!((rc_of(parent), rc_of(child)), (1, -1));

        // Take `child` out of `parent` (freeing `parent`) and lazily heal `child` `-1 -> +1`.
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(true));
        let extracted = unsafe { take_field(parent, 0) };
        assert_eq!(extracted, child);
        assert_eq!(rc_of(child), -1);
        assert_eq!(unsafe { cinch_is_unique(child) }, 1);
        assert_eq!(rc_of(child), 1);
        assert_eq!(freed_by(|| unsafe { cinch_drop(child) }), vec![child as usize]);
        crate::heap::FORCE_RC_DEBUG.with(|d| d.set(false));
    }

    #[test]
    fn release_debug_slot_zero_park_restores_mortal_rc() {
        // Regression test (#148): under `CINCH_RC_DEBUG=1` (tail-free disabled),
        // descending into a non-leaf dying child at slot `0` parks the parent
        // with `with_rc(h, 0)` (`0 == RC_IMMORTAL`). On return from slot `0`,
        // `release` must restore a mortal count (`RC_FRESH`) before freeing a
        // shaped block allocated outside `small` (e.g. `#[global-heap]` or
        // `heap/system`), otherwise `block::payload_bytes` sees `RC_IMMORTAL`
        // and panics.
        unsafe extern "C" fn body_apply(self_clo: i64, _argc: i64, _argv: *mut i64) -> i64 {
            let nil = immortal_nil();
            let leaf = ctor(CONS_T, &[((1i64) << 1) | 1, nil]);
            let child = ctor(CONS_O, &[leaf, nil]);
            let parent = ctor(CONS_O, &[child, nil]);
            let p = parent as usize as *mut u8;
            let h = unsafe { read_header(p) };
            // Verify `parent` is a non-`small` shaped block (same free path as `#[global-heap]`).
            assert!(!crate::small::owns(unsafe { p.sub(block::HEADER_BYTES) }));
            unsafe { release(p, h, true) };
            unsafe { cinch_drop(self_clo) };
            ((0i64) << 1) | 1
        }

        unsafe {
            let clo = block::allocate_shaped(3 * 8, KIND_CLOSURE, block::shape_field(0, 0), false)
                .cast::<i64>();
            clo.add(0).write(body_apply as *const () as usize as i64);
            clo.add(1).write(1);
            clo.add(2).write(0);
            let sys = crate::allocator::cinch_heap_spec_system();
            let r = crate::allocator::cinch_heap_with(
                sys,
                block::SCAN_RAW as i64,
                clo as usize as i64,
            );
            assert_eq!(r, ((0i64) << 1) | 1);
            cinch_drop(clo as usize as i64);
            cinch_drop(sys);
        }
    }
}
