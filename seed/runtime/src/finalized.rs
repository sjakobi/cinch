//! Finalized blocks (`KIND_FINALIZED`): the runtime carrier of `Managed a`,
//! `LocalManaged a`, and `Owned a`.
//!
//! A finalized block holds a reclaimer closure (payload word 0, always a
//! counted `Obj`) and the managed payload word (payload word 1, counted when
//! the payload's static representation class is `Obj`/`TObj`). The header's
//! shaped layout records the counted mask, so `cinch_mark_mt` marks both
//! words atomic when the carrier crosses a task boundary.
//!
//! When the last Perceus reference drops, the block's payload is transferred
//! to the reclaimer closure through the standard closure apply-stub ABI: the
//! closure and the payload reference move to the apply stub (which consumes
//! both). The finalized block's memory is then released without scanning its
//! words again. The reclaimer never receives the dying block itself, so
//! object resurrection is impossible by construction.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use crate::block::{self, KIND_FINALIZED};

/// Set once the process allocates any `KIND_FINALIZED` block. While false,
/// no observable finalizer order (D390) can exist, so `rc::release_graph` can
/// traverse inline shaped blocks low-to-high and fire tail-free on list spines.
static HAS_FINALIZERS: AtomicBool = AtomicBool::new(false);

/// Whether any `KIND_FINALIZED` block has been created in this process.
#[inline(always)]
pub(crate) fn has_finalizers() -> bool {
    HAS_FINALIZERS.load(Relaxed)
}

type ApplyStub = unsafe extern "C" fn(i64, i64, *mut i64) -> i64;

#[inline]
unsafe fn apply1(clo: i64, arg: i64) -> i64 {
    if clo == 0 {
        return 0;
    }
    let code = unsafe { *(clo as usize as *const i64) };
    let stub: ApplyStub = unsafe { std::mem::transmute(code as usize) };
    let mut argv = [arg];
    unsafe { stub(clo, 1, argv.as_mut_ptr()) }
}

/// Allocate a finalized block owning `closure` (a 1-argument reclaimer
/// closure) and `payload`. `payload_counted` is 1 when the payload word is a
/// counted reference (`Obj`/`TObj`) and 0 for a raw word.
///
/// # Safety
///
/// `closure` is a live closure word, `payload` is the owned payload word
/// (a counted reference when `payload_counted != 0`), and the caller
/// transfers both references to the block.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_finalized_new(
    closure: i64,
    payload: i64,
    payload_counted: i64,
) -> i64 {
    HAS_FINALIZERS.store(true, Relaxed);
    let mask = 1u64 | (u64::from(payload_counted != 0) << 1);
    let field = block::shape_field(0, mask);
    let p = unsafe { block::allocate_shaped(16, KIND_FINALIZED, field, false) };
    let slots = p.cast::<i64>();
    unsafe {
        slots.write(closure);
        slots.add(1).write(payload);
    }
    p as usize as i64
}

/// Charge the finalized block's reclaimer with both owned words and clear
/// them before the block memory is released.
///
/// # Safety
///
/// `p` is the payload pointer of a live `KIND_FINALIZED` block whose last
/// reference is being released. The block is not read again.
pub(crate) unsafe fn finalize_block(p: *mut u8, _h: u64) {
    let slots = p.cast::<i64>();
    let closure = unsafe { slots.read() };
    let payload = unsafe { slots.add(1).read() };
    unsafe {
        slots.write(0);
        slots.add(1).write(0);
        apply1(closure, payload);
    }
}

/// Borrow the payload of a live finalized block, returning an owned reference
/// (`cinch_dup` when the payload is counted) so ordinary Perceus balancing in
/// the caller stays exact.
///
/// # Safety
///
/// `block_word` is a live `KIND_FINALIZED` block word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_finalized_borrow(block_word: i64, payload_counted: i64) -> i64 {
    let p = block_word as usize as *const i64;
    let payload = unsafe { *p.add(1) };
    if payload_counted != 0 {
        unsafe { crate::rc::cinch_dup(payload) };
    }
    payload
}

