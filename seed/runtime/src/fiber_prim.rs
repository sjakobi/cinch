//! Unscheduled `%1` linear stackful fibers (`prim/fiber`).
//!
//! Exposes the raw stack-switching, guard-page, and `Locals`-swapping
//! mechanism of [`crate::sched::backend`] with NO scheduler queues, timers,
//! or worker threads attached:
//!
//! * Local `Fiber a` (`shared == 0`): **never** calls `cinch_mark_mt` or
//!   `small::disable_fast_sole()`. All captured blocks retain positive
//!   non-atomic Perceus reference counts (`rc > 0`).
//! * Migratable `SharedFiber a` (`shared != 0`): marks the entry closure
//!   atomic once on creation via `cinch_mark_mt` so callers may move the
//!   `%1` handle across OS threads between `resume` calls.
//! * Stack acquisition is lazy (0 bytes mapped until first `resume`) and
//!   recycled immediately when the fiber returns `Done`.
//! * `cinch_fiber_cancel_unwind` cooperatively unwinds a suspended fiber via
//!   `effects::cinch_ev_abort(0, 0, 0)` (sentinel marker `0`, which never
//!   matches any user handler marker `>= 1`) so live frames drop Perceus
//!   locals and run `using` / `Dispose` cleanups cleanly before recycling.

use std::cell::{Cell, UnsafeCell};
use std::sync::atomic::{AtomicU8, Ordering};

const STATUS_UNSTARTED: u8 = 0;
const STATUS_RUNNING: u8 = 1;
const STATUS_SUSPENDED: u8 = 2;
const STATUS_UNWINDING: u8 = 3;
const STATUS_DONE: u8 = 4;

#[cfg(all(
    any(target_arch = "aarch64", target_arch = "x86_64"),
    not(cinch_thread_tasks)
))]
mod imp {
    use super::*;
    use crate::sched::backend::{obtain_stack, recycle_stack, switch, Locals, NO_ZONE};
    use crate::stack::{self, Zone};

    const STACK_BYTES: usize = crate::task::TASK_STACK_BYTES;

    pub(super) struct UnscheduledFiber {
        status: AtomicU8,
        _shared: bool,
        closure_word: i64,
        result_word: UnsafeCell<i64>,
        caller_sp: UnsafeCell<usize>,
        fiber_sp: UnsafeCell<usize>,
        stack_base: UnsafeCell<usize>,
        zone: UnsafeCell<Zone>,
        locals: UnsafeCell<Locals>,
    }

    // SAFETY: Ownership is strictly linear (`%1`) at the Cinch ABI boundary;
    // `resume` returns `Yielded` only after `switch::switch` leaves the fiber stack.
    unsafe impl Send for UnscheduledFiber {}

    thread_local! {
        static CURRENT_FIBER: Cell<*mut UnscheduledFiber> = const { Cell::new(std::ptr::null_mut()) };
    }

    extern "C" fn fiber_entry(ptr: usize) -> ! {
        let f = unsafe { &*(ptr as *mut UnscheduledFiber) };
        let closure = f.closure_word;
        // Apply the entry closure to Unit (0). `apply_closure` consumes one ref
        // in generated Cinch closures.
        let result = unsafe { crate::task::apply_closure(closure, 0) };
        let was_unwinding = f.status.load(Ordering::SeqCst) == STATUS_UNWINDING;
        if was_unwinding {
            // Reset cooperative abort state so returning to the caller never
            // leaks YIELD_ABORT across the fiber boundary.
            let _ = crate::effects::swap_state(crate::effects::EffectState::IDLE);
            if result != 0 && crate::rc::reclaiming() {
                unsafe { crate::rc::cinch_drop(result) };
            }
            unsafe { *f.result_word.get() = 0 };
        } else {
            unsafe { *f.result_word.get() = result };
        }
        f.status.store(STATUS_DONE, Ordering::SeqCst);
        unsafe { switch::switch(f.fiber_sp.get(), *f.caller_sp.get()) };
        crate::abi::panic_exit(b"compiler bug: completed unscheduled fiber was resumed")
    }

