//! Portable atomic operations seam for 64-bit block headers and pointer-width
//! allocator/remote-free primitives.
//!
//! * On targets with native 64-bit atomics (`cfg(target_has_atomic = "64")`),
//!   the `*_u64` helpers compile directly to single hardware `AtomicU64`
//!   instructions on whole-word `u64` headers (big-endian safe).
//! * On 32-bit targets without 64-bit atomics (e.g. `riscv32imac`, Cortex-M4)
//!   but with 8/32-bit CAS, the `*_u64` helpers serialize through a small
//!   address-striped spinlock table.
//! * On CAS-less single-core bare-metal targets (e.g. `thumbv6m`, `riscv32imc`),
//!   both `*_u64` and `*_ptr` / `*_usize` helpers execute inside an
//!   interrupt-masked critical section.

pub(crate) use core::sync::atomic::Ordering;

#[cfg(target_has_atomic = "64")]
use core::sync::atomic::AtomicU64;

#[cfg(target_has_atomic = "ptr")]
use core::sync::atomic::{AtomicPtr, AtomicUsize};

// ---------------------------------------------------------------------------
// Critical-section fallback (only compiled on targets lacking 64-bit or ptr atomics)
// ---------------------------------------------------------------------------

#[cfg(all(
    not(all(target_has_atomic = "64", target_has_atomic = "ptr")),
    target_has_atomic = "8"
))]
mod cs {
    use core::sync::atomic::{AtomicBool, Ordering};

    const STRIPES: usize = 64;
    static LOCKS: [AtomicBool; STRIPES] = [const { AtomicBool::new(false) }; STRIPES];

    #[inline]
    pub(super) fn with_lock<R>(addr: usize, f: impl FnOnce() -> R) -> R {
        let lock = &LOCKS[(addr >> 4) & (STRIPES - 1)];
        while lock
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
        let out = f();
        lock.store(false, Ordering::Release);
        out
    }
}

#[cfg(all(
    not(all(target_has_atomic = "64", target_has_atomic = "ptr")),
    not(target_has_atomic = "8")
))]
mod cs {
    use core::sync::atomic::{compiler_fence, Ordering};

    #[inline]
    pub(super) fn with_lock<R>(_addr: usize, f: impl FnOnce() -> R) -> R {
        #[cfg(target_arch = "arm")]
        unsafe {
            let primask: u32;
            core::arch::asm!("mrs {}, PRIMASK", "cpsid i", out(reg) primask, options(nomem, nostack));
            compiler_fence(Ordering::SeqCst);
            let out = f();
            compiler_fence(Ordering::SeqCst);
            if (primask & 1) == 0 {
                core::arch::asm!("cpsie i", options(nomem, nostack));
            }
            out
        }
        #[cfg(target_arch = "riscv32")]
        unsafe {
            let mstatus: usize;
            core::arch::asm!("csrrci {}, mstatus, 8", out(reg) mstatus, options(nomem, nostack));
            compiler_fence(Ordering::SeqCst);
            let out = f();
            compiler_fence(Ordering::SeqCst);
            if (mstatus & 8) != 0 {
                core::arch::asm!("csrsi mstatus, 8", options(nomem, nostack));
            }
            out
        }
        #[cfg(not(any(target_arch = "arm", target_arch = "riscv32")))]
        {
            compiler_fence(Ordering::SeqCst);
            let out = f();
            compiler_fence(Ordering::SeqCst);
            out
        }
    }
}

// ---------------------------------------------------------------------------
// 64-bit whole-word atomic helpers (block header RC & flags, big-endian safe)
// ---------------------------------------------------------------------------

/// Atomically load a 64-bit whole-word value from `ptr`.
///
/// # Safety
/// `ptr` must be valid for 8-byte aligned reads for the duration of the call.
#[inline(always)]
pub(crate) unsafe fn load_u64(ptr: *const u64, order: Ordering) -> u64 {
    #[cfg(target_has_atomic = "64")]
    {
        unsafe { &*ptr.cast::<AtomicU64>() }.load(order)
    }
    #[cfg(not(target_has_atomic = "64"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe { ptr.read_volatile() })
    }
}

/// Atomically store a 64-bit whole-word value to `ptr`.
///
/// # Safety
/// `ptr` must be valid for 8-byte aligned writes for the duration of the call.
#[inline(always)]
pub(crate) unsafe fn store_u64(ptr: *mut u64, val: u64, order: Ordering) {
    #[cfg(target_has_atomic = "64")]
    {
        unsafe { &*ptr.cast::<AtomicU64>() }.store(val, order);
    }
    #[cfg(not(target_has_atomic = "64"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe { ptr.write_volatile(val) });
    }
}

/// Atomically add `val` to the whole 64-bit word at `ptr`, returning the
/// previous whole-word value.
///
/// # Safety
/// `ptr` must be valid for 8-byte aligned atomic RMW operations.
#[inline(always)]
pub(crate) unsafe fn fetch_add_u64(ptr: *mut u64, val: u64, order: Ordering) -> u64 {
    #[cfg(target_has_atomic = "64")]
    {
        unsafe { &*ptr.cast::<AtomicU64>() }.fetch_add(val, order)
    }
    #[cfg(not(target_has_atomic = "64"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe {
            let old = ptr.read_volatile();
            ptr.write_volatile(old.wrapping_add(val));
            old
        })
    }
}

/// Atomically subtract `val` from the whole 64-bit word at `ptr`, returning
/// the previous whole-word value.
///
/// # Safety
/// `ptr` must be valid for 8-byte aligned atomic RMW operations.
#[inline(always)]
pub(crate) unsafe fn fetch_sub_u64(ptr: *mut u64, val: u64, order: Ordering) -> u64 {
    #[cfg(target_has_atomic = "64")]
    {
        unsafe { &*ptr.cast::<AtomicU64>() }.fetch_sub(val, order)
    }
    #[cfg(not(target_has_atomic = "64"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe {
            let old = ptr.read_volatile();
            ptr.write_volatile(old.wrapping_sub(val));
            old
        })
    }
}

