//! Lazy edge-triggered readiness reactor (`EPOLLET` on Linux, `EV_CLEAR` on
//! Darwin) backing M:N green-thread sockets, pipes, FIFOs, and PTYs.
//!
//! Zero FDs are opened and zero memory is allocated until the first fiber
//! actually hits `EWOULDBLOCK` and calls [`wait_ready`].
//!
//! Every `PollDesc` mirrors the bit layout and transitions verified in
//! `packages/stdlib/effect/scheduler/kernel.cinch`:
//!   * bits 63..40 : 24-bit fd generation (`GEN_MASK = 0xFFFFFF`)
//!   * bits 39..38 : 2-bit tag (`TAG_EMPTY = 0`, `TAG_READY = 1`, `TAG_WAITING = 2`)
//!   * bits 37..0  : 38-bit waiter slab index (`WAKER_MASK = 0x3FFFFFFFFF`)

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::park::{Parker, WakeBatch};

// Exact constants from `effect/scheduler/kernel.cinch`.
const TAG_EMPTY: u64 = 0;
const TAG_READY: u64 = 1;
const TAG_WAITING: u64 = 2;
const GEN_MASK: u64 = 0xFF_FFFF;
const WAKER_MASK: u64 = 0x3F_FFFF_FFFF;

#[inline(always)]
fn slot_pack(gen: u64, tag: u64, wid: u64) -> u64 {
    ((gen & GEN_MASK) << 40) | ((tag & 3) << 38) | (wid & WAKER_MASK)
}

#[inline(always)]
fn slot_gen(slot: u64) -> u64 {
    (slot >> 40) & GEN_MASK
}

#[inline(always)]
fn slot_tag(slot: u64) -> u64 {
    (slot >> 38) & 3
}

#[inline(always)]
fn slot_waker(slot: u64) -> u64 {
    slot & WAKER_MASK
}

const PAGE_SIZE: usize = 1024;
const MAX_PAGES: usize = 64; // 65,536 descriptors lock-free; higher fds spill to overflow map.

#[cfg(target_os = "linux")]
const WAKE_TOKEN: u64 = u64::MAX;
#[cfg(target_os = "linux")]
const URING_TOKEN: u64 = u64::MAX - 1;

struct PollDesc {
    registered: AtomicU8, // 0 = unregistered, 1 = registering, 2 = registered
    gen: AtomicU32,
    read_slot: AtomicU64,
    write_slot: AtomicU64,
}

impl PollDesc {
    const fn new() -> Self {
        Self {
            registered: AtomicU8::new(0),
            gen: AtomicU32::new(1),
            read_slot: AtomicU64::new(1u64 << 40),
            write_slot: AtomicU64::new(1u64 << 40),
        }
    }

    fn slot(&self, write: bool) -> &AtomicU64 {
        if write { &self.write_slot } else { &self.read_slot }
    }
}

struct FdTable {
    pages: [AtomicPtr<[PollDesc; PAGE_SIZE]>; MAX_PAGES],
    overflow: Mutex<BTreeMap<i64, Arc<PollDesc>>>,
}

impl FdTable {
    fn new() -> Self {
        Self {
            pages: [const { AtomicPtr::new(std::ptr::null_mut()) }; MAX_PAGES],
            overflow: Mutex::new(BTreeMap::new()),
        }
    }

    fn get(&self, fd: i64) -> Option<*const PollDesc> {
        if fd < 0 {
            return None;
        }
        let idx = fd as usize;
        let page_idx = idx / PAGE_SIZE;
        if page_idx < MAX_PAGES {
            let ptr = self.pages[page_idx].load(Ordering::Acquire);
            if !ptr.is_null() {
                return Some(unsafe { &(*ptr)[idx % PAGE_SIZE] as *const PollDesc });
            }
            return None;
        }
        self.overflow
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&fd)
            .map(Arc::as_ptr)
    }

    fn get_or_alloc(&self, fd: i64) -> *const PollDesc {
        let idx = fd as usize;
        let page_idx = idx / PAGE_SIZE;
        if page_idx < MAX_PAGES {
            let mut ptr = self.pages[page_idx].load(Ordering::Acquire);
            if ptr.is_null() {
                let page: Box<[PollDesc; PAGE_SIZE]> =
                    Box::new(std::array::from_fn(|_| PollDesc::new()));
                let raw = Box::into_raw(page);
                match self.pages[page_idx].compare_exchange(
                    std::ptr::null_mut(),
                    raw,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => ptr = raw,
                    Err(existing) => {
                        unsafe { drop(Box::from_raw(raw)) };
                        ptr = existing;
                    }
                }
            }
            return unsafe { &(*ptr)[idx % PAGE_SIZE] as *const PollDesc };
        }
        let mut map = self.overflow.lock().unwrap_or_else(|e| e.into_inner());
        let entry = map.entry(fd).or_insert_with(|| Arc::new(PollDesc::new()));
        Arc::as_ptr(entry)
    }
}