    pub(super) unsafe fn make(closure_word: i64, shared: bool) -> i64 {
        if closure_word != 0 && crate::rc::reclaiming() {
            unsafe { crate::rc::cinch_dup(closure_word) };
            if shared {
                unsafe { crate::rc::cinch_mark_mt(closure_word) };
                crate::small::disable_fast_sole();
            }
        } else if shared {
            crate::small::disable_fast_sole();
        }
        let runtime = crate::waker::current_active();
        let boxed = Box::new(UnscheduledFiber {
            status: AtomicU8::new(STATUS_UNSTARTED),
            _shared: shared,
            closure_word,
            result_word: UnsafeCell::new(0),
            caller_sp: UnsafeCell::new(0),
            fiber_sp: UnsafeCell::new(0),
            stack_base: UnsafeCell::new(0),
            zone: UnsafeCell::new(NO_ZONE),
            locals: UnsafeCell::new(Locals::of_with_runtime(None, runtime)),
        });
        Box::into_raw(boxed) as usize as i64
    }

    /// Resume `handle` once. Returns:
    /// * `0` if the fiber yielded (`SUSPENDED`)
    /// * `1` if the fiber finished (`DONE`, stack recycled)
    #[inline(never)]
    pub(super) unsafe fn resume(handle: i64, unwinding: bool) -> i64 {
        if handle == 0 {
            crate::abi::panic_exit(b"prim/fiber: null fiber handle");
        }
        let f = unsafe { &mut *(handle as usize as *mut UnscheduledFiber) };
        let st = f.status.load(Ordering::SeqCst);
        if st == STATUS_UNSTARTED {
            let base = obtain_stack();
            unsafe {
                *f.stack_base.get() = base;
                *f.zone.get() = Zone { lo: base, hi: base + stack::GUARD_BYTES };
                *f.fiber_sp.get() =
                    switch::prepare(base + STACK_BYTES, fiber_entry, f as *mut _ as usize);
            }
        } else if st != STATUS_SUSPENDED {
            crate::abi::panic_exit(b"prim/fiber: attempted to resume non-suspended fiber");
        }
        f.status.store(
            if unwinding { STATUS_UNWINDING } else { STATUS_RUNNING },
            Ordering::SeqCst,
        );
        // Exchange per-fiber locals (effects, arena, allocator, active runtime, stack guard).
        let caller_locals = unsafe {
            std::ptr::replace(f.locals.get(), Locals::of(None))
        }
        .install();
        let caller_zone = unsafe { stack::swap_zone(f.zone.get()) };
        let prev_fiber = CURRENT_FIBER.with(|c| c.replace(f as *mut UnscheduledFiber));

        unsafe { switch::switch(f.caller_sp.get(), *f.fiber_sp.get()) };

        // Safely back on caller's stack after switch returns.
        CURRENT_FIBER.with(|c| c.set(prev_fiber));
        unsafe {
            stack::swap_zone(caller_zone);
            *f.locals.get() = caller_locals.install();
        }

        let after = f.status.load(Ordering::SeqCst);
        if after == STATUS_DONE {
            let base = unsafe {
                *f.locals.get() = Locals::of(None);
                *f.zone.get() = NO_ZONE;
                std::mem::replace(&mut *f.stack_base.get(), 0)
            };
            if base != 0 {
                recycle_stack(base);
            }
            1
        } else {
            0
        }
    }

