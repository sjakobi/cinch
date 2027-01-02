//! Native bounded channels (`ChannelCell a`) and multi-channel atomic `select`
//! (`SelectCell`) backing `Effect.Channel`.
//!
//! # Guarantees
//!
//! * **Bounded capacity:** Capacity `0` is a synchronous rendezvous channel
//!   (direct sender-to-receiver handoff); capacity `N > 0` is a bounded FIFO
//!   ring buffer holding at most `N` items.
//! * **Strict FIFO fairness:** Each channel is guarded by [`FairMutex`] and
//!   maintains FIFO sender and receiver wait queues. Non-blocking operations
//!   cannot barge ahead of queued waiters.
//! * **Ownership transfer at commit:** Every sent value is marked shared
//!   (`cinch_mark_mt`) on entry. A send that fails before commit (`Closed`,
//!   `Full`, `Cancelled`, `TimedOut`, or losing a multi-channel `select`)
//!   returns ownership of the message untouched to the caller — a linear
//!   message is never lost or duplicated.
//! * **Closure semantics:** Closing a channel is idempotent. Buffered items
//!   remain receivable in FIFO order until drained; blocked senders wake with
//!   their unsent message returned (`SendClosed`); blocked receivers wake with
//!   `RecvClosed`.
//! * **Atomic multi-channel `select`:** Locks deduplicated participating
//!   channels in ascending pointer-address order (deadlock-free, including
//!   self-select on the same channel), checks readiness in rotating start order
//!   for fairness, or arms all channels atomically behind one [`SelectToken`]
//!   with CAS commitment (`UNDECIDED -> CLAIMING -> READY`). Every losing
//!   registration is removed from its channel's wait queue before returning.

#[cfg(not(target_family = "wasm"))]
use crate::park;
use crate::mvar::fair_lock::FairMutex;
use crate::{abi, block, rc};
use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

// Select wait modes shared with codegen and Effect.Channel.
const MODE_BLOCK: i64 = 0;
const MODE_TRY: i64 = 1;
const MODE_CANCEL: i64 = 2;
const MODE_TIMEOUT: i64 = 3;

// Select wait outcomes (< 0 means no arm won; >= 0 is the winning arm index).
const WAIT_PENDING: i64 = -1;
const WAIT_CANCELLED: i64 = -2;
const WAIT_TIMED_OUT: i64 = -3;

// SelectToken atomic states.
const TOKEN_UNDECIDED: u8 = 0;
const TOKEN_CLAIMING: u8 = 1;
const TOKEN_READY: u8 = 2;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static SELECT_SEED: Cell<usize> = const { Cell::new(0) };
}

fn next_select_start(n: usize) -> usize {
    if n <= 1 {
        return 0;
    }
    SELECT_SEED.with(|s| {
        let cur = s.get();
        s.set(cur.wrapping_add(1));
        cur % n
    })
}

/// One owned ABI word with its scan format (`SCAN_RAW`, `SCAN_OBJ`, `SCAN_TOBJ`, `SCAN_UNIQUE`).
/// Stored inside channels and select arms; `Drop` releases counted values.
struct Value {
    word: i64,
    format: i64,
}

impl Value {
    unsafe fn owned(word: i64, format: i64) -> Self {
        if format != block::SCAN_RAW as i64
            && format != block::SCAN_UNIQUE as i64
            && rc::reclaiming()
        {
            // Exclusive move transfer: channels never duplicate a stored `Value`,
            // so uniquely owned leaves (`rc == +1`, `n_ptrs == 0`) stay ST (`+1`)
            // in O(1) across the mutex handoff, while aliased leaves and all
            // non-leaf containers fall through to `cinch_mark_mt`.
            unsafe { rc::cinch_mark_mt_move(word) };
        }
        Self { word, format }
    }

    fn into_word(self) -> i64 {
        let word = self.word;
        std::mem::forget(self);
        word
    }
}

impl Drop for Value {
    fn drop(&mut self) {
        if self.format != block::SCAN_RAW as i64 && rc::reclaiming() {
            unsafe { rc::cinch_drop(self.word) };
        }
    }
}

/// Owned reference to a `KIND_CHANNEL` box word held by a `SelectArm`.
struct ChannelRef {
    word: i64,
}

impl ChannelRef {
    unsafe fn dup(word: i64) -> Self {
        // Validate the word before duplicating.
        let _ = unsafe { channel_cell(word) };
        if rc::reclaiming() {
            unsafe { rc::cinch_dup(word) };
        }
        Self { word }
    }

    fn box_ref(&self) -> &ChannelBox {
        unsafe { channel_cell(self.word) }
    }

    fn addr(&self) -> usize {
        self.word as usize
    }
}

impl Drop for ChannelRef {
    fn drop(&mut self) {
        if rc::reclaiming() {
            unsafe { rc::cinch_drop(self.word) };
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokenOutcome {
    Arm { arm: usize, closed: bool },
    Cancelled,
    TimedOut,
}

/// Shared atomic commitment token for a blocking channel op or multi-channel `select`.
struct SelectToken {
    state: AtomicU8,
    #[cfg(not(target_family = "wasm"))]
    parker: park::Parker,
    outcome: Mutex<Option<TokenOutcome>>,
}

impl SelectToken {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            state: AtomicU8::new(TOKEN_UNDECIDED),
            #[cfg(not(target_family = "wasm"))]
            parker: park::current(),
            outcome: Mutex::new(None),
        })
    }

