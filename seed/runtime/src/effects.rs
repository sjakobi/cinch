//! Cross-call algebraic effect evidence stack, cooperative bubbling, and
//! generalized Koka-style continuation capture/resumption.
//!
//! Each `handle` expression pushes a stack-allocated [`EvEntry`] onto the
//! current fiber's linked evidence chain (`ev_head`) via [`cinch_ev_push`] or
//! [`cinch_ev_push_ex`] and pops it on exit via [`cinch_ev_pop`].
//!
//! Each operation slot `s` on an [`EvEntry`] falls into one of three modes:
//!
//! * **Tail-resumptive** (`abort_mask` bit `s == 0`, `capture_mask` bit `s == 0`):
//!   looks up the innermost matching [`EvEntry`] by canonical `label_hash`,
//!   invokes the handler's clause directly with an immortal identity
//!   continuation, and returns the resumed value without unwinding.
//! * **Abortive** (`abort_mask` bit `s == 1`): records the target `marker`,
//!   operation `slot`, and owned payload `arg` in [`EffectState`] via
//!   [`cinch_ev_abort`], setting `yielding = YIELD_ABORT`. Every intermediate
//!   effectful frame drops its owned locals and returns cooperatively until the
//!   matching `handle` catches `marker`.
//! * **General / non-tail / multi-shot** (`capture_mask` bit `s == 1`): records
//!   the target `marker`, `slot`, and owned payload `arg` via
//!   [`cinch_ev_capture`], setting `yielding = YIELD_CAPTURE`. Each unwinding
//!   non-tail frame moves its live locals into a 1-argument `KIND_CLOSURE`
//!   continuation and appends it via [`cinch_ev_yield_extend`]; intervening
//!   handlers wrap the captured prefix via [`cinch_ev_yield_rehandle`]. When
//!   the matching `handle` catches `marker`, [`cinch_ev_take_yield_cont`]
//!   reverses the chain into an immutable, Perceus reference-counted
//!   `KIND_CLOSURE` whose apply stub [`cinch_ev_resume_apply`] re-installs the
//!   deep handler and replays the chain — supporting 0-shot drop, 1-shot, and
//!   multi-shot resumptions. The driver replays nested prompts iteratively.
//!   Certified direct calls transfer back to the same driver. Opaque and
//!   escaping resumptions retain ordinary synchronous calls.
//!
//! [`EffectState`] is fiber-local: `sched/fiber.rs` exchanges it on every fiber
//! switch alongside `CURRENT_TASK`, `arena::CURRENT`, and `eval::TLS`, so
//! handlers migrate safely across OS worker threads and work unchanged on
//! `wasm32`.

use std::cell::Cell;
mod trace;
pub(crate) use trace::{TraceState, swap_trace};
use std::mem::MaybeUninit;

use crate::block::{
    self, allocate_ctor, allocate_shaped, shape_field, CLOSURE_PREFIX_WORDS, KIND_CLOSURE,
};
use crate::rc::{cinch_drop, cinch_dup};

/// Not yielding: normal direct execution.
pub const YIELD_NONE: u8 = 0;
/// Cooperative abort bubbling: intermediate frames drop locals and return zero.
pub const YIELD_ABORT: u8 = 1;
/// Cooperative capture bubbling: intermediate frames extend `yield_cont`.
pub const YIELD_CAPTURE: u8 = 2;

/// Operation slot modes returned by [`cinch_ev_entry_slot_mode`].
pub const SLOT_TAIL: i64 = 0;
pub const SLOT_ABORT: i64 = 1;
pub const SLOT_CAPTURE: i64 = 2;

/// `KIND_CTOR` tag for a single captured frame closure: `[frame_clo, next]`.
const CONT_TAG_FRAME: u64 = 0;
/// `KIND_CTOR` tag for a spliced forward sub-chain: `[sub_fwd, next]`.
const CONT_TAG_CHAIN: u64 = 1;
/// `KIND_CTOR` tag for an intervening handler re-install frame:
/// `[label_hash, vtable, dispatch_clo, abort_mask, capture_mask, subcont_fwd, next]`.
const CONT_TAG_REHANDLE: u64 = 2;
/// `KIND_CTOR` tag for an intervening scoped-heap re-entry frame (`with-heap`):
/// `[spec, ret_class, subcont_fwd, next]`.
const CONT_TAG_REHEAP: u64 = 3;

/// Inline shape fields for the four continuation chain node tags.
const SHAPE_CONT_FRAME: u32 = shape_field(CONT_TAG_FRAME, 0b11);
const SHAPE_CONT_CHAIN: u32 = shape_field(CONT_TAG_CHAIN, 0b11);
/// Words 1 (`vtable`), 2 (`dispatch_clo`), 5 (`subcont_fwd`), 6 (`next`) are counted.
const SHAPE_CONT_REHANDLE: u32 = shape_field(CONT_TAG_REHANDLE, 0b110_0110);
/// Words 0 (`spec`), 2 (`subcont_fwd`), 3 (`next`) are counted; word 1 (`ret_class`) is raw.
const SHAPE_CONT_REHEAP: u32 = shape_field(CONT_TAG_REHEAP, 0b1101);

/// Saved-field count and counted mask for a resume `KIND_CLOSURE` block:
/// saved[0..6] = `[label_hash, vtable, dispatch_clo, abort_mask, capture_mask, fwd_chain]`.
/// Counted saved words: 1 (`vtable`), 2 (`dispatch_clo`), 5 (`fwd_chain`).
const RESUME_SAVED_WORDS: usize = 6;
const SHAPE_RESUME_CLOSURE: u32 = shape_field(0, 0b10_0110);

type ApplyStub = unsafe extern "C" fn(i64, i64, *const i64) -> i64;

#[inline]
unsafe fn apply_n(clo: i64, nargs: i64, args: *const i64) -> i64 {
    let code = unsafe { *(clo as usize as *const i64) };
    let stub: ApplyStub = unsafe { std::mem::transmute(code as usize) };
    unsafe { stub(clo, nargs, args) }
}

#[inline]
unsafe fn apply1(clo: i64, arg0: i64) -> i64 {
    let argv = [arg0];
    unsafe { apply_n(clo, 1, argv.as_ptr()) }
}

#[inline]
unsafe fn apply2(clo: i64, arg0: i64, arg1: i64) -> i64 {
    let argv = [arg0, arg1];
    unsafe { apply_n(clo, 2, argv.as_ptr()) }
}

/// Stack-allocated handler evidence node linked into [`EffectState::ev_head`].
///
/// Generated code reserves 6 `i64` words (`48` bytes) on the stack frame with
/// `alloca [6 x i64]` and passes the pointer to [`cinch_ev_push`] /
/// [`cinch_ev_push_ex`] / [`cinch_ev_pop`]. Zero heap allocation per `handle`.
///
/// Stores `handler_alloc` (the active scoped allocator when this handler was
/// installed) alongside packed 32-bit `abort_mask` and `capture_mask` fields so
/// the struct remains 48 bytes on 64-bit targets (`<= 48` on 32-bit targets).
#[repr(C)]
pub struct EvEntry {
    pub prev: *mut EvEntry,
    pub label_hash: u64,
    pub marker: u64,
    pub vtable: i64,
    /// Scoped allocator active when this handler was installed (`null_mut()` at
    /// root depth 0). Restored when this handler exits or dispatches.
    pub handler_alloc: *mut crate::allocator::ScopedAllocator,
    /// Bitmask of abortive operation slots (`bit s == 1` means operation slot `s`
    /// never calls `resume k` and aborts cooperatively to this prompt).
    pub abort_mask: u32,
    /// Bitmask of general capturing operation slots (`bit s == 1` means operation
    /// slot `s` captures a delimited continuation via `YIELD_CAPTURE`).
    pub capture_mask: u32,
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<EvEntry>() == 48);
#[cfg(target_pointer_width = "32")]
const _: () = assert!(std::mem::size_of::<EvEntry>() <= 48);

/// Per-fiber algebraic effect evidence and cooperative bubbling state.
#[derive(Clone, Copy)]
pub struct EffectState {
    pub ev_head: *mut EvEntry,
    pub yielding: u8,
    pub yield_marker: u64,
    pub yield_slot: u64,
    pub yield_arg: i64,
    /// Owned head of the reversed continuation chain accumulated during
    /// `YIELD_CAPTURE` bubbling (a `KIND_CTOR` node, or `0` when empty).
    pub yield_cont: i64,
    pub next_marker: u64,
    // Owned resume closure during a private driver transfer. It is
    // consumed before inspecting any dynamic handler marker.
    transfer: i64,
    // Outermost frame during any capture. The common single
    // return never needs an intermediate continuation-chain node.
    pending_return: i64,
    // One retained, scalar-only replay frame during apply_frame.
    replay: i64,
    // Target catching handler's allocator & lexical depth during active
    // `YIELD_ABORT` / `YIELD_CAPTURE` bubbling.
    yield_target_alloc: *mut crate::allocator::ScopedAllocator,
    yield_target_depth: u32,
}

impl EffectState {
    pub const IDLE: EffectState = EffectState {
        ev_head: std::ptr::null_mut(),
        yielding: YIELD_NONE,
        yield_marker: 0,
        yield_slot: 0,
        yield_arg: 0,
        yield_cont: 0,
        next_marker: 1,
        transfer: 0,
        pending_return: 0,
        replay: 0,
        yield_target_alloc: std::ptr::null_mut(),
        yield_target_depth: 0,
    };
}

thread_local! {
    static EFFECTS: Cell<EffectState> = const { Cell::new(EffectState::IDLE) };
}

