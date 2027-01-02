//! Universal one-shot cross-scheduler `Waker`, two-speed
//! `CINCH_RUNTIME_ACTIVE` latch, and per-context `ActiveRuntime` hooks.
//!
//! Mirrors the verified Dekker state machine in
//! `packages/stdlib/effect/scheduler/kernel.cinch`:
//!
//! * `STATE_EMPTY = 0`
//! * `STATE_ARMED = 1`
//! * `STATE_WOKEN = 2`
//!
//! While `CINCH_RUNTIME_ACTIVE == 0` (the startup default for sequential CLI
//! tools, batch compilers, FFI libraries, and pure `parMap`/GPU compute), no
//! reactor FD, background thread, or custom-runtime dispatch is initialized.

use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

/// Dekker Waker states (matching `effect/scheduler/kernel.cinch`).
pub const STATE_EMPTY: u8 = 0;
pub const STATE_ARMED: u8 = 1;
pub const STATE_WOKEN: u8 = 2;

/// Cache-line-isolated two-speed runtime latch.
#[repr(align(128))]
pub struct RuntimeLatch(pub AtomicU8);

/// Global read-mostly flag: `0` when no concurrency scope or custom runtime
/// has been activated in this process; `1` once activated.
#[unsafe(no_mangle)]
pub static CINCH_RUNTIME_ACTIVE: RuntimeLatch = RuntimeLatch(AtomicU8::new(0));

/// Fast check returning `0` in pure `Direct` mode and `1` once any runtime
/// or concurrency scope is active.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_runtime_is_active() -> i64 {
    i64::from(CINCH_RUNTIME_ACTIVE.0.load(Ordering::Relaxed))
}

/// Flip the global latch to active (`1`). Idempotent and lock-free.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_runtime_activate() -> i64 {
    CINCH_RUNTIME_ACTIVE.0.store(1, Ordering::Release);
    1
}

/// Built-in runtime backend tags stored inside [`ActiveRuntime`].
pub const BACKEND_DEFAULT: u8 = 0;
pub const BACKEND_OS_THREADS: u8 = 1;
pub const BACKEND_WORK_STEALING: u8 = 2;
pub const BACKEND_CUSTOM: u8 = 3;

/// One-shot cross-scheduler wakeup callback target.
enum WakeTarget {
    /// Raw C-ABI function pointer + opaque context word.
    RawFn {
        wake_fn: unsafe extern "C" fn(u64),
        wake_ctx: u64,
    },
    /// Cinch closure word (retained with `+1` RC and marked MT when reclaiming)
    /// applied to `ctx`.
    Closure {
        closure_word: i64,
        ctx: i64,
    },
    /// Native runtime [`crate::park::Parker`] (fiber, helper, or OS thread).
    Parker(crate::park::Parker),
}

/// Thread-safe one-shot wakeup token matching `effect/scheduler/kernel.cinch`.
pub struct CustomWaker {
    state: AtomicU8,
    target: WakeTarget,
}

// SAFETY: RawFn callbacks are required to be thread-safe by the scheduler
// contract; Closure targets are marked atomic via `cinch_mark_mt` on creation
// when reclamation is active; Parker is Clone + Send + Sync.
unsafe impl Send for CustomWaker {}
unsafe impl Sync for CustomWaker {}

impl Drop for CustomWaker {
    fn drop(&mut self) {
        if let WakeTarget::Closure { closure_word, .. } = self.target {
            if closure_word != 0 && crate::rc::reclaiming() {
                unsafe { crate::rc::cinch_drop(closure_word) };
            }
        }
    }
}

impl CustomWaker {
    /// Create a `Waker` backed by a thread-safe C callback.
    pub fn from_raw(wake_fn: unsafe extern "C" fn(u64), wake_ctx: u64) -> Arc<Self> {
        Arc::new(Self {
            state: AtomicU8::new(STATE_EMPTY),
            target: WakeTarget::RawFn { wake_fn, wake_ctx },
        })
    }

    /// Create a `Waker` backed by a [`crate::park::Parker`].
    pub fn from_parker(parker: crate::park::Parker) -> Arc<Self> {
        Arc::new(Self {
            state: AtomicU8::new(STATE_EMPTY),
            target: WakeTarget::Parker(parker),
        })
    }

    /// Create a `Waker` backed by a Cinch closure word (read from a `TVar`
    /// cell or raw closure word). Marks the closure MT when reclaiming.
    pub unsafe fn from_closure(closure_word: i64, ctx: i64) -> Arc<Self> {
        if closure_word != 0 && crate::rc::reclaiming() {
            unsafe {
                crate::rc::cinch_dup(closure_word);
                crate::rc::cinch_mark_mt(closure_word);
            }
            crate::small::disable_fast_sole();
        }
        Arc::new(Self {
            state: AtomicU8::new(STATE_EMPTY),
            target: WakeTarget::Closure { closure_word, ctx },
        })
    }