const SLAB_IDX_MASK: u64 = 0xF_FFFF;
const SLAB_GEN_MASK: u32 = 0x3_FFFF;

struct WaiterEntry {
    gen: u32,
    parker: Option<Parker>,
}

struct WaiterSlab {
    entries: Mutex<(Vec<WaiterEntry>, Vec<u32>)>,
}

impl WaiterSlab {
    fn new() -> Self {
        // Reserve index 0 as sentinel "no waiter".
        Self {
            entries: Mutex::new((
                vec![WaiterEntry { gen: 0, parker: None }],
                Vec::new(),
            )),
        }
    }

    fn insert(&self, parker: Parker) -> u64 {
        let mut g = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let (idx, wgen) = if let Some(idx) = g.1.pop() {
            let entry = &mut g.0[idx as usize];
            entry.parker = Some(parker);
            (idx as u64, entry.gen as u64)
        } else {
            let idx = g.0.len() as u64;
            assert!(idx <= SLAB_IDX_MASK, "WaiterSlab capacity exceeded");
            g.0.push(WaiterEntry { gen: 1, parker: Some(parker) });
            (idx, 1)
        };
        (wgen << 20) | idx
    }

    fn take(&self, wid: u64) -> Option<Parker> {
        let idx = (wid & SLAB_IDX_MASK) as usize;
        if idx == 0 {
            return None;
        }
        let wgen = ((wid >> 20) as u32) & SLAB_GEN_MASK;
        let mut g = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let entry = g.0.get_mut(idx)?;
        if entry.gen != wgen {
            return None;
        }
        let parker = entry.parker.take()?;
        entry.gen = entry.gen.wrapping_add(1) & SLAB_GEN_MASK;
        g.1.push(idx as u32);
        Some(parker)
    }
}

pub(crate) struct Reactor {
    #[cfg(target_os = "linux")]
    epfd: i64,
    #[cfg(target_os = "linux")]
    wake_fd: i64,
    #[cfg(target_os = "macos")]
    kqfd: i64,
    #[cfg(target_os = "macos")]
    wake_r: i32,
    #[cfg(target_os = "macos")]
    wake_w: i32,
    fds: FdTable,
    waiters: WaiterSlab,
}

static REACTOR: OnceLock<Option<Reactor>> = OnceLock::new();
static IO_WAITERS: AtomicUsize = AtomicUsize::new(0);
static POLLER_CLAIMED: AtomicBool = AtomicBool::new(false);
static POLLER_SLEEPING: AtomicBool = AtomicBool::new(false);

/// Number of contexts currently parked in readiness or `io_uring` waits.
#[inline(always)]
pub(crate) fn io_waiters() -> usize {
    IO_WAITERS.load(Ordering::Relaxed)
}

/// Whether an idle worker currently holds the designated poller slot.
#[inline]
pub(crate) fn is_poller_claimed() -> bool {
    POLLER_CLAIMED.load(Ordering::Acquire)
}

