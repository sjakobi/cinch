//! The fiber backend: tasks as stackful fibers over a few worker threads.
//! The model, the state machine and the rules this file follows are the
//! module docs of [`crate::sched`].

use std::cell::{Cell, UnsafeCell};
use std::collections::{BTreeMap, VecDeque};
use std::ptr::{null, null_mut};
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release, SeqCst};
use std::sync::atomic::{fence, AtomicBool, AtomicPtr, AtomicU32, AtomicU64, AtomicU8, AtomicUsize};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use super::Stats;
use crate::otel::flight;
use crate::stack::{self, Zone};
use crate::task::TaskState;

#[path = "queue.rs"]
mod queue;
#[path = "switch.rs"]
pub(crate) mod switch;

use queue::{LocalQueue, LOCAL_CAP};

pub(super) const FIBERS: bool = true;

/// Maximum number of concurrent scheduler worker/helper slots in the
/// work-stealing table (matches `par::MAX_PARTICIPANTS`).
const MAX_SLOTS: usize = 256;

/// How often (in local pops) a worker checks the global injection/overflow
/// queue first so externally injected or overflowed fibers never starve
/// (Tokio/Go fairness cadence).
const GLOBAL_CHECK_INTERVAL: u32 = 61;

// The states of a fiber (module docs of `crate::sched`).
const RUNNABLE: u8 = 0;
const RUNNING: u8 = 1;
const PARKING: u8 = 2;
const PARKED: u8 = 3;
const DONE: u8 = 4;

/// The stack reserved for each fiber.
const STACK_BYTES: usize = crate::task::TASK_STACK_BYTES;

/// The stack of a worker thread. It runs the scheduler loop and nothing
/// else: every task frame is on a fiber's stack.
const WORKER_STACK_BYTES: usize = 2 * stack::MIN_STACK_BYTES;

/// Finished fibers' stacks kept mapped for the next fibers, beyond the
/// one each scheduler thread keeps for itself. A stack past the cap is
/// unmapped, so a burst of suspended fibers does not pin its high-water
/// mark of stacks for the rest of the run.
const STACK_CACHE: usize = 64;

/// The state that the runtime keeps per OS thread but that belongs to
/// whatever context the thread is running (the thread-local audit in the
/// module docs of `crate::sched`). A fiber's copy is installed when the
/// fiber is switched in and taken back when it is switched out.
pub(crate) struct Locals {
    task: Option<Arc<TaskState>>,
    arena: *mut crate::arena::Arena,
    alloc: crate::allocator::AllocState,
    escape_depth: usize,
    eval: crate::eval::State,
    effects: crate::effects::EffectState,
    trace: crate::effects::TraceState,
    runtime: crate::waker::ActiveRuntime,
}

impl Locals {
    /// The state of a context that runs `task`'s body and has entered
    /// nothing yet.
    pub(crate) fn of(task: Option<Arc<TaskState>>) -> Locals {
        Locals {
            task,
            arena: std::ptr::null_mut(),
            alloc: crate::allocator::AllocState::IDLE,
            escape_depth: 0,
            eval: crate::eval::State::IDLE,
            effects: crate::effects::EffectState::IDLE,
            trace: crate::effects::TraceState::default(),
            runtime: crate::waker::ActiveRuntime::DEFAULT,
        }
    }

    /// The state of a context inheriting `runtime` (e.g. a newly spawned fiber).
    pub(crate) fn of_with_runtime(
        task: Option<Arc<TaskState>>,
        runtime: crate::waker::ActiveRuntime,
    ) -> Locals {
        Locals {
            task,
            arena: std::ptr::null_mut(),
            alloc: crate::allocator::AllocState::IDLE,
            escape_depth: 0,
            eval: crate::eval::State::IDLE,
            effects: crate::effects::EffectState::IDLE,
            trace: crate::effects::TraceState::default(),
            runtime,
        }
    }

    /// Make this the calling thread's state and answer the state it
    /// replaces.
    pub(crate) fn install(self) -> Locals {
        Locals {
            task: crate::task::swap_current(self.task),
            arena: crate::arena::replace_current(self.arena),
            alloc: crate::allocator::current_alloc_swap(self.alloc),
            escape_depth: crate::escape::swap_escape_depth(self.escape_depth),
            eval: crate::eval::swap_state(self.eval),
            effects: crate::effects::swap_state(self.effects),
            trace: crate::effects::swap_trace(self.trace),
            runtime: crate::waker::swap_active(self.runtime),
        }
    }
}

/// One fiber: a task body, the stack it runs on and its place in the
/// state machine.
///
/// `state` and `token` are shared by every thread that parks, unparks or
/// schedules the fiber. The other fields have one owner at a time and
/// need no synchronization of their own: whoever made the fiber until it
/// is queued, then the scheduler thread that took it from the queue
/// (while the state is `RUNNABLE` in its hands, or `RUNNING`, `PARKING`
/// or `DONE` after the switch back), and the fiber's own code while it
/// runs. Storing `PARKED` gives the ownership up: any thread may queue
/// the fiber from then on.
pub(crate) struct Fiber {
    // Readable even by a remote waker while the saved locals are inaccessible.
    span: usize,
    // Native clock ticks with YIELD_BIT. Converted at snapshot or trigger check.
    ready_stamp: AtomicU64,
    state: AtomicU8,
    token: AtomicBool,
    /// How many blocking regions the fiber's code is inside.
    blocking: AtomicU32,
    /// The saved context while the fiber is switched out.
    sp: UnsafeCell<usize>,
    /// The lowest address of the fiber's stack, 0 before its first run
    /// and after its last.
    stack: UnsafeCell<usize>,
    /// The stack's guard band, which the fault handler reads through the
    /// thread's key while the fiber runs.
    zone: UnsafeCell<Zone>,
    body: UnsafeCell<Option<Box<dyn FnOnce() + Send>>>,
    locals: UnsafeCell<Locals>,
}

// A cooperative yield is runnable as soon as its registers are saved.
// Record one interval from that transition to dispatch. The ordinary park
// path still needs separate wake, handoff and resumed-body timestamps.
const YIELD_BIT: u64 = 1 << 63;

impl Fiber {
    #[inline]
    fn became_ready(&self, cause: &'static str, timer: Option<Instant>, journal: Option<&flight::Scheduler>) {
        if flight::enabled() {
            let at = if self.ready_stamp.load(Relaxed) == YIELD_BIT {
                // A remote wake can win PARKED -> RUNNABLE even for a
                // yielding task. Record on the winning thread in either case.
                let at = match journal {
                    Some(local) => local.yielded(self.span),
                    None => flight::ready(self.span, "yield_ready", None),
                };
                at | YIELD_BIT
            } else {
                flight::ready(self.span, cause, timer)
            };
            self.ready_stamp.store(at, Relaxed);
        } else {
            crate::otel::ready(self.span, cause);
        }
    }
}

// SAFETY: the non-atomic fields have one owner at a time (see the type's
// docs), and the raw arena pointer in `locals` is only ever dereferenced
// by the context that entered the arena.
unsafe impl Send for Fiber {}
unsafe impl Sync for Fiber {}

/// A thread that runs fibers while it waits (the program's thread): its
/// wake token, the condition variable it sleeps on when nothing is
/// runnable, and how many blocking regions its own code is inside.
pub(crate) struct Helper {
    token: AtomicBool,
    wake: Condvar,
    blocking: AtomicU32,
}