    /// Transition `EMPTY -> ARMED`. Returns `true` iff the caller won the
    /// transition and MUST suspend; returns `false` if already `WOKEN`.
    pub fn arm(&self) -> bool {
        self.state
            .compare_exchange(STATE_EMPTY, STATE_ARMED, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    /// Publish a wake token (`-> WOKEN`). Invokes the wake target exactly once
    /// if the transition was `ARMED -> WOKEN`.
    pub fn wake(&self) {
        let prev = self.state.swap(STATE_WOKEN, Ordering::SeqCst);
        if prev == STATE_ARMED {
            match &self.target {
                WakeTarget::RawFn { wake_fn, wake_ctx } => unsafe { wake_fn(*wake_ctx) },
                WakeTarget::Closure { closure_word, ctx } => {
                    if *closure_word != 0 {
                        if crate::rc::reclaiming() {
                            unsafe { crate::rc::cinch_dup(*closure_word) };
                        }
                        unsafe {
                            let _ = crate::task::apply_closure(*closure_word, *ctx);
                        }
                    }
                }
                WakeTarget::Parker(parker) => parker.unpark(),
            }
        }
    }

    /// Whether `wake` has already fired.
    pub fn is_woken(&self) -> bool {
        self.state.load(Ordering::SeqCst) == STATE_WOKEN
    }
}

/// Read the Cinch value/closure word stored inside a `TVar` cell (`*(addr + 8)`).
///
/// # Safety
/// `cell_addr` must be a valid `TVar` payload address returned by `stmCellAddr`.
#[inline]
pub(crate) unsafe fn read_cell_word(cell_addr: i64) -> i64 {
    if cell_addr == 0 {
        return 0;
    }
    unsafe { (cell_addr as usize as *const i64).add(1).read() }
}

/// Create a `Waker` backed by a Cinch closure stored in a `TVar` cell (`cell_addr`).
/// Returns a leaked `Arc<CustomWaker>` handle word (release with `cinch_waker_drop`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_waker_new_closure(closure_cell_addr: i64, ctx: i64) -> i64 {
    let closure_word = unsafe { read_cell_word(closure_cell_addr) };
    let waker = unsafe { CustomWaker::from_closure(closure_word, ctx) };
    Arc::into_raw(waker) as usize as i64
}

/// Create a `Waker` backed by a raw C function pointer and context word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_waker_new_raw(wake_fn: i64, wake_ctx: i64) -> i64 {
    if wake_fn == 0 {
        return 0;
    }
    let f: unsafe extern "C" fn(u64) = unsafe { std::mem::transmute(wake_fn as usize) };
    let waker = CustomWaker::from_raw(f, wake_ctx as u64);
    Arc::into_raw(waker) as usize as i64
}

/// Create a `Waker` wrapping the calling execution context's [`crate::park::Parker`].
#[unsafe(no_mangle)]
pub extern "C" fn cinch_waker_current() -> i64 {
    let waker = CustomWaker::from_parker(crate::park::current());
    Arc::into_raw(waker) as usize as i64
}

/// Return `1` if `wake` has already been called on this handle, else `0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_waker_is_woken(handle: i64) -> i64 {
    if handle == 0 {
        return 0;
    }
    let w = unsafe { &*(handle as usize as *const CustomWaker) };
    i64::from(w.is_woken())
}

/// Attempt `EMPTY -> ARMED`. Returns `1` if caller must suspend, `0` if already woken.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_waker_arm(handle: i64) -> i64 {
    if handle == 0 {
        return 0;
    }
    let w = unsafe { &*(handle as usize as *const CustomWaker) };
    i64::from(w.arm())
}

/// Wake a `Waker` handle (idempotent; triggers notification at most once).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_waker_wake(handle: i64) -> i64 {
    if handle == 0 {
        return 0;
    }
    let w = unsafe { &*(handle as usize as *const CustomWaker) };
    w.wake();
    0
}

/// Clone a `Waker` handle (+1 Arc ref).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_waker_clone(handle: i64) -> i64 {
    if handle == 0 {
        return 0;
    }
    unsafe { Arc::increment_strong_count(handle as usize as *const CustomWaker) };
    handle
}