/// Increment active I/O waiter count (RAII guard decrements on return/unwind).
pub(crate) struct WaiterGuard;
impl WaiterGuard {
    pub(crate) fn enter() -> Self {
        IO_WAITERS.fetch_add(1, Ordering::SeqCst);
        Self
    }
}
impl Drop for WaiterGuard {
    fn drop(&mut self) {
        IO_WAITERS.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Attempt to become the sole designated idle-worker poller.
#[inline]
pub(crate) fn try_claim_poller() -> bool {
    POLLER_CLAIMED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        .is_ok()
}

pub(crate) struct PollerGuard;
impl Drop for PollerGuard {
    fn drop(&mut self) {
        POLLER_SLEEPING.store(false, Ordering::SeqCst);
        POLLER_CLAIMED.store(false, Ordering::Release);
    }
}

/// Wake the designated sleeping poller if one is currently blocked in
/// `epoll_pwait` / `kevent` (called from `Shared::rouse`).
#[inline]
pub(crate) fn wake_poller_if_sleeping() {
    if !POLLER_SLEEPING.swap(false, Ordering::SeqCst) {
        return;
    }
    if let Some(Some(r)) = REACTOR.get() {
        r.ring_bell();
    }
}

/// Obtain the lazily initialized global reactor (opening 0 FDs until first call).
pub(crate) fn get() -> Option<&'static Reactor> {
    REACTOR.get_or_init(Reactor::create).as_ref()
}

impl Reactor {
    #[cfg(target_os = "linux")]
    fn create() -> Option<Self> {
        let (epfd, _) = crate::sys::epoll_create1();
        if epfd < 0 {
            return None;
        }
        let (wake_fd, _) = crate::sys::eventfd_nonblock();
        if wake_fd < 0 {
            let _ = crate::sys::close(epfd);
            return None;
        }
        // Register wake bell (EPOLLIN = 1, EPOLLET = 1 << 31).
        let mut ev = crate::sys::EpollEvent {
            events: 1 | (1 << 31),
            data: WAKE_TOKEN,
        };
        let _ = crate::sys::epoll_ctl(epfd, 1 /* ADD */, wake_fd, Some(&mut ev));
        Some(Self {
            epfd,
            wake_fd,
            fds: FdTable::new(),
            waiters: WaiterSlab::new(),
        })
    }