/// Find the `(handler_alloc, depth)` of the active [`EvEntry`] matching
/// `marker`, or `(null_mut(), 0)` if none is on the stack.
///
/// Marker `0` is reserved for private driver transfers (`transfer_apply`),
/// which stay in the current allocator scope.
fn find_handler_alloc(
    ev_head: *mut EvEntry,
    marker: u64,
) -> (*mut crate::allocator::ScopedAllocator, u32) {
    if marker == 0 {
        return (
            crate::allocator::current_raw(),
            crate::allocator::current_depth(),
        );
    }
    let mut cur = ev_head;
    while !cur.is_null() {
        let entry = unsafe { &*cur };
        if entry.marker == marker {
            let alloc = entry.handler_alloc;
            let depth = crate::allocator::depth_of_alloc(alloc);
            return (alloc, depth);
        }
        cur = entry.prev;
    }
    (std::ptr::null_mut(), 0)
}

/// Promote an untyped payload word (`yield_arg` on `YIELD_ABORT` /
/// `YIELD_CAPTURE`) to `(target_depth, target_alloc)` when the current scoped
/// heap is deeper than the catching handler's heap. Uses `class_code == -1`
/// so raw integers (e.g. `throw 42`) are never dereferenced.
#[inline]
unsafe fn promote_untyped_to_target(
    word: i64,
    target_depth: u32,
    target_alloc: *mut crate::allocator::ScopedAllocator,
) -> i64 {
    if crate::allocator::current_depth() > target_depth {
        unsafe {
            crate::allocator::evacuate_word_to_depth(word, -1, target_depth, target_alloc)
        }
    } else {
        word
    }
}

/// Promote a counted `Obj` block word (frame closure, continuation node,
/// vtable, dispatch closure, or heap spec) to `(target_depth, target_alloc)`
/// when the current scoped heap is deeper than the catching handler's heap.
#[inline]
unsafe fn promote_obj_to_target(
    word: i64,
    target_depth: u32,
    target_alloc: *mut crate::allocator::ScopedAllocator,
) -> i64 {
    if word != 0 && crate::allocator::current_depth() > target_depth {
        unsafe {
            crate::allocator::evacuate_word_to_depth(
                word,
                block::SCAN_OBJ as i64,
                target_depth,
                target_alloc,
            )
        }
    } else {
        word
    }
}

/// Run `f` with `CURRENT_ALLOC` temporarily set to `target_alloc` whenever the
/// current scoped heap is deeper than `target_depth`, so continuation chain
/// nodes allocate directly inside the catching handler's heap.
#[inline]
unsafe fn with_target_alloc<R>(
    target_alloc: *mut crate::allocator::ScopedAllocator,
    target_depth: u32,
    f: impl FnOnce() -> R,
) -> R {
    if crate::allocator::current_depth() > target_depth {
        let saved = unsafe { crate::allocator::restore_handler_alloc(target_alloc) };
        let out = f();
        let _ = unsafe { crate::allocator::restore_handler_alloc(saved) };
        out
    } else {
        f()
    }
}

/// Exchange the calling thread's [`EffectState`] with `next`, returning the
/// previous state. Marked `#[inline(never)]` per the scheduler's fiber
/// migration rule (`sched.rs`).
#[inline(never)]
pub(crate) fn swap_state(next: EffectState) -> EffectState {
    EFFECTS.with(|c| c.replace(next))
}

/// Snapshot the current evidence head and yielding flag for arena $O(1)$
/// escape prompts (`escape.rs`).
#[inline(never)]
pub(crate) fn snapshot_for_escape() -> (*mut EvEntry, u8) {
    EFFECTS.with(|c| {
        let s = c.get();
        (s.ev_head, s.yielding)
    })
}

/// Restore the evidence head and yielding flag on an $O(1)$ arena escape jump.
#[inline(never)]
pub(crate) fn restore_after_escape(ev_head: *mut EvEntry, yielding: u8) {
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.ev_head = ev_head;
        s.yielding = yielding;
        if yielding == YIELD_NONE {
            s.yield_marker = 0;
            s.yield_slot = 0;
            s.yield_arg = 0;
            s.yield_target_alloc = std::ptr::null_mut();
            s.yield_target_depth = 0;
            let cont = std::mem::take(&mut s.yield_cont);
            let pending = std::mem::take(&mut s.pending_return);
            let transfer = std::mem::take(&mut s.transfer);
            c.set(s);
            for owned in [cont, pending, transfer] {
                if owned != 0 {
                    unsafe { cinch_drop(owned) };
                }
            }
            return;
        }
        c.set(s);
    });
}

/// Push a stack-allocated [`EvEntry`] onto the fiber's evidence stack (with
/// `capture_mask = 0`) and return its unique nonzero `marker`.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_push(
    entry: *mut EvEntry,
    label_hash: i64,
    vtable: i64,
    abort_mask: i64,
) -> i64 {
    unsafe { cinch_ev_push_ex(entry, label_hash, vtable, abort_mask, 0) }
}

/// Push a stack-allocated [`EvEntry`] with both `abort_mask` and
/// `capture_mask` onto the fiber's evidence stack, recording the active
/// `handler_alloc` and returning its unique nonzero `marker`.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_push_ex(
    entry: *mut EvEntry,
    label_hash: i64,
    vtable: i64,
    abort_mask: i64,
    capture_mask: i64,
) -> i64 {
    let handler_alloc = crate::allocator::current_raw();
    debug_assert!(
        (abort_mask as u64) <= u32::MAX as u64 && (capture_mask as u64) <= u32::MAX as u64,
        "effect handler mask exceeds 32 slots"
    );
    EFFECTS.with(|c| {
        let mut s = c.get();
        let marker = s.next_marker;
        s.next_marker = marker.wrapping_add(1).max(1);
        unsafe {
            entry.write(EvEntry {
                prev: s.ev_head,
                label_hash: label_hash as u64,
                marker,
                vtable,
                handler_alloc,
                abort_mask: abort_mask as u32,
                capture_mask: capture_mask as u32,
            });
        }
        s.ev_head = entry;
        c.set(s);
        marker as i64
    })
}

/// Pop `entry` from the top of the fiber's evidence stack, tearing down any
/// intermediate scoped heaps left above `entry.handler_alloc` and restoring
/// `CURRENT_ALLOC` to `entry.handler_alloc`.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_pop(entry: *mut EvEntry) -> i64 {
    let handler_alloc = unsafe { (*entry).handler_alloc };
    EFFECTS.with(|c| {
        let mut s = c.get();
        if s.ev_head != entry {
            crate::abi::panic_exit(b"compiler bug: effect evidence frame popped out of order");
        }
        s.ev_head = unsafe { (*entry).prev };
        c.set(s);
    });
    if crate::allocator::current_raw() != handler_alloc {
        unsafe {
            crate::allocator::unwind_to_alloc(handler_alloc);
            crate::allocator::restore_handler_alloc(handler_alloc);
        }
    }
    0
}

/// Look up the innermost [`EvEntry`] matching `label_hash`.
///
/// Well-typed programs always have an enclosing handler on the evidence stack;
/// reaching the end without a match is a compiler bug trap.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_ev_lookup(label_hash: i64) -> *mut EvEntry {
    let want = label_hash as u64;
    EFFECTS.with(|c| {
        let mut cur = c.get().ev_head;
        while !cur.is_null() {
            let entry = unsafe { &*cur };
            if entry.label_hash == want {
                return cur;
            }
            cur = entry.prev;
        }
        crate::abi::panic_exit(b"compiler bug: unhandled effect operation reached evidence lookup");
    })
}

/// Read the handler vtable word from `entry`.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_entry_vtable(entry: *mut EvEntry) -> i64 {
    unsafe { (*entry).vtable }
}

/// Read slot `slot` (0 = return, 1.. = operations) from `entry`'s handler
/// tuple block and retain (+1 RC) the closure word for the caller.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_vtable_slot(entry: *mut EvEntry, slot: i64) -> i64 {
    let vtable = unsafe { (*entry).vtable };
    if vtable == 0 || slot < 0 {
        crate::abi::panic_exit(b"compiler bug: invalid handler vtable slot lookup");
    }
    let clo = unsafe { (vtable as usize as *const i64).add(slot as usize).read() };
    unsafe { cinch_dup(clo) };
    clo
}

/// Read the unique prompt marker from `entry`.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_entry_marker(entry: *mut EvEntry) -> i64 {
    unsafe { (*entry).marker as i64 }
}

/// Return `1` if operation `slot` on `entry` is abortive, `0` otherwise.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_entry_slot_aborts(entry: *mut EvEntry, slot: i64) -> i64 {
    let mask = unsafe { (*entry).abort_mask };
    if slot >= 0 && (slot as u32) < 32 && ((mask >> (slot as u32)) & 1) != 0 {
        1
    } else {
        0
    }
}

/// Return the dispatch mode of operation `slot` on `entry`:
/// `0` = tail-resumptive, `1` = abortive, `2` = general capture.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_entry_slot_mode(entry: *mut EvEntry, slot: i64) -> i64 {
    if slot < 0 || (slot as u32) >= 32 {
        return SLOT_TAIL;
    }
    let bit = 1u32 << (slot as u32);
    let e = unsafe { &*entry };
    if (e.abort_mask & bit) != 0 {
        SLOT_ABORT
    } else if (e.capture_mask & bit) != 0 {
        SLOT_CAPTURE
    } else {
        SLOT_TAIL
    }
}