/// Release a `Waker` handle (-1 Arc ref).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_waker_drop(handle: i64) -> i64 {
    if handle == 0 {
        return 0;
    }
    unsafe { drop(Arc::from_raw(handle as usize as *const CustomWaker)) };
    0
}

/// Custom driver hook slot indices (arity-1 closures `I64 -> [IO] I64`).
/// Extra arguments beyond `arg0` are read via [`cinch_driver_arg`].
pub const DRIVER_SLOT_CLOCK_MONO_NS: usize = 0;
pub const DRIVER_SLOT_FS_READ: usize = 1;
pub const DRIVER_SLOT_FS_WRITE: usize = 2;
pub const DRIVER_SLOT_FILE_OPEN: usize = 3;
pub const DRIVER_SLOT_FILE_READ: usize = 4;
pub const DRIVER_SLOT_FILE_WRITE: usize = 5;
pub const DRIVER_SLOT_FILE_FLUSH: usize = 6;
pub const DRIVER_SLOT_FILE_CLOSE: usize = 7;
pub const DRIVER_SLOT_TCP_CONNECT: usize = 8;
pub const DRIVER_SLOT_TCP_LISTEN: usize = 9;
pub const DRIVER_SLOT_TCP_ACCEPT: usize = 10;
pub const DRIVER_SLOT_NET_READ: usize = 11;
pub const DRIVER_SLOT_NET_WRITE: usize = 12;
pub const DRIVER_SLOT_NET_CLOSE: usize = 13;
pub const DRIVER_SLOT_NET_LISTENER_CLOSE: usize = 14;
pub const DRIVER_SLOT_SLEEP_NS: usize = 15;
pub const DRIVER_SLOT_COUNT: usize = 16;

/// Heap-owned table of optional Cinch closures (`I64 -> [IO] I64`) backing a
/// custom pure-Cinch `Driver` (for example `engine/sim/runtime`).
pub struct CustomDriverHooks {
    slots: [std::sync::atomic::AtomicI64; DRIVER_SLOT_COUNT],
}

impl Default for CustomDriverHooks {
    fn default() -> Self {
        Self {
            slots: [const { std::sync::atomic::AtomicI64::new(0) }; DRIVER_SLOT_COUNT],
        }
    }
}

impl Drop for CustomDriverHooks {
    fn drop(&mut self) {
        if crate::rc::reclaiming() {
            for slot in &self.slots {
                let w = slot.swap(0, Ordering::AcqRel);
                if w != 0 {
                    unsafe { crate::rc::cinch_drop(w) };
                }
            }
        }
    }
}

static DRIVER_NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static DRIVER_TABLES: std::sync::LazyLock<
    std::sync::Mutex<std::collections::BTreeMap<u64, Arc<CustomDriverHooks>>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::BTreeMap::new()));

thread_local! {
    static DRIVER_ARGS: Cell<[i64; 4]> = const { Cell::new([0; 4]) };
}

/// Read an extra argument (`0..4`) passed to the active custom driver hook.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_driver_arg(idx: i64) -> i64 {
    if !(0..4).contains(&idx) {
        return 0;
    }
    DRIVER_ARGS.with(|c| c.get()[idx as usize])
}

/// Invoke a registered custom driver hook if `CINCH_RUNTIME_ACTIVE != 0` and
/// the calling context has installed a closure for `slot`.
#[inline]
pub(crate) fn try_call_driver_hook(slot: usize, arg0: i64, arg1: i64, arg2: i64) -> Option<i64> {
    if CINCH_RUNTIME_ACTIVE.0.load(Ordering::Relaxed) == 0 || slot >= DRIVER_SLOT_COUNT {
        return None;
    }
    let driver_id = current_active().custom_driver_id;
    if driver_id == 0 {
        return None;
    }
    let hooks = {
        let map = DRIVER_TABLES.lock().unwrap_or_else(|e| e.into_inner());
        map.get(&driver_id).cloned()?
    };
    let clo = hooks.slots[slot].load(Ordering::Acquire);
    if clo == 0 {
        return None;
    }
    // Protect against re-entrant calls (e.g., a custom driver logging or calling host clock).
    let prev_active = ACTIVE_RUNTIME.with(|c| {
        let prev = c.get();
        let mut next = prev;
        next.custom_driver_id = 0;
        c.set(next);
        prev
    });
    let prev_args = DRIVER_ARGS.with(|c| c.replace([arg0, arg1, arg2, 0]));
    if crate::rc::reclaiming() {
        unsafe { crate::rc::cinch_dup(clo) };
    }
    let result = unsafe { crate::task::apply_closure(clo, arg0) };
    DRIVER_ARGS.with(|c| c.set(prev_args));
    ACTIVE_RUNTIME.with(|c| c.set(prev_active));
    Some(result)
}

