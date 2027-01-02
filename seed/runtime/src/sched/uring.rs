//! Cancel-safe Linux `io_uring` completion ring for asynchronous filesystem
//! operations (`read`, `pread`, `write`, `fsync`).
//!
//! Mirrors the exact `UringSlot` state machine verified in
//! `packages/stdlib/effect/io/uring-slot/kernel.cinch`:
//!   * `SLOT_FREE = 0`
//!   * `SLOT_IN_FLIGHT = 1`
//!   * `SLOT_COMPLETED = 2`
//!   * `SLOT_DETACHED = 3`
//!
//! Every in-flight SQE stores a heap-owned `Vec<u8>` buffer inside its
//! `UringSlot`. If the waiting fiber is cancelled or times out before the CQE
//! retires, the slot transitions `IN_FLIGHT -> DETACHED`, queues a best-effort
//! `IORING_OP_ASYNC_CANCEL` SQE, and returns immediately while keeping the
//! backing buffer alive until `reap_completions` observes the late CQE and
//! transitions `DETACHED -> FREE`.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::park::{Parker, WakeBatch};

// Exact constants from `effect/io/uring-slot/kernel.cinch`.
const SLOT_FREE: u64 = 0;
const SLOT_IN_FLIGHT: u64 = 1;
const SLOT_COMPLETED: u64 = 2;
const SLOT_DETACHED: u64 = 3;

const RING_ENTRIES: u32 = 256;
const MAX_SLOTS: usize = 256;

const IORING_FEAT_SINGLE_MMAP: u32 = 1;
const IORING_OFF_SQ_RING: i64 = 0;
const IORING_OFF_CQ_RING: i64 = 0x800_0000;
const IORING_OFF_SQES: i64 = 0x1000_0000;

const IORING_OP_FSYNC: u8 = 3;
const IORING_OP_ASYNC_CANCEL: u8 = 14;
const IORING_OP_READ: u8 = 22;
const IORING_OP_WRITE: u8 = 23;

#[inline(always)]
fn slot_pack(phase: u64, retained: u64, waker: u64, gen: u64) -> u64 {
    ((gen & 0xFFFF_FFFF) << 32) | ((waker & 1) << 3) | ((retained & 1) << 2) | (phase & 3)
}

#[inline(always)]
fn slot_phase(s: u64) -> u64 {
    s & 3
}