    #[cfg(target_os = "macos")]
    fn create() -> Option<Self> {
        let (kqfd, _) = crate::sys::kqueue_create();
        if kqfd < 0 {
            return None;
        }
        let Ok((wake_r, wake_w)) = crate::sys::pipe_nonblock() else {
            let _ = crate::sys::close(kqfd);
            return None;
        };
        let ch = [crate::sys::Kevent {
            ident: wake_r as usize,
            filter: -1, // EVFILT_READ
            flags: 0x25, // EV_ADD | EV_ENABLE | EV_CLEAR
            fflags: 0,
            data: 0,
            udata: usize::MAX,
        }];
        let _ = crate::sys::kevent_call(kqfd, &ch, &mut [], Some(0));
        Some(Self {
            kqfd,
            wake_r,
            wake_w,
            fds: FdTable::new(),
            waiters: WaiterSlab::new(),
        })
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    fn create() -> Option<Self> {
        None
    }

    /// Register an external event fd (such as Linux `io_uring`'s `ring_fd`)
    /// so `epoll_pwait` wakes on async filesystem completions too.
    #[cfg(target_os = "linux")]
    pub(crate) fn register_uring_fd(&self, ring_fd: i64) {
        let mut ev = crate::sys::EpollEvent {
            events: 1, // EPOLLIN (level-triggered: readable iff CQ head != tail)
            data: URING_TOKEN,
        };
        let _ = crate::sys::epoll_ctl(self.epfd, 1 /* ADD */, ring_fd, Some(&mut ev));
    }

    fn ring_bell(&self) {
        #[cfg(target_os = "linux")]
        {
            let one = 1u64.to_ne_bytes();
            let _ = crate::sys::write(self.wake_fd, &one);
        }
        #[cfg(target_os = "macos")]
        {
            let one = [1u8; 1];
            let _ = crate::sys::write(i64::from(self.wake_w), &one);
        }
    }

    fn drain_bell(&self) {
        #[cfg(target_os = "linux")]
        {
            let mut buf = [0u8; 8];
            let _ = crate::sys::read(self.wake_fd, &mut buf);
        }
        #[cfg(target_os = "macos")]
        {
            let mut buf = [0u8; 64];
            let _ = crate::sys::read(i64::from(self.wake_r), &mut buf);
        }
    }

    /// Register `fd` edge-triggered at most once per open descriptor lifetime.
    fn ensure_registered(&self, fd: i64, pd: &PollDesc, gen: u64) -> Result<(), i64> {
        loop {
            match pd.registered.load(Ordering::Acquire) {
                2 => return Ok(()),
                0 => {
                    if pd
                        .registered
                        .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
                        .is_err()
                    {
                        continue;
                    }
                    let res = self.register_os(fd, gen);
                    if res.0 < 0 {
                        pd.registered.store(0, Ordering::Release);
                        return Err(res.1);
                    }
                    pd.registered.store(2, Ordering::Release);
                    return Ok(());
                }
                _ => std::hint::spin_loop(),
            }
        }
    }

    #[cfg(target_os = "linux")]
    fn register_os(&self, fd: i64, gen: u64) -> (i64, i64) {
        // data = (gen << 32) | (fd as u32)
        let data = ((gen & GEN_MASK) << 32) | (fd as u32 as u64);
        let mut ev = crate::sys::EpollEvent {
            // EPOLLIN (1) | EPOLLOUT (4) | EPOLLRDHUP (0x2000) | EPOLLET (1<<31)
            events: 1 | 4 | 0x2000 | (1 << 31),
            data,
        };
        let r = crate::sys::epoll_ctl(self.epfd, 1 /* ADD */, fd, Some(&mut ev));
        if r.0 < 0 && r.1 == 17 /* EEXIST */ {
            return crate::sys::epoll_ctl(self.epfd, 3 /* MOD */, fd, Some(&mut ev));
        }
        r
    }

    #[cfg(target_os = "macos")]
    fn register_os(&self, fd: i64, gen: u64) -> (i64, i64) {
        let udata = (((gen & GEN_MASK) << 32) | (fd as u32 as u64)) as usize;
        let changes = [
            crate::sys::Kevent {
                ident: fd as usize,
                filter: -1, // EVFILT_READ
                flags: 0x25, // EV_ADD | EV_ENABLE | EV_CLEAR
                fflags: 0,
                data: 0,
                udata,
            },
            crate::sys::Kevent {
                ident: fd as usize,
                filter: -2, // EVFILT_WRITE
                flags: 0x25,
                fflags: 0,
                data: 0,
                udata,
            },
        ];
        crate::sys::kevent_call(self.kqfd, &changes, &mut [], Some(0))
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    fn register_os(&self, _fd: i64, _gen: u64) -> (i64, i64) {
        (-1, 38)
    }

    fn on_edge(&self, fd: i64, event_gen: u64, write: bool, to_wake: &mut WakeBatch) {
        let Some(pd_ptr) = self.fds.get(fd) else {
            return;
        };
        let pd = unsafe { &*pd_ptr };
        let atomic = pd.slot(write);
        let mut cur = atomic.load(Ordering::Acquire);
        loop {
            if slot_gen(cur) != (event_gen & GEN_MASK) {
                return; // Stale event from previous closed fd generation.
            }
            let desired = slot_pack(event_gen, TAG_READY, 0);
            match atomic.compare_exchange_weak(cur, desired, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => {
                    if slot_tag(cur) == TAG_WAITING {
                        if let Some(p) = self.waiters.take(slot_waker(cur)) {
                            to_wake.push(p);
                        }
                    }
                    return;
                }
                Err(actual) => cur = actual,
            }
        }
    }

    /// Reap OS readiness events and optional `io_uring` completions.
    /// `timeout_ns == Some(0)` is non-blocking; `None` waits indefinitely.
    pub(crate) fn poll(&self, timeout_ns: Option<i64>) -> usize {
        let mut to_wake = WakeBatch::new();
        #[cfg(target_os = "linux")]
        {
            let mut events = [crate::sys::EpollEvent::default(); 128];
            let timeout_ms = match timeout_ns {
                None => -1,
                Some(0) => 0,
                Some(ns) => ((ns.max(0) + 999_999) / 1_000_000).min(i64::from(i32::MAX)) as i32,
            };
            let (n, _err) = crate::sys::epoll_pwait(self.epfd, &mut events, timeout_ms);
            if n > 0 {
                for ev in &events[..n as usize] {
                    let data = ev.data;
                    let flags = ev.events;
                    if data == WAKE_TOKEN {
                        self.drain_bell();
                        continue;
                    }
                    if data == URING_TOKEN {
                        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
                        crate::sched::uring::reap_completions(&mut to_wake);
                        continue;
                    }
                    let fd = (data & 0xFFFF_FFFF) as i64;
                    let gen = (data >> 32) & GEN_MASK;
                    // EPOLLIN=1, EPOLLERR=8, EPOLLHUP=16, EPOLLRDHUP=0x2000
                    if flags & (1 | 8 | 16 | 0x2000) != 0 {
                        self.on_edge(fd, gen, false, &mut to_wake);
                    }
                    // EPOLLOUT=4, EPOLLERR=8, EPOLLHUP=16
                    if flags & (4 | 8 | 16) != 0 {
                        self.on_edge(fd, gen, true, &mut to_wake);
                    }
                }
            }
            // Also drain any CQEs already posted in userspace memory (0 syscalls if empty).
            #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
            crate::sched::uring::reap_completions(&mut to_wake);
        }
        #[cfg(target_os = "macos")]
        {
            let mut events = [crate::sys::Kevent::default(); 128];
            let (n, _err) = crate::sys::kevent_call(self.kqfd, &[], &mut events, timeout_ns);
            if n > 0 {
                for ev in &events[..n as usize] {
                    if ev.udata == usize::MAX {
                        self.drain_bell();
                        continue;
                    }
                    let fd = (ev.udata as u64 & 0xFFFF_FFFF) as i64;
                    let gen = ((ev.udata as u64) >> 32) & GEN_MASK;
                    if ev.filter == -1 {
                        self.on_edge(fd, gen, false, &mut to_wake);
                    } else if ev.filter == -2 {
                        self.on_edge(fd, gen, true, &mut to_wake);
                    }
                }
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let _ = timeout_ns;

        let woken = to_wake.len();
        to_wake.wake_all();
        woken
    }
}

/// Opportunistic non-blocking poll called every 61 scheduler ticks when
/// `io_waiters() > 0`. On Linux `io_uring`, skips syscalls completely if no
/// CQE is pending and no poller slot is free.
pub(crate) fn poll_nonblocking() {
    if io_waiters() == 0 {
        return;
    }
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        if crate::sched::uring::has_unreaped_cqes() {
            let mut to_wake = WakeBatch::new();
            crate::sched::uring::reap_completions(&mut to_wake);
            to_wake.wake_all();
        }
    }
    if try_claim_poller() {
        let _guard = PollerGuard;
        if let Some(r) = REACTOR.get().and_then(|o| o.as_ref()) {
            let _ = r.poll(Some(0));
        }
    }
}

/// Advertise `POLLER_SLEEPING = true` before the caller's final Dekker
/// run-queue / token check.
#[inline]
pub(crate) fn arm_poller_sleep() {
    POLLER_SLEEPING.store(true, Ordering::SeqCst);
}

/// Wait in the OS reactor (clamped to `timeout`). Caller must hold `PollerGuard`
/// and have called [`arm_poller_sleep`] before its final queue check.
pub(crate) fn poll_blocking(timeout: Option<Duration>) {
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        if crate::sched::uring::has_unreaped_cqes() {
            POLLER_SLEEPING.store(false, Ordering::SeqCst);
            let mut to_wake = WakeBatch::new();
            crate::sched::uring::reap_completions(&mut to_wake);
            to_wake.wake_all();
            return;
        }
    }
    let Some(r) = REACTOR.get().and_then(|o| o.as_ref()) else {
        POLLER_SLEEPING.store(false, Ordering::SeqCst);
        return;
    };
    let timeout_ns = timeout.map(|d| d.as_nanos().min(i64::MAX as u128) as i64);
    let _ = r.poll(timeout_ns);
    POLLER_SLEEPING.store(false, Ordering::SeqCst);
}

/// Notify the reactor right BEFORE closing an OS descriptor so stale kernel
/// events from the closing descriptor can never wake a future fiber reusing `fd`.
pub(crate) fn notify_fd_closed(fd: i64) {
    let Some(r) = REACTOR.get().and_then(|o| o.as_ref()) else {
        return;
    };
    let Some(pd_ptr) = r.fds.get(fd) else {
        return;
    };
    let pd = unsafe { &*pd_ptr };
    let next_gen = (pd.gen.fetch_add(1, Ordering::AcqRel).wrapping_add(1) as u64) & GEN_MASK;
    let empty_next = slot_pack(next_gen, TAG_EMPTY, 0);
    let old_r = pd.read_slot.swap(empty_next, Ordering::AcqRel);
    let old_w = pd.write_slot.swap(empty_next, Ordering::AcqRel);
    if slot_tag(old_r) == TAG_WAITING {
        if let Some(p) = r.waiters.take(slot_waker(old_r)) {
            p.unpark();
        }
    }
    if slot_tag(old_w) == TAG_WAITING {
        if let Some(p) = r.waiters.take(slot_waker(old_w)) {
            p.unpark();
        }
    }
    pd.registered.store(0, Ordering::Release);
    #[cfg(target_os = "linux")]
    let _ = crate::sys::epoll_ctl(r.epfd, 2 /* DEL */, fd, None);
}

/// Suspend the calling fiber until `fd` is ready for reading or writing,
/// `deadline_ns` passes, or (if `honor_cancel`) the current task is cancelled.
///
/// Returns:
/// * `Ok(())` when the descriptor is (likely) ready to retry I/O,
/// * `Err(-8)` (`TIMED_OUT`) on deadline expiration,
/// * `Err(-9)` (`CANCELLED`) on cancellation,
/// * `Err(-io_code)` on OS registration error.
#[inline(never)]
pub(crate) fn wait_ready(
    fd: i64,
    write: bool,
    deadline_ns: Option<i64>,
    honor_cancel: bool,
) -> Result<(), i64> {
    let Some(r) = get() else {
        return Err(-crate::platform::IO_ERROR);
    };
    let pd = unsafe { &*r.fds.get_or_alloc(fd) };
    let gen = (pd.gen.load(Ordering::Acquire) as u64) & GEN_MASK;
    if let Err(err) = r.ensure_registered(fd, pd, gen) {
        return Err(-crate::platform::io_code_errno(err));
    }
    let atomic = pd.slot(write);

    // Check deadline / cancel before arming.
    if let Some(dl) = deadline_ns {
        if crate::platform::cinch_clock_monotonic_ns() >= dl {
            return Err(-8);
        }
    }
    if honor_cancel && crate::task::current_task_canceled() {
        return Err(-9);
    }

    // Fast path: consume a cached READY edge without parking.
    let mut cur = atomic.load(Ordering::Acquire);
    if slot_gen(cur) == gen && slot_tag(cur) == TAG_READY {
        let _ = atomic.compare_exchange(
            cur,
            slot_pack(gen, TAG_EMPTY, 0),
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        return Ok(());
    }

    let me = crate::park::current();
    let wid = r.waiters.insert(me.clone());
    let desired = slot_pack(gen, TAG_WAITING, wid);

    // Atomically move EMPTY -> WAITING.
    let armed = loop {
        cur = atomic.load(Ordering::Acquire);
        if slot_gen(cur) != gen {
            let _ = r.waiters.take(wid);
            return Err(-crate::platform::INVALID_ARGUMENT);
        }
        if slot_tag(cur) == TAG_READY {
            let _ = atomic.compare_exchange(
                cur,
                slot_pack(gen, TAG_EMPTY, 0),
                Ordering::AcqRel,
                Ordering::Acquire,
            );
            let _ = r.waiters.take(wid);
            return Ok(());
        }
        if slot_tag(cur) == TAG_WAITING {
            // Multiple waiters on same fd direction: fall back to short cooperative yield.
            let _ = r.waiters.take(wid);
            crate::sched::yield_now();
            return Ok(());
        }
        match atomic.compare_exchange_weak(cur, desired, Ordering::SeqCst, Ordering::Acquire) {
            Ok(_) => break true,
            Err(_) => continue,
        }
    };
    debug_assert!(armed);

    let _waiter_guard = WaiterGuard::enter();
    // Ensure a sleeping poller wakes up? Not needed since `fd` is already registered in epoll/kqueue!
    // Park loop until woken by edge, deadline, close, or cancel.
    let outcome = loop {
        let after = atomic.load(Ordering::SeqCst);
        if slot_gen(after) != gen {
            break Err(-crate::platform::INVALID_ARGUMENT);
        }
        if slot_tag(after) == TAG_READY {
            let _ = atomic.compare_exchange(
                after,
                slot_pack(gen, TAG_EMPTY, 0),
                Ordering::AcqRel,
                Ordering::Acquire,
            );
            break Ok(());
        }
        if slot_tag(after) != TAG_WAITING || slot_waker(after) != (wid & WAKER_MASK) {
            break Ok(());
        }
        if honor_cancel && crate::task::current_task_canceled() {
            break Err(-9);
        }
        match deadline_ns {
            Some(dl) => {
                let rem = dl - crate::platform::cinch_clock_monotonic_ns();
                if rem <= 0 {
                    break Err(-8);
                }
                let _ = Instant::now();
                crate::park::park_timeout_for("io_wait", Duration::from_nanos(rem as u64));
            }
            None => crate::park::park_for("io_wait"),
        }
    };

    // Clean up our waiter slot only if we win the transition out of WAITING
    // (if `on_edge` or `notify_fd_closed` already transitioned `atomic`, it
    // already consumed `wid` from `r.waiters`).
    let mut cur = atomic.load(Ordering::Acquire);
    while slot_gen(cur) == gen
        && slot_tag(cur) == TAG_WAITING
        && slot_waker(cur) == (wid & WAKER_MASK)
    {
        match atomic.compare_exchange_weak(
            cur,
            slot_pack(gen, TAG_EMPTY, 0),
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => {
                let _ = r.waiters.take(wid);
                break;
            }
            Err(actual) => cur = actual,
        }
    }
    outcome
}