/// Allocate an empty custom driver hook table and return its handle ID (`>= 1`).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_driver_table_new() -> i64 {
    let id = DRIVER_NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let mut map = DRIVER_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    map.insert(id, Arc::new(CustomDriverHooks::default()));
    id as i64
}

/// Register a Cinch closure (`I64 -> [IO] I64`, read from `TVar` cell address)
/// into `slot` of custom driver table `table_id`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_driver_table_set(
    table_id: i64,
    slot: i64,
    closure_cell_addr: i64,
) -> i64 {
    if table_id <= 0 || slot < 0 || (slot as usize) >= DRIVER_SLOT_COUNT {
        return 0;
    }
    let clo = unsafe { read_cell_word(closure_cell_addr) };
    if clo != 0 && crate::rc::reclaiming() {
        unsafe {
            crate::rc::cinch_dup(clo);
            crate::rc::cinch_mark_mt(clo);
        }
        crate::small::disable_fast_sole();
    }
    let hooks = {
        let map = DRIVER_TABLES.lock().unwrap_or_else(|e| e.into_inner());
        map.get(&(table_id as u64)).cloned()
    };
    if let Some(h) = hooks {
        let prev = h.slots[slot as usize].swap(clo, Ordering::AcqRel);
        if prev != 0 && crate::rc::reclaiming() {
            unsafe { crate::rc::cinch_drop(prev) };
        }
        1
    } else {
        if clo != 0 && crate::rc::reclaiming() {
            unsafe { crate::rc::cinch_drop(clo) };
        }
        0
    }
}

/// Release a custom driver hook table handle created by [`cinch_driver_table_new`].
#[unsafe(no_mangle)]
pub extern "C" fn cinch_driver_table_drop(table_id: i64) -> i64 {
    if table_id <= 0 {
        return 0;
    }
    let removed = {
        let mut map = DRIVER_TABLES.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&(table_id as u64))
    };
    drop(removed);
    0
}

/// Read the boxed value word from a `TVar` cell (`*(addr + 8)`) with `+1`
/// Perceus retain when reclaiming, for returning `Bytes` from plain-`ccall`
/// custom `Driver` hooks.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_driver_word_of_cell(cell_addr: i64) -> i64 {
    let w = unsafe { read_cell_word(cell_addr) };
    if w != 0 && crate::rc::reclaiming() {
        unsafe { crate::rc::cinch_dup(w) };
    }
    w
}

/// Return the byte length of a boxed `Bytes` ABI word (borrowed).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_driver_bytes_len(bytes_word: i64) -> i64 {
    if bytes_word <= 0 {
        return 0;
    }
    unsafe { crate::abi::as_bytes(bytes_word) }.as_slice().len() as i64
}

/// Copy `len` bytes out of a boxed `Bytes` ABI word into `dst_ptr`. When
/// `consume != 0` and reclamation is enabled, drops one reference to
/// `bytes_word` after copying.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_driver_bytes_copy_out(
    bytes_word: i64,
    dst_ptr: i64,
    len: i64,
    consume: i64,
) -> i64 {
    if bytes_word <= 0 {
        return 0;
    }
    let n = len.max(0) as usize;
    if dst_ptr != 0 && n > 0 {
        let src = unsafe { crate::abi::as_bytes(bytes_word) }.as_slice();
        let copy_n = n.min(src.len());
        unsafe {
            std::ptr::copy_nonoverlapping(src.as_ptr(), dst_ptr as usize as *mut u8, copy_n);
        }
    }
    if consume != 0 && crate::rc::reclaiming() {
        unsafe { crate::rc::cinch_drop(bytes_word) };
    }
    0
}

/// Per-context active runtime descriptor swapped inside `sched/fiber.rs` `Locals`
/// and `fiber_prim.rs` `Locals`.
///
/// When `backend == BACKEND_DEFAULT` and all optional fields are `0`, ordinary
/// `sched` / `park` / `direct` paths execute with zero indirection.
#[derive(Clone, Copy)]
pub struct ActiveRuntime {
    pub backend: u8,
    /// Optional opaque Cinch `Scheduler` vtable word (0 if none).
    pub custom_sched_word: i64,
    /// Optional custom driver hook table ID created by `cinch_driver_table_new` (0 if none).
    pub custom_driver_id: u64,
    /// Optional active `Waker` override (used when running inside a custom
    /// scheduler's `park-if` callback so `MVar`/`STM`/`Channel`/`TaskState`
    /// observe the custom `Waker`).
    pub active_waker_ptr: usize,
}