    /// Atomically claim this token (`UNDECIDED -> CLAIMING`).
    /// Only one arm (or cancel/timeout) can ever succeed.
    fn try_claim(&self) -> bool {
        self.state
            .compare_exchange(
                TOKEN_UNDECIDED,
                TOKEN_CLAIMING,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok()
    }

    /// Publish the outcome after `try_claim()` succeeded and wake the waiter.
    fn finish(&self, outcome: TokenOutcome) {
        *lock(&self.outcome) = Some(outcome);
        self.state.store(TOKEN_READY, Ordering::Release);
        #[cfg(not(target_family = "wasm"))]
        self.parker.unpark();
    }

    fn state(&self) -> u8 {
        self.state.load(Ordering::Acquire)
    }

    fn take_outcome(&self) -> TokenOutcome {
        lock(&self.outcome)
            .expect("compiler bug: SelectToken READY without outcome")
    }
}

struct WaiterEntry {
    token: Arc<SelectToken>,
    arm: usize,
    slot: Arc<Mutex<Option<Value>>>,
}

struct ChannelState {
    closed: bool,
    buffer: VecDeque<Value>,
    senders: VecDeque<WaiterEntry>,
    receivers: VecDeque<WaiterEntry>,
}

impl ChannelState {
    fn new(capacity: usize) -> Self {
        Self {
            closed: false,
            buffer: VecDeque::with_capacity(capacity.min(64)),
            senders: VecDeque::new(),
            receivers: VecDeque::new(),
        }
    }

    /// Pop the first live waiting receiver and claim its token atomically.
    /// Discards any stale entries whose tokens were already claimed elsewhere.
    fn claim_receiver(&mut self) -> Option<WaiterEntry> {
        while let Some(r) = self.receivers.pop_front() {
            if r.token.try_claim() {
                return Some(r);
            }
        }
        None
    }

    /// Pop the first live waiting sender and claim its token atomically.
    /// Discards any stale entries whose tokens were already claimed elsewhere.
    fn claim_sender(&mut self) -> Option<WaiterEntry> {
        while let Some(s) = self.senders.pop_front() {
            if s.token.try_claim() {
                return Some(s);
            }
        }
        None
    }

    /// Attempt an immediate non-blocking send of the value inside `slot`.
    /// Returns:
    /// * `Ok(true)` if committed (value was taken from `slot`)
    /// * `Ok(false)` if closed (value stays in `slot`)
    /// * `Err(())` if full / no receiver for rendezvous (value stays in `slot`)
    fn try_send_slot(
        &mut self,
        capacity: usize,
        slot: &Mutex<Option<Value>>,
    ) -> Result<bool, ()> {
        if self.closed {
            return Ok(false);
        }
        if let Some(r) = self.claim_receiver() {
            let val = lock(slot)
                .take()
                .expect("compiler bug: missing send payload on commit");
            *lock(&r.slot) = Some(val);
            r.token.finish(TokenOutcome::Arm {
                arm: r.arm,
                closed: false,
            });
            return Ok(true);
        }
        if self.buffer.len() < capacity {
            let val = lock(slot)
                .take()
                .expect("compiler bug: missing send payload on buffer push");
            self.buffer.push_back(val);
            return Ok(true);
        }
        Err(())
    }

    /// Attempt an immediate non-blocking receive.
    /// Returns:
    /// * `Ok(Some(val))` if a value was received
    /// * `Ok(None)` if closed and buffer drained
    /// * `Err(())` if empty and open
    fn try_recv(&mut self) -> Result<Option<Value>, ()> {
        if let Some(val) = self.buffer.pop_front() {
            // Buffer now has a free slot; admit the oldest queued sender in FIFO order.
            if let Some(s) = self.claim_sender() {
                let next_val = lock(&s.slot)
                    .take()
                    .expect("compiler bug: missing queued sender payload");
                self.buffer.push_back(next_val);
                s.token.finish(TokenOutcome::Arm {
                    arm: s.arm,
                    closed: false,
                });
            }
            return Ok(Some(val));
        }
        // Buffer empty: rendezvous directly with the oldest queued sender if any.
        if let Some(s) = self.claim_sender() {
            let val = lock(&s.slot)
                .take()
                .expect("compiler bug: missing rendezvous sender payload");
            s.token.finish(TokenOutcome::Arm {
                arm: s.arm,
                closed: false,
            });
            return Ok(Some(val));
        }
        if self.closed {
            Ok(None)
        } else {
            Err(())
        }
    }

    /// Close the channel (idempotent). Wakes all blocked receivers with
    /// `RecvClosed` and all blocked senders with `SendClosed` (leaving their
    /// unsent payloads untouched in their slots). Buffered items remain readable.
    fn close(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        while let Some(r) = self.receivers.pop_front() {
            if r.token.try_claim() {
                r.token.finish(TokenOutcome::Arm {
                    arm: r.arm,
                    closed: true,
                });
            }
        }
        while let Some(s) = self.senders.pop_front() {
            if s.token.try_claim() {
                s.token.finish(TokenOutcome::Arm {
                    arm: s.arm,
                    closed: true,
                });
            }
        }
    }

