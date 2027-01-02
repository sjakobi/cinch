//! The suspension seam: how an execution context stops running until
//! another one wakes it.
//!
//! Everything in the runtime that waits for an event another context
//! produces (a transaction blocked in `retry`, [`crate::stm`]; a join or
//! a scope's close waiting for a child, [`crate::task`]; `ioSleep`) goes
//! through this module instead of owning a condition variable, so the
//! question "what is suspended, and who resumes it" has one answer.
//!
//! # The contract
//!
//! A [`Parker`] names one execution context. [`current`] is the calling
//! context's, [`park`] suspends the calling context, and
//! [`Parker::unpark`] resumes the context it names. A wake is a token,
//! not a signal:
//!
//! * `unpark` on a context that is not parked leaves one token, and the
//!   context's next `park` consumes it and returns at once. A wake that
//!   races with a park is therefore never lost.
//! * Tokens do not accumulate: two `unpark`s before a `park` leave one.
//! * `park` may return with no `unpark` at all (a spurious wake). Every
//!   caller parks in a loop over its own condition, which it publishes
//!   before parking and the waker sets before unparking.
//!
//! # What a context is
//!
//! One of three things, chosen by [`current`] ([`crate::sched`]):
//!
//! * A fiber: a task body. Parking it gives its worker thread to the
//!   next runnable fiber, and `unpark` makes it runnable again, on
//!   whichever worker takes it. This is what lets one OS thread carry
//!   many tasks that wait for each other.
//! * A helping thread: the program's own thread. While it is parked it
//!   runs fibers itself, and it returns to its own code when its token
//!   arrives.
//! * Any other thread (a parallel pool worker, a thread foreign code
//!   created): it parks as an OS thread.
//!
//! Callers do not know which they have: they only ever name a context
//! and never a thread. A caller that is a fiber may return from a park
//! on a different OS thread than it parked on, so it keeps nothing it
//! derived from a thread-local across the call (the migration rule of
//! [`crate::sched`]).
//!
//! The cooperative backend ([`crate::coop`]) has one thread and bodies
//! that run to completion, so it has no context to switch to. A wait
//! there drains the ready queue instead, and one that still cannot
//! proceed is reported rather than slept on ([`crate::stm`]).

use std::time::Duration;

/// One execution context that can be resumed.
#[derive(Clone)]
pub struct Parker {
    inner: ParkerInner,
}

#[derive(Clone)]
enum ParkerInner {
    Sched(crate::sched::Context),
    Custom(std::sync::Arc<crate::waker::CustomWaker>),
}

impl Parker {
    /// The parker of `context`.
    pub(crate) fn of(context: crate::sched::Context) -> Parker {
        Parker { inner: ParkerInner::Sched(context) }
    }

    /// The parker wrapping a cross-scheduler [`crate::waker::CustomWaker`].
    pub(crate) fn of_waker(waker: std::sync::Arc<crate::waker::CustomWaker>) -> Parker {
        Parker { inner: ParkerInner::Custom(waker) }
    }

    /// Resume the context, or leave it one token if it is not parked.
    pub fn unpark(&self) {
        match &self.inner {
            ParkerInner::Sched(ctx) => ctx.unpark(),
            ParkerInner::Custom(w) => w.wake(),
        }
    }