#[inline(always)]
fn slot_gen(s: u64) -> u64 {
    (s >> 32) & 0xFFFF_FFFF
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct SqringOffsets {
    head: u32,
    tail: u32,
    ring_mask: u32,
    ring_entries: u32,
    flags: u32,
    dropped: u32,
    array: u32,
    resv1: u32,
    user_addr: u64,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct CqringOffsets {
    head: u32,
    tail: u32,
    ring_mask: u32,
    ring_entries: u32,
    overflow: u32,
    cqes: u32,
    flags: u32,
    resv1: u32,
    user_addr: u64,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct UringParams {
    sq_entries: u32,
    cq_entries: u32,
    flags: u32,
    sq_thread_cpu: u32,
    sq_thread_idle: u32,
    features: u32,
    wq_fd: u32,
    resv: [u32; 3],
    sq_off: SqringOffsets,
    cq_off: CqringOffsets,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct UringSqe {
    opcode: u8,
    flags: u8,
    ioprio: u16,
    fd: i32,
    off: u64,
    addr: u64,
    len: u32,
    op_flags: u32,
    user_data: u64,
    buf_index: u16,
    personality: u16,
    splice_fd_in: i32,
    addr3: u64,
    pad2: u64,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct UringCqe {
    user_data: u64,
    res: i32,
    flags: u32,
}

struct SlotData {
    state: AtomicU64,
    res: i32,
    buf: Option<Vec<u8>>,
    waker: Option<Parker>,
}

struct RingInner {
    ring_fd: i64,
    sq_ring_ptr: *mut u8,
    sq_head_off: usize,
    sq_tail_off: usize,
    sq_mask: u32,
    sq_array_off: usize,
    sqes_ptr: *mut UringSqe,
    cq_ring_ptr: *mut u8,
    cq_head_off: usize,
    cq_tail_off: usize,
    cq_mask: u32,
    cqes_off: usize,
    slots: Vec<SlotData>,
}

// SAFETY: Access to SQ submission and slot buffers is guarded by `submit_lock`;
// CQ head/tail use Acquire/Release atomics.
unsafe impl Send for RingInner {}
unsafe impl Sync for RingInner {}

pub(crate) struct UringDriver {
    inner: Mutex<RingInner>,
    cq_head_ptr: *const AtomicU32,
    cq_tail_ptr: *const AtomicU32,
}

unsafe impl Send for UringDriver {}
unsafe impl Sync for UringDriver {}

static URING: OnceLock<Option<UringDriver>> = OnceLock::new();
static URING_DISABLED: AtomicBool = AtomicBool::new(false);

fn disabled_by_env() -> bool {
    if URING_DISABLED.load(Ordering::Relaxed) {
        return true;
    }
    if let Some(val) = crate::sys::getenv(b"CINCH_DISABLE_URING") {
        if val == b"1" {
            URING_DISABLED.store(true, Ordering::Relaxed);
            return true;
        }
    }
    false
}

/// Lazily initialize the scheduler-owned `io_uring` instance (returns `None`
/// if disabled by env or blocked by kernel/seccomp).
pub(crate) fn get() -> Option<&'static UringDriver> {
    if disabled_by_env() {
        return None;
    }
    URING.get_or_init(UringDriver::create).as_ref()
}

/// Zero-syscall userspace check: returns `true` iff CQ ring holds unreaped CQEs.
#[inline(always)]
pub(crate) fn has_unreaped_cqes() -> bool {
    let Some(Some(u)) = URING.get() else {
        return false;
    };
    let head = unsafe { (*u.cq_head_ptr).load(Ordering::Acquire) };
    let tail = unsafe { (*u.cq_tail_ptr).load(Ordering::Acquire) };
    head != tail
}

/// Drain completed CQEs into `to_wake` and retire any `DETACHED` slots cleanly.
pub(crate) fn reap_completions(to_wake: &mut WakeBatch) {
    let Some(Some(u)) = URING.get() else {
        return;
    };
    if !has_unreaped_cqes() {
        return;
    }
    let mut inner = u.inner.lock().unwrap_or_else(|e| e.into_inner());
    inner.drain_cqes(to_wake);
}

impl UringDriver {
    fn create() -> Option<Self> {
        let mut params = UringParams::default();
        let (ring_fd, _) =
            crate::sys::io_uring_setup(RING_ENTRIES, (&mut params as *mut UringParams).cast());
        if ring_fd < 0 {
            return None;
        }
        let sq_ring_size =
            params.sq_off.array as usize + params.sq_entries as usize * size_of::<u32>();
        let cq_ring_size =
            params.cq_off.cqes as usize + params.cq_entries as usize * size_of::<UringCqe>();
        let sq_map_size = if params.features & IORING_FEAT_SINGLE_MMAP != 0 {
            sq_ring_size.max(cq_ring_size)
        } else {
            sq_ring_size
        };
        let (sq_ptr, _) = crate::sys::mmap_shared_fd(ring_fd, sq_map_size, IORING_OFF_SQ_RING);
        if sq_ptr < 0 {
            let _ = crate::sys::close(ring_fd);
            return None;
        }
        let cq_ptr = if params.features & IORING_FEAT_SINGLE_MMAP != 0 {
            sq_ptr
        } else {
            let (p, _) = crate::sys::mmap_shared_fd(ring_fd, cq_ring_size, IORING_OFF_CQ_RING);
            if p < 0 {
                let _ = crate::sys::munmap(sq_ptr, sq_map_size);
                let _ = crate::sys::close(ring_fd);
                return None;
            }
            p
        };
        let sqes_size = params.sq_entries as usize * size_of::<UringSqe>();
        let (sqes_ptr, _) = crate::sys::mmap_shared_fd(ring_fd, sqes_size, IORING_OFF_SQES);
        if sqes_ptr < 0 {
            if params.features & IORING_FEAT_SINGLE_MMAP == 0 {
                let _ = crate::sys::munmap(cq_ptr, cq_ring_size);
            }
            let _ = crate::sys::munmap(sq_ptr, sq_map_size);
            let _ = crate::sys::close(ring_fd);
            return None;
        }

        let sq_ring_ptr = sq_ptr as usize as *mut u8;
        let cq_ring_ptr = cq_ptr as usize as *mut u8;
        let sq_mask = unsafe {
            *(sq_ring_ptr.add(params.sq_off.ring_mask as usize) as *const u32)
        };
        let cq_mask = unsafe {
            *(cq_ring_ptr.add(params.cq_off.ring_mask as usize) as *const u32)
        };
        let cq_head_ptr =
            unsafe { cq_ring_ptr.add(params.cq_off.head as usize) as *const AtomicU32 };
        let cq_tail_ptr =
            unsafe { cq_ring_ptr.add(params.cq_off.tail as usize) as *const AtomicU32 };

        let mut slots = Vec::with_capacity(MAX_SLOTS);
        for _ in 0..MAX_SLOTS {
            slots.push(SlotData {
                state: AtomicU64::new(slot_pack(SLOT_FREE, 0, 0, 1)),
                res: 0,
                buf: None,
                waker: None,
            });
        }

        // Register `ring_fd` into the readiness reactor's epoll instance so the
        // designated idle worker wakes automatically when disk CQEs arrive.
        if let Some(r) = crate::sched::reactor::get() {
            r.register_uring_fd(ring_fd);
        }

        Some(Self {
            inner: Mutex::new(RingInner {
                ring_fd,
                sq_ring_ptr,
                sq_head_off: params.sq_off.head as usize,
                sq_tail_off: params.sq_off.tail as usize,
                sq_mask,
                sq_array_off: params.sq_off.array as usize,
                sqes_ptr: sqes_ptr as usize as *mut UringSqe,
                cq_ring_ptr,
                cq_head_off: params.cq_off.head as usize,
                cq_tail_off: params.cq_off.tail as usize,
                cq_mask,
                cqes_off: params.cq_off.cqes as usize,
                slots,
            }),
            cq_head_ptr,
            cq_tail_ptr,
        })
    }

    fn submit_and_wait(
        &self,
        opcode: u8,
        fd: i64,
        offset: u64,
        op_flags: u32,
        buf: Option<Vec<u8>>,
        deadline_ns: Option<i64>,
        honor_cancel: bool,
    ) -> Result<(i32, Option<Vec<u8>>), i64> {
        let len = buf.as_ref().map_or(0, |b| b.len() as u32);
        let me = crate::park::current();
        let _waiter_guard = crate::sched::reactor::WaiterGuard::enter();

        let mut drain_wake = WakeBatch::new();
        let alloc_res = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.drain_cqes(&mut drain_wake);
            if let Some((idx, gen)) = inner.alloc_slot(buf, me) {
                let addr = inner.slots[idx]
                    .buf
                    .as_ref()
                    .map_or(0, |b| b.as_ptr() as u64);
                // user_data = (gen << 32) | idx
                let user_data = ((gen & 0xFFFF_FFFF) << 32) | (idx as u64);
                let sqe = UringSqe {
                    opcode,
                    fd: fd as i32,
                    off: offset,
                    addr,
                    len,
                    op_flags,
                    user_data,
                    ..UringSqe::default()
                };
                if inner.push_sqe(sqe) {
                    let _ = crate::sys::io_uring_enter(inner.ring_fd, 1, 0, 0);
                    Ok((idx, gen))
                } else {
                    let _ = inner.slots[idx].buf.take();
                    let _ = inner.slots[idx].waker.take();
                    let next_gen = (gen.wrapping_add(1)) & 0xFFFF_FFFF;
                    inner.slots[idx]
                        .state
                        .store(slot_pack(SLOT_FREE, 0, 0, next_gen), Ordering::Release);
                    Err(-crate::platform::IO_ERROR)
                }
            } else {
                Err(-crate::platform::IO_ERROR)
            }
        };
        drain_wake.wake_all();
        let (slot_idx, gen) = alloc_res?;

        loop {
            let st = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let mut to_wake = WakeBatch::new();
            let mut inner = st;
            inner.drain_cqes(&mut to_wake);
            let sw = inner.slots[slot_idx].state.load(Ordering::Acquire);
            if slot_gen(sw) == gen && slot_phase(sw) == SLOT_COMPLETED {
                let res = inner.slots[slot_idx].res;
                let buf = inner.slots[slot_idx].buf.take();
                inner.slots[slot_idx].waker = None;
                let next_gen = (gen.wrapping_add(1)) & 0xFFFF_FFFF;
                inner.slots[slot_idx]
                    .state
                    .store(slot_pack(SLOT_FREE, 0, 0, next_gen), Ordering::Release);
                drop(inner);
                to_wake.wake_all();
                return Ok((res, buf));
            }
            if honor_cancel && crate::task::current_task_canceled() {
                inner.detach_and_cancel(slot_idx, gen);
                drop(inner);
                to_wake.wake_all();
                return Err(-9);
            }
            if let Some(dl) = deadline_ns {
                let rem = dl - crate::platform::cinch_clock_monotonic_ns();
                if rem <= 0 {
                    inner.detach_and_cancel(slot_idx, gen);
                    drop(inner);
                    to_wake.wake_all();
                    return Err(-8);
                }
                drop(inner);
                to_wake.wake_all();
                crate::park::park_timeout_for("io_uring", Duration::from_nanos(rem as u64));
            } else {
                drop(inner);
                to_wake.wake_all();
                crate::park::park_for("io_uring");
            }
        }
    }
}

impl RingInner {
    fn alloc_slot(&mut self, buf: Option<Vec<u8>>, waker: Parker) -> Option<(usize, u64)> {
        for (idx, s) in self.slots.iter_mut().enumerate() {
            let sw = s.state.load(Ordering::Acquire);
            if slot_phase(sw) == SLOT_FREE {
                let gen = slot_gen(sw);
                s.res = 0;
                s.buf = buf;
                s.waker = Some(waker);
                s.state
                    .store(slot_pack(SLOT_IN_FLIGHT, 1, 1, gen), Ordering::Release);
                return Some((idx, gen));
            }
        }
        None
    }

    fn push_sqe(&mut self, sqe: UringSqe) -> bool {
        let head = unsafe {
            (*(self.sq_ring_ptr.add(self.sq_head_off) as *const AtomicU32)).load(Ordering::Acquire)
        };
        let tail_ref =
            unsafe { &*(self.sq_ring_ptr.add(self.sq_tail_off) as *const AtomicU32) };
        let tail = tail_ref.load(Ordering::Relaxed);
        if tail.wrapping_sub(head) >= RING_ENTRIES {
            return false;
        }
        let idx = (tail & self.sq_mask) as usize;
        unsafe {
            self.sqes_ptr.add(idx).write(sqe);
            let arr = self.sq_ring_ptr.add(self.sq_array_off) as *mut u32;
            arr.add(idx).write(idx as u32);
        }
        tail_ref.store(tail.wrapping_add(1), Ordering::Release);
        true
    }

    fn detach_and_cancel(&mut self, slot_idx: usize, gen: u64) {
        let s = &mut self.slots[slot_idx];
        let sw = s.state.load(Ordering::Acquire);
        if slot_gen(sw) == gen && slot_phase(sw) == SLOT_IN_FLIGHT {
            s.waker = None;
            // Buffer remains retained (`buf_retained == 1`) until late CQE arrives.
            s.state
                .store(slot_pack(SLOT_DETACHED, 1, 0, gen), Ordering::Release);
            let target_ud = ((gen & 0xFFFF_FFFF) << 32) | (slot_idx as u64);
            let cancel_sqe = UringSqe {
                opcode: IORING_OP_ASYNC_CANCEL,
                addr: target_ud,
                user_data: u64::MAX, // Sentinel ignored by drain_cqes
                ..UringSqe::default()
            };
            if self.push_sqe(cancel_sqe) {
                let _ = crate::sys::io_uring_enter(self.ring_fd, 1, 0, 0);
            }
        }
    }

    fn drain_cqes(&mut self, to_wake: &mut WakeBatch) {
        let head_ref =
            unsafe { &*(self.cq_ring_ptr.add(self.cq_head_off) as *const AtomicU32) };
        let tail_ref =
            unsafe { &*(self.cq_ring_ptr.add(self.cq_tail_off) as *const AtomicU32) };
        let mut head = head_ref.load(Ordering::Relaxed);
        let tail = tail_ref.load(Ordering::Acquire);
        while head != tail {
            let idx = (head & self.cq_mask) as usize;
            let cqe = unsafe {
                (self.cq_ring_ptr.add(self.cqes_off) as *const UringCqe)
                    .add(idx)
                    .read()
            };
            head = head.wrapping_add(1);
            if cqe.user_data == u64::MAX {
                continue; // Async cancel completion itself.
            }
            let slot_idx = (cqe.user_data & 0xFFFF_FFFF) as usize;
            let cqe_gen = (cqe.user_data >> 32) & 0xFFFF_FFFF;
            if slot_idx >= self.slots.len() {
                continue;
            }
            let s = &mut self.slots[slot_idx];
            let sw = s.state.load(Ordering::Acquire);
            if slot_gen(sw) != cqe_gen {
                continue;
            }
            match slot_phase(sw) {
                SLOT_IN_FLIGHT => {
                    s.res = cqe.res;
                    let waker = s.waker.take();
                    s.state
                        .store(slot_pack(SLOT_COMPLETED, 1, 0, cqe_gen), Ordering::Release);
                    if let Some(p) = waker {
                        to_wake.push(p);
                    }
                }
                SLOT_DETACHED => {
                    // Kernel DMA is now complete; safe to drop retained buffer and reuse slot.
                    let _ = s.buf.take();
                    s.waker = None;
                    let next_gen = (cqe_gen.wrapping_add(1)) & 0xFFFF_FFFF;
                    s.state
                        .store(slot_pack(SLOT_FREE, 0, 0, next_gen), Ordering::Release);
                }
                _ => {}
            }
        }
        head_ref.store(head, Ordering::Release);
    }
}

/// Execute an async `pread` (`offset == u64::MAX` for current cursor) via `io_uring`.
pub(crate) fn read_async(
    fd: i64,
    len: usize,
    offset: u64,
    deadline_ns: Option<i64>,
    honor_cancel: bool,
) -> Option<Result<Vec<u8>, i64>> {
    let u = get()?;
    let buf = vec![0u8; len];
    match u.submit_and_wait(IORING_OP_READ, fd, offset, 0, Some(buf), deadline_ns, honor_cancel) {
        Ok((res, Some(mut b))) => {
            if res < 0 {
                Some(Err(-crate::platform::io_code_errno(i64::from(-res))))
            } else {
                b.truncate(res as usize);
                Some(Ok(b))
            }
        }
        Ok((_, None)) => Some(Err(-crate::platform::IO_ERROR)),
        Err(e) => Some(Err(e)),
    }
}

/// Execute an async `pwrite` (`offset == u64::MAX` for current cursor) via `io_uring`.
pub(crate) fn write_async(
    fd: i64,
    data: &[u8],
    offset: u64,
    deadline_ns: Option<i64>,
    honor_cancel: bool,
) -> Option<Result<usize, i64>> {
    let u = get()?;
    let buf = data.to_vec();
    match u.submit_and_wait(IORING_OP_WRITE, fd, offset, 0, Some(buf), deadline_ns, honor_cancel) {
        Ok((res, _)) => {
            if res < 0 {
                Some(Err(-crate::platform::io_code_errno(i64::from(-res))))
            } else {
                Some(Ok(res as usize))
            }
        }
        Err(e) => Some(Err(e)),
    }
}

/// Execute an async `fsync` / `fdatasync` via `io_uring`.
pub(crate) fn fsync_async(
    fd: i64,
    datasync: bool,
    deadline_ns: Option<i64>,
    honor_cancel: bool,
) -> Option<Result<(), i64>> {
    let u = get()?;
    let flags = if datasync { 1 } else { 0 };
    match u.submit_and_wait(IORING_OP_FSYNC, fd, 0, flags, None, deadline_ns, honor_cancel) {
        Ok((res, _)) => {
            if res < 0 {
                Some(Err(-crate::platform::io_code_errno(i64::from(-res))))
            } else {
                Some(Ok(()))
            }
        }
        Err(e) => Some(Err(e)),
    }
}