    #[inline(never)]
    pub(super) fn yield_current(token: i64) -> i64 {
        let f_ptr = CURRENT_FIBER.with(|c| c.get());
        if f_ptr.is_null() {
            crate::abi::panic_exit(b"prim/fiber: yield called outside a running fiber");
        }
        let expected = f_ptr as usize as i64;
        if token != 0 && token != expected {
            crate::abi::panic_exit(b"prim/fiber: yield token does not match active fiber");
        }
        let f = unsafe { &*f_ptr };
        if f.status.load(Ordering::SeqCst) == STATUS_UNWINDING {
            crate::effects::cinch_ev_abort(0, 0, 0);
            return 1;
        }
        f.status.store(STATUS_SUSPENDED, Ordering::SeqCst);
        unsafe { switch::switch(f.fiber_sp.get(), *f.caller_sp.get()) };
        // Resumed: check if we were resumed solely to unwind.
        if f.status.load(Ordering::SeqCst) == STATUS_UNWINDING {
            crate::effects::cinch_ev_abort(0, 0, 0);
            1
        } else {
            0
        }
    }

    #[inline(never)]
    pub(super) unsafe fn take_result(handle: i64) -> i64 {
        if handle == 0 {
            return 0;
        }
        let f = unsafe { &*(handle as usize as *const UnscheduledFiber) };
        unsafe { std::mem::replace(&mut *f.result_word.get(), 0) }
    }

    #[inline(never)]
    pub(super) unsafe fn cancel_and_free(handle: i64) {
        if handle == 0 {
            return;
        }
        let f = unsafe { &*(handle as usize as *const UnscheduledFiber) };
        let st = f.status.load(Ordering::SeqCst);
        match st {
            STATUS_UNSTARTED => {
                if f.closure_word != 0 && crate::rc::reclaiming() {
                    unsafe { crate::rc::cinch_drop(f.closure_word) };
                }
            }
            STATUS_SUSPENDED => {
                // Cooperative YIELD_ABORT unwinds frames back to `fiber_entry`.
                let res = unsafe { resume(handle, true) };
                if res == 0 {
                    // Fiber yielded again before exiting (e.g. inside a plain loop
                    // without abort checks); ensure stack is still recycled safely.
                    let base = unsafe { std::mem::replace(&mut *f.stack_base.get(), 0) };
                    if base != 0 {
                        recycle_stack(base);
                    }
                }
            }
            STATUS_DONE => {
                let leftover = unsafe { std::mem::replace(&mut *f.result_word.get(), 0) };
                if leftover != 0 && crate::rc::reclaiming() {
                    unsafe { crate::rc::cinch_drop(leftover) };
                }
            }
            _ => {}
        }
        unsafe { drop(Box::from_raw(handle as usize as *mut UnscheduledFiber)) };
    }
}

#[cfg(not(all(
    any(target_arch = "aarch64", target_arch = "x86_64"),
    not(cinch_thread_tasks)
)))]
mod imp {
    use super::*;

    struct StubFiber {
        closure_word: i64,
        result_word: i64,
        status: u8,
    }

    pub(super) unsafe fn make(closure_word: i64, _shared: bool) -> i64 {
        if closure_word != 0 && crate::rc::reclaiming() {
            unsafe { crate::rc::cinch_dup(closure_word) };
        }
        Box::into_raw(Box::new(StubFiber {
            closure_word,
            result_word: 0,
            status: STATUS_UNSTARTED,
        })) as usize as i64
    }

    pub(super) unsafe fn resume(handle: i64, _unwinding: bool) -> i64 {
        let f = unsafe { &mut *(handle as usize as *mut StubFiber) };
        f.result_word = unsafe { crate::task::apply_closure(f.closure_word, 0) };
        f.status = STATUS_DONE;
        1
    }

    pub(super) fn yield_current(_token: i64) -> i64 {
        crate::abi::panic_exit(b"prim/fiber: stackful yield unsupported on this target")
    }

    pub(super) unsafe fn take_result(handle: i64) -> i64 {
        let f = unsafe { &mut *(handle as usize as *mut StubFiber) };
        std::mem::replace(&mut f.result_word, 0)
    }