    /// Whether `other` names the same context.
    pub fn is(&self, other: &Parker) -> bool {
        match (&self.inner, &other.inner) {
            (ParkerInner::Sched(a), ParkerInner::Sched(b)) => a.is(b),
            (ParkerInner::Custom(a), ParkerInner::Custom(b)) => std::sync::Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// The calling context.
pub fn current() -> Parker {
    if let Some(w) = crate::waker::active_waker_override() {
        return Parker::of_waker(w);
    }
    Parker::of(crate::sched::current())
}

/// Suspend the calling context until its token arrives. May return
/// spuriously: the caller rechecks its condition.
pub fn park() {
    park_for("park");
}

pub(crate) fn park_for(reason: &'static str) {
    crate::sched::park(reason);
}

/// [`park`], returning as well once `timeout` has passed. A caller that
/// needs to know which happened reads the clock.
pub fn park_timeout(timeout: Duration) {
    park_timeout_for("park", timeout);
}

pub(crate) fn park_timeout_for(reason: &'static str, timeout: Duration) {
    crate::sched::park_timeout(reason, timeout);
}

/// Accumulator of [`Parker`]s collected while holding a lock, to be resumed
/// once the lock is released.
///
/// Dropping a non-empty `WakeBatch` without calling [`WakeBatch::wake_all`]
/// panics in debug builds (unless already unwinding) and defensively unparks
/// all remaining waiters in release builds (and during unwind) so wakeups can
/// never be silently lost.
#[must_use = "call wake_all() on WakeBatch so queued parkers are not silently dropped"]
pub(crate) struct WakeBatch(Vec<Parker>);

impl WakeBatch {
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }

    pub(crate) fn push(&mut self, p: Parker) {
        self.0.push(p);
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    #[allow(dead_code)]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn wake_all(mut self) {
        for p in self.0.drain(..) {
            p.unpark();
        }
    }
}

impl Drop for WakeBatch {
    fn drop(&mut self) {
        if self.0.is_empty() {
            return;
        }
        for p in self.0.drain(..) {
            p.unpark();
        }
        #[cfg(debug_assertions)]
        if !std::thread::panicking() {
            panic!("WakeBatch dropped with pending Parker(s); call wake_all()");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    #[test]
    fn a_wake_before_the_park_is_kept_as_a_token() {
        current().unpark();
        // Returns at once: the token is consumed. A hang here is the bug.
        park();
    }

    #[test]
    fn a_parked_context_resumes_when_its_condition_is_set() {
        let ready = Arc::new(AtomicBool::new(false));
        let (send, recv) = std::sync::mpsc::channel();
        let waiter = {
            let ready = Arc::clone(&ready);
            std::thread::spawn(move || {
                send.send(current()).unwrap();
                while !ready.load(Ordering::SeqCst) {
                    park();
                }
            })
        };
        let parker = recv.recv().unwrap();
        ready.store(true, Ordering::SeqCst);
        parker.unpark();
        waiter.join().unwrap();
    }

    #[test]
    fn wake_batch_wake_all_unparks_waiters() {
        let ready = Arc::new(AtomicBool::new(false));
        let (send, recv) = std::sync::mpsc::channel();
        let waiter = {
            let ready = Arc::clone(&ready);
            std::thread::spawn(move || {
                send.send(current()).unwrap();
                while !ready.load(Ordering::SeqCst) {
                    park();
                }
            })
        };
        let mut batch = WakeBatch::new();
        assert!(batch.is_empty());
        assert_eq!(batch.len(), 0);
        batch.push(recv.recv().unwrap());
        assert!(!batch.is_empty());
        assert_eq!(batch.len(), 1);
        ready.store(true, Ordering::SeqCst);
        batch.wake_all();
        waiter.join().unwrap();
    }

    #[test]
    fn wake_batch_drop_empty_is_allowed() {
        let batch = WakeBatch::new();
        assert!(batch.is_empty());
        drop(batch);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "WakeBatch dropped with pending Parker(s); call wake_all()")]
    fn wake_batch_drop_non_empty_panics_in_debug() {
        let mut batch = WakeBatch::new();
        batch.push(current());
        drop(batch);
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn wake_batch_drop_non_empty_unparks_in_release() {
        let ready = Arc::new(AtomicBool::new(false));
        let (send, recv) = std::sync::mpsc::channel();
        let waiter = {
            let ready = Arc::clone(&ready);
            std::thread::spawn(move || {
                send.send(current()).unwrap();
                while !ready.load(Ordering::SeqCst) {
                    park();
                }
            })
        };
        let mut batch = WakeBatch::new();
        batch.push(recv.recv().unwrap());
        ready.store(true, Ordering::SeqCst);
        drop(batch);
        waiter.join().unwrap();
    }
}