    fn withdraw(&mut self, token: &Arc<SelectToken>) {
        self.senders.retain(|w| !Arc::ptr_eq(&w.token, token));
        self.receivers.retain(|w| !Arc::ptr_eq(&w.token, token));
    }
}

/// Native bounded channel payload inside a `KIND_CHANNEL` runtime block.
pub(crate) struct ChannelBox {
    capacity: usize,
    format: i64,
    state: FairMutex<ChannelState>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArmKind {
    Recv,
    Send,
}

struct SelectArm {
    channel: ChannelRef,
    kind: ArmKind,
    slot: Arc<Mutex<Option<Value>>>,
    closed: bool,
}

/// Native multi-channel select builder inside a `KIND_SELECT` runtime block.
pub(crate) struct SelectBuilder {
    arms: Mutex<Vec<SelectArm>>,
}

unsafe fn channel_cell<'a>(word: i64) -> &'a ChannelBox {
    if word == 0
        || word & 7 != 0
        || block::kind(unsafe { block::read_header(word as usize as *const u8) })
            != block::KIND_CHANNEL
    {
        abi::panic_exit(b"compiler bug: corrupt Channel");
    }
    unsafe { &*(word as usize as *const ChannelBox) }
}

unsafe fn select_cell<'a>(word: i64) -> &'a SelectBuilder {
    if word == 0
        || word & 7 != 0
        || block::kind(unsafe { block::read_header(word as usize as *const u8) })
            != block::KIND_SELECT
    {
        abi::panic_exit(b"compiler bug: corrupt Select");
    }
    unsafe { &*(word as usize as *const SelectBuilder) }
}

fn cancelled() -> bool {
    #[cfg(not(target_family = "wasm"))]
    {
        crate::task::current_task_canceled()
    }
    #[cfg(target_family = "wasm")]
    {
        crate::coop::current_task_canceled()
    }
}

#[cfg(not(target_family = "wasm"))]
fn wait_for_token(token: &SelectToken, mode: i64, deadline: Option<Instant>) -> TokenOutcome {
    loop {
        let st = token.state();
        if st == TOKEN_READY {
            return token.take_outcome();
        }
        if st == TOKEN_CLAIMING {
            // A partner already won the CAS and is publishing the outcome;
            // yield briefly until READY without ever overwriting their claim.
            std::thread::yield_now();
            continue;
        }
        if (mode == MODE_CANCEL || mode == MODE_TIMEOUT) && cancelled() {
            if token.try_claim() {
                token.finish(TokenOutcome::Cancelled);
                return token.take_outcome();
            }
            continue;
        }
        if let Some(dl) = deadline {
            let now = Instant::now();
            if now >= dl {
                if token.try_claim() {
                    token.finish(TokenOutcome::TimedOut);
                    return token.take_outcome();
                }
                continue;
            }
            park::park_timeout_for("channel", dl - now);
        } else {
            park::park_for("channel");
        }
    }
}

#[cfg(target_family = "wasm")]
fn wait_for_token(token: &SelectToken, mode: i64, deadline: Option<Instant>) -> TokenOutcome {
    loop {
        let st = token.state();
        if st == TOKEN_READY {
            return token.take_outcome();
        }
        if (mode == MODE_CANCEL || mode == MODE_TIMEOUT) && cancelled() {
            if token.try_claim() {
                token.finish(TokenOutcome::Cancelled);
                return token.take_outcome();
            }
            continue;
        }
        if let Some(dl) = deadline {
            if Instant::now() >= dl {
                if token.try_claim() {
                    token.finish(TokenOutcome::TimedOut);
                    return token.take_outcome();
                }
                continue;
            }
        }
        crate::coop::io_sleep(0);
        if token.state() == TOKEN_UNDECIDED {
            if (mode == MODE_CANCEL || mode == MODE_TIMEOUT) && cancelled() {
                continue;
            }
            if deadline.is_some() {
                if token.try_claim() {
                    token.finish(TokenOutcome::TimedOut);
                    return token.take_outcome();
                }
                continue;
            }
            abi::panic_exit(b"Channel blocked: no runnable task can complete the operation");
        }
    }
}

// ---------------------------------------------------------------------------
// Direct Channel externs
// ---------------------------------------------------------------------------

/// Allocate a bounded channel with `capacity` (`>= 0`; negative clamped to 0)
/// and payload scan code `format`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_channel_new(capacity: i64, format: i64) -> i64 {
    if !(block::SCAN_RAW as i64..=block::SCAN_UNIQUE as i64).contains(&format) {
        abi::panic_exit(b"compiler bug: invalid Channel value format");
    }
    let cap = if capacity <= 0 { 0 } else { capacity as usize };
    block::allocate_value(
        block::KIND_CHANNEL,
        block::RC_FRESH,
        ChannelBox {
            capacity: cap,
            format,
            state: FairMutex::new(ChannelState::new(cap)),
        },
    ) as usize as i64
}

/// Close the channel (idempotent). Returns 0 for uniform Cinch i64 C ABI.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_channel_close(word: i64) -> i64 {
    let ch = unsafe { channel_cell(word) };
    let mut state = ch.state.lock();
    state.close();
    0
}

/// Snapshot of the number of buffered items currently in the channel.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_channel_len(word: i64) -> i64 {
    let ch = unsafe { channel_cell(word) };
    let state = ch.state.lock();
    state.buffer.len() as i64
}

/// Snapshot of whether the channel has been closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_channel_is_closed(word: i64) -> i64 {
    let ch = unsafe { channel_cell(word) };
    let state = ch.state.lock();
    i64::from(state.closed)
}