/// Run `callback` with an exclusive `Mut` view of the payload of the `Owned a`
/// whose block word sits in the word slot pointed to by `owned_cell_ptr`.
/// The payload is moved into a stack cell with an immortal header, mutated in
/// place by the callback (including through `refSet`), and restored into the
/// finalized block before returning.
///
/// # Safety
///
/// `owned_cell_ptr` points to a word holding a live `KIND_FINALIZED` block
/// word whose payload the caller owns exclusively; `callback` is a live
/// 1-argument closure word and is consumed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_finalized_owned_with_mut(
    owned_cell_ptr: i64,
    callback: i64,
    _payload_counted: i64,
) -> i64 {
    let cell = owned_cell_ptr as usize as *mut i64;
    let owned_word = unsafe { *cell };
    let block_p = owned_word as usize as *mut i64;
    let payload = unsafe { *block_p.add(1) };
    unsafe { *block_p.add(1) = 0 };
    let mut storage = [0i64, payload];
    let slot = storage.as_mut_ptr();
    let payload_ptr = unsafe { slot.add(1) } as usize as i64;
    let result = unsafe { apply1(callback, payload_ptr) };
    let next = unsafe { *slot.add(1) };
    unsafe { *block_p.add(1) = next };
    result
}

/// Disarm a finalized block and transfer its payload reference to the caller:
/// the reclaimer is dropped without running, the payload is detached, and the
/// caller's reference to the block is released (freeing it when it was the
/// last reference; a compiler-managed local duplicate sees an empty finalized
/// block whose zero reclaimer is a no-op).
///
/// # Safety
///
/// `block_word` is a live finalized block word and the caller owns one
/// reference; the caller takes over the returned payload reference.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_finalized_into_raw(block_word: i64) -> i64 {
    let p = block_word as usize as *mut u8;
    let h = unsafe { block::read_header(p) };
    if block::kind(h) != KIND_FINALIZED {
        crate::abi::panic_exit(b"compiler bug: owned-into-raw on a non-finalized block");
    }
    let slots = p.cast::<i64>();
    let closure = unsafe { slots.read() };
    let payload = unsafe { slots.add(1).read() };
    unsafe {
        slots.write(0);
        slots.add(1).write(0);
    }
    if closure != 0 {
        unsafe { crate::rc::cinch_drop(closure) };
    }
    unsafe { crate::rc::cinch_drop(block_word) };
    payload
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rc::{cinch_drop, cinch_dup, cinch_mark_mt};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn published_finalizer_and_payload_survive_concurrent_last_drops() {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        unsafe extern "C" fn reclaim(closure: i64, _argc: i64, argv: *mut i64) -> i64 {
            unsafe {
                cinch_drop(*argv);
                cinch_drop(closure);
            }
            CALLS.fetch_add(1, Ordering::SeqCst);
            0
        }

        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        for round in 1..=16 {
            let resource = unsafe {
                let stub = block::allocate_shaped(24, block::KIND_CLOSURE, block::shape_field(0, 0), false);
                stub.cast::<[i64; 3]>().write([reclaim as *const () as usize as i64, 1, 0]);
                let payload = block::allocate_ctor(8, block::shape_field(0, 0), true);
                let word = cinch_finalized_new(stub as usize as i64, payload as usize as i64, 1);
                cinch_mark_mt(word);
                for ptr in [stub, payload, word as usize as *mut u8] {
                    assert_eq!(block::rc(block::read_header(ptr)), -1);
                }
                for _ in 1..4 {
                    cinch_dup(word);
                }
                word
            };
            std::thread::scope(|scope| {
                for _ in 0..4 {
                    scope.spawn(move || unsafe {
                        for _ in 0..256 {
                            let borrowed = cinch_finalized_borrow(resource, 1);
                            cinch_drop(borrowed);
                        }
                        cinch_drop(resource);
                    });
                }
            });
            assert_eq!(CALLS.load(Ordering::SeqCst), round);
        }
    }
}