/// Begin cooperative abort bubbling toward `marker` with operation `slot` and
/// owned payload word `arg`. Promotes `arg` to the catching handler's heap
/// depth before intermediate scoped heaps tear down. Returns `0` (ignored by
/// callers when yielding).
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_ev_abort(marker: i64, slot: i64, arg: i64) -> i64 {
    trace::start_abort();
    let (target_alloc, target_depth) =
        EFFECTS.with(|c| find_handler_alloc(c.get().ev_head, marker as u64));
    let promoted_arg = unsafe { promote_untyped_to_target(arg, target_depth, target_alloc) };
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.yielding = YIELD_ABORT;
        s.yield_marker = marker as u64;
        s.yield_slot = slot as u64;
        s.yield_arg = promoted_arg;
        s.yield_cont = 0;
        s.yield_target_alloc = target_alloc;
        s.yield_target_depth = target_depth;
        c.set(s);
    });
    0
}

/// Sticky latch set on the first [`cinch_ev_capture`] in the process so
/// ordinary heap closure allocations (`cinch_alloc_shaped`) never touch
/// `EFFECTS` TLS when no non-tail continuation capture has ever occurred.
static EVER_CAPTURED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Begin cooperative continuation capture toward `marker` with operation `slot`
/// and owned payload word `arg`. Promotes `arg` to the catching handler's heap
/// depth before intermediate scoped heaps unwind. Returns `0`.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_ev_capture(marker: i64, slot: i64, arg: i64) -> i64 {
    if !EVER_CAPTURED.swap(true, std::sync::atomic::Ordering::AcqRel) {
        crate::heap::inc_slow_alloc_hooks();
    }
    let (target_alloc, target_depth) =
        EFFECTS.with(|c| find_handler_alloc(c.get().ev_head, marker as u64));
    let promoted_arg = unsafe { promote_untyped_to_target(arg, target_depth, target_alloc) };
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.yielding = YIELD_CAPTURE;
        s.yield_marker = marker as u64;
        s.yield_slot = slot as u64;
        s.yield_arg = promoted_arg;
        s.yield_cont = 0;
        s.yield_target_alloc = target_alloc;
        s.yield_target_depth = target_depth;
        c.set(s);
    });
    0
}

/// Return the current yield state: `0` = not yielding, `1` = aborting,
/// `2` = capturing a continuation.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_ev_is_yielding() -> i64 {
    EFFECTS.with(|c| c.get().yielding as i64)
}

/// Return `1` iff an active yield is bubbling specifically to `marker`, else `0`.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_ev_is_caught(marker: i64) -> i64 {
    EFFECTS.with(|c| {
        let s = c.get();
        i64::from(s.yielding != YIELD_NONE && s.yield_marker == marker as u64)
    })
}

/// Read the caught yield's operation slot (1-based).
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_ev_yield_slot() -> i64 {
    EFFECTS.with(|c| c.get().yield_slot as i64)
}

/// Consume the caught yield's owned payload word transferred from the
/// performing call site. Also clears `yielding`/`marker`/`slot` when not
/// already cleared by [`cinch_ev_take_yield_cont`].
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_ev_take_yield_arg() -> i64 {
    EFFECTS.with(|c| {
        let mut s = c.get();
        let arg = s.yield_arg;
        trace::finish_dispatch();
        s.yielding = YIELD_NONE;
        s.yield_marker = 0;
        s.yield_slot = 0;
        s.yield_arg = 0;
        s.yield_target_alloc = std::ptr::null_mut();
        s.yield_target_depth = 0;
        c.set(s);
        arg
    })
}

/// Reverse a uniquely-owned (`rc == 1`) singly-linked continuation chain
/// in-place, returning the head in forward execution order.
unsafe fn reverse_cont_chain(mut head: i64) -> i64 {
    let mut prev: i64 = 0;
    while head != 0 {
        let p = head as usize as *mut i64;
        let h = unsafe { block::read_header(p.cast::<u8>()) };
        let tag = block::shape_field_tag(block::layout(h));
        let next_idx = match tag {
            CONT_TAG_REHANDLE => 6,
            CONT_TAG_REHEAP => 3,
            _ => 1,
        };
        let next = unsafe { p.add(next_idx).read() };
        unsafe { p.add(next_idx).write(prev) };
        prev = head;
        head = next;
    }
    prev
}

/// Append a 1-arg `KIND_CLOSURE` frame continuation `frame_clo` (taking
/// ownership) onto the currently capturing `yield_cont`. Promotes `frame_clo`
/// to the catching handler's heap before storing.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_yield_extend(frame_clo: i64) -> i64 {
    let (target_alloc, target_depth) = EFFECTS.with(|c| {
        let s = c.get();
        (s.yield_target_alloc, s.yield_target_depth)
    });
    let frame_clo = unsafe { promote_obj_to_target(frame_clo, target_depth, target_alloc) };
    let spill = EFFECTS.with(|cell| {
        let mut s = cell.get();
        let older = std::mem::replace(&mut s.pending_return, frame_clo);
        cell.set(s);
        older
    });
    if spill != 0 {
        unsafe { append_frame(spill) };
    }
    0
}

unsafe fn append_frame(frame_clo: i64) {
    let (prev, target_alloc, target_depth) = EFFECTS.with(|c| {
        let s = c.get();
        (s.yield_cont, s.yield_target_alloc, s.yield_target_depth)
    });
    let frame_clo = unsafe { promote_obj_to_target(frame_clo, target_depth, target_alloc) };
    let node = unsafe {
        with_target_alloc(target_alloc, target_depth, || {
            allocate_ctor(16, SHAPE_CONT_FRAME, false)
        })
    }
    .cast::<i64>();
    unsafe {
        node.add(0).write(frame_clo);
        node.add(1).write(prev);
    }
    let word = node as usize as i64;
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.yield_cont = word;
        c.set(s);
    });
}

// A chain link is only needed when a second frame, a splice, or a
// prompt boundary requires the full representation.
unsafe fn flush_frame() {
    let pending = EFFECTS.with(|cell| {
        let mut s = cell.get();
        let pending = std::mem::take(&mut s.pending_return);
        cell.set(s);
        pending
    });
    if pending != 0 {
        unsafe { append_frame(pending) };
    }
}

/// Splice an owned forward continuation sub-chain `sub_fwd` onto the currently
/// capturing `yield_cont` (used when a resumed chain yields again mid-flight).
unsafe fn yield_extend_chain(sub_fwd: i64) {
    if sub_fwd == 0 {
        return;
    }
    unsafe { flush_frame() };
    let (prev, target_alloc, target_depth) = EFFECTS.with(|c| {
        let s = c.get();
        (s.yield_cont, s.yield_target_alloc, s.yield_target_depth)
    });
    let sub_fwd = unsafe { promote_obj_to_target(sub_fwd, target_depth, target_alloc) };
    let node = unsafe {
        with_target_alloc(target_alloc, target_depth, || {
            allocate_ctor(16, SHAPE_CONT_CHAIN, false)
        })
    }
    .cast::<i64>();
    unsafe {
        node.add(0).write(sub_fwd);
        node.add(1).write(prev);
    }
    let word = node as usize as i64;
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.yield_cont = word;
        c.set(s);
    });
}

/// Wrap the currently accumulated `yield_cont` inside a `CONT_TAG_REHANDLE`
/// frame for an intervening handler whose `marker != yield_marker`, so that
/// resuming the outer continuation re-installs this inner handler around the
/// captured prefix.
///
/// Borrows `vtable` and `dispatch_clo` (retaining +1 RC for the stored node).
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_yield_rehandle(
    label_hash: i64,
    vtable: i64,
    dispatch_clo: i64,
    abort_mask: i64,
    capture_mask: i64,
) -> i64 {
    unsafe { flush_frame() };
    let (rev, target_alloc, target_depth) = EFFECTS.with(|c| {
        let mut s = c.get();
        let prev = s.yield_cont;
        s.yield_cont = 0;
        c.set(s);
        (prev, s.yield_target_alloc, s.yield_target_depth)
    });
    let subcont_fwd = unsafe { reverse_cont_chain(rev) };
    unsafe {
        cinch_dup(vtable);
        cinch_dup(dispatch_clo);
    }
    let vtable = unsafe { promote_obj_to_target(vtable, target_depth, target_alloc) };
    let dispatch_clo = unsafe { promote_obj_to_target(dispatch_clo, target_depth, target_alloc) };
    let subcont_fwd = unsafe { promote_obj_to_target(subcont_fwd, target_depth, target_alloc) };
    let node = unsafe {
        with_target_alloc(target_alloc, target_depth, || {
            allocate_ctor(7 * 8, SHAPE_CONT_REHANDLE, false)
        })
    }
    .cast::<i64>();
    unsafe {
        node.add(0).write(label_hash);
        node.add(1).write(vtable);
        node.add(2).write(dispatch_clo);
        node.add(3).write(abort_mask);
        node.add(4).write(capture_mask);
        node.add(5).write(subcont_fwd);
        node.add(6).write(0);
    }
    let word = node as usize as i64;
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.yield_cont = word;
        c.set(s);
    });
    0
}