/// Blocking non-cancellable send.
/// Takes ownership of `value`.
/// Returns `0` when committed (`Ok ()`, `out` untouched).
/// Returns `1` when closed (`Err (SendClosed returned)`, owned `value` written to `out`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_channel_send(word: i64, value: i64, out: *mut i64) -> i64 {
    let ch = unsafe { channel_cell(word) };
    let val = unsafe { Value::owned(value, ch.format) };
    let slot = Arc::new(Mutex::new(Some(val)));
    let token = {
        let mut state = ch.state.lock();
        match state.try_send_slot(ch.capacity, &slot) {
            Ok(true) => return 0,
            Ok(false) => {
                let returned = lock(&slot).take().unwrap();
                unsafe { out.write(returned.into_word()) };
                return 1;
            }
            Err(()) => {
                let token = SelectToken::new();
                state.senders.push_back(WaiterEntry {
                    token: Arc::clone(&token),
                    arm: 0,
                    slot: Arc::clone(&slot),
                });
                token
            }
        }
    };
    let outcome = wait_for_token(&token, MODE_BLOCK, None);
    match outcome {
        TokenOutcome::Arm { closed: false, .. } => 0,
        TokenOutcome::Arm { closed: true, .. } => {
            let returned = lock(&slot)
                .take()
                .expect("compiler bug: closed send missing returned payload");
            unsafe { out.write(returned.into_word()) };
            1
        }
        _ => abi::panic_exit(b"compiler bug: unexpected outcome on blocking channel send"),
    }
}

/// Blocking non-cancellable receive.
/// Returns `1` and writes the owned received word to `out` on success.
/// Returns `0` (`RecvClosed`, `out` untouched) when closed and drained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_channel_recv(word: i64, out: *mut i64) -> i64 {
    let ch = unsafe { channel_cell(word) };
    let slot: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
    let token = {
        let mut state = ch.state.lock();
        match state.try_recv() {
            Ok(Some(val)) => {
                unsafe { out.write(val.into_word()) };
                return 1;
            }
            Ok(None) => return 0,
            Err(()) => {
                let token = SelectToken::new();
                state.receivers.push_back(WaiterEntry {
                    token: Arc::clone(&token),
                    arm: 0,
                    slot: Arc::clone(&slot),
                });
                token
            }
        }
    };
    let outcome = wait_for_token(&token, MODE_BLOCK, None);
    match outcome {
        TokenOutcome::Arm { closed: false, .. } => {
            let val = lock(&slot)
                .take()
                .expect("compiler bug: completed recv missing value");
            unsafe { out.write(val.into_word()) };
            1
        }
        TokenOutcome::Arm { closed: true, .. } => 0,
        _ => abi::panic_exit(b"compiler bug: unexpected outcome on blocking channel recv"),
    }
}

/// Cancellable channel receive (`recv-or-cancel`).
/// Returns `1` and writes the owned received word to `out` on success.
/// Returns `0` (`None`, `out` untouched) when closed and drained, or when
/// cooperative cancellation is requested before a message is committed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_channel_recv_or_cancel(word: i64, out: *mut i64) -> i64 {
    let ch = unsafe { channel_cell(word) };
    let slot: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
    let token = {
        let mut state = ch.state.lock();
        match state.try_recv() {
            Ok(Some(val)) => {
                unsafe { out.write(val.into_word()) };
                return 1;
            }
            Ok(None) => return 0,
            Err(()) => {
                if cancelled() {
                    return 0;
                }
                let token = SelectToken::new();
                state.receivers.push_back(WaiterEntry {
                    token: Arc::clone(&token),
                    arm: 0,
                    slot: Arc::clone(&slot),
                });
                token
            }
        }
    };
    let outcome = wait_for_token(&token, MODE_CANCEL, None);
    match outcome {
        TokenOutcome::Arm { closed: false, .. } => {
            let val = lock(&slot)
                .take()
                .expect("compiler bug: completed recv_or_cancel missing value");
            unsafe { out.write(val.into_word()) };
            1
        }
        TokenOutcome::Arm { closed: true, .. } => 0,
        TokenOutcome::Cancelled => {
            let mut state = ch.state.lock();
            state.withdraw(&token);
            0
        }
        TokenOutcome::TimedOut => {
            abi::panic_exit(b"compiler bug: unexpected timeout on recv_or_cancel")
        }
    }
}

// ---------------------------------------------------------------------------
// Multi-channel Select externs
// ---------------------------------------------------------------------------

/// Allocate an empty `SelectBuilder` (`KIND_SELECT`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_select_new() -> i64 {
    block::allocate_value(
        block::KIND_SELECT,
        block::RC_FRESH,
        SelectBuilder {
            arms: Mutex::new(Vec::new()),
        },
    ) as usize as i64
}

/// Register a receive arm on `sel` for channel `ch_word`. Returns the arm index.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_select_add_recv(sel_word: i64, ch_word: i64) -> i64 {
    let sel = unsafe { select_cell(sel_word) };
    let ch_ref = unsafe { ChannelRef::dup(ch_word) };
    let mut arms = lock(&sel.arms);
    let idx = arms.len() as i64;
    arms.push(SelectArm {
        channel: ch_ref,
        kind: ArmKind::Recv,
        slot: Arc::new(Mutex::new(None)),
        closed: false,
    });
    idx
}

/// Register a send arm on `sel` for channel `ch_word`, taking ownership of `value`.
/// Returns the arm index.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_select_add_send(
    sel_word: i64,
    ch_word: i64,
    value: i64,
) -> i64 {
    let sel = unsafe { select_cell(sel_word) };
    let ch_ref = unsafe { ChannelRef::dup(ch_word) };
    let format = ch_ref.box_ref().format;
    let val = unsafe { Value::owned(value, format) };
    let mut arms = lock(&sel.arms);
    let idx = arms.len() as i64;
    arms.push(SelectArm {
        channel: ch_ref,
        kind: ArmKind::Send,
        slot: Arc::new(Mutex::new(Some(val))),
        closed: false,
    });
    idx
}