    pub(super) unsafe fn cancel_and_free(handle: i64) {
        if handle == 0 {
            return;
        }
        let f = unsafe { Box::from_raw(handle as usize as *mut StubFiber) };
        if f.status == STATUS_UNSTARTED && f.closure_word != 0 && crate::rc::reclaiming() {
            unsafe { crate::rc::cinch_drop(f.closure_word) };
        }
    }
}

/// Construct an unstarted fiber from a closure stored in a `TVar` cell.
/// When `shared == 0`, skips `cinch_mark_mt` and keeps non-atomic Perceus RC.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_fiber_make(closure_cell_addr: i64, shared: i64) -> i64 {
    let closure_word = unsafe { crate::waker::read_cell_word(closure_cell_addr) };
    unsafe { imp::make(closure_word, shared != 0) }
}

/// Resume a fiber once. Returns `0` (`Yielded`) or `1` (`Done`).
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_fiber_resume(handle: i64) -> i64 {
    unsafe { imp::resume(handle, false) }
}

/// Suspend the currently running fiber back to its `resume` caller.
/// Returns `0` on normal resume, `1` if resumed to unwind (cooperative abort).
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_fiber_yield(token: i64) -> i64 {
    imp::yield_current(token)
}

/// Read and clear the completed fiber's result word (store into caller's slot).
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_fiber_take_result(handle: i64) -> i64 {
    unsafe { imp::take_result(handle) }
}

/// Cooperatively unwind a suspended fiber (or drop an unstarted/done fiber) and
/// free its handle and stack.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_fiber_cancel_unwind(handle: i64) -> i64 {
    unsafe { imp::cancel_and_free(handle) };
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn yield_twice(_self: i64, _argc: i64, _argv: *mut i64) -> i64 {
        assert_eq!(cinch_fiber_yield(0), 0);
        assert_eq!(cinch_fiber_yield(0), 0);
        42
    }

    unsafe extern "C" fn yield_until_unwind(_self: i64, _argc: i64, _argv: *mut i64) -> i64 {
        if cinch_fiber_yield(0) != 0 {
            return 99;
        }
        42
    }

    #[test]
    fn local_fiber_yields_and_completes_without_marking_mt() {
        let header = crate::block::static_header(crate::block::KIND_CLOSURE, 0);
        #[repr(C, align(8))]
        struct Clo {
            hdr: u64,
            code: i64,
            arity: i64,
            nfilled: i64,
        }
        let clo = Clo {
            hdr: header,
            code: yield_twice as *const () as usize as i64,
            arity: 1,
            nfilled: 0,
        };
        let clo_word = (&clo.code as *const i64) as usize as i64;
        let h = unsafe { imp::make(clo_word, false) };
        assert_eq!(unsafe { cinch_fiber_resume(h) }, 0);
        assert_eq!(unsafe { cinch_fiber_resume(h) }, 0);
        assert_eq!(unsafe { cinch_fiber_resume(h) }, 1);
        assert_eq!(unsafe { cinch_fiber_take_result(h) }, 42);
        unsafe { cinch_fiber_cancel_unwind(h) };
    }

    #[test]
    fn suspended_fiber_cancel_unwind_recycles_cleanly() {
        let header = crate::block::static_header(crate::block::KIND_CLOSURE, 0);
        #[repr(C, align(8))]
        struct Clo {
            hdr: u64,
            code: i64,
            arity: i64,
            nfilled: i64,
        }
        let clo = Clo {
            hdr: header,
            code: yield_until_unwind as *const () as usize as i64,
            arity: 1,
            nfilled: 0,
        };
        let clo_word = (&clo.code as *const i64) as usize as i64;
        let h = unsafe { imp::make(clo_word, false) };
        assert_eq!(unsafe { cinch_fiber_resume(h) }, 0);
        unsafe { cinch_fiber_cancel_unwind(h) };
    }
}