/// Per-scheduler-thread work-stealing slot: a 1-slot `runnext` fast path plus
/// a 256-slot bounded lock-free ring buffer. Allocated lazily once and kept
/// `'static` so thieves can scan active slots without locking or hazard-pointer
/// reclamation.
struct WorkerSlot {
    active: AtomicBool,
    /// Stealable single-fiber fast slot (stored as `Arc::into_raw`).
    runnext: AtomicPtr<Fiber>,
    queue: LocalQueue<Arc<Fiber>>,
}

impl WorkerSlot {
    fn new() -> Self {
        Self {
            active: AtomicBool::new(true),
            runnext: AtomicPtr::new(null_mut()),
            queue: LocalQueue::new(),
        }
    }

    #[inline]
    fn try_put_runnext(&self, fiber: Arc<Fiber>) -> Result<(), Arc<Fiber>> {
        if !self.runnext.load(Relaxed).is_null() {
            return Err(fiber);
        }
        let raw = Arc::into_raw(fiber) as *mut Fiber;
        if self
            .runnext
            .compare_exchange(null_mut(), raw, AcqRel, Relaxed)
            .is_ok()
        {
            Ok(())
        } else {
            // SAFETY: CAS failed so we still own the refcount from `into_raw`.
            Err(unsafe { Arc::from_raw(raw) })
        }
    }

    #[inline]
    fn take_runnext(&self) -> Option<Arc<Fiber>> {
        if self.runnext.load(Relaxed).is_null() {
            return None;
        }
        let raw = self.runnext.swap(null_mut(), AcqRel);
        if raw.is_null() {
            None
        } else {
            // SAFETY: We exclusively took ownership of the `Arc::into_raw` pointer.
            Some(unsafe { Arc::from_raw(raw) })
        }
    }

    #[inline]
    fn pop_local(&self) -> Option<Arc<Fiber>> {
        self.take_runnext().or_else(|| self.queue.pop())
    }

    #[inline]
    fn steal_into(&self, dst: &WorkerSlot) -> Option<Arc<Fiber>> {
        self.queue
            .steal_into(&dst.queue)
            .or_else(|| self.take_runnext())
    }

    #[inline]
    fn steal_one(&self) -> Option<Arc<Fiber>> {
        self.queue.steal_one().or_else(|| self.take_runnext())
    }
}

static SLOTS: [AtomicPtr<WorkerSlot>; MAX_SLOTS] = [const { AtomicPtr::new(null_mut()) }; MAX_SLOTS];
static SLOT_COUNT: AtomicUsize = AtomicUsize::new(0);

fn acquire_slot() -> Option<(usize, &'static WorkerSlot)> {
    let count = SLOT_COUNT.load(Acquire).min(MAX_SLOTS);
    for idx in 0..count {
        let ptr = SLOTS[idx].load(Acquire);
        if !ptr.is_null() {
            let slot = unsafe { &*ptr };
            if slot
                .active
                .compare_exchange(false, true, AcqRel, Acquire)
                .is_ok()
            {
                return Some((idx, slot));
            }
        }
    }
    let idx = SLOT_COUNT.fetch_add(1, AcqRel);
    if idx >= MAX_SLOTS {
        return None;
    }
    let slot: &'static WorkerSlot = Box::leak(Box::new(WorkerSlot::new()));
    SLOTS[idx].store(slot as *const WorkerSlot as *mut WorkerSlot, Release);
    Some((idx, slot))
}

fn release_slot(slot: &'static WorkerSlot) {
    // Drain any remaining local fibers to the global queue before marking inactive
    // so nothing can ever be orphaned on thread exit.
    let mut leftover = Vec::new();
    while let Some(f) = slot.pop_local() {
        leftover.push(f);
    }
    if !leftover.is_empty() {
        let mut shared = lock();
        for f in leftover {
            shared.run.push_back(f);
        }
        GLOBAL_QUEUED.store(shared.run.len(), Relaxed);
        shared.rouse();
    }
    slot.active.store(false, Release);
}

struct SlotGuard {
    slot: Option<&'static WorkerSlot>,
}