/// Execute the atomic multi-channel select over all registered arms.
///
/// Modes:
/// * `0` (`MODE_BLOCK`): wait until an arm commits or observes closed.
/// * `1` (`MODE_TRY`): non-blocking poll; returns `-1` if no arm is immediately ready.
/// * `2` (`MODE_CANCEL`): wait with cooperative cancellation; returns `-2` if cancelled before commit.
/// * `3` (`MODE_TIMEOUT`): wait up to `timeout_ms` milliseconds with cancellation;
///   returns `-2` if cancelled, `-3` if timed out before commit.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_select_wait(sel_word: i64, mode: i64, timeout_ms: i64) -> i64 {
    if !(MODE_BLOCK..=MODE_TIMEOUT).contains(&mode) {
        abi::panic_exit(b"compiler bug: invalid select wait mode");
    }
    let sel = unsafe { select_cell(sel_word) };
    let mut arms = lock(&sel.arms);
    let n = arms.len();
    if n == 0 {
        return WAIT_PENDING;
    }

    let start = next_select_start(n);

    // Collect deduplicated channel pointers sorted by ascending address for
    // deadlock-free multi-channel locking (including self-select on one channel).
    let mut unique_addrs: Vec<usize> = arms.iter().map(|a| a.channel.addr()).collect();
    unique_addrs.sort_unstable();
    unique_addrs.dedup();

    // Acquire all participating channel locks in canonical ascending address order.
    let token = {
        let mut guards: Vec<_> = unique_addrs
            .iter()
            .map(|&addr| {
                let ch = unsafe { &*(addr as *const ChannelBox) };
                (addr, ch.capacity, ch.state.lock())
            })
            .collect();

        // Phase 1: atomic immediate readiness poll in rotating order.
        for offset in 0..n {
            let idx = (start + offset) % n;
            let addr = arms[idx].channel.addr();
            let pos = unique_addrs
                .binary_search(&addr)
                .expect("compiler bug: arm channel missing from lock set");
            let (_, cap, ref mut st) = guards[pos];
            match arms[idx].kind {
                ArmKind::Recv => match st.try_recv() {
                    Ok(Some(val)) => {
                        *lock(&arms[idx].slot) = Some(val);
                        arms[idx].closed = false;
                        return idx as i64;
                    }
                    Ok(None) => {
                        arms[idx].closed = true;
                        return idx as i64;
                    }
                    Err(()) => {}
                },
                ArmKind::Send => match st.try_send_slot(cap, &arms[idx].slot) {
                    Ok(true) => {
                        arms[idx].closed = false;
                        return idx as i64;
                    }
                    Ok(false) => {
                        arms[idx].closed = true;
                        return idx as i64;
                    }
                    Err(()) => {}
                },
            }
        }

        // Phase 2: non-blocking / already-cancelled / zero-timeout fast exit.
        if mode == MODE_TRY {
            return WAIT_PENDING;
        }
        if (mode == MODE_CANCEL || mode == MODE_TIMEOUT) && cancelled() {
            return WAIT_CANCELLED;
        }
        if mode == MODE_TIMEOUT && timeout_ms <= 0 {
            return WAIT_TIMED_OUT;
        }

        // Phase 3: arm all channels atomically behind one shared SelectToken.
        let token = SelectToken::new();
        for offset in 0..n {
            let idx = (start + offset) % n;
            let addr = arms[idx].channel.addr();
            let pos = unique_addrs
                .binary_search(&addr)
                .expect("compiler bug: arm channel missing from lock set");
            let (_, _, ref mut st) = guards[pos];
            let entry = WaiterEntry {
                token: Arc::clone(&token),
                arm: idx,
                slot: Arc::clone(&arms[idx].slot),
            };
            match arms[idx].kind {
                ArmKind::Recv => st.receivers.push_back(entry),
                ArmKind::Send => st.senders.push_back(entry),
            }
        }
        // Release all channel locks before parking!
        token
    };

    let deadline = if mode == MODE_TIMEOUT {
        Some(Instant::now() + Duration::from_millis(timeout_ms as u64))
    } else {
        None
    };

    // Phase 4: park until a branch commits, closes, cancels, or times out.
    let outcome = wait_for_token(&token, mode, deadline);

    // Phase 5: strictly unregister all losing arms from every channel before returning.
    for &addr in &unique_addrs {
        let ch = unsafe { &*(addr as *const ChannelBox) };
        let mut st = ch.state.lock();
        st.withdraw(&token);
    }

    match outcome {
        TokenOutcome::Arm { arm, closed } => {
            arms[arm].closed = closed;
            arm as i64
        }
        TokenOutcome::Cancelled => WAIT_CANCELLED,
        TokenOutcome::TimedOut => WAIT_TIMED_OUT,
    }
}

/// Non-blocking single-call select poll (`MODE_TRY`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_select_try_wait(sel_word: i64) -> i64 {
    unsafe { cinch_select_wait(sel_word, MODE_TRY, 0) }
}