/// Wrap the currently accumulated `yield_cont` inside a `CONT_TAG_REHEAP`
/// frame for an intervening scoped heap (`with-heap spec`), so that each
/// resumption of the captured continuation re-enters a fresh heap activation
/// built from `spec` (supporting 0-shot drop, 1-shot, and `#[multishot]`).
///
/// Borrows `spec` (retaining +1 RC for the stored node).
#[inline(never)]
pub(crate) unsafe fn yield_extend_reheap(spec: i64, ret_class: i64) {
    unsafe { flush_frame() };
    let (rev, target_alloc, target_depth) = EFFECTS.with(|c| {
        let mut s = c.get();
        let prev = s.yield_cont;
        s.yield_cont = 0;
        c.set(s);
        (prev, s.yield_target_alloc, s.yield_target_depth)
    });
    let subcont_fwd = unsafe { reverse_cont_chain(rev) };
    unsafe { cinch_dup(spec) };
    let spec = unsafe { promote_obj_to_target(spec, target_depth, target_alloc) };
    let subcont_fwd = unsafe { promote_obj_to_target(subcont_fwd, target_depth, target_alloc) };
    let node = unsafe {
        with_target_alloc(target_alloc, target_depth, || {
            allocate_ctor(4 * 8, SHAPE_CONT_REHEAP, false)
        })
    }
    .cast::<i64>();
    unsafe {
        node.add(0).write(spec);
        node.add(1).write(ret_class);
        node.add(2).write(subcont_fwd);
        node.add(3).write(0);
    }
    let word = node as usize as i64;
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.yield_cont = word;
        c.set(s);
    });
}

/// Allocate a 1-arg `KIND_CLOSURE` whose apply stub is [`cinch_ev_resume_apply`]
/// holding owned references to `vtable`, `dispatch_clo`, and `fwd_chain`.
unsafe fn make_resume_closure(
    spare: i64,
    deferred: bool,
    label_hash: i64,
    vtable: i64,
    dispatch_clo: i64,
    abort_mask: i64,
    capture_mask: i64,
    fwd_chain: i64,
) -> i64 {
    let total_words = CLOSURE_PREFIX_WORDS as usize + RESUME_SAVED_WORDS;
    let p = if spare == 0 {
        unsafe { allocate_shaped(total_words * 8, KIND_CLOSURE, SHAPE_RESUME_CLOSURE, false) }
            .cast::<i64>()
    } else {
        spare as usize as *mut i64
    };
    unsafe {
        let apply = if deferred {
            transfer_apply
        } else {
            cinch_ev_resume_apply
        };
        p.add(0).write(apply as *const () as usize as i64);
        p.add(1).write(1); // arity = 1
        p.add(2).write(RESUME_SAVED_WORDS as i64);
        p.add(3).write(label_hash);
        p.add(4).write(vtable);
        p.add(5).write(dispatch_clo);
        p.add(6).write(abort_mask);
        p.add(7).write(capture_mask);
        p.add(8).write(fwd_chain);
    }
    p as usize as i64
}

/// Consume the captured `yield_cont` at a catching handler prompt, clear
/// `yielding`/`yield_marker`/`yield_slot` (leaving `yield_arg` intact for
/// [`cinch_ev_take_yield_arg`]), and return an owned 1-arg `KIND_CLOSURE`
/// representing the deep-handled delimited continuation `k`.
///
/// Borrows `vtable` and `dispatch_clo` (retaining +1 RC inside `k`).
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_take_yield_cont(
    label_hash: i64,
    vtable: i64,
    dispatch_clo: i64,
    abort_mask: i64,
    capture_mask: i64,
) -> i64 {
    unsafe {
        take_cont(
            0,
            false,
            label_hash,
            vtable,
            dispatch_clo,
            abort_mask,
            capture_mask,
        )
    }
}

unsafe fn take_cont(
    spare: i64,
    deferred: bool,
    label_hash: i64,
    vtable: i64,
    dispatch_clo: i64,
    abort_mask: i64,
    capture_mask: i64,
) -> i64 {
    if EFFECTS.with(|c| c.get().yield_cont != 0) {
        unsafe { flush_frame() };
    }
    let (rev, single) = EFFECTS.with(|c| {
        let mut s = c.get();
        let single = std::mem::take(&mut s.pending_return);
        let prev = s.yield_cont;
        s.yield_cont = 0;
        s.yielding = YIELD_NONE;
        s.yield_marker = 0;
        s.yield_slot = 0;
        s.yield_target_alloc = std::ptr::null_mut();
        s.yield_target_depth = 0;
        c.set(s);
        (prev, single)
    });
    let fwd_chain = if single != 0 {
        single
    } else {
        unsafe { reverse_cont_chain(rev) }
    };
    unsafe {
        cinch_dup(vtable);
        cinch_dup(dispatch_clo);
        make_resume_closure(
            spare,
            deferred,
            label_hash,
            vtable,
            dispatch_clo,
            abort_mask,
            capture_mask,
            fwd_chain,
        )
    }
}

/// Clear `yielding`/`yield_marker`/`yield_slot` while leaving `yield_arg`
/// ready for `dispatch_clo` to read via [`cinch_ev_take_yield_arg`].
fn clear_yielding_keep_arg() {
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.yielding = YIELD_NONE;
        s.yield_marker = 0;
        s.yield_slot = 0;
        s.yield_target_alloc = std::ptr::null_mut();
        s.yield_target_depth = 0;
        c.set(s);
    });
}

// Operation slots start at one. Bit zero on the capture mask certifies
// that every capturing clause lowers direct k applications as suspension
// points. Older or opaque clauses keep the synchronous calling convention.
const DRIVER_READY: i64 = 1;

// Called only by certified clauses dispatched *inside* a running driver.
// Transfer ownership of the invocation to the driver. The existing capture
// protocol outlines the remainder of the caller up to the dispatch return.
unsafe extern "C" fn transfer_apply(k: i64, argc: i64, args: *const i64) -> i64 {
    if argc != 1 || args.is_null() {
        return unsafe { cinch_ev_resume_apply(k, argc, args) };
    }
    cinch_ev_capture(0, 0, unsafe { *args });
    EFFECTS.with(|cell| {
        let mut state = cell.get();
        state.transfer = k;
        cell.set(state);
    });
    0
}

#[inline(never)]
fn take_transfer() -> Option<(i64, i64, i64, i64)> {
    EFFECTS.with(|cell| {
        let mut s = cell.get();
        if s.transfer == 0 {
            return None;
        }
        let request = (s.transfer, s.yield_arg, s.yield_cont, s.pending_return);
        s.pending_return = 0;
        s.transfer = 0;
        s.yielding = YIELD_NONE;
        s.yield_arg = 0;
        s.yield_cont = 0;
        cell.set(s);
        Some(request)
    })
}

// A single escaped resume normally has one prompt and one frame.
// Keep the bottom element inline. Spill only nested work, preserving
// the same LIFO order and prompt boundaries as a flat vector.
struct DriverStack<T> {
    bottom: Option<T>,
    spill: Vec<T>,
}

impl<T> DriverStack<T> {
    fn new() -> Self {
        Self {
            bottom: None,
            spill: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        usize::from(self.bottom.is_some()) + self.spill.len()
    }

    fn push(&mut self, value: T) {
        if self.bottom.is_none() {
            self.bottom = Some(value);
        } else {
            self.spill.push(value);
        }
    }

    fn pop(&mut self) -> Option<T> {
        self.spill.pop().or_else(|| self.bottom.take())
    }

    fn last(&self) -> Option<&T> {
        self.spill.last().or(self.bottom.as_ref())
    }

    fn last_above(&mut self, base: usize) -> Option<&mut T> {
        if self.len() <= base {
            return None;
        }
        self.spill.last_mut().or(self.bottom.as_mut())
    }
}

// Evidence links must stay valid even when Driver moves or a spill
// vector grows. The outer cell belongs to the apply stub for the entire
// run. Nested prompts each own a stable allocation. Only the handle moves.
type EntryCell = Cell<MaybeUninit<EvEntry>>;
enum EntrySlot<'a> {
    Outer(&'a EntryCell),
    Nested(Box<EntryCell>),
}

impl EntrySlot<'_> {
    fn ptr(&self) -> *mut EvEntry {
        let cell: &EntryCell = match self {
            Self::Outer(cell) => cell,
            Self::Nested(cell) => cell,
        };
        cell.as_ptr().cast()
    }
}

struct Prompt<'a> {
    base: usize,
    entry: EntrySlot<'a>,
    dispatch: i64,
}

enum Work {
    Chain(i64),
    // Each repetition owns a separate reference. Coalescing adjacent
    // identical closures saves space, never removes an invocation.
    Returns(i64, std::num::NonZeroUsize),
}

struct Driver<'a> {
    stack: DriverStack<Work>,
    prompts: DriverStack<Prompt<'a>>,
    spare: Option<EntrySlot<'a>>,
    // At most one empty resume shell. No counted edges remain in it.
    spare_resume: i64,
}

impl Drop for Driver<'_> {
    fn drop(&mut self) {
        if self.spare_resume != 0 {
            unsafe { cinch_drop(self.spare_resume) };
        }
    }
}

// A retained reference makes the saturated stub's drop observable without
// changing the lifetime of any child. Never retain a counted heap value,
// even transiently: that could inhibit unique updates in the resumed body.
unsafe fn scalar_frame(clo: i64) -> bool {
    let p = clo as *const u64;
    let h = unsafe { block::read_header(p.cast()) };
    let field = block::layout(h);
    if block::rc(h) != block::RC_FRESH
        || block::kind(h) != KIND_CLOSURE
        || block::shape_escaped(field)
    {
        return false;
    }
    let mut mask = block::shape_field_mask(field);
    let filled = unsafe { p.add(block::CLOSURE_FILLED_WORD as usize).read() };
    while mask != 0 {
        let i = mask.trailing_zeros() as u64;
        if i >= filled {
            break;
        }
        let word = unsafe { p.add((CLOSURE_PREFIX_WORDS + i) as usize).read() };
        if word != 0 && word & 1 == 0 {
            return false;
        }
        mask &= mask - 1;
    }
    true
}