/// Atomically compare-and-exchange the whole 64-bit word at `ptr`.
///
/// # Safety
/// `ptr` must be valid for 8-byte aligned atomic RMW operations.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn compare_exchange_u64(
    ptr: *mut u64,
    current: u64,
    new: u64,
    success: Ordering,
    failure: Ordering,
) -> Result<u64, u64> {
    #[cfg(target_has_atomic = "64")]
    {
        unsafe { &*ptr.cast::<AtomicU64>() }.compare_exchange(current, new, success, failure)
    }
    #[cfg(not(target_has_atomic = "64"))]
    {
        let _ = (success, failure);
        cs::with_lock(ptr as usize, || unsafe {
            let old = ptr.read_volatile();
            if old == current {
                ptr.write_volatile(new);
                Ok(old)
            } else {
                Err(old)
            }
        })
    }
}

// ---------------------------------------------------------------------------
// Pointer-width (`usize` / `*mut T`) atomic helpers (counters & `remote_free`)
// ---------------------------------------------------------------------------

/// Atomically load a `usize` word from `ptr`.
///
/// # Safety
/// `ptr` must be valid for pointer-aligned reads.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn load_usize(ptr: *const usize, order: Ordering) -> usize {
    #[cfg(target_has_atomic = "ptr")]
    {
        unsafe { &*ptr.cast::<AtomicUsize>() }.load(order)
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe { ptr.read_volatile() })
    }
}

/// Atomically store a `usize` word to `ptr`.
///
/// # Safety
/// `ptr` must be valid for pointer-aligned writes.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn store_usize(ptr: *mut usize, val: usize, order: Ordering) {
    #[cfg(target_has_atomic = "ptr")]
    {
        unsafe { &*ptr.cast::<AtomicUsize>() }.store(val, order);
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe { ptr.write_volatile(val) });
    }
}

/// Atomically add `val` to a `usize` word at `ptr`, returning the previous value.
///
/// # Safety
/// `ptr` must be valid for pointer-aligned atomic RMW operations.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn fetch_add_usize(ptr: *mut usize, val: usize, order: Ordering) -> usize {
    #[cfg(target_has_atomic = "ptr")]
    {
        unsafe { &*ptr.cast::<AtomicUsize>() }.fetch_add(val, order)
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe {
            let old = ptr.read_volatile();
            ptr.write_volatile(old.wrapping_add(val));
            old
        })
    }
}

/// Atomically subtract `val` from a `usize` word at `ptr`, returning the previous value.
///
/// # Safety
/// `ptr` must be valid for pointer-aligned atomic RMW operations.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn fetch_sub_usize(ptr: *mut usize, val: usize, order: Ordering) -> usize {
    #[cfg(target_has_atomic = "ptr")]
    {
        unsafe { &*ptr.cast::<AtomicUsize>() }.fetch_sub(val, order)
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe {
            let old = ptr.read_volatile();
            ptr.write_volatile(old.wrapping_sub(val));
            old
        })
    }
}

/// Atomically load a raw pointer from `ptr`.
///
/// # Safety
/// `ptr` must be valid for pointer-aligned reads.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn load_ptr<T>(ptr: *const *mut T, order: Ordering) -> *mut T {
    #[cfg(target_has_atomic = "ptr")]
    {
        unsafe { &*ptr.cast::<AtomicPtr<T>>() }.load(order)
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe { ptr.read_volatile() })
    }
}

/// Atomically store a raw pointer to `ptr`.
///
/// # Safety
/// `ptr` must be valid for pointer-aligned writes.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn store_ptr<T>(ptr: *mut *mut T, val: *mut T, order: Ordering) {
    #[cfg(target_has_atomic = "ptr")]
    {
        unsafe { &*ptr.cast::<AtomicPtr<T>>() }.store(val, order);
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe { ptr.write_volatile(val) });
    }
}

/// Atomically swap a raw pointer at `ptr`, returning the previous value.
///
/// # Safety
/// `ptr` must be valid for pointer-aligned atomic RMW operations.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn swap_ptr<T>(ptr: *mut *mut T, val: *mut T, order: Ordering) -> *mut T {
    #[cfg(target_has_atomic = "ptr")]
    {
        unsafe { &*ptr.cast::<AtomicPtr<T>>() }.swap(val, order)
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let _ = order;
        cs::with_lock(ptr as usize, || unsafe {
            let old = ptr.read_volatile();
            ptr.write_volatile(val);
            old
        })
    }
}

/// Atomically compare-and-exchange a raw pointer at `ptr` (weak).
///
/// # Safety
/// `ptr` must be valid for pointer-aligned atomic RMW operations.
#[inline(always)]
#[allow(dead_code)]
pub(crate) unsafe fn compare_exchange_weak_ptr<T>(
    ptr: *mut *mut T,
    current: *mut T,
    new: *mut T,
    success: Ordering,
    failure: Ordering,
) -> Result<*mut T, *mut T> {
    #[cfg(target_has_atomic = "ptr")]
    {
        unsafe { &*ptr.cast::<AtomicPtr<T>>() }.compare_exchange_weak(current, new, success, failure)
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let _ = (success, failure);
        cs::with_lock(ptr as usize, || unsafe {
            let old = ptr.read_volatile();
            if old == current {
                ptr.write_volatile(new);
                Ok(old)
            } else {
                Err(old)
            }
        })
    }
}