/// Extract the received payload from receive arm `idx` of `sel`.
/// Returns `1` and writes the owned word to `out` if a value was received;
/// returns `0` (`None`, `out` untouched) if the arm observed `RecvClosed` or did not win.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_select_take_recv(
    sel_word: i64,
    idx: i64,
    out: *mut i64,
) -> i64 {
    let sel = unsafe { select_cell(sel_word) };
    let arms = lock(&sel.arms);
    let Some(arm) = arms.get(idx as usize) else {
        abi::panic_exit(b"compiler bug: select arm index out of bounds");
    };
    if arm.kind != ArmKind::Recv {
        abi::panic_exit(b"compiler bug: select_take_recv on send arm");
    }
    let taken = lock(&arm.slot).take();
    match taken {
        Some(val) => {
            unsafe { out.write(val.into_word()) };
            1
        }
        None => 0,
    }
}

/// Extract an uncommitted send payload from send arm `idx` of `sel`.
/// Returns `0` (`None`, `out` untouched) if the send COMMITTED (ownership transferred).
/// Returns `1` and writes the returned owned word to `out` if the send did NOT commit
/// (channel closed, another arm won, pending, cancelled, or timed out).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_select_take_send(
    sel_word: i64,
    idx: i64,
    out: *mut i64,
) -> i64 {
    let sel = unsafe { select_cell(sel_word) };
    let arms = lock(&sel.arms);
    let Some(arm) = arms.get(idx as usize) else {
        abi::panic_exit(b"compiler bug: select arm index out of bounds");
    };
    if arm.kind != ArmKind::Send {
        abi::panic_exit(b"compiler bug: select_take_send on recv arm");
    }
    let taken = lock(&arm.slot).take();
    match taken {
        Some(val) => {
            unsafe { out.write(val.into_word()) };
            1
        }
        None => 0,
    }
}