impl SlotGuard {
    fn enter() -> Self {
        let acquired = acquire_slot();
        if let Some((idx, slot)) = acquired {
            RUN.with(|run| {
                run.slot_idx.set(idx);
                run.slot.set(slot as *const WorkerSlot);
                run.rng.set((idx as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            });
            Self { slot: Some(slot) }
        } else {
            Self { slot: None }
        }
    }
}

impl Drop for SlotGuard {
    fn drop(&mut self) {
        if let Some(slot) = self.slot.take() {
            RUN.with(|run| {
                run.slot.set(null());
                run.slot_idx.set(usize::MAX);
            });
            release_slot(slot);
        }
    }
}

/// What this OS thread is doing for the scheduler.
struct Run {
    /// The thread's own context while it runs a fiber: where a fiber
    /// that suspends switches to.
    sched_sp: Cell<usize>,
    /// The fiber this thread is running, or null.
    fiber: Cell<*const Fiber>,
    /// This thread's helper record when it is a helping thread, or null.
    helper: Cell<*const Helper>,
    /// While a helping thread runs a fiber: when its own timed wait ends.
    deadline: Cell<Option<Instant>>,
    /// A finished fiber's stack this thread keeps for the next fiber it
    /// starts, or 0.
    spare: Cell<usize>,
    /// Index of this thread's [`WorkerSlot`] in [`SLOTS`], or `usize::MAX`.
    slot_idx: Cell<usize>,
    /// Pointer to this thread's `'static` [`WorkerSlot`], or null.
    slot: Cell<*const WorkerSlot>,
    /// Per-thread dispatch tick counter for periodic global-queue polling.
    tick: Cell<u32>,
    /// Per-thread xorshift64 PRNG state for randomized victim selection.
    rng: Cell<u64>,
}

thread_local! {
    static RUN: Run = const {
        Run {
            sched_sp: Cell::new(0),
            fiber: Cell::new(null()),
            helper: Cell::new(null()),
            deadline: Cell::new(None),
            spare: Cell::new(0),
            slot_idx: Cell::new(usize::MAX),
            slot: Cell::new(null()),
            tick: Cell::new(0),
            rng: Cell::new(0x243F_6A88_85A3_08D3),
        }
    };
}

#[inline]
fn next_rand() -> usize {
    RUN.with(|run| {
        let mut x = run.rng.get();
        if x == 0 {
            x = 0x243F_6A88_85A3_08D3;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        run.rng.set(x);
        x as usize
    })
}

/// One execution context that can be resumed (the three kinds of
/// [`crate::park`]).
#[derive(Clone)]
pub(crate) enum Context {
    /// A thread the scheduler does not own: it parks as a thread.
    Thread(std::thread::Thread),
    Helper(Arc<Helper>),
    Fiber(Arc<Fiber>),
}

impl Context {
    /// Resume the context, or leave it one token.
    pub(crate) fn unpark(&self) {
        match self {
            Context::Thread(thread) => thread.unpark(),
            Context::Helper(helper) => {
                // The sleeper checks the token under the lock before it
                // waits, so a notification under the lock cannot fall
                // between its check and its wait.
                if !helper.token.swap(true, SeqCst) {
                    if flight::enabled() {
                        flight::ready(0, "wake", None);
                    } else {
                        crate::otel::ready(0, "wake");
                    }
                    let _held = lock();
                    helper.wake.notify_one();
                    crate::sched::reactor::wake_poller_if_sleeping();
                }
            }
            Context::Fiber(fiber) => {
                fiber.token.store(true, SeqCst);
                if fiber.state.compare_exchange(PARKED, RUNNABLE, SeqCst, SeqCst).is_ok() {
                    fiber.became_ready("wake", None, None);
                    enqueue(Arc::clone(fiber), true);
                }
            }
        }
    }

    /// Whether both name the same context.
    pub(crate) fn is(&self, other: &Context) -> bool {
        match (self, other) {
            (Context::Thread(a), Context::Thread(b)) => a.id() == b.id(),
            (Context::Helper(a), Context::Helper(b)) => Arc::ptr_eq(a, b),
            (Context::Fiber(a), Context::Fiber(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// Everything the scheduler threads share, behind one lock.
struct Shared {
    /// The global injection/overflow run queue: fibers pushed from foreign
    /// threads, timers, or overflowed local rings, oldest first.
    run: VecDeque<Arc<Fiber>>,
    /// The timer queue: fibers in a timed park, by deadline. The second
    /// key component makes equal deadlines distinct.
    timers: BTreeMap<(Instant, u64), Arc<Fiber>>,
    timer_seq: u64,
    /// Worker threads alive.
    workers: usize,
    /// Worker threads not running a fiber: waiting on [`IDLE`], or
    /// started and not yet at their first look at the queue.
    idle: usize,
    /// How many threads are already on their way to the queue for a
    /// fiber that was queued: idle workers that were notified, workers
    /// that were started, helping threads that were woken. One queued
    /// fiber claims one of them, so a second fiber does not count on the
    /// same thread.
    roused: usize,
    /// Helping threads registered.
    helpers: usize,
    /// Helping threads asleep in a park with nothing to run, unclaimed.
    asleep: Vec<Arc<Helper>>,
    /// Scheduler contexts inside a blocking region.
    blocked: usize,
    /// Whether a thread the scheduler does not own has spawned a fiber.
    /// Such a thread cannot run fibers itself, so from then on one worker
    /// is allowed whatever the budget says.
    foreign: bool,
    /// Stacks of finished fibers, kept mapped (at most [`STACK_CACHE`]).
    stacks: Vec<usize>,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
    run: VecDeque::new(),
    timers: BTreeMap::new(),
    timer_seq: 0,
    workers: 0,
    idle: 0,
    roused: 0,
    helpers: 0,
    asleep: Vec::new(),
    blocked: 0,
    foreign: false,
    stacks: Vec::new(),
});

/// Where idle workers wait for work to arrive.
static IDLE: Condvar = Condvar::new();

/// Total runnable fibers across all local rings, `runnext` slots, and the
/// global queue, readable without the lock.
static QUEUED: AtomicUsize = AtomicUsize::new(0);

/// Number of fibers currently in `SHARED.run` (global injection/overflow queue).
static GLOBAL_QUEUED: AtomicUsize = AtomicUsize::new(0);

/// Number of scheduler threads (workers + helpers) currently asleep or in
/// their final pre-sleep scan. Part of the Dekker wakeup protocol with
/// [`enqueue`].
static SLEEPERS: AtomicUsize = AtomicUsize::new(0);

/// Advisory flag: `true` whenever `shared.workers < shared.allowed()`.
/// Initialized `true` so the first spawn always enters `lock()` to check budget.
static CAN_SPAWN_WORKER: AtomicBool = AtomicBool::new(true);

/// Lock-free timer hints for [`yield_now`]: `TIMER_COUNT == 0` avoids touching
/// `Instant::now()` or `SHARED` on normal yields; `NEXT_TIMER_NS` avoids
/// parking/locking until the earliest pending timer deadline arrives.
static TIMER_EPOCH: OnceLock<Instant> = OnceLock::new();
static TIMER_COUNT: AtomicUsize = AtomicUsize::new(0);
static NEXT_TIMER_NS: AtomicU64 = AtomicU64::new(u64::MAX);
static TIMERS_FIRED: AtomicBool = AtomicBool::new(false);

fn instant_to_ns(t: Instant) -> u64 {
    let epoch = *TIMER_EPOCH.get_or_init(Instant::now);
    t.saturating_duration_since(epoch)
        .as_nanos()
        .min(u64::MAX as u128 - 1) as u64
}

static SPAWNED: AtomicU64 = AtomicU64::new(0);
static SWITCHES: AtomicU64 = AtomicU64::new(0);
static THREADS: AtomicU64 = AtomicU64::new(0);
static MAPPED: AtomicUsize = AtomicUsize::new(0);
static STEALS: AtomicU64 = AtomicU64::new(0);

fn lock() -> MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|e| e.into_inner())
}

/// Queue a fiber whose state the caller just made `RUNNABLE`.
///
/// When called from a scheduler thread (worker or helping thread), pushes
/// lock-free into the thread's `runnext` slot (when `allow_runnext` is true)
/// or 256-slot [`LocalQueue`], touching [`SHARED`] only if the local ring
/// overflows or a worker is asleep / needs to be spawned.
fn enqueue(fiber: Arc<Fiber>, allow_runnext: bool) {
    let slot_ptr = RUN.with(|run| run.slot.get());
    if !slot_ptr.is_null() {
        let slot = unsafe { &*slot_ptr };
        QUEUED.fetch_add(1, Release);
        let overflowed = if allow_runnext {
            match slot.try_put_runnext(fiber) {
                Ok(()) => false,
                Err(f) => match slot.queue.try_push(f) {
                    Ok(()) => false,
                    Err(f) => {
                        let mut batch = Vec::new();
                        slot.queue.push_overflow(f, &mut batch);
                        if !batch.is_empty() {
                            let mut shared = lock();
                            for item in batch {
                                shared.run.push_back(item);
                            }
                            GLOBAL_QUEUED.store(shared.run.len(), Relaxed);
                            shared.rouse();
                        }
                        true
                    }
                },
            }
        } else {
            match slot.queue.try_push(fiber) {
                Ok(()) => false,
                Err(f) => {
                    let mut batch = Vec::new();
                    slot.queue.push_overflow(f, &mut batch);
                    if !batch.is_empty() {
                        let mut shared = lock();
                        for item in batch {
                            shared.run.push_back(item);
                        }
                        GLOBAL_QUEUED.store(shared.run.len(), Relaxed);
                        shared.rouse();
                    }
                    true
                }
            }
        };
        if !overflowed {
            // Dekker store-load fence with sleepers: we published the fiber
            // above (`Release`), now check whether any worker is sleeping or
            // we have budget to start one.
            fence(SeqCst);
            if SLEEPERS.load(SeqCst) > 0 || CAN_SPAWN_WORKER.load(SeqCst) {
                lock().rouse();
            }
        }
    } else {
        lock().push_global(fiber);
    }
}

/// Try to steal a fiber from any active peer slot into `dst` (or steal one
/// directly if `dst` is `None`).
fn steal_from_peers(my_idx: usize, dst: Option<&WorkerSlot>) -> Option<Arc<Fiber>> {
    let count = SLOT_COUNT.load(Acquire).min(MAX_SLOTS);
    if count == 0 {
        return None;
    }
    let start = next_rand() % count;
    for offset in 0..count {
        let idx = (start + offset) % count;
        if idx == my_idx {
            continue;
        }
        let ptr = SLOTS[idx].load(Acquire);
        if ptr.is_null() {
            continue;
        }
        let victim = unsafe { &*ptr };
        let stolen = match dst {
            Some(d) => victim.steal_into(d),
            None => victim.steal_one(),
        };
        if let Some(fiber) = stolen {
            QUEUED.fetch_sub(1, Relaxed);
            STEALS.fetch_add(1, Relaxed);
            flight::target(fiber.span, "steal", idx as u64);
            return Some(fiber);
        }
    }
    None
}

/// Lock-free fast path to find the next runnable fiber for a scheduler thread:
/// 1. Every [`GLOBAL_CHECK_INTERVAL`] (61) ticks, poll the global queue first
///    so externally injected or overflowed fibers never starve.
/// 2. Pop from this thread's `runnext` / 256-slot [`LocalQueue`].
/// 3. Steal half of a peer worker's [`LocalQueue`] (or its `runnext`).
/// 4. Pull a batch from the global queue (taking 1 mutex acquisition).
fn next_lockfree(my_idx: usize, slot: &WorkerSlot) -> Option<Arc<Fiber>> {
    let tick = RUN.with(|run| {
        let t = run.tick.get().wrapping_add(1);
        run.tick.set(t);
        t
    });

    if tick % GLOBAL_CHECK_INTERVAL == 0 && crate::sched::reactor::io_waiters() > 0 {
        crate::sched::reactor::poll_nonblocking();
    }

    if GLOBAL_QUEUED.load(Relaxed) > 0
        && (tick % GLOBAL_CHECK_INTERVAL == 0 || TIMERS_FIRED.swap(false, Acquire))
    {
        if let Some(f) = pop_global_batch(slot) {
            return Some(f);
        }
    }

    if let Some(f) = slot.pop_local() {
        QUEUED.fetch_sub(1, Relaxed);
        return Some(f);
    }

    if let Some(f) = steal_from_peers(my_idx, Some(slot)) {
        return Some(f);
    }

    if GLOBAL_QUEUED.load(Relaxed) > 0 {
        if let Some(f) = pop_global_batch(slot) {
            return Some(f);
        }
    }

    None
}

/// Pop one fiber from the global queue and batch-refill up to half of `slot`
/// in a single lock acquisition (amortizing global mutex contention).
fn pop_global_batch(slot: &WorkerSlot) -> Option<Arc<Fiber>> {
    let mut shared = lock();
    let first = shared.pop_global()?;
    let avail = shared.run.len();
    if avail > 0 {
        let workers = (shared.workers + shared.helpers).max(1);
        let target = (avail / workers).clamp(1, LOCAL_CAP / 2);
        for _ in 0..target {
            let Some(item) = shared.run.pop_front() else {
                break;
            };
            if let Err(item) = slot.queue.try_push(item) {
                shared.run.push_front(item);
                break;
            }
        }
        GLOBAL_QUEUED.store(shared.run.len(), Relaxed);
    }
    Some(first)
}

impl Shared {
    /// How many worker threads may exist: the budget less the helping
    /// threads, which are workers themselves, plus one for every context
    /// in a blocking region.
    fn allowed(&self) -> usize {
        let own = crate::par::budget().saturating_sub(self.helpers);
        own.max(usize::from(self.foreign)) + self.blocked
    }

    #[inline]
    fn refresh_can_spawn(&self) {
        CAN_SPAWN_WORKER.store(self.workers < self.allowed(), Release);
    }

    /// Queue a fiber onto the global queue (used by foreign threads, timers,
    /// and slot-less callers).
    fn push_global(&mut self, fiber: Arc<Fiber>) {
        self.run.push_back(fiber);
        GLOBAL_QUEUED.store(self.run.len(), Relaxed);
        QUEUED.fetch_add(1, Release);
        self.rouse();
    }

    fn pop_global(&mut self) -> Option<Arc<Fiber>> {
        let fiber = self.run.pop_front()?;
        GLOBAL_QUEUED.store(self.run.len(), Relaxed);
        QUEUED.fetch_sub(1, Relaxed);
        Some(fiber)
    }

    /// Get one more thread to look for work: a sleeper if there is one,
    /// else a new worker if the budget allows. With neither, the threads
    /// already running fibers reach the queues when their fiber suspends
    /// or ends.
    fn rouse(&mut self) {
        crate::sched::reactor::wake_poller_if_sleeping();
        if self.wake_sleeper() {
            return;
        }
        if self.workers < self.allowed() {
            // A worker that is starting is an idle one already claimed.
            self.workers += 1;
            self.idle += 1;
            self.roused += 1;
            self.refresh_can_spawn();
            start_worker();
        } else {
            self.refresh_can_spawn();
        }
    }

    /// Wake one sleeping scheduler thread that nothing has claimed yet,
    /// if there is one.
    fn wake_sleeper(&mut self) -> bool {
        if self.idle > self.roused {
            self.roused += 1;
            IDLE.notify_one();
            crate::sched::reactor::wake_poller_if_sleeping();
            true
        } else if let Some(helper) = self.asleep.pop() {
            self.roused += 1;
            helper.wake.notify_one();
            crate::sched::reactor::wake_poller_if_sleeping();
            true
        } else {
            false
        }
    }

    /// A worker has reached the queue, from its start or from a wait:
    /// it is no longer idle, and the claim that brought it is spent. A
    /// worker that woke for a timer spends a claim meant for another,
    /// which that one then finds already spent: the count never stays
    /// above the threads still on their way.
    fn arrive(&mut self) {
        self.idle -= 1;
        self.roused = self.roused.saturating_sub(1);
    }

    /// Whether a queued fiber has no thread on its way to it.
    fn unclaimed(&self) -> bool {
        QUEUED.load(Relaxed) > self.roused
    }

    fn refresh_timer_hint(&self) {
        let next = self
            .timers
            .first_key_value()
            .map(|(k, _)| instant_to_ns(k.0))
            .unwrap_or(u64::MAX);
        NEXT_TIMER_NS.store(next, Release);
        TIMER_COUNT.store(self.timers.len(), Release);
    }

    /// Resume every fiber whose timed park ended at or before `now`.
    fn fire(&mut self, now: Instant) -> bool {
        let mut fired = false;
        while self.timers.first_key_value().is_some_and(|(key, _)| key.0 <= now) {
            let Some(((deadline, _), fiber)) = self.timers.pop_first() else {
                break;
            };
            fired = true;
            fiber.token.store(true, SeqCst);
            if fiber.state.compare_exchange(PARKED, RUNNABLE, SeqCst, SeqCst).is_ok() {
                fiber.became_ready("timer", Some(deadline), None);
                self.push_global(fiber);
            }
        }
        if fired {
            self.refresh_timer_hint();
            TIMERS_FIRED.store(true, Release);
        }
        fired
    }

    /// Fire the due timers and answer the next global fiber to run, or how
    /// long a thread with nothing to run may sleep before a timer needs it.
    fn next(&mut self) -> Result<Arc<Fiber>, Option<Duration>> {
        let mut sleep = None;
        if !self.timers.is_empty() {
            let now = Instant::now();
            self.fire(now);
            sleep = self.timers.first_key_value().map(|(key, _)| key.0.saturating_duration_since(now));
        }
        self.pop_global().ok_or(sleep)
    }
}

/// Start one worker thread. The caller counted it already, as a worker
/// and as an idle one that has been roused.
#[cold]
#[inline(never)]
fn start_worker() {
    crate::small::disable_fast_sole();
    THREADS.fetch_add(1, Relaxed);
    std::thread::Builder::new()
        .name("cinch-sched".into())
        .stack_size(WORKER_STACK_BYTES)
        .spawn(|| stack::guarded(worker))
        .unwrap_or_else(|e| stack::spawn_refused(&e));
}

/// A worker thread's life: run local/stolen/global fibers without locking on
/// the hot path, sleep when nothing is runnable, and leave when it is idle
/// and the budget no longer has room for it.
fn worker() {
    let _slot_guard = SlotGuard::enter();
    let (my_idx, my_slot) = RUN.with(|run| (run.slot_idx.get(), run.slot.get()));
    let mut journal = flight::Scheduler::default();
    {
        let mut shared = lock();
        shared.arrive();
    }
    loop {
        if !my_slot.is_null() {
            let slot = unsafe { &*my_slot };
            if let Some(fiber) = next_lockfree(my_idx, slot) {
                run(fiber, &mut journal, my_idx);
                continue;
            }
        }

        // Slow path: check timers, global queue, and do one final steal scan
        // under the Dekker `SLEEPERS` protocol before sleeping.
        let mut shared = lock();
        match shared.next() {
            Ok(fiber) => {
                drop(shared);
                run(fiber, &mut journal, my_idx);
            }
            Err(sleep) => {
                if shared.workers > shared.allowed()
                    && !(crate::sched::reactor::io_waiters() > 0
                        && !crate::sched::reactor::is_poller_claimed())
                {
                    shared.workers -= 1;
                    shared.refresh_can_spawn();
                    drop(shared);
                    release_spare();
                    return;
                }
                SLEEPERS.fetch_add(1, SeqCst);
                fence(SeqCst);
                // Final scan after advertising in `SLEEPERS`: catches any
                // lock-free local push that raced with us going to sleep.
                let stolen = if !my_slot.is_null() {
                    let slot = unsafe { &*my_slot };
                    slot.pop_local()
                        .inspect(|_| {
                            QUEUED.fetch_sub(1, Relaxed);
                        })
                        .or_else(|| steal_from_peers(my_idx, Some(slot)))
                } else {
                    steal_from_peers(usize::MAX, None)
                };
                if let Some(fiber) = stolen {
                    SLEEPERS.fetch_sub(1, SeqCst);
                    drop(shared);
                    run(fiber, &mut journal, my_idx);
                    continue;
                }
                flight::event("idle", my_idx as u64);
                if crate::sched::reactor::io_waiters() > 0
                    && crate::sched::reactor::try_claim_poller()
                {
                    let _poller_guard = crate::sched::reactor::PollerGuard;
                    crate::sched::reactor::arm_poller_sleep();
                    drop(shared);
                    fence(SeqCst);
                    if QUEUED.load(SeqCst) == 0 && crate::sched::reactor::io_waiters() > 0 {
                        crate::sched::reactor::poll_blocking(sleep);
                    }
                    drop(_poller_guard);
                    SLEEPERS.fetch_sub(1, SeqCst);
                    flight::event("active", my_idx as u64);
                } else {
                    shared.idle += 1;
                    shared = match sleep {
                        Some(timeout) => IDLE.wait_timeout(shared, timeout).unwrap_or_else(|e| e.into_inner()).0,
                        None => IDLE.wait(shared).unwrap_or_else(|e| e.into_inner()),
                    };
                    flight::event("active", my_idx as u64);
                    shared.arrive();
                    SLEEPERS.fetch_sub(1, SeqCst);
                    drop(shared);
                }
            }
        }
    }
}

/// Switch into `fiber` on the calling thread and, once it switches back,
/// finish the transition it asked for. The caller took `fiber` from a
/// queue, so it is the only thread that holds it.
fn run(fiber: Arc<Fiber>, journal: &mut flight::Scheduler, slot: usize) {
    if flight::enabled() {
        let at = fiber.ready_stamp.load(Relaxed);
        fiber.ready_stamp.store(0, Relaxed);
        journal.dispatch(fiber.span, at & !YIELD_BIT, at & YIELD_BIT != 0, slot);
    }
    unsafe {
        if *fiber.stack.get() == 0 {
            let base = obtain_stack();
            *fiber.stack.get() = base;
            *fiber.zone.get() = Zone { lo: base, hi: base + stack::GUARD_BYTES };
            *fiber.sp.get() = switch::prepare(base + STACK_BYTES, fiber_main, Arc::as_ptr(&fiber) as usize);
        }
    }
    fiber.state.store(RUNNING, SeqCst);
    // The thread's own state waits in this frame while the fiber's is
    // installed. This frame never moves to another thread (a fiber
    // switches back to the context of the thread it is running on), so
    // the thread-local reads on both sides of the switch are the same
    // thread's.
    let own = unsafe { std::ptr::replace(fiber.locals.get(), Locals::of(None)) }.install();
    let own_zone = unsafe { stack::swap_zone(fiber.zone.get()) };
    RUN.with(|run| {
        run.fiber.set(Arc::as_ptr(&fiber));
        unsafe { switch::switch(run.sched_sp.as_ptr(), *fiber.sp.get()) };
        run.fiber.set(null());
    });
    unsafe {
        stack::swap_zone(own_zone);
        *fiber.locals.get() = own.install();
    }
    SWITCHES.fetch_add(1, Relaxed);
    match fiber.state.load(SeqCst) {
        PARKING => {
            // The fiber's registers are saved and this thread is off its
            // stack: from this store on, any thread may resume it.
            fiber.state.store(PARKED, SeqCst);
            // An unpark that found the fiber still `PARKING` left its
            // token and nothing else. Either that unpark's exchange or
            // this one queues the fiber, never both.
            // Pass `allow_runnext = false` so a yielding fiber goes to the
            // back of the local ring behind other waiting fibers.
            if fiber.token.load(SeqCst)
                && fiber.state.compare_exchange(PARKED, RUNNABLE, SeqCst, SeqCst).is_ok()
            {
                fiber.became_ready("handoff", None, Some(journal));
                enqueue(fiber, false);
            }
        }
        DONE => {
            let base = unsafe {
                *fiber.locals.get() = Locals::of(None);
                *fiber.zone.get() = NO_ZONE;
                std::mem::replace(&mut *fiber.stack.get(), 0)
            };
            recycle_stack(base);
        }
        _ => crate::abi::panic_exit(b"compiler bug: a fiber switched out in a state it cannot leave from"),
    }
}

/// The first frame of every fiber.
extern "C" fn fiber_main(fiber: usize) -> ! {
    let fiber = unsafe { &*(fiber as *const Fiber) };
    if let Some(body) = unsafe { (*fiber.body.get()).take() } {
        body();
    }
    fiber.state.store(DONE, SeqCst);
    suspend(fiber);
    crate::abi::panic_exit(b"compiler bug: a finished fiber was resumed")
}

/// Leave `fiber`, the fiber the calling thread is running, for the
/// thread's scheduler context. Returns when a scheduler thread resumes
/// the fiber, which may be a different thread: the caller reads nothing
/// thread-local it found before the call.
#[inline(never)]
fn suspend(fiber: &Fiber) {
    let scheduler = RUN.with(|run| run.sched_sp.get());
    unsafe { switch::switch(fiber.sp.get(), scheduler) };
}

/// Park `fiber`, the running fiber, with its state already `RUNNING`:
/// record the intent, leave, and consume the token on the way back in.
fn park_fiber(fiber: &Fiber) {
    fiber.state.store(PARKING, SeqCst);
    suspend(fiber);
    fiber.token.store(false, SeqCst);
}

/// The zone of a fiber that has no stack: no address is in it.
pub(crate) const NO_ZONE: Zone = Zone { lo: 0, hi: 0 };

/// Reserve a fiber's stack: address space only, committed as it is
/// touched, whose low [`stack::GUARD_BYTES`] stay inaccessible (the
/// fiber's fault zone). Answers the mapping's lowest address, or `None`
/// when the system has no address space or mapping left for it.
fn map_stack() -> Option<usize> {
    let (base, _) = crate::sys::mmap_reserve(STACK_BYTES);
    if base < 0 {
        return None;
    }
    let usable = base + stack::GUARD_BYTES as i64;
    let access = stack::PROT_READ | stack::PROT_WRITE;
    if crate::sys::mprotect(usable, STACK_BYTES - stack::GUARD_BYTES, access).0 != 0 {
        crate::sys::munmap(base, STACK_BYTES);
        return None;
    }
    MAPPED.fetch_add(1, Relaxed);
    Some(base as usize)
}

fn unmap_stack(base: usize) {
    crate::sys::munmap(base as i64, STACK_BYTES);
    MAPPED.fetch_sub(1, Relaxed);
}

/// A stack for a fiber's first run: this thread's spare one, a cached
/// one, or a new mapping. A refused mapping is the stack `Exhausted`
/// exit.
pub(crate) fn obtain_stack() -> usize {
    let spare = RUN.with(|run| run.spare.replace(0));
    if spare != 0 {
        return spare;
    }
    if let Some(base) = lock().stacks.pop() {
        return base;
    }
    map_stack().unwrap_or_else(|| crate::abi::exhausted(crate::abi::Resource::Stack))
}

/// Keep a finished fiber's stack for the next one: on this thread if it
/// has none, else in the shared cache, else not at all.
pub(crate) fn recycle_stack(base: usize) {
    let held = RUN.with(|run| {
        if run.spare.get() == 0 {
            run.spare.set(base);
            true
        } else {
            false
        }
    });
    if !held {
        cache_stack(base);
    }
}

fn cache_stack(base: usize) {
    let mut shared = lock();
    if shared.stacks.len() < STACK_CACHE {
        shared.stacks.push(base);
        return;
    }
    drop(shared);
    unmap_stack(base);
}

/// Hand this thread's spare stack on before the thread stops running
/// fibers.
fn release_spare() {
    let spare = RUN.with(|run| run.spare.replace(0));
    if spare != 0 {
        cache_stack(spare);
    }
}

/// The calling context.
#[inline(never)]
pub(crate) fn current() -> Context {
    let (fiber, helper) = RUN.with(|run| (run.fiber.get(), run.helper.get()));
    if !fiber.is_null() {
        Context::Fiber(unsafe { share(fiber) })
    } else if !helper.is_null() {
        Context::Helper(unsafe { share(helper) })
    } else {
        Context::Thread(std::thread::current())
    }
}

/// Another reference to the record `this` points at.
///
/// # Safety
///
/// `this` came from `Arc::as_ptr` of a reference that is still held.
unsafe fn share<T>(this: *const T) -> Arc<T> {
    unsafe {
        Arc::increment_strong_count(this);
        Arc::from_raw(this)
    }
}

/// Suspend the calling context until its token arrives.
#[inline(never)]
pub(crate) fn park() {
    let (fiber, helper) = RUN.with(|run| (run.fiber.get(), run.helper.get()));
    if !fiber.is_null() {
        let fiber = unsafe { &*fiber };
        if !fiber.token.swap(false, SeqCst) {
            park_fiber(fiber);
        }
    } else if !helper.is_null() {
        help(helper, None);
    } else {
        std::thread::park();
    }
}

/// Suspend the calling context until its token arrives or `timeout` has
/// passed.
#[inline(never)]
pub(crate) fn park_timeout(timeout: Duration) {
    let (fiber, helper) = RUN.with(|run| (run.fiber.get(), run.helper.get()));
    // A deadline past the clock's range never arrives.
    let deadline = Instant::now().checked_add(timeout);
    if !fiber.is_null() {
        let this = unsafe { &*fiber };
        if this.token.swap(false, SeqCst) {
            return;
        }
        let timer = deadline.map(|at| {
            crate::otel::deadline(at);
            add_timer(at, unsafe { share(fiber) })
        });
        park_fiber(this);
        if let Some(key) = timer {
            let mut shared = lock();
            if shared.timers.remove(&key).is_some() {
                shared.refresh_timer_hint();
            }
        }
    } else if !helper.is_null() {
        if let Some(at) = deadline { crate::otel::deadline(at); }
        help(helper, deadline);
    } else {
        std::thread::park_timeout(timeout);
    }
}

/// Queue `fiber` to be resumed at `at`, and answer the timer's key.
fn add_timer(at: Instant, fiber: Arc<Fiber>) -> (Instant, u64) {
    let mut shared = lock();
    shared.timer_seq += 1;
    let key = (at, shared.timer_seq);
    shared.timers.insert(key, fiber);
    shared.refresh_timer_hint();
    // A sleeper waits no longer than the earliest timer it saw. This one
    // is earlier: one sleeper reads the queue again.
    if shared.timers.first_key_value().is_some_and(|(first, _)| *first == key) {
        shared.wake_sleeper();
    }
    key
}

// A helper observes its own deadline while servicing other tasks. It
// never enters the shared timer queue, so capture the winning check here.
fn helper_ready(this: &Helper, deadline: Option<Instant>) -> bool {
    if this.token.swap(false, SeqCst) {
        return true;
    }
    if deadline.is_some_and(|at| Instant::now() >= at) {
        if flight::enabled() {
            flight::ready(0, "timer", deadline);
        } else {
            crate::otel::ready(0, "timer");
        }
        return true;
    }
    false
}

#[inline]
fn helper_peek_ready(this: &Helper, deadline: Option<Instant>) -> bool {
    this.token.load(SeqCst) || deadline.is_some_and(|at| Instant::now() >= at)
}

/// A helping thread's park: run fibers until the thread's own token
/// arrives or `deadline` passes, and sleep while there is none to run.
fn help(helper: *const Helper, deadline: Option<Instant>) {
    let this = unsafe { &*helper };
    let mut journal = flight::Scheduler::default();
    let (my_idx, my_slot) = RUN.with(|run| (run.slot_idx.get(), run.slot.get()));
    loop {
        if helper_ready(this, deadline) {
            if QUEUED.load(Relaxed) > 0 {
                let mut shared = lock();
                if shared.unclaimed() {
                    shared.rouse();
                }
            }
            return;
        }

        // Fast lock-free path: local runnext/ring -> steal -> global batch.
        if !my_slot.is_null() {
            let slot = unsafe { &*my_slot };
            if let Some(fiber) = next_lockfree(my_idx, slot) {
                RUN.with(|run| run.deadline.set(deadline));
                run(fiber, &mut journal, my_idx);
                RUN.with(|run| run.deadline.set(None));
                continue;
            }
        }

        let mut shared = lock();
        let fiber = loop {
            if helper_ready(this, deadline) {
                // A queued fiber may have woken this thread for itself:
                // the thread is leaving, so another one is asked to look.
                if shared.unclaimed() {
                    shared.rouse();
                }
                return;
            }
            match shared.next() {
                Ok(fiber) => break fiber,
                Err(sleep) => {
                    SLEEPERS.fetch_add(1, SeqCst);
                    fence(SeqCst);
                    let stolen = if !my_slot.is_null() {
                        let slot = unsafe { &*my_slot };
                        slot.pop_local()
                            .inspect(|_| {
                                QUEUED.fetch_sub(1, Relaxed);
                            })
                            .or_else(|| steal_from_peers(my_idx, Some(slot)))
                    } else {
                        steal_from_peers(usize::MAX, None)
                    };
                    if let Some(fiber) = stolen {
                        SLEEPERS.fetch_sub(1, SeqCst);
                        break fiber;
                    }
                    let own = deadline.map(|at| at.saturating_duration_since(Instant::now()));
                    let timeout = match (sleep, own) {
                        (Some(a), Some(b)) => Some(a.min(b)),
                        (a, b) => a.or(b),
                    };
                    flight::event("idle", my_idx as u64);
                    if crate::sched::reactor::io_waiters() > 0
                        && crate::sched::reactor::try_claim_poller()
                    {
                        let _poller_guard = crate::sched::reactor::PollerGuard;
                        crate::sched::reactor::arm_poller_sleep();
                        drop(shared);
                        fence(SeqCst);
                        if !helper_peek_ready(this, deadline)
                            && QUEUED.load(SeqCst) == 0
                            && crate::sched::reactor::io_waiters() > 0
                        {
                            crate::sched::reactor::poll_blocking(timeout);
                        }
                        drop(_poller_guard);
                        shared = lock();
                        flight::event("active", my_idx as u64);
                        SLEEPERS.fetch_sub(1, SeqCst);
                    } else {
                        let me = unsafe { share(helper) };
                        shared.asleep.push(Arc::clone(&me));
                        shared = match timeout {
                            Some(t) => this.wake.wait_timeout(shared, t).unwrap_or_else(|e| e.into_inner()).0,
                            None => this.wake.wait(shared).unwrap_or_else(|e| e.into_inner()),
                        };
                        flight::event("active", my_idx as u64);
                        SLEEPERS.fetch_sub(1, SeqCst);
                        // Still listed: the thread woke for its own token or
                        // a deadline. Taken off the list: a queued fiber
                        // claimed it, and the claim is spent now.
                        let listed = shared.asleep.len();
                        shared.asleep.retain(|other| !Arc::ptr_eq(other, &me));
                        if shared.asleep.len() == listed {
                            shared.roused = shared.roused.saturating_sub(1);
                        }
                    }
                }
            }
        };
        drop(shared);
        RUN.with(|run| run.deadline.set(deadline));
        run(fiber, &mut journal, my_idx);
        RUN.with(|run| run.deadline.set(None));
    }
}

/// Give the processor to another runnable fiber, if one waits or the
/// thread underneath wants its own context back. A helping thread that
/// is not in a fiber runs one queued fiber instead.
#[inline(never)]
pub(crate) fn yield_now() {
    if TIMER_COUNT.load(Acquire) > 0
        && instant_to_ns(Instant::now()) >= NEXT_TIMER_NS.load(Acquire)
    {
        let now = Instant::now();
        let mut shared = lock();
        shared.fire(now);
    }
    let (fiber, helper, deadline, my_idx, my_slot) = RUN.with(|run| {
        (
            run.fiber.get(),
            run.helper.get(),
            run.deadline.get(),
            run.slot_idx.get(),
            run.slot.get(),
        )
    });
    if fiber.is_null() {
        if !helper.is_null() && QUEUED.load(Relaxed) != 0 {
            let next = if !my_slot.is_null() {
                next_lockfree(my_idx, unsafe { &*my_slot }).or_else(|| lock().next().ok())
            } else {
                lock().next().ok()
            };
            if let Some(next) = next {
                flight::event("yield", 0);
                // The fiber gives the thread back at its next yield.
                RUN.with(|run| run.deadline.set(Some(Instant::now())));
                run(next, &mut flight::Scheduler::default(), my_idx);
                RUN.with(|run| run.deadline.set(None));
                flight::event("resume", 0);
            }
        }
        return;
    }
    let host_waits = !helper.is_null()
        && (unsafe { (*helper).token.load(SeqCst) } || deadline.is_some_and(|at| Instant::now() >= at));
    if QUEUED.load(Relaxed) == 0 && !host_waits {
        return;
    }
    // A yield is a park whose wake has already happened: the scheduler
    // finds the token and queues the fiber behind the ones waiting.
    let fiber = unsafe { &*fiber };
    if flight::enabled() {
        fiber.ready_stamp.store(YIELD_BIT, Relaxed);
    }
    fiber.token.store(true, SeqCst);
    park_fiber(fiber);
}

/// Run `body` as a fiber with `task` as its running task.
pub(crate) fn spawn(task: Arc<TaskState>, body: Box<dyn FnOnce() + Send>) {
    crate::waker::cinch_runtime_activate();
    let parent_rt = crate::waker::current_active();
    let inherited_rt = crate::waker::ActiveRuntime {
        backend: parent_rt.backend,
        custom_sched_word: parent_rt.custom_sched_word,
        custom_driver_id: parent_rt.custom_driver_id,
        active_waker_ptr: 0,
    };
    let fiber = Arc::new(Fiber {
        span: task.span,
        ready_stamp: AtomicU64::new(0),
        state: AtomicU8::new(RUNNABLE),
        token: AtomicBool::new(false),
        blocking: AtomicU32::new(0),
        sp: UnsafeCell::new(0),
        stack: UnsafeCell::new(0),
        zone: UnsafeCell::new(NO_ZONE),
        body: UnsafeCell::new(Some(body)),
        locals: UnsafeCell::new(Locals::of_with_runtime(Some(Arc::clone(&task)), inherited_rt)),
    });
    // The task can be cancelled as soon as it can run: its context is
    // recorded before the fiber is queued.
    task.set_parker(crate::park::Parker::of(Context::Fiber(Arc::clone(&fiber))));
    SPAWNED.fetch_add(1, Relaxed);
    if flight::enabled() {
        fiber.ready_stamp.store(flight::ready(fiber.span, "enqueue", None), Relaxed);
    }
    let owned = RUN.with(|run| !run.fiber.get().is_null() || !run.helper.get().is_null());
    if owned {
        enqueue(fiber, true);
    } else {
        let mut shared = lock();
        if !shared.foreign {
            shared.foreign = true;
            shared.refresh_can_spawn();
        }
        shared.push_global(fiber);
    }
}

/// True iff the calling context is a scheduled fiber (not a bare OS thread or unspawned helper).
#[inline(never)]
pub(crate) fn is_fiber_context() -> bool {
    RUN.with(|run| !run.fiber.get().is_null())
}

/// True iff any scheduler fiber has been spawned or is active.
#[inline(always)]
pub(crate) fn has_spawned_fibers() -> bool {
    SPAWNED.load(Relaxed) > 0
}

/// True iff the calling thread is a scheduler worker or helper thread.
#[inline(never)]
pub(crate) fn is_scheduler_thread() -> bool {
    RUN.with(|run| !run.fiber.get().is_null() || !run.helper.get().is_null())
}

/// The blocking depth counter of the calling context, when it is one the
/// budget counts (a fiber or a helping thread).
fn blocking_depth() -> Option<&'static AtomicU32> {
    let (fiber, helper) = RUN.with(|run| (run.fiber.get(), run.helper.get()));
    // The records outlive the region: a fiber's is held by the thread
    // running it, a helper's by its registration.
    if !fiber.is_null() {
        Some(unsafe { &(*fiber).blocking })
    } else if !helper.is_null() {
        Some(unsafe { &(*helper).blocking })
    } else {
        None
    }
}

/// The calling context is about to block its thread in the operating
/// system.
#[inline(never)]
pub(crate) fn blocking_enter() {
    let Some(depth) = blocking_depth() else {
        return;
    };
    if depth.fetch_add(1, Relaxed) != 0 {
        return;
    }
    let mut shared = lock();
    shared.blocked += 1;
    shared.refresh_can_spawn();
    // This thread stops taking fibers. If one is queued with no thread
    // on its way to it, the allowance that just grew starts a worker.
    if shared.unclaimed() {
        shared.rouse();
    }
}

/// The calling context's thread is back from the operating system.
#[inline(never)]
pub(crate) fn blocking_exit() {
    let Some(depth) = blocking_depth() else {
        return;
    };
    if depth.fetch_sub(1, Relaxed) != 1 {
        return;
    }
    let mut shared = lock();
    shared.blocked -= 1;
    shared.refresh_can_spawn();
    // The worker that stood in is surplus once it is idle: let an idle
    // one find that out now.
    if shared.workers > shared.allowed() && shared.idle > shared.roused {
        shared.roused += 1;
        IDLE.notify_one();
    }
}

/// Run `body` with the calling thread registered as a helping thread.
pub(crate) fn program_thread<R>(body: impl FnOnce() -> R) -> R {
    let helper = Arc::new(Helper {
        token: AtomicBool::new(false),
        wake: Condvar::new(),
        blocking: AtomicU32::new(0),
    });
    let _slot_guard = SlotGuard::enter();
    {
        let mut shared = lock();
        shared.helpers += 1;
        shared.refresh_can_spawn();
    }
    RUN.with(|run| run.helper.set(Arc::as_ptr(&helper)));
    let result = body();
    RUN.with(|run| run.helper.set(null()));
    {
        let mut shared = lock();
        shared.helpers -= 1;
        shared.refresh_can_spawn();
    }
    release_spare();
    result
}

/// The lowest stack address at which the calling fiber may still take
/// more work onto its stack (half of the stack remains above it), or
/// `None` when the caller is not a fiber.
#[inline(never)]
pub(crate) fn help_floor() -> Option<usize> {
    let fiber = RUN.with(|run| run.fiber.get());
    if fiber.is_null() {
        return None;
    }
    let base = unsafe { *(*fiber).stack.get() };
    Some(base + STACK_BYTES / 2)
}

pub(super) fn stats() -> Stats {
    let shared = lock();
    Stats {
        fibers: true,
        workers: shared.workers,
        idle: shared.idle,
        queued: QUEUED.load(Relaxed),
        blocked: shared.blocked,
        timers: shared.timers.len(),
        spawned: SPAWNED.load(Relaxed),
        switches: SWITCHES.load(Relaxed),
        threads_started: THREADS.load(Relaxed),
        stacks_mapped: MAPPED.load(Relaxed),
    }
}

/// Total work-stealing transfers performed across worker/helper slots.
#[allow(dead_code)]
pub(super) fn steals() -> u64 {
    STEALS.load(Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One context that records each time it is switched in.
    struct Probe {
        own: usize,
        other: usize,
        seen: Vec<usize>,
    }

    extern "C" fn probe_main(arg: usize) -> ! {
        let probe = arg as *mut Probe;
        unsafe {
            for round in [0, 1, 2, 99] {
                (*probe).seen.push(round);
                switch::switch(&raw mut (*probe).own, (*probe).other);
            }
        }
        unreachable!("a finished context was resumed");
    }

    #[test]
    fn a_context_runs_on_its_own_stack_and_resumes_where_it_left() {
        let base = map_stack().expect("a stack");
        let probe = Box::into_raw(Box::new(Probe { own: 0, other: 0, seen: Vec::new() }));
        unsafe {
            (*probe).own = switch::prepare(base + STACK_BYTES, probe_main, probe as usize);
            for round in 0..4 {
                // Callee-saved state on this side survives each round trip.
                let kept = std::hint::black_box(round as f64 * 1.5);
                switch::switch(&raw mut (*probe).other, (*probe).own);
                assert_eq!((*probe).seen.len(), round + 1);
                assert_eq!(kept, round as f64 * 1.5);
            }
            assert_eq!((*probe).seen, [0, 1, 2, 99]);
            // The context's frames were on the mapped stack, above its band.
            assert!((base + stack::GUARD_BYTES..base + STACK_BYTES).contains(&(*probe).own));
            drop(Box::from_raw(probe));
        }
        unmap_stack(base);
    }

    #[test]
    fn fiber_switch_swaps_alloc_state_and_chain_id_without_leaking() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let done_a = Arc::new(AtomicBool::new(false));
        let done_b = Arc::new(AtomicBool::new(false));
        let da = Arc::clone(&done_a);
        let db = Arc::clone(&done_b);

        // Run both fibers on a single helping thread so they genuinely interleave
        // via `yield_now()` on the same OS thread.
        let prev_workers = crate::par::budget();
        crate::par::cinch_par_set_workers(1);

        program_thread(|| {
            let task_a = Arc::new(TaskState::new("test.fiber.alloc_a"));
            let task_b = Arc::new(TaskState::new("test.fiber.alloc_b"));

            spawn(task_a, Box::new(move || {
                // Simulate entering a fiber-owned scoped allocator state with a distinct chain_id.
                let sentinel = 0x1000_usize as *mut crate::allocator::ScopedAllocator;
                let state = crate::allocator::AllocState {
                    current: sentinel,
                    chain_id: 0xABCD_1234,
                };
                let prev = crate::allocator::current_alloc_swap(state);
                assert!(prev.current.is_null());

                for _ in 0..8 {
                    assert_eq!(crate::allocator::current_raw(), sentinel);
                    assert_eq!(crate::allocator::current_chain_id(), 0xABCD_1234);
                    yield_now();
                    assert_eq!(
                        crate::allocator::current_raw(),
                        sentinel,
                        "fiber A's CURRENT_ALLOC must be restored after yield"
                    );
                    assert_eq!(
                        crate::allocator::current_chain_id(),
                        0xABCD_1234,
                        "fiber A's chain_id must be restored after yield"
                    );
                }

                let restored = crate::allocator::current_alloc_swap(prev);
                assert_eq!(restored.current, sentinel);
                assert_eq!(restored.chain_id, 0xABCD_1234);
                da.store(true, SeqCst);
            }));

            spawn(task_b, Box::new(move || {
                for _ in 0..8 {
                    assert!(
                        crate::allocator::current_raw().is_null(),
                        "fiber A's CURRENT_ALLOC must never leak onto sibling fiber B"
                    );
                    assert_ne!(
                        crate::allocator::current_chain_id(),
                        0xABCD_1234,
                        "fiber A's chain_id must never leak onto sibling fiber B"
                    );
                    yield_now();
                }
                db.store(true, SeqCst);
            }));

            while !done_a.load(SeqCst) || !done_b.load(SeqCst) {
                yield_now();
                if !done_a.load(SeqCst) || !done_b.load(SeqCst) {
                    assert!(
                        crate::allocator::current_raw().is_null(),
                        "fiber A's CURRENT_ALLOC must never leak onto the host/worker thread"
                    );
                }
            }
        });

        crate::par::cinch_par_set_workers(prev_workers as i64);
        assert!(crate::allocator::current_raw().is_null());
    }
}