#[inline]
fn ordinary_heap() -> bool {
    crate::arena::current().is_null() && crate::allocator::current().is_null()
}

// Keep the slot in fiber state. Nested calls leave the outer owner in
// charge of cleanup. Never keep a TLS address across a call into Cinch.
unsafe fn apply_frame(clo: i64, arg: i64) -> i64 {
    if !unsafe { scalar_frame(clo) } || !ordinary_heap() || EFFECTS.with(|c| c.get().replay != 0) {
        return unsafe { apply1(clo, arg) };
    }
    unsafe { cinch_dup(clo) };
    EFFECTS.with(|c| {
        let mut s = c.get();
        s.replay = clo;
        c.set(s);
    });
    let result = unsafe { apply1(clo, arg) };
    let unused = EFFECTS.with(|c| {
        let mut s = c.get();
        let unused = std::mem::take(&mut s.replay);
        c.set(s);
        unused
    });
    if unused != 0 {
        unsafe { cinch_drop(unused) };
    }
    result
}

// The applied closure must already have consumed its reference. At that
// point the slot is the only owner and there are no children to release.
// Transfer that ownership once, for an identical inline closure layout.
#[inline]
pub(crate) fn take_replay_storage(size: usize, field: u32) -> Option<*mut u8> {
    if !EVER_CAPTURED.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    EFFECTS.with(|c| {
        let mut s = c.get();
        if s.replay == 0 || s.yielding != YIELD_CAPTURE || !ordinary_heap() {
            return None;
        }
        let p = s.replay as *mut u8;
        let h = unsafe { block::read_header(p) };
        if block::rc(h) != block::RC_FRESH
            || block::layout(h) != field
            || unsafe { block::payload_bytes(p, h) } != Some((size, false))
        {
            return None;
        }
        s.replay = 0;
        c.set(s);
        Some(p)
    })
}

impl<'a> Driver<'a> {
    fn new(entry: &'a EntryCell) -> Self {
        Self {
            stack: DriverStack::new(),
            prompts: DriverStack::new(),
            spare: Some(EntrySlot::Outer(entry)),
            spare_resume: 0,
        }
    }

    unsafe fn install(
        &mut self,
        label: i64,
        vt: i64,
        dispatch: i64,
        abort: i64,
        capture: i64,
        chain: i64,
    ) {
        let entry = self
            .spare
            .take()
            .unwrap_or_else(|| EntrySlot::Nested(Box::new(Cell::new(MaybeUninit::uninit()))));
        unsafe { cinch_ev_push_ex(entry.ptr(), label, vt, abort, capture) };
        self.prompts.push(Prompt {
            base: self.stack.len(),
            entry,
            dispatch,
        });
        if chain != 0 {
            // The owned root is either a bare frame closure or a ctor
            // chain. Both have a normal RC header and the same drop ABI.
            let h = unsafe { block::read_header(chain as usize as *const u8) };
            self.stack.push(if block::kind(h) == KIND_CLOSURE {
                Work::Returns(chain, std::num::NonZeroUsize::MIN)
            } else {
                Work::Chain(chain)
            });
        }
    }

    unsafe fn resume(&mut self, self_clo: i64) {
        let p = self_clo as usize as *const i64;
        let label_hash = unsafe { p.add(3).read() };
        let vtable = unsafe { p.add(4).read() };
        let dispatch_clo = unsafe { p.add(5).read() };
        let abort_mask = unsafe { p.add(6).read() };
        let capture_mask = unsafe { p.add(7).read() };
        let fwd_chain = unsafe { p.add(8).read() };
        // A fresh RC permits moving all three owned fields, just like
        // take_field. Shared captures must remain immutable for replay.
        let header = unsafe { block::read_header(p.cast::<u8>()) };
        if self.spare_resume == 0 && block::rc(header) == block::RC_FRESH {
            unsafe {
                let slots = p.cast_mut();
                slots.add(4).write(0);
                slots.add(5).write(0);
                slots.add(8).write(0);
            }
            self.spare_resume = self_clo;
        } else {
            unsafe {
                cinch_dup(vtable);
                cinch_dup(dispatch_clo);
                if fwd_chain != 0 {
                    cinch_dup(fwd_chain);
                }
                cinch_drop(self_clo);
            }
        }
        unsafe {
            self.install(
                label_hash,
                vtable,
                dispatch_clo,
                abort_mask,
                capture_mask,
                fwd_chain,
            )
        };
    }

    unsafe fn run(&mut self, mut cur: i64) -> i64 {
        loop {
            let y = cinch_ev_is_yielding();
            if y == YIELD_CAPTURE as i64 {
                if let Some((k, reply, after, outer)) = take_transfer() {
                    if outer != 0 {
                        let base = self.prompts.last().map_or(0, |p| p.base);
                        match self.stack.last_above(base) {
                            Some(Work::Returns(f, n)) if *f == outer => {
                                *n = n.checked_add(1).expect("continuation depth overflow")
                            }
                            _ => self
                                .stack
                                .push(Work::Returns(outer, std::num::NonZeroUsize::MIN)),
                        }
                    }
                    if after != 0 {
                        self.stack
                            .push(Work::Chain(unsafe { reverse_cont_chain(after) }));
                    }
                    unsafe { self.resume(k) };
                    cur = reply;
                    continue;
                }
            }
            let base = self.prompts.last().map_or(0, |p| p.base);
            if self.stack.len() == base {
                let Some(prompt) = self.prompts.pop() else {
                    return cur;
                };
                unsafe { cinch_ev_pop(prompt.entry.ptr()) };
                let ev = unsafe { prompt.entry.ptr().read() };
                self.spare = Some(prompt.entry);
                cur = unsafe { finish_prompt(ev, prompt.dispatch, cur, &mut self.spare_resume) };
                continue;
            }
            let node = match self.stack.pop().unwrap() {
                Work::Returns(clo, n) => {
                    if let Some(rest) = std::num::NonZeroUsize::new(n.get() - 1) {
                        self.stack.push(Work::Returns(clo, rest));
                    }
                    match y as u8 {
                        YIELD_NONE => cur = unsafe { apply_frame(clo, cur) },
                        YIELD_CAPTURE => {
                            unsafe { cinch_ev_yield_extend(clo) };
                        }
                        _ => unsafe { cinch_drop(clo) },
                    }
                    continue;
                }
                Work::Chain(node) => node,
            };
            if y != YIELD_NONE as i64 {
                if y == YIELD_CAPTURE as i64 {
                    unsafe { yield_extend_chain(node) };
                } else {
                    unsafe { cinch_drop(node) };
                }
                continue;
            }
            let p = node as usize as *const i64;
            let h = unsafe { block::read_header(p.cast::<u8>()) };
            let tag = block::shape_field_tag(block::layout(h));
            match tag {
                CONT_TAG_FRAME => {
                    let next = unsafe { p.add(1).read() };
                    if next != 0 {
                        unsafe { cinch_dup(next) };
                        self.stack.push(Work::Chain(next));
                    }
                    let clo = unsafe { crate::rc::take_field(node, 0) };
                    cur = unsafe { apply_frame(clo, cur) };
                }
                CONT_TAG_CHAIN => {
                    let sub = unsafe { p.add(0).read() };
                    let next = unsafe { p.add(1).read() };
                    unsafe {
                        if next != 0 {
                            cinch_dup(next);
                            self.stack.push(Work::Chain(next));
                        }
                        if sub != 0 {
                            cinch_dup(sub);
                            self.stack.push(Work::Chain(sub));
                        }
                        cinch_drop(node);
                    }
                    continue;
                }
                CONT_TAG_REHANDLE => {
                    let lh = unsafe { p.add(0).read() };
                    let vt = unsafe { p.add(1).read() };
                    let dc = unsafe { p.add(2).read() };
                    let am = unsafe { p.add(3).read() };
                    let cm = unsafe { p.add(4).read() };
                    let sub = unsafe { p.add(5).read() };
                    let next = unsafe { p.add(6).read() };
                    unsafe {
                        cinch_dup(vt);
                        cinch_dup(dc);
                        if sub != 0 {
                            cinch_dup(sub);
                        }
                        if next != 0 {
                            cinch_dup(next);
                            self.stack.push(Work::Chain(next));
                        }
                        cinch_drop(node);
                    }
                    unsafe { self.install(lh, vt, dc, am, cm, sub) };
                }
                CONT_TAG_REHEAP => {
                    let spec = unsafe { p.add(0).read() };
                    let ret_class = unsafe { p.add(1).read() };
                    let sub = unsafe { p.add(2).read() };
                    let next = unsafe { p.add(3).read() };
                    unsafe {
                        cinch_dup(spec);
                        if sub != 0 {
                            cinch_dup(sub);
                        }
                        if next != 0 {
                            cinch_dup(next);
                            self.stack.push(Work::Chain(next));
                        }
                        cinch_drop(node);
                    }
                    cur = unsafe {
                        crate::allocator::with_spec_resume(spec, ret_class, || {
                            if sub == 0 {
                                cur
                            } else {
                                let dummy_entry = Cell::new(MaybeUninit::uninit());
                                let mut sub_driver = Driver::new(&dummy_entry);
                                let h_sub = block::read_header(sub as usize as *const u8);
                                if block::kind(h_sub) == KIND_CLOSURE {
                                    sub_driver
                                        .stack
                                        .push(Work::Returns(sub, std::num::NonZeroUsize::MIN));
                                } else {
                                    sub_driver.stack.push(Work::Chain(sub));
                                }
                                sub_driver.run(cur)
                            }
                        })
                    };
                    unsafe { cinch_drop(spec) };
                }
                _ => crate::abi::panic_exit(b"compiler bug: corrupt continuation chain node"),
            }
        }
    }
}