impl ActiveRuntime {
    pub const DEFAULT: ActiveRuntime = ActiveRuntime {
        backend: BACKEND_DEFAULT,
        custom_sched_word: 0,
        custom_driver_id: 0,
        active_waker_ptr: 0,
    };
}

thread_local! {
    static ACTIVE_RUNTIME: Cell<ActiveRuntime> = const { Cell::new(ActiveRuntime::DEFAULT) };
}

/// Exchange the calling thread's [`ActiveRuntime`] with `next`, returning the
/// previous state. Marked `#[inline(never)]` per the fiber migration rule.
#[inline(never)]
pub(crate) fn swap_active(next: ActiveRuntime) -> ActiveRuntime {
    ACTIVE_RUNTIME.with(|c| c.replace(next))
}

/// Read the calling context's current [`ActiveRuntime`].
#[inline(never)]
pub(crate) fn current_active() -> ActiveRuntime {
    ACTIVE_RUNTIME.with(|c| c.get())
}

/// Set the calling context's backend tag and activate `CINCH_RUNTIME_ACTIVE`.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_runtime_set_backend(backend: i64) -> i64 {
    let prev = current_active();
    let tag = match backend {
        1 => BACKEND_OS_THREADS,
        2 => BACKEND_WORK_STEALING,
        3 => BACKEND_CUSTOM,
        _ => BACKEND_DEFAULT,
    };
    if tag != BACKEND_DEFAULT {
        cinch_runtime_activate();
    }
    ACTIVE_RUNTIME.with(|c| {
        let mut cur = c.get();
        cur.backend = tag;
        c.set(cur);
    });
    i64::from(prev.backend)
}

/// Return the calling context's backend tag (`0=Default, 1=OsThreads, 2=WorkStealing, 3=Custom`).
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_runtime_get_backend() -> i64 {
    i64::from(current_active().backend)
}

/// Install a custom runtime pair `(sched_word, driver_table_id)` for the dynamic
/// extent of a scope, returning a heap-allocated token encoding the previous
/// [`ActiveRuntime`] to pass to [`cinch_runtime_pop_custom`].
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_runtime_push_custom(
    backend: i64,
    sched_cell_addr: i64,
    driver_table_id: i64,
) -> i64 {
    let sched_word = unsafe { read_cell_word(sched_cell_addr) };
    if crate::rc::reclaiming() && sched_word != 0 {
        unsafe { crate::rc::cinch_dup(sched_word) };
    }
    let tag = match backend {
        0 => BACKEND_DEFAULT,
        1 => BACKEND_OS_THREADS,
        2 => BACKEND_WORK_STEALING,
        _ => BACKEND_CUSTOM,
    };
    if tag != BACKEND_DEFAULT || driver_table_id > 0 || sched_word != 0 {
        cinch_runtime_activate();
    }
    let prev = swap_active(ActiveRuntime {
        backend: tag,
        custom_sched_word: sched_word,
        custom_driver_id: if driver_table_id > 0 { driver_table_id as u64 } else { 0 },
        active_waker_ptr: 0,
    });
    Box::into_raw(Box::new(prev)) as usize as i64
}

/// Restore the previous [`ActiveRuntime`] saved by [`cinch_runtime_push_custom`].
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_runtime_pop_custom(token: i64) -> i64 {
    if token == 0 {
        return 0;
    }
    let prev = *unsafe { Box::from_raw(token as usize as *mut ActiveRuntime) };
    let popped = swap_active(prev);
    if crate::rc::reclaiming() && popped.custom_sched_word != 0 {
        unsafe { crate::rc::cinch_drop(popped.custom_sched_word) };
    }
    0
}

/// Return the installed custom `Driver` table ID on the calling context, or `0`.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_runtime_driver_word() -> i64 {
    current_active().custom_driver_id as i64
}

/// Return the installed custom `Scheduler` word on the calling context, or `0`.
#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn cinch_runtime_sched_word() -> i64 {
    current_active().custom_sched_word
}

/// Optional cooperative yield / sleep dispatch hook for custom schedulers.
pub(crate) fn active_waker_override() -> Option<Arc<CustomWaker>> {
    let ptr = current_active().active_waker_ptr;
    if ptr == 0 {
        return None;
    }
    unsafe {
        Arc::increment_strong_count(ptr as *const CustomWaker);
        Some(Arc::from_raw(ptr as *const CustomWaker))
    }
}

/// Check if the calling context is configured for 1:1 `OsThreads`.
#[inline(never)]
pub(crate) fn is_os_threads() -> bool {
    current_active().backend == BACKEND_OS_THREADS
}