/// Extract a guaranteed-uncommitted send payload from send arm `idx` of `sel`.
/// Faults only if called on an arm that already committed (internal library invariant).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_select_take_send_must(sel_word: i64, idx: i64) -> i64 {
    let sel = unsafe { select_cell(sel_word) };
    let arms = lock(&sel.arms);
    let Some(arm) = arms.get(idx as usize) else {
        abi::panic_exit(b"compiler bug: select arm index out of bounds");
    };
    if arm.kind != ArmKind::Send {
        abi::panic_exit(b"compiler bug: select_take_send_must on recv arm");
    }
    let taken = lock(&arm.slot).take();
    match taken {
        Some(val) => val.into_word(),
        None => abi::panic_exit(b"compiler bug: select_take_send_must on committed arm"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn bounded_fifo_backpressure_and_closure_draining() {
        unsafe {
            let ch = cinch_channel_new(2, block::SCAN_RAW as i64);
            let mut out = -1;
            assert_eq!(cinch_channel_send(ch, 10, &mut out), 0);
            assert_eq!(cinch_channel_send(ch, 20, &mut out), 0);
            assert_eq!(cinch_channel_len(ch), 2);
            assert_eq!(cinch_channel_is_closed(ch), 0);

            // Try-send on full channel returns pending and preserves value.
            let sel = cinch_select_new();
            let idx = cinch_select_add_send(sel, ch, 30);
            assert_eq!(cinch_select_try_wait(sel), WAIT_PENDING);
            assert_eq!(cinch_select_take_send(sel, idx, &mut out), 1);
            assert_eq!(out, 30);
            rc::cinch_drop(sel);

            // Close channel while 2 items are buffered.
            cinch_channel_close(ch);
            assert_eq!(cinch_channel_is_closed(ch), 1);

            // Sending on closed channel returns the message intact.
            assert_eq!(cinch_channel_send(ch, 99, &mut out), 1);
            assert_eq!(out, 99);

            // Buffered items still drain in strict FIFO order.
            assert_eq!(cinch_channel_recv(ch, &mut out), 1);
            assert_eq!(out, 10);
            assert_eq!(cinch_channel_recv(ch, &mut out), 1);
            assert_eq!(out, 20);
            // Once drained, recv reports closed.
            assert_eq!(cinch_channel_recv(ch, &mut out), 0);

            rc::cinch_drop(ch);
        }
    }

    #[test]
    fn rendezvous_capacity_zero_hands_off_directly() {
        unsafe {
            let ch = cinch_channel_new(0, block::SCAN_RAW as i64);
            // Non-blocking send on capacity-0 channel without receiver is pending.
            let sel = cinch_select_new();
            let idx = cinch_select_add_send(sel, ch, 77);
            assert_eq!(cinch_select_try_wait(sel), WAIT_PENDING);
            let mut out = -1;
            assert_eq!(cinch_select_take_send(sel, idx, &mut out), 1);
            assert_eq!(out, 77);
            rc::cinch_drop(sel);

            let (tx, rx) = mpsc::channel();
            let sender = std::thread::spawn(move || {
                let mut ret_out = -1;
                let st = cinch_channel_send(ch, 42, &mut ret_out);
                tx.send((st, ret_out)).unwrap();
            });
            let mut got = -1;
            assert_eq!(cinch_channel_recv(ch, &mut got), 1);
            assert_eq!(got, 42);
            assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), (0, -1));
            sender.join().unwrap();
            rc::cinch_drop(ch);
        }
    }

    #[test]
    fn blocked_sender_gets_message_back_on_close() {
        unsafe {
            let ch = cinch_channel_new(1, block::SCAN_RAW as i64);
            let mut out = -1;
            assert_eq!(cinch_channel_send(ch, 1, &mut out), 0);

            let (tx, rx) = mpsc::channel();
            let blocked = std::thread::spawn(move || {
                let mut ret_out = -1;
                let st = cinch_channel_send(ch, 2, &mut ret_out);
                tx.send((st, ret_out)).unwrap();
            });

            // Wait until the sender registers.
            let start = Instant::now();
            loop {
                let s = channel_cell(ch).state.lock();
                if s.senders.len() == 1 {
                    break;
                }
                drop(s);
                assert!(start.elapsed() < Duration::from_secs(5));
                std::thread::yield_now();
            }

            cinch_channel_close(ch);
            assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), (1, 2));
            blocked.join().unwrap();

            // First item is still buffered and readable.
            assert_eq!(cinch_channel_recv(ch, &mut out), 1);
            assert_eq!(out, 1);
            assert_eq!(cinch_channel_recv(ch, &mut out), 0);
            rc::cinch_drop(ch);
        }
    }

    #[test]
    fn multi_channel_select_send_recv_and_self_select_preserve_messages() {
        unsafe {
            let ch1 = cinch_channel_new(1, block::SCAN_RAW as i64);
            let ch2 = cinch_channel_new(1, block::SCAN_RAW as i64);
            let mut out = -1;
            // Fill ch1 so sending to ch1 would block; put a value into ch2 so recv from ch2 is ready.
            assert_eq!(cinch_channel_send(ch1, 100, &mut out), 0);
            assert_eq!(cinch_channel_send(ch2, 200, &mut out), 0);

            let sel = cinch_select_new();
            let s0 = cinch_select_add_send(sel, ch1, 111);
            let r1 = cinch_select_add_recv(sel, ch2);
            let winner = cinch_select_wait(sel, MODE_BLOCK, 0);
            assert_eq!(winner, r1);
            assert_eq!(cinch_select_take_recv(sel, r1, &mut out), 1);
            assert_eq!(out, 200);
            // Unsent message on arm s0 is returned intact!
            assert_eq!(cinch_select_take_send(sel, s0, &mut out), 1);
            assert_eq!(out, 111);
            rc::cinch_drop(sel);

            // Self-select (recv and send on the same channel) must never deadlock.
            let ch3 = cinch_channel_new(0, block::SCAN_RAW as i64);
            let sel2 = cinch_select_new();
            let _a = cinch_select_add_recv(sel2, ch3);
            let b = cinch_select_add_send(sel2, ch3, 555);
            assert_eq!(cinch_select_wait(sel2, MODE_TIMEOUT, 15), WAIT_TIMED_OUT);
            assert_eq!(cinch_select_take_send(sel2, b, &mut out), 1);
            assert_eq!(out, 555);
            // Both registrations must have been cleaned up.
            {
                let st = channel_cell(ch3).state.lock();
                assert!(st.senders.is_empty());
                assert!(st.receivers.is_empty());
            }
            rc::cinch_drop(sel2);

            rc::cinch_drop(ch1);
            rc::cinch_drop(ch2);
            rc::cinch_drop(ch3);
        }
    }

    #[test]
    fn counted_values_are_published_and_reclaimed_cleanly() {
        unsafe {
            rc::cinch_reclaim_enable();
            let ch = cinch_channel_new(3, block::SCAN_OBJ as i64);
            let v1 = abi::cinch_bytes_new(8);
            let v2 = abi::cinch_bytes_new(8);
            let aliased = abi::cinch_bytes_new(8);
            rc::cinch_dup(aliased); // sender keeps one ref -> rc = 2
            let count = |w: i64| block::rc(block::read_header(w as usize as *const u8));
            let mut out = 0;

            // Unique leaves (`rc == +1`, `n_ptrs == 0`) move exclusively in O(1),
            // staying single-threaded (`+1`) across the synchronizing mutex handoff.
            assert_eq!(cinch_channel_send(ch, v1, &mut out), 0);
            assert_eq!(count(v1), 1);

            assert_eq!(cinch_channel_send(ch, v2, &mut out), 0);
            assert_eq!(count(v2), 1);

            // Aliased leaf (`rc == +2`) MUST be marked MT (`-2`).
            assert_eq!(cinch_channel_send(ch, aliased, &mut out), 0);
            assert_eq!(count(aliased), -2);

            // Receive v1; ownership transfers to caller as ST (`+1`).
            assert_eq!(cinch_channel_recv(ch, &mut out), 1);
            assert_eq!(out, v1);
            assert_eq!(count(out), 1);
            rc::cinch_drop(out);

            // Drop sender's remaining ref to `aliased` (`-2 -> -1`).
            rc::cinch_drop(aliased);
            assert_eq!(count(aliased), -1);

            // Dropping channel frees remaining buffered v2 and aliased cleanly.
            rc::cinch_drop(ch);
        }
    }

    /// Structural invariant check over `ChannelState` matching the formal
    /// `BoundedChannelModel` invariants:
    /// 1. `buffer.len() <= capacity`
    /// 2. No live waiting receiver exists while `buffer` is non-empty
    /// 3. No live waiting sender exists while `buffer.len() < capacity`
    /// 4. No live waiting sender or receiver survives `closed`
    fn assert_channel_invariants(ch: i64) {
        let bx = unsafe { channel_cell(ch) };
        let st = bx.state.lock();
        assert!(
            st.buffer.len() <= bx.capacity,
            "capacity invariant violated: len={} > cap={}",
            st.buffer.len(),
            bx.capacity
        );
        let live_receivers = st
            .receivers
            .iter()
            .filter(|w| w.token.state() == TOKEN_UNDECIDED)
            .count();
        let live_senders = st
            .senders
            .iter()
            .filter(|w| w.token.state() == TOKEN_UNDECIDED)
            .count();
        if !st.buffer.is_empty() {
            assert_eq!(
                live_receivers, 0,
                "liveness invariant violated: non-empty buffer with live receiver"
            );
        }
        if st.buffer.len() < bx.capacity {
            assert_eq!(
                live_senders, 0,
                "liveness invariant violated: free buffer slot with live sender"
            );
        }
        if st.closed {
            assert_eq!(live_senders, 0, "closure invariant violated: live sender after close");
            assert_eq!(live_receivers, 0, "closure invariant violated: live receiver after close");
        }
    }

    #[test]
    fn select_token_at_most_one_winner_under_contention() {
        use std::sync::atomic::{AtomicUsize, Ordering as AOrd};
        use std::sync::Barrier;

        for round in 0..400 {
            let token = SelectToken::new();
            let barrier = Arc::new(Barrier::new(4));
            let wins = Arc::new(AtomicUsize::new(0));
            let mut handles = Vec::new();
            for tid in 0..4usize {
                let tok = Arc::clone(&token);
                let bar = Arc::clone(&barrier);
                let w = Arc::clone(&wins);
                handles.push(std::thread::spawn(move || {
                    bar.wait();
                    if tok.try_claim() {
                        w.fetch_add(1, AOrd::SeqCst);
                        let outcome = match tid {
                            0 => TokenOutcome::Arm { arm: 0, closed: false },
                            1 => TokenOutcome::Arm { arm: 1, closed: false },
                            2 => TokenOutcome::Cancelled,
                            _ => TokenOutcome::TimedOut,
                        };
                        tok.finish(outcome);
                    }
                }));
            }
            for h in handles {
                h.join().unwrap();
            }
            assert_eq!(
                wins.load(AOrd::SeqCst),
                1,
                "round {round}: SelectToken must allow exactly one winner"
            );
            assert_eq!(token.state(), TOKEN_READY);
            let _ = token.take_outcome();
        }
    }

    #[test]
    fn opposing_select_orders_are_deadlock_free_and_conserve_messages() {
        use std::sync::atomic::{AtomicI64, Ordering as AOrd};

        unsafe {
            // Two capacity-0 rendezvous channels raced in opposite arm orders
            // across four threads: address-ordered locking prevents AB-BA deadlock,
            // every message is either delivered once or returned once, and zero
            // stale waiters remain afterwards.
            rc::cinch_reclaim_enable();
            let c1 = cinch_channel_new(0, block::SCAN_RAW as i64);
            let c2 = cinch_channel_new(0, block::SCAN_RAW as i64);
            // These native test threads bypass Cinch's task publication path.
            rc::cinch_mark_mt(c1);
            rc::cinch_mark_mt(c2);
            let received_sum = Arc::new(AtomicI64::new(0));
            let returned_sum = Arc::new(AtomicI64::new(0));

            let rounds = 60i64;
            let mut expected_sum = 0i64;
            let mut threads = Vec::new();

            for tid in 0..4i64 {
                let rsum = Arc::clone(&received_sum);
                let ret_sum = Arc::clone(&returned_sum);
                for k in 1..=rounds {
                    expected_sum += tid * 1000 + k;
                }
                threads.push(std::thread::spawn(move || {
                    let (a, b) = if tid % 2 == 0 { (c1, c2) } else { (c2, c1) };
                    for k in 1..=rounds {
                        let msg = tid * 1000 + k;
                        let sel = cinch_select_new();
                        let s_idx = cinch_select_add_send(sel, a, msg);
                        let r_idx = cinch_select_add_recv(sel, b);
                        let winner = cinch_select_wait(sel, MODE_TIMEOUT, 5);
                        let mut out = 0i64;
                        if winner == s_idx {
                            // Committed send: payload must have been consumed.
                            assert_eq!(cinch_select_take_send(sel, s_idx, &mut out), 0);
                        } else if winner == r_idx {
                            if cinch_select_take_recv(sel, r_idx, &mut out) == 1 {
                                rsum.fetch_add(out, AOrd::SeqCst);
                            }
                            assert_eq!(cinch_select_take_send(sel, s_idx, &mut out), 1);
                            assert_eq!(out, msg);
                            ret_sum.fetch_add(out, AOrd::SeqCst);
                        } else {
                            assert_eq!(winner, WAIT_TIMED_OUT);
                            assert_eq!(cinch_select_take_send(sel, s_idx, &mut out), 1);
                            assert_eq!(out, msg);
                            ret_sum.fetch_add(out, AOrd::SeqCst);
                        }
                        rc::cinch_drop(sel);
                    }
                }));
            }

            for t in threads {
                t.join().unwrap();
            }

            // Conservation: every single message was either received once or returned once.
            assert_eq!(
                received_sum.load(AOrd::SeqCst) + returned_sum.load(AOrd::SeqCst),
                expected_sum,
                "message conservation violated under opposing multi-channel select"
            );

            // Stale-waiter freedom & structural invariants on both channels.
            assert_channel_invariants(c1);
            assert_channel_invariants(c2);
            assert!(channel_cell(c1).state.lock().senders.is_empty());
            assert!(channel_cell(c1).state.lock().receivers.is_empty());
            assert!(channel_cell(c2).state.lock().senders.is_empty());
            assert!(channel_cell(c2).state.lock().receivers.is_empty());

            rc::cinch_drop(c1);
            rc::cinch_drop(c2);
        }
    }
}