unsafe fn finish_prompt(entry: EvEntry, dispatch_clo: i64, res: i64, spare: &mut i64) -> i64 {
    let label_hash = entry.label_hash as i64;
    let vtable = entry.vtable;
    let marker = entry.marker as i64;
    let abort_mask = entry.abort_mask as i64;
    let capture_mask = entry.capture_mask as i64;
    let y = cinch_ev_is_yielding();
    if y == YIELD_NONE as i64 {
        if vtable != 0 {
            let ret_clo = unsafe { *(vtable as usize as *const i64) };
            unsafe {
                cinch_dup(ret_clo);
                cinch_drop(vtable);
                cinch_drop(dispatch_clo);
                apply1(ret_clo, res)
            }
        } else {
            // Fast-path `Effect.Throw.catch` rehandle: `dispatch_clo` handles
            // slot 0 (`Ok`) and slot 1 (`Err`).
            unsafe { apply2(dispatch_clo, 0, res) }
        }
    } else if cinch_ev_is_caught(marker) != 0 {
        let slot = cinch_ev_yield_slot();
        let k = if y == YIELD_CAPTURE as i64 {
            unsafe {
                take_cont(
                    std::mem::take(spare),
                    capture_mask & DRIVER_READY != 0,
                    label_hash,
                    vtable,
                    dispatch_clo,
                    abort_mask,
                    capture_mask,
                )
            }
        } else {
            clear_yielding_keep_arg();
            cinch_ev_id_closure()
        };
        unsafe {
            cinch_drop(vtable);
            apply2(dispatch_clo, slot, k)
        }
    } else {
        if y == YIELD_CAPTURE as i64 {
            unsafe {
                cinch_ev_yield_rehandle(label_hash, vtable, dispatch_clo, abort_mask, capture_mask)
            };
        }
        unsafe {
            cinch_drop(vtable);
            cinch_drop(dispatch_clo);
        }
        0
    }
}

/// Apply stub for captured delimited continuation closures created by
/// [`cinch_ev_take_yield_cont`]. Follows Cinch's closure apply-stub ABI:
/// consumes `self_clo` and `args[0..nargs]`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_resume_apply(self_clo: i64, nargs: i64, args: *const i64) -> i64 {
    if nargs <= 0 || args.is_null() {
        return self_clo;
    }
    let entry = Cell::new(MaybeUninit::uninit());
    let mut driver = Driver::new(&entry);
    unsafe { driver.resume(self_clo) };
    let res = unsafe { driver.run(*args) };
    if nargs > 1 && cinch_ev_is_yielding() == YIELD_NONE as i64 {
        unsafe { apply_n(res, nargs - 1, args.add(1)) }
    } else {
        res
    }
}

/// Immortal identity continuation stub used by cross-call tail-resumptive and
/// abortive handlers. Follows Cinch's closure apply-stub ABI:
/// `extern "C" fn(self_ptr: i64, nargs: i64, args: *const i64) -> i64`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_ev_id_apply(_self: i64, nargs: i64, args: *const i64) -> i64 {
    if nargs < 1 || args.is_null() {
        return 0;
    }
    unsafe { *args }
}

/// Layout of an immortal 1-arg static closure block for [`cinch_ev_id_apply`]:
/// header word (`RC_IMMORTAL`, `KIND_CLOSURE`, layout `0`) followed by
/// `[stub_ptr, arity=1, nenv=0]`.
#[repr(C, align(8))]
struct IdClosureBlock {
    header: u64,
    stub: usize,
    arity: i64,
    nenv: i64,
}

static mut ID_CLOSURE: IdClosureBlock = IdClosureBlock {
    header: crate::block::header(crate::block::RC_IMMORTAL, crate::block::KIND_CLOSURE, 0),
    stub: 0,
    arity: 1,
    nenv: 0,
};

