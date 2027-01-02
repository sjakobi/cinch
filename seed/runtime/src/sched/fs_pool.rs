//! Lazy bounded async-FS offloader pool (`4..=16` daemon threads exiting
//! after 10 seconds idle).
//!
//! Used automatically on Darwin/non-Linux targets, when `io_uring_setup` fails
//! with `-ENOSYS`/`-EPERM` (container seccomp), or when `CINCH_DISABLE_URING=1`
//! is set. Prevents unbounded thread-per-file-op spawning under bursty disk I/O.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

use crate::park::Parker;

const IDLE_EXIT: Duration = Duration::from_secs(10);

struct Job {
    work: Box<dyn FnOnce() + Send>,
}

struct PoolInner {
    queue: VecDeque<Job>,
    workers: usize,
    idle: usize,
    max_workers: usize,
}

struct Pool {
    inner: Mutex<PoolInner>,
    cv: Condvar,
}

static POOL: OnceLock<Pool> = OnceLock::new();

fn pool() -> &'static Pool {
    POOL.get_or_init(|| {
        let cpus = std::thread::available_parallelism()
            .map(usize::from)
            .unwrap_or(4);
        let max_workers = cpus.clamp(4, 16);
        Pool {
            inner: Mutex::new(PoolInner {
                queue: VecDeque::new(),
                workers: 0,
                idle: 0,
                max_workers,
            }),
            cv: Condvar::new(),
        }
    })
}

fn spawn_worker(p: &'static Pool) {
    let _ = std::thread::Builder::new()
        .name("cinch-fs-pool".into())
        .spawn(move || loop {
            let job = {
                let mut g = p.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.idle += 1;
                loop {
                    if let Some(job) = g.queue.pop_front() {
                        g.idle -= 1;
                        break Some(job);
                    }
                    let (next_g, timeout) =
                        p.cv.wait_timeout(g, IDLE_EXIT).unwrap_or_else(|e| e.into_inner());
                    g = next_g;
                    if timeout.timed_out() && g.queue.is_empty() {
                        g.idle -= 1;
                        g.workers -= 1;
                        break None;
                    }
                }
            };
            let Some(job) = job else {
                return;
            };
            (job.work)();
        });
}

/// Execute `f` on the bounded FS pool while parking the calling fiber cleanly.
/// If cancelled before completion, returns `Err(-9)` while the job finishes
/// safely against its own owned data without touching the fiber's stack.
pub(crate) fn run<R: Send + 'static>(
    deadline_ns: Option<i64>,
    honor_cancel: bool,
    f: impl FnOnce() -> R + Send + 'static,
) -> Result<R, i64> {
    struct Shared<R> {
        done: AtomicBool,
        result: Mutex<Option<R>>,
        waiter: Parker,
    }
    let state = Arc::new(Shared {
        done: AtomicBool::new(false),
        result: Mutex::new(None),
        waiter: crate::park::current(),
    });
    let st = Arc::clone(&state);
    let p = pool();
    {
        let mut g = p.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.queue.push_back(Job {
            work: Box::new(move || {
                let res = f();
                *st.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(res);
                st.done.store(true, Ordering::SeqCst);
                st.waiter.unpark();
            }),
        });
        if g.idle > 0 {
            p.cv.notify_one();
        } else if g.workers < g.max_workers {
            g.workers += 1;
            spawn_worker(p);
        }
    }

    let _waiter_guard = crate::sched::reactor::WaiterGuard::enter();
    loop {
        if state.done.load(Ordering::SeqCst) {
            if let Some(res) = state.result.lock().unwrap_or_else(|e| e.into_inner()).take() {
                return Ok(res);
            }
        }
        if honor_cancel && crate::task::current_task_canceled() {
            return Err(-9);
        }
        match deadline_ns {
            Some(dl) => {
                let rem = dl - crate::platform::cinch_clock_monotonic_ns();
                if rem <= 0 {
                    return Err(-8);
                }
                crate::park::park_timeout_for("fs_pool", Duration::from_nanos(rem as u64));
            }
            None => crate::park::park_for("fs_pool"),
        }
    }
}