/// Return the immortal 1-argument identity closure word `(\x -> x)`.
/// Safe for `cinch_dup`/`cinch_drop` (immortal RC = 0) and `__apply`.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_ev_id_closure() -> i64 {
    use std::sync::Once;
    static INIT: Once = Once::new();
    INIT.call_once(|| unsafe {
        ID_CLOSURE.stub = cinch_ev_id_apply as *const () as usize;
    });
    let payload = unsafe { (&raw const ID_CLOSURE.stub).cast::<u8>() };
    payload as usize as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn make_test_closure(
        stub: ApplyStub,
        arity: i64,
        saved: &[i64],
        counted_mask: u64,
    ) -> i64 {
        let total_words = CLOSURE_PREFIX_WORDS as usize + saved.len();
        let p = unsafe {
            allocate_shaped(
                total_words * 8,
                KIND_CLOSURE,
                shape_field(0, counted_mask),
                false,
            )
        }
        .cast::<i64>();
        unsafe {
            p.add(0).write(stub as *const () as usize as i64);
            p.add(1).write(arity);
            p.add(2).write(saved.len() as i64);
            for (i, &w) in saved.iter().enumerate() {
                p.add(3 + i).write(w);
            }
        }
        p as usize as i64
    }

    /// Closure `(\x -> x + saved[0])`, consumes `self_clo`.
    unsafe extern "C" fn add_k_apply(self_clo: i64, _nargs: i64, args: *const i64) -> i64 {
        let k = unsafe { *(self_clo as usize as *const i64).add(3) };
        let x = unsafe { *args };
        unsafe { cinch_drop(self_clo) };
        x + k
    }

    /// Closure `(\x -> x * saved[0])`, consumes `self_clo`.
    unsafe extern "C" fn mul_k_apply(self_clo: i64, _nargs: i64, args: *const i64) -> i64 {
        let k = unsafe { *(self_clo as usize as *const i64).add(3) };
        let x = unsafe { *args };
        unsafe { cinch_drop(self_clo) };
        x * k
    }

    /// Closure `(\x -> x + 1)` that holds an owned counted `saved[0]` block.
    unsafe extern "C" fn add_with_boxed_apply(
        self_clo: i64,
        _nargs: i64,
        args: *const i64,
    ) -> i64 {
        let boxed = unsafe { *(self_clo as usize as *const i64).add(3) };
        let v = unsafe { crate::abi::cinch_int_to_i64(boxed) };
        let x = unsafe { *args };
        unsafe { cinch_drop(self_clo) };
        x + (v & 0xff)
    }

    /// Return clause `(\x -> x * 2)`.
    unsafe extern "C" fn ret_double_apply(self_clo: i64, _nargs: i64, args: *const i64) -> i64 {
        let x = unsafe { *args };
        unsafe { cinch_drop(self_clo) };
        x * 2
    }

    /// Multi-shot Amb dispatch: calls `k(1) + k(2)` for slot 1.
    unsafe extern "C" fn amb_dispatch_apply(
        self_clo: i64,
        _nargs: i64,
        args: *const i64,
    ) -> i64 {
        let _slot = unsafe { *args };
        let k = unsafe { *args.add(1) };
        let _arg = cinch_ev_take_yield_arg();
        unsafe { cinch_drop(self_clo) };
        unsafe { cinch_dup(k) };
        let a = unsafe { apply1(k, 1) };
        let b = unsafe { apply1(k, 2) };
        a + b
    }

    /// Frame that re-yields to label `777` (Amb) with `arg = x`, then adds `x`
    /// to the second resumed value.
    unsafe extern "C" fn reyield_frame_apply(
        self_clo: i64,
        _nargs: i64,
        args: *const i64,
    ) -> i64 {
        let x = unsafe { *args };
        unsafe { cinch_drop(self_clo) };
        let entry = cinch_ev_lookup(777);
        let marker = unsafe { cinch_ev_entry_marker(entry) };
        cinch_ev_capture(marker, 1, x);
        let k_after = unsafe { make_test_closure(add_k_apply, 1, &[x * 10], 0) };
        unsafe { cinch_ev_yield_extend(k_after) };
        0
    }

    #[test]
    fn evidence_push_lookup_abort_catch_and_pop() {
        let mut e1 = MaybeUninit::<EvEntry>::uninit();
        let mut e2 = MaybeUninit::<EvEntry>::uninit();
        let m1 = unsafe { cinch_ev_push(e1.as_mut_ptr(), 111, 0x1000, 0b10) };
        let m2 = unsafe { cinch_ev_push_ex(e2.as_mut_ptr(), 222, 0x2000, 0, 0b10) };
        assert_ne!(m1, m2);
        let found1 = cinch_ev_lookup(111);
        let found2 = cinch_ev_lookup(222);
        assert_eq!(unsafe { cinch_ev_entry_vtable(found1) }, 0x1000);
        assert_eq!(unsafe { cinch_ev_entry_slot_aborts(found1, 1) }, 1);
        assert_eq!(unsafe { cinch_ev_entry_slot_mode(found1, 1) }, SLOT_ABORT);
        assert_eq!(unsafe { cinch_ev_entry_vtable(found2) }, 0x2000);
        assert_eq!(unsafe { cinch_ev_entry_slot_aborts(found2, 1) }, 0);
        assert_eq!(unsafe { cinch_ev_entry_slot_mode(found2, 1) }, SLOT_CAPTURE);
        assert_eq!(unsafe { cinch_ev_entry_slot_mode(found2, 2) }, SLOT_TAIL);
        assert_eq!(cinch_ev_is_yielding(), 0);
        cinch_ev_abort(m1, 1, 42);
        assert_eq!(cinch_ev_is_yielding(), YIELD_ABORT as i64);
        assert_eq!(cinch_ev_is_caught(m2), 0);
        assert_eq!(cinch_ev_is_caught(m1), 1);
        assert_eq!(cinch_ev_yield_slot(), 1);
        assert_eq!(cinch_ev_take_yield_arg(), 42);
        assert_eq!(cinch_ev_is_yielding(), 0);
        unsafe { cinch_ev_pop(e2.as_mut_ptr()) };
        unsafe { cinch_ev_pop(e1.as_mut_ptr()) };
        assert_eq!(snapshot_for_escape().0, std::ptr::null_mut());
    }

    #[test]
    fn id_closure_is_immortal_and_returns_first_arg() {
        let clo = cinch_ev_id_closure();
        assert_ne!(clo, 0);
        let h = unsafe { block::read_header(clo as usize as *const u8) };
        assert_eq!(block::rc(h), block::RC_IMMORTAL);
        let args = [99i64];
        assert_eq!(unsafe { apply_n(clo, 1, args.as_ptr()) }, 99);
    }

    #[test]
    fn inline_stack_cannot_coalesce_returns_across_a_prompt() {
        let mut stack = DriverStack::new();
        // Exercise both the inline/spill boundary and vector growth.
        for n in 0..128 {
            assert!(stack.last_above(n).is_none());
            stack.push(n);
            assert_eq!(stack.last_above(n).copied(), Some(n));
            assert!(stack.last_above(n + 1).is_none());
        }
        for n in (0..128).rev() {
            assert_eq!(stack.len(), n + 1);
            assert_eq!(stack.last(), Some(&n));
            assert_eq!(stack.pop(), Some(n));
            assert!(stack.last_above(n).is_none());
        }
        assert_eq!(stack.pop(), None);
        stack.push(42);
        assert_eq!(stack.last_above(0).copied(), Some(42));
    }

    // Replay is synchronous. Count only its thread's allocations and
    // releases so concurrent tests cannot create or hide a leak. An
    // adopted heap can start with a nonzero tally, so compare deltas.
    fn replay_block_balance() -> u64 {
        crate::heap::thread_header_blocks().0.wrapping_sub(crate::heap::thread_freed())
    }

    #[test]
    fn singleton_replay_preserves_shared_capture_then_moves_unique_fields() {
        let _heavy = crate::heap::TEST_HEAVY
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let before = replay_block_balance();
        unsafe {
            let vt = allocate_ctor(8, shape_field(0, 1), false).cast::<i64>();
            vt.write(make_test_closure(ret_double_apply, 1, &[], 0));
            let dispatch = make_test_closure(amb_dispatch_apply, 2, &[], 0);
            let f = make_test_closure(add_k_apply, 1, &[3], 1);
            cinch_ev_capture(99, 1, 0);
            cinch_ev_yield_extend(f);
            EFFECTS.with(|c| {
                assert_eq!(c.get().pending_return, f);
                assert_eq!(c.get().yield_cont, 0);
            });
            let k = cinch_ev_take_yield_cont(555, vt as i64, dispatch, 0, 2);
            cinch_ev_take_yield_arg();
            cinch_drop(vt as i64);
            cinch_drop(dispatch);
            let entry = Cell::new(MaybeUninit::uninit());
            let mut driver = Driver::new(&entry);
            cinch_dup(k);
            driver.resume(k);
            assert_eq!(driver.spare_resume, 0);
            assert_eq!(driver.stack.spill.capacity(), 0);
            assert_eq!(driver.prompts.spill.capacity(), 0);
            assert_eq!(snapshot_for_escape().0, entry.as_ptr().cast());
            assert_eq!(driver.run(4), 14);
            driver.resume(k);
            assert_eq!(driver.spare_resume, k);
            assert_eq!(driver.run(5), 16);
        }
        assert_eq!(replay_block_balance(), before);
    }

    #[test]
    fn replay_storage_requires_final_owner_and_identical_layout() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            let boxed = crate::abi::cinch_int_from_i64(i64::MIN);
            let frame = make_test_closure(add_with_boxed_apply, 1, &[boxed], 1);
            assert!(!scalar_frame(frame));
            cinch_drop(frame);
            let f = make_test_closure(add_k_apply, 1, &[3], 1);
            assert!(scalar_frame(f));
            let field = shape_field(0, 1);
            cinch_dup(f);
            cinch_ev_capture(99, 1, 0);
            EFFECTS.with(|c| c.set(EffectState { replay: f, ..c.get() }));
            assert!(take_replay_storage(32, field).is_none());
            cinch_drop(f);
            assert!(take_replay_storage(40, field).is_none());
            assert!(take_replay_storage(32, shape_field(0, 0)).is_none());
            assert_eq!(take_replay_storage(32, field), Some(f as *mut u8));
            assert!(take_replay_storage(32, field).is_none());
            cinch_ev_take_yield_arg();
            cinch_drop(f);
        }
    }

    #[test]
    fn capture_multishot_and_drop_release_cleanly() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let before = replay_block_balance();

        unsafe {
            // Handler vtable: 1-slot tuple `[ret_double_clo]`.
            let ret_clo = make_test_closure(ret_double_apply, 1, &[], 0);
            let vtable = allocate_ctor(8, shape_field(0, 0b1), false).cast::<i64>();
            vtable.write(ret_clo);
            let vtable_w = vtable as usize as i64;
            let dispatch = make_test_closure(amb_dispatch_apply, 2, &[], 0);

            // Simulate capture of 2 frames: f1 (\x -> x + (boxed & 0xff)), f2 (\y -> y * 3).
            let boxed = crate::abi::cinch_int_from_i64(i64::MIN); // boxed heap Int, low byte 0
            let f1 = make_test_closure(add_with_boxed_apply, 1, &[boxed], 0b1);
            let f2 = make_test_closure(mul_k_apply, 1, &[3], 0);

            cinch_ev_capture(99, 1, 0);
            cinch_ev_yield_extend(f1);
            cinch_ev_yield_extend(f2);

            let k = cinch_ev_take_yield_cont(555, vtable_w, dispatch, 0, 0b10);
            let _ = cinch_ev_take_yield_arg();
            assert_eq!(cinch_ev_is_yielding(), 0);

            // Multi-shot: call k twice:
            // k(10) = ((10 + 0) * 3) * 2 = 60
            // k(5)  = ((5 + 0) * 3) * 2 = 30
            cinch_dup(k);
            let r1 = apply1(k, 10);
            let r2 = apply1(k, 5);
            assert_eq!(r1, 60);
            assert_eq!(r2, 30);

            // 0-shot drop: capture another chain with a heap Int and drop k without calling it.
            let boxed2 = crate::abi::cinch_int_from_i64(i64::MIN);
            let f3 = make_test_closure(add_with_boxed_apply, 1, &[boxed2], 0b1);
            cinch_ev_capture(100, 1, 0);
            cinch_ev_yield_extend(f3);
            let k_dropped = cinch_ev_take_yield_cont(555, vtable_w, dispatch, 0, 0b10);
            let _ = cinch_ev_take_yield_arg();
            cinch_drop(k_dropped);

            cinch_drop(vtable_w);
            cinch_drop(dispatch);
        }

        assert_eq!(replay_block_balance(), before, "zero blocks leaked across multi-shot & 0-shot");
    }

    #[test]
    fn deep_prompt_replay() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let before = replay_block_balance();
        unsafe {
            let vt = allocate_ctor(8, shape_field(0, 0b1), false).cast::<i64>();
            vt.write(make_test_closure(add_k_apply, 1, &[1], 0));
            let vt = vt as usize as i64;
            let dispatch = make_test_closure(amb_dispatch_apply, 2, &[], 0);
            cinch_ev_capture(1, 1, 0);
            for _ in 0..10_000 {
                cinch_ev_yield_rehandle(888, vt, dispatch, 0, 0);
            }
            let k = cinch_ev_take_yield_cont(777, vt, dispatch, 0, 2);
            cinch_ev_take_yield_arg();
            assert_eq!(apply1(k, 0), 10_001);
            cinch_drop(vt);
            cinch_drop(dispatch);
        }
        assert_eq!(replay_block_balance(), before);
    }

    #[test]
    fn multishot_reyield_and_nested_rehandle() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let before = replay_block_balance();

        unsafe {
            // Outer Amb handler (label 777): return x -> x * 2; op 1 -> k(1) + k(2).
            let ret_outer = make_test_closure(ret_double_apply, 1, &[], 0);
            let vt_outer = allocate_ctor(8, shape_field(0, 0b1), false).cast::<i64>();
            vt_outer.write(ret_outer);
            let vt_outer_w = vt_outer as usize as i64;
            let disp_outer = make_test_closure(amb_dispatch_apply, 2, &[], 0);

            // Inner handler (label 888): return x -> x + 100.
            let ret_inner = make_test_closure(add_k_apply, 1, &[100], 0);
            let vt_inner = allocate_ctor(8, shape_field(0, 0b1), false).cast::<i64>();
            vt_inner.write(ret_inner);
            let vt_inner_w = vt_inner as usize as i64;
            let disp_inner = make_test_closure(amb_dispatch_apply, 2, &[], 0);

            // First yield inside inner handler:
            // Inner body: let x = amb1() in let y = amb2() in x*10 + y
            // Inner return adds +100, then outer frame multiplies *1 (none), outer return *2.
            // Expected branches (x in {1,2}, y in {1,2}):
            // (1,1): ((10+1)+100)*2 = 222
            // (1,2): ((10+2)+100)*2 = 224
            // (2,1): ((20+1)+100)*2 = 242
            // (2,2): ((20+2)+100)*2 = 244
            // Sum = 932.
            let f_reyield = make_test_closure(reyield_frame_apply, 1, &[], 0);
            cinch_ev_capture(1, 1, 0);
            cinch_ev_yield_extend(f_reyield);
            // Passing through inner handler 888:
            cinch_ev_yield_rehandle(888, vt_inner_w, disp_inner, 0, 0);

            // Outer handler 777 catches:
            let k = cinch_ev_take_yield_cont(777, vt_outer_w, disp_outer, 0, 0b10);
            let _ = cinch_ev_take_yield_arg();
            cinch_dup(disp_outer);
            let total = apply2(disp_outer, 1, k);
            assert_eq!(total, 932);

            cinch_drop(vt_outer_w);
            cinch_drop(disp_outer);
            cinch_drop(vt_inner_w);
            cinch_drop(disp_inner);
        }

        assert_eq!(replay_block_balance(), before, "zero blocks leaked across re-yield & rehandle");
    }

    #[test]
    fn abort_from_bump_heap_promotes_payload_and_restores_handler_alloc() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        crate::block::install_test_layouts();
        let before = crate::heap::live_blocks();

        // Thunk run inside depth-1 bump heap: allocates a 1-field constructor
        // block in bump memory and aborts to the depth-0 handler `marker`.
        unsafe extern "C" fn abort_with_bump_block(
            self_clo: i64,
            _nargs: i64,
            _args: *const i64,
        ) -> i64 {
            let marker = unsafe { *(self_clo as usize as *const i64).add(3) };
            assert_eq!(crate::allocator::current_depth(), 1);
            let p = unsafe { allocate_ctor(8, shape_field(0, 0), false) }.cast::<i64>();
            unsafe { p.write(0xDEAD_BEEF_i64) };
            let payload = p as usize as i64;
            cinch_ev_abort(marker, 1, payload);
            unsafe { cinch_drop(self_clo) };
            0
        }

        // Thunk run inside depth-1 bump heap: aborts with a raw even integer (42).
        unsafe extern "C" fn abort_with_raw_int(
            self_clo: i64,
            _nargs: i64,
            _args: *const i64,
        ) -> i64 {
            let marker = unsafe { *(self_clo as usize as *const i64).add(3) };
            assert_eq!(crate::allocator::current_depth(), 1);
            cinch_ev_abort(marker, 1, 42);
            unsafe { cinch_drop(self_clo) };
            0
        }

        unsafe {
            let mut entry = MaybeUninit::<EvEntry>::uninit();
            let marker = cinch_ev_push(entry.as_mut_ptr(), 901, 0, 0b10);
            assert!(entry.assume_init_ref().handler_alloc.is_null());

            let default_spec = crate::allocator::cinch_heap_spec_default();
            let bump_spec = crate::allocator::cinch_heap_spec_bump_over(default_spec);

            // 1. Heap block payload allocated in depth-1 bump must be promoted to depth 0.
            let thunk1 = make_test_closure(abort_with_bump_block, 1, &[marker], 0);
            let _ = crate::allocator::cinch_heap_with(bump_spec, block::SCAN_RAW as i64, thunk1);
            cinch_drop(thunk1);
            assert_eq!(crate::allocator::current_depth(), 0);
            assert_eq!(cinch_ev_is_yielding(), YIELD_ABORT as i64);
            assert_eq!(cinch_ev_is_caught(marker), 1);
            let promoted = cinch_ev_take_yield_arg();
            assert_ne!(promoted, 0);
            let h = block::read_header(promoted as usize as *const u8);
            assert_eq!(block::rc(h), block::RC_FRESH, "promoted abort payload must be mortal at depth 0");
            assert_eq!(*(promoted as usize as *const i64), 0xDEAD_BEEF_i64);
            cinch_drop(promoted);

            // 2. Raw even integer payload (`42`) must pass through untouched without dereference.
            let thunk2 = make_test_closure(abort_with_raw_int, 1, &[marker], 0);
            let _ = crate::allocator::cinch_heap_with(bump_spec, block::SCAN_RAW as i64, thunk2);
            cinch_drop(thunk2);
            assert_eq!(cinch_ev_is_yielding(), YIELD_ABORT as i64);
            assert_eq!(cinch_ev_take_yield_arg(), 42);

            cinch_ev_pop(entry.as_mut_ptr());
            assert!(crate::allocator::current_raw().is_null());
            cinch_drop(bump_spec);
            cinch_drop(default_spec);
        }

        assert_eq!(
            crate::heap::live_blocks(),
            before,
            "zero blocks leaked across YIELD_ABORT promotion from bump heap"
        );
    }

    #[test]
    fn capture_across_bump_heap_promotes_frames_and_reenters_fresh_heap_on_multishot() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        crate::block::install_test_layouts();
        let before = crate::heap::live_blocks();

        // Resumed frame closure: verifies it executes inside a fresh depth-1 bump heap,
        // reads its promoted captured block `saved[0]`, adds `arg`, and returns a fresh
        // bump-allocated 1-field constructor block (which `with_spec_resume` promotes to depth 0).
        unsafe extern "C" fn resumed_in_fresh_heap_apply(
            self_clo: i64,
            _nargs: i64,
            args: *const i64,
        ) -> i64 {
            assert_eq!(
                crate::allocator::current_depth(),
                1,
                "resumed continuation frame must re-enter a fresh depth-1 heap"
            );
            let captured_box = unsafe { *(self_clo as usize as *const i64).add(3) };
            let base_val = unsafe { *(captured_box as usize as *const i64) };
            let x = unsafe { *args };
            unsafe { cinch_drop(self_clo) };
            let out = unsafe { allocate_ctor(8, shape_field(0, 0), false) }.cast::<i64>();
            unsafe { out.write(base_val + x) };
            out as usize as i64
        }

        // Identity return clause for the catching handler (`\x -> x`).
        unsafe extern "C" fn ret_id_apply(
            self_clo: i64,
            _nargs: i64,
            args: *const i64,
        ) -> i64 {
            let x = unsafe { *args };
            unsafe { cinch_drop(self_clo) };
            x
        }

        // Thunk run inside depth-1 bump heap: allocates a bump payload & captured box,
        // performs `YIELD_CAPTURE`, extends with a bump-allocated frame closure, and unwinds.
        unsafe extern "C" fn capture_inside_bump(
            self_clo: i64,
            _nargs: i64,
            _args: *const i64,
        ) -> i64 {
            let marker = unsafe { *(self_clo as usize as *const i64).add(3) };
            assert_eq!(crate::allocator::current_depth(), 1);
            let cap_payload = unsafe { allocate_ctor(8, shape_field(0, 0), false) }.cast::<i64>();
            unsafe { cap_payload.write(1234) };
            let captured_box = unsafe { allocate_ctor(8, shape_field(0, 0), false) }.cast::<i64>();
            unsafe { captured_box.write(100) };

            cinch_ev_capture(marker, 1, cap_payload as usize as i64);
            let frame_clo = unsafe {
                make_test_closure(
                    resumed_in_fresh_heap_apply,
                    1,
                    &[captured_box as usize as i64],
                    0b1,
                )
            };
            unsafe { cinch_ev_yield_extend(frame_clo) };
            unsafe { cinch_drop(self_clo) };
            0
        }

        unsafe {
            let ret_clo = make_test_closure(ret_id_apply, 1, &[], 0);
            let vtable = allocate_ctor(8, shape_field(0, 0b1), false).cast::<i64>();
            vtable.write(ret_clo);
            let vtable_w = vtable as usize as i64;
            let dispatch = make_test_closure(amb_dispatch_apply, 2, &[], 0);

            let mut entry = MaybeUninit::<EvEntry>::uninit();
            let marker = cinch_ev_push_ex(entry.as_mut_ptr(), 902, vtable_w, 0, 0b10);

            let default_spec = crate::allocator::cinch_heap_spec_default();
            let bump_spec = crate::allocator::cinch_heap_spec_bump_over(default_spec);
            let thunk = make_test_closure(capture_inside_bump, 1, &[marker], 0);

            let _ = crate::allocator::cinch_heap_with(bump_spec, block::SCAN_OBJ as i64, thunk);
            cinch_drop(thunk);
            // Bump heap has torn down; we are back at depth 0 with `YIELD_CAPTURE`.
            assert_eq!(crate::allocator::current_depth(), 0);
            assert_eq!(cinch_ev_is_yielding(), YIELD_CAPTURE as i64);
            assert_eq!(cinch_ev_is_caught(marker), 1);

            cinch_ev_pop(entry.as_mut_ptr());
            let k = cinch_ev_take_yield_cont(902, vtable_w, dispatch, 0, 0b10);
            let cap_arg = cinch_ev_take_yield_arg();
            assert_ne!(cap_arg, 0);
            assert_eq!(*(cap_arg as usize as *const i64), 1234);
            cinch_drop(cap_arg);

            // Multi-shot resumption: invoke `k` twice — each must re-enter a fresh bump heap
            // and promote its result cleanly to depth 0.
            cinch_dup(k);
            let r1 = apply1(k, 7);
            let r2 = apply1(k, 25);
            assert_eq!(crate::allocator::current_depth(), 0);
            assert_eq!(*(r1 as usize as *const i64), 107);
            assert_eq!(*(r2 as usize as *const i64), 125);
            cinch_drop(r1);
            cinch_drop(r2);

            cinch_drop(bump_spec);
            cinch_drop(default_spec);
            cinch_drop(vtable_w);
            cinch_drop(dispatch);
        }

        assert_eq!(
            crate::heap::live_blocks(),
            before,
            "zero blocks leaked across YIELD_CAPTURE promotion & multishot fresh-heap re-entry"
        );
    }
}

