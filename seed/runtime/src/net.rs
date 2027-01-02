//! Networking runtime support (P40's networking family): the
//! `cinch_net_*` externs behind the prelude's socket and name-resolution
//! homes (`design/stdlib-parity-ruby.md`'s `Socket`/`Resolv`/`Net::HTTP`
//! entries; the transports P32's OTel export needs).
//!
//! # Boundary convention
//!
//! The platform layer's (`crate::platform`): a `Bytes` argument and a
//! `Bytes` result cross as their word (read through `crate::abi::as_bytes`,
//! freshly boxed through `crate::abi::box_bytes`), ports, handles and
//! byte counts as machine scalars, and a NEGATIVE result is the negated
//! error code of the shared named vocabulary (a refused connection or a
//! broken stream is `IO_ERROR`; a handle that was closed or never
//! existed, and a malformed host or port, are `INVALID_ARGUMENT`).
//! Because platform.rs's codes are the shared vocabulary, this module
//! reads them from there rather than restating them.
//!
//! # The handle table
//!
//! Live sockets live in a `Mutex`-guarded map keyed by a counter value
//! handed out once and never reused (the ownership style of
//! `crate::task`'s scope records), so a handle the caller invented, or
//! one this module already closed, is always `INVALID_ARGUMENT` rather
//! than somebody else's socket. The lock is held only for the lookup: a
//! blocking read or write works on a `try_clone`d dup of the stream, so
//! one socket's blocking call never stalls another's. Closing shuts down
//! both directions of the actual socket before dropping the table's copy,
//! so an outstanding dup read wakes with EOF (or a socket error).
//! Socket descriptors are made nonblocking exactly once, while uniquely
//! owned and before publication. Legacy read/write keep their blocking API
//! by waiting for kernel readiness without a deadline or cancellation.
//! No operation toggles the shared file-description mode of a live dup.
//!
//! # The resolved-address format
//!
//! `cinch_net_resolve` returns a fresh `Bytes` holding one line per
//! resolved address, each spelled `<ip>:<port>` and newline terminated:
//! the `std::net::SocketAddr` text (`127.0.0.1:8080`, and the bracketed
//! `[::1]:8080` for IPv6), UTF-8, in the resolver's order. That is the
//! format the DNS home presents.
//!
//! # Named refusals (boundaries this module does not cross)
//!
//! * plain TCP only: no TLS (a caller that needs it wraps the stream),
//!   no UDP, no listening or accepting (this module is the client side).
//! * legacy connect/read/write are blocking, without cancellation or
//!   deadlines. The separate `*Until` exports use one absolute
//!   `platform::cinch_clock_monotonic_ns` budget and poll the running task's
//!   cancellation between bounded kernel readiness waits. Until connect
//!   accepts only numeric IPv4/IPv6; DNS remains an explicit separate call.
//! * UTF-8 host names only: a host word that is not UTF-8 text is
//!   `INVALID_ARGUMENT` (the resolver takes text; an arbitrary byte name
//!   is not something the platform resolves).
//! * one read, not a filled length: a read returns what one platform
//!   call produced (at most `max` bytes, and fewer when the kernel says
//!   so), never a loop to fill the requested length.
//! * legacy writes retain the platform's signal discipline. Bounded
//!   writes suppress SIGPIPE (per-send on Linux, SO_NOSIGPIPE on Darwin).
//!   Darwin's socket option also protects subsequent legacy writes on
//!   that socket; no process-wide signal disposition is changed.
//!
//! Until-only errors are `TIMED_OUT` (8) and `CANCELLED` (9), in addition
//! to the unchanged platform vocabulary 1..7. A negative deadline is an
//! invalid argument, as is an honor_cancel flag other than 0 or 1.
//! Expiration wins over cancellation when both hold. Flag 1 checks the
//! current task; flag 0 is explicit deadline-only cleanup, not a global mask.
//! Read still returns one available chunk; write completes the whole
//! buffer or reports an error, possibly after a partial transfer. Retrying
//! a failed write must account for that possibility at the protocol layer.
//!
//! The exports are `#[unsafe(no_mangle)]` `cinch_*` externs verified with
//! `nm` by the tests below (the standing runtime rule).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use crate::platform::{io_code, io_code_errno, INVALID_ARGUMENT};

/// A live connected stream socket (TCP or Unix domain).
enum LiveStream {
    Tcp(TcpStream),
    Unix(UnixStream),
}

impl LiveStream {
    fn read_once(&self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            LiveStream::Tcp(s) => (&*s).read(buf),
            LiveStream::Unix(s) => (&*s).read(buf),
        }
    }

    fn write_all_bytes(&self, data: &[u8]) -> std::io::Result<()> {
        match self {
            LiveStream::Tcp(s) => (&*s).write_all(data),
            LiveStream::Unix(s) => (&*s).write_all(data),
        }
    }

    fn set_read_timeout(&self, dur: Option<Duration>) -> std::io::Result<()> {
        match self {
            LiveStream::Tcp(s) => s.set_read_timeout(dur),
            LiveStream::Unix(s) => s.set_read_timeout(dur),
        }
    }

    fn set_write_timeout(&self, dur: Option<Duration>) -> std::io::Result<()> {
        match self {
            LiveStream::Tcp(s) => s.set_write_timeout(dur),
            LiveStream::Unix(s) => s.set_write_timeout(dur),
        }
    }

    fn shutdown(&self, how: Shutdown) -> std::io::Result<()> {
        match self {
            LiveStream::Tcp(s) => s.shutdown(how),
            LiveStream::Unix(s) => s.shutdown(how),
        }
    }

    fn raw_fd(&self) -> i64 {
        match self {
            LiveStream::Tcp(s) => i64::from(s.as_raw_fd()),
            LiveStream::Unix(s) => i64::from(s.as_raw_fd()),
        }
    }
}

/// A live stream listener (TCP or Unix domain).
enum LiveListener {
    Tcp(TcpListener),
    Unix(UnixListener),
}

impl LiveListener {
    fn raw_fd(&self) -> i64 {
        match self {
            LiveListener::Tcp(l) => i64::from(l.as_raw_fd()),
            LiveListener::Unix(l) => i64::from(l.as_raw_fd()),
        }
    }
}

/// The live sockets, by handle word.
static SOCKETS: LazyLock<Mutex<BTreeMap<i64, Arc<LiveStream>>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

/// The live stream listeners, by handle word.
static LISTENERS: LazyLock<Mutex<BTreeMap<i64, Arc<LiveListener>>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

/// The live bound UDP sockets, by handle word.
static UDP_SOCKETS: LazyLock<Mutex<BTreeMap<i64, Arc<UdpSocket>>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

/// The next handle word. Handles are handed out once and never reused,
/// so a stale handle is always invalid rather than live again.
static NEXT_HANDLE: AtomicI64 = AtomicI64::new(1);

/// The handle table (a poisoned lock is recovered: the table's
/// invariant is per-entry, never per-call).
fn table() -> std::sync::MutexGuard<'static, BTreeMap<i64, Arc<LiveStream>>> {
    SOCKETS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The listener handle table.
fn listener_table() -> std::sync::MutexGuard<'static, BTreeMap<i64, Arc<LiveListener>>> {
    LISTENERS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The bound UDP socket table.
fn udp_table() -> std::sync::MutexGuard<'static, BTreeMap<i64, Arc<UdpSocket>>> {
    UDP_SOCKETS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Optional read/write timeouts configured on nonblocking TCP stream handles.
static TCP_TIMEOUTS: LazyLock<Mutex<BTreeMap<i64, (Option<Duration>, Option<Duration>)>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

fn tcp_timeouts_table(
) -> std::sync::MutexGuard<'static, BTreeMap<i64, (Option<Duration>, Option<Duration>)>> {
    TCP_TIMEOUTS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Make a uniquely owned TCP stream nonblocking before publication; Unix
/// domain streams stay blocking for native kernel socket timeouts.
fn insert(stream: LiveStream) -> i64 {
    if let LiveStream::Tcp(ref s) = stream {
        if let Err(error) = s.set_nonblocking(true) {
            return -io_code(&error);
        }
    }
    insert_nonblocking(stream)
}

/// Publish a uniquely owned stream whose nonblocking mode is already set.
fn insert_nonblocking(stream: LiveStream) -> i64 {
    let h = NEXT_HANDLE.fetch_add(1, Ordering::SeqCst);
    table().insert(h, Arc::new(stream));
    h
}

/// Take ownership of a bound listener and answer its handle word.
fn insert_listener(listener: LiveListener) -> i64 {
    let h = NEXT_HANDLE.fetch_add(1, Ordering::SeqCst);
    listener_table().insert(h, Arc::new(listener));
    h
}

/// Take ownership of a bound UDP socket and answer its handle word.
fn insert_udp(sock: UdpSocket) -> i64 {
    let h = NEXT_HANDLE.fetch_add(1, Ordering::SeqCst);
    udp_table().insert(h, Arc::new(sock));
    h
}

/// A shared handle reference to a live stream, or `None` when the handle is
/// not live. Reading and writing through the `Arc` keeps the canonical fd
/// number stable for reactor registration while releasing the table lock.
fn dup(h: i64) -> Option<Arc<LiveStream>> {
    table().get(&h).cloned()
}

/// A shared handle reference to a live listener so blocking `accept` runs outside the lock.
fn dup_listener(h: i64) -> Option<Arc<LiveListener>> {
    listener_table().get(&h).cloned()
}

/// A shared handle reference to a live UDP socket so blocking `recv_from`/`send_to` runs outside the lock.
fn dup_udp(h: i64) -> Option<Arc<UdpSocket>> {
    udp_table().get(&h).cloned()
}

/// A port word: the `u16` range only.
fn port_of(port: i64) -> Option<u16> {
    u16::try_from(port).ok()
}

/// The UTF-8 host text of a `Bytes` word, or `None` when the word does
/// not hold UTF-8. A word that is not a `Bytes` word is the undefined
/// value fault path, as for every `Bytes` intrinsic.
unsafe fn host_of<'a>(word: i64) -> Option<&'a str> {
    std::str::from_utf8(unsafe { crate::abi::as_bytes(word) }.as_slice()).ok()
}

/// Net-only named errors: keep platform's shared 1..7 vocabulary unchanged.
const TIMED_OUT: i64 = 8;
const CANCELLED: i64 = 9;
/// A kernel readiness timeout, not a sleep or a new connection attempt.
const CANCEL_QUANTUM_NS: i64 = 20_000_000;

struct Budget {
    deadline: i64,
    honor_cancel: bool,
    #[cfg(test)]
    wait_handle: i64,
}

impl Budget {
    fn new(deadline: i64, honor_cancel: i64) -> Result<Self, i64> {
        if deadline < 0 || !matches!(honor_cancel, 0 | 1) {
            return Err(-INVALID_ARGUMENT);
        }
        let budget = Self {
            deadline,
            honor_cancel: honor_cancel == 1,
            #[cfg(test)]
            wait_handle: 0,
        };
        budget.remaining()?;
        Ok(budget)
    }

    fn remaining(&self) -> Result<i64, i64> {
        if self.honor_cancel {
            // A helping thread may be driving this fiber while waiting on its
            // scope. Let its join observe a failed sibling and request cancel.
            crate::sched::yield_now();
        }
        let now = crate::platform::cinch_clock_monotonic_ns();
        if now >= self.deadline {
            return Err(-TIMED_OUT);
        }
        if self.honor_cancel && crate::task::current_task_canceled() {
            return Err(-CANCELLED);
        }
        Ok(self.deadline - now)
    }

    #[cfg(test)]
    fn with_handle(mut self, handle: i64) -> Self {
        self.wait_handle = handle;
        self
    }

    fn wait(&self, fd: i64, write: bool) -> Result<(), i64> {
        #[cfg(test)]
        deadline_tests::notify_wait(self.wait_handle);

        // 1. M:N Work-Stealing Fiber: edge-triggered readiness reactor (0 blocking threads).
        #[cfg(not(target_family = "wasm"))]
        if crate::sched::is_fiber_context() {
            return crate::sched::reactor::wait_ready(
                fd,
                write,
                Some(self.deadline),
                self.honor_cancel,
            );
        }

        // 2. 1:1 OS Thread with cancel interrupt fd (`eventfd` on Linux, `pipe` on Darwin).
        #[cfg(not(target_family = "wasm"))]
        if self.honor_cancel {
            if let Some(res) = wait_os_thread_interruptible(fd, write, Some(self.deadline)) {
                return res;
            }
        }

        // 3. Direct / fallback wait (no sched::blocking overhead when not on a fiber).
        loop {
            let timeout = self.remaining()?.min(CANCEL_QUANTUM_NS);
            let (ready, err) = crate::sys::tcp_wait(fd, write, timeout);
            // The wait may have ended at the deadline or after cancellation.
            self.remaining()?;
            if ready > 0 {
                return Ok(());
            }
            if ready < 0 && err != crate::sys::EINTR {
                return Err(-io_code_errno(err));
            }
        }
    }
}

/// Lazily allocate a per-task cancel interrupt descriptor and wait in `ppoll`/`poll`
/// for instant `< 1 µs` cancellation on 1:1 OS threads (no 20 ms `CANCEL_QUANTUM_NS`).
#[cfg(not(target_family = "wasm"))]
fn wait_os_thread_interruptible(
    fd: i64,
    write: bool,
    deadline_ns: Option<i64>,
) -> Option<Result<(), i64>> {
    if !crate::waker::is_os_threads() {
        return None;
    }
    let task = crate::task::current_task()?;
    if task.is_canceled() {
        return Some(Err(-CANCELLED));
    }

    #[cfg(target_os = "linux")]
    let (read_fd, write_fd) = {
        let (efd, _) = crate::sys::eventfd_nonblock();
        if efd < 0 {
            return None;
        }
        (efd, efd)
    };
    #[cfg(target_os = "macos")]
    let (read_fd, write_fd) = {
        let Ok((r, w)) = crate::sys::pipe_nonblock() else {
            return None;
        };
        (i64::from(r), i64::from(w))
    };
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    return None;

    struct CancelFdGuard {
        read_fd: i64,
        write_fd: i64,
    }
    impl Drop for CancelFdGuard {
        fn drop(&mut self) {
            let _ = crate::sys::close(self.read_fd);
            if self.write_fd != self.read_fd {
                let _ = crate::sys::close(self.write_fd);
            }
        }
    }
    let _guard = CancelFdGuard { read_fd, write_fd };

    let hook_res = task.register_cancel_hook(Box::new(move || {
        let one = 1u64.to_ne_bytes();
        let _ = crate::sys::write(write_fd, &one);
    }));
    let Ok(hook_id) = hook_res else {
        return Some(Err(-CANCELLED));
    };

    let outcome = loop {
        if task.is_canceled() {
            break Err(-CANCELLED);
        }
        let timeout_ns = match deadline_ns {
            Some(dl) => {
                let rem = dl - crate::platform::cinch_clock_monotonic_ns();
                if rem <= 0 {
                    break Err(-TIMED_OUT);
                }
                rem
            }
            None => -1,
        };
        let (ready, err) =
            crate::sys::poll_wait_interruptible(fd, write, read_fd, timeout_ns);
        if ready == 2 || task.is_canceled() {
            break Err(-CANCELLED);
        }
        if ready == 1 {
            break Ok(());
        }
        if ready == 0 {
            if deadline_ns.is_some() {
                break Err(-TIMED_OUT);
            }
            continue;
        }
        if err != crate::sys::EINTR {
            break Err(-io_code_errno(err));
        }
    };

    let _ = task.unregister_cancel_hook(hook_id);
    Some(outcome)
}

fn connect_until(ip: IpAddr, port: u16, budget: &Budget) -> Result<TcpStream, i64> {
    budget.remaining()?;
    let (fd, err) = crate::sys::tcp_socket(ip.is_ipv6());
    if fd < 0 {
        return Err(-io_code_errno(err));
    }
    // The new descriptor is uniquely owned, including on every error path.
    let socket = unsafe { OwnedFd::from_raw_fd(fd as i32) };
    let (result, err) = match ip {
        IpAddr::V4(ip) => crate::sys::tcp_connect(fd, &ip.octets(), port),
        IpAddr::V6(ip) => crate::sys::tcp_connect(fd, &ip.octets(), port),
    };
    if result < 0 {
        if err != crate::sys::EINPROGRESS && err != crate::sys::EINTR {
            return Err(-io_code_errno(err));
        }
        budget.wait(fd, true)?;
        let (error, err) = crate::sys::tcp_error(fd);
        if error < 0 {
            return Err(-io_code_errno(err));
        }
        if error != 0 {
            return Err(-io_code_errno(error));
        }
    }
    let stream = TcpStream::from(socket);
    // Keep O_NONBLOCK for the stream's entire published lifetime. Darwin
    // MSG_DONTWAIT alone does not prevent sosend's buffer-space wait.
    budget.remaining()?;
    Ok(stream)
}

/// Numeric-only TCP connect under an absolute monotonic deadline.
/// No resolver is entered, and exactly one socket/connect is attempted.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_tcp_connect_until(host: i64, port: i64, deadline: i64, honor_cancel: i64) -> i64 {
    let Some(name) = (unsafe { host_of(host) }) else {
        return -INVALID_ARGUMENT;
    };
    let (Ok(ip), Some(port)) = (name.parse::<IpAddr>(), port_of(port)) else {
        return -INVALID_ARGUMENT;
    };
    let budget = match Budget::new(deadline, honor_cancel) {
        Ok(budget) => budget,
        Err(error) => return error,
    };
    match connect_until(ip, port, &budget) {
        Ok(stream) => insert_nonblocking(LiveStream::Tcp(stream)),
        Err(error) => error,
    }
}

fn read_until(stream: &TcpStream, buf: &mut [u8], budget: &Budget) -> Result<usize, i64> {
    let fd = i64::from(stream.as_raw_fd());
    loop {
        budget.remaining()?;
        let (n, err) = crate::sys::tcp_recv(fd, buf);
        if n >= 0 {
            return Ok(n as usize);
        }
        if err == crate::sys::EWOULDBLOCK {
            budget.wait(fd, false)?;
        } else if err != crate::sys::EINTR {
            return Err(-io_code_errno(err));
        }
    }
}

/// One available read chunk (or EOF) under the same absolute clock budget.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_read_until(h: i64, max: i64, deadline: i64, honor_cancel: i64) -> i64 {
    let Ok(max) = usize::try_from(max) else {
        return -INVALID_ARGUMENT;
    };
    if max == 0 {
        return -INVALID_ARGUMENT;
    }
    let budget = match Budget::new(deadline, honor_cancel) {
        Ok(budget) => budget,
        Err(error) => return error,
    };
    let Some(s) = dup(h) else {
        return -INVALID_ARGUMENT;
    };
    let LiveStream::Tcp(ref stream) = *s else {
        return -INVALID_ARGUMENT;
    };
    #[cfg(test)]
    let budget = budget.with_handle(h);
    let mut buf = vec![0u8; max];
    match read_until(stream, &mut buf, &budget) {
        Ok(n) => {
            buf.truncate(n);
            crate::abi::box_bytes(crate::bytes::Bytes::from(buf))
        }
        Err(error) => error,
    }
}

fn write_until(stream: &TcpStream, data: &[u8], budget: &Budget) -> Result<usize, i64> {
    let fd = i64::from(stream.as_raw_fd());
    budget.remaining()?;
    let (result, err) = crate::sys::tcp_prepare_write(fd);
    if result < 0 {
        return Err(-io_code_errno(err));
    }
    let mut written = 0;
    while written < data.len() {
        // Successful partial sends do not create a fresh timeout.
        budget.remaining()?;
        let (n, err) = crate::sys::tcp_send(fd, &data[written..]);
        if n > 0 {
            written += n as usize;
        } else if n == 0 {
            return Err(-crate::platform::IO_ERROR);
        } else if err == crate::sys::EWOULDBLOCK {
            budget.wait(fd, true)?;
        } else if err != crate::sys::EINTR {
            return Err(-io_code_errno(err));
        }
    }
    Ok(written)
}

/// Write the whole buffer with one deadline across all partial sends.
/// Errors do not imply that zero bytes reached the peer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_write_until(h: i64, data: i64, deadline: i64, honor_cancel: i64) -> i64 {
    let budget = match Budget::new(deadline, honor_cancel) {
        Ok(budget) => budget,
        Err(error) => return error,
    };
    let Some(s) = dup(h) else {
        return -INVALID_ARGUMENT;
    };
    let LiveStream::Tcp(ref stream) = *s else {
        return -INVALID_ARGUMENT;
    };
    let data = unsafe { crate::abi::as_bytes(data) }.as_slice();
    #[cfg(test)]
    let budget = budget.with_handle(h);
    match write_until(stream, data, &budget) {
        Ok(n) => n as i64,
        Err(error) => error,
    }
}

/// Legacy operations remain blocking, but never put a shared socket back
/// into blocking descriptor mode. Only this wait is unbounded unless a
/// `cinch_net_set_*_timeout` deadline is active on the handle.
fn wait_blocking(fd: i64, write: bool) -> Result<(), i64> {
    #[cfg(not(target_family = "wasm"))]
    if crate::sched::is_fiber_context() {
        return crate::sched::reactor::wait_ready(fd, write, None, false);
    }
    loop {
        let (ready, err) = crate::sys::tcp_wait(fd, write, -1);
        if ready > 0 {
            return Ok(());
        }
        if ready < 0 && err != crate::sys::EINTR {
            return Err(-io_code_errno(err));
        }
    }
}

fn wait_with_timeout(fd: i64, write: bool, deadline_ns: i64) -> Result<(), i64> {
    #[cfg(not(target_family = "wasm"))]
    if crate::sched::is_fiber_context() {
        return crate::sched::reactor::wait_ready(fd, write, Some(deadline_ns), false);
    }
    loop {
        let rem = deadline_ns - crate::platform::cinch_clock_monotonic_ns();
        if rem <= 0 {
            return Err(-TIMED_OUT);
        }
        let (ready, err) = crate::sys::tcp_wait(fd, write, rem);
        if ready > 0 {
            return Ok(());
        }
        if ready == 0 {
            return Err(-TIMED_OUT);
        }
        if err != crate::sys::EINTR {
            return Err(-io_code_errno(err));
        }
    }
}

fn read_blocking(stream: &TcpStream, buf: &mut [u8], handle: i64) -> Result<usize, i64> {
    let fd = i64::from(stream.as_raw_fd());
    let deadline_ns = tcp_timeouts_table()
        .get(&handle)
        .and_then(|t| t.0)
        .map(|d| {
            crate::platform::cinch_clock_monotonic_ns()
                .saturating_add(i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        });
    loop {
        let (n, err) = crate::sys::read(fd, buf);
        if n >= 0 {
            return Ok(n as usize);
        }
        if err == crate::sys::EWOULDBLOCK {
            #[cfg(test)]
            deadline_tests::notify_wait(handle);
            match deadline_ns {
                Some(dl) => wait_with_timeout(fd, false, dl)?,
                None => wait_blocking(fd, false)?,
            }
        } else if err != crate::sys::EINTR {
            return Err(-io_code_errno(err));
        }
    }
}

#[cfg(test)]
mod deadline_tests {
    use super::*;
    use std::io::Read;
    use std::sync::mpsc::{self, Sender};
    use std::time::Duration;

    const ACK_TIMEOUT: Duration = Duration::from_secs(2);
    static WAITING: LazyLock<Mutex<BTreeMap<i64, Sender<()>>>> =
        LazyLock::new(|| Mutex::new(BTreeMap::new()));
    type TaskReport = Result<Vec<i64>, &'static str>;
    static OUTCOMES: LazyLock<Mutex<BTreeMap<i64, Sender<TaskReport>>>> =
        LazyLock::new(|| Mutex::new(BTreeMap::new()));

    // Test-only observation at a real WouldBlock -> readiness wait. No
    // timing guess determines when cancellation or close may proceed.
    pub(super) fn notify_wait(handle: i64) {
        let sender = WAITING.lock().unwrap_or_else(|e| e.into_inner()).remove(&handle);
        if let Some(sender) = sender {
            let _ = sender.send(());
        }
    }

    fn bytes(data: &[u8]) -> i64 {
        crate::abi::box_bytes(crate::bytes::Bytes::from(data.to_vec()))
    }

    fn deadline(ms: i64) -> i64 {
        crate::platform::cinch_clock_monotonic_ns().saturating_add(ms * 1_000_000)
    }

    type Stub = unsafe extern "C" fn(i64, i64, *mut i64) -> i64;

    fn task_closure(stub: Stub, handle: i64) -> i64 {
        let closure = unsafe { crate::abi::cinch_alloc_shaped(32,
            i64::from(crate::block::KIND_CLOSURE), i64::from(crate::block::shape_field(0, 0))) }.cast::<i64>();
        unsafe {
            closure.write(stub as *const () as usize as i64);
            // The saved scalar counts as one filled argument. Allocation,
            // scan and deallocation all derive the payload from this count.
            closure.add(1).write(2);
            closure.add(2).write(1);
            closure.add(3).write(handle);
        }
        closure as i64
    }

    fn task_result() -> i64 {
        let result = unsafe { crate::abi::cinch_alloc_ctor_tagged(8, crate::task::TASK_OK_TAG, 0) };
        unsafe { result.cast::<i64>().write(0) };
        result as i64
    }

    fn pair(ip: &str) -> (i64, TcpStream) {
        let listener = TcpListener::bind((ip, 0)).expect("bind loopback");
        let h = unsafe {
            cinch_net_tcp_connect_until(bytes(ip.as_bytes()),
                i64::from(listener.local_addr().unwrap().port()), deadline(1000), 1)
        };
        assert!(h > 0, "numeric connect: {h}");
        let (peer, _) = listener.accept().expect("accept loopback");
        (h, peer)
    }

    #[test]
    fn until_numeric_ipv4_ipv6_and_argument_errors() {
        for ip in ["127.0.0.1", "::1"] {
            let (h, mut peer) = pair(ip);
            let data = bytes(b"ping");
            assert_eq!(unsafe { cinch_net_write_until(h, data, deadline(1000), 1) }, 4);
            let mut got = [0u8; 4];
            peer.read_exact(&mut got).unwrap();
            assert_eq!(&got, b"ping");
            peer.write_all(b"!").unwrap();
            let reply = unsafe { cinch_net_read_until(h, 1, deadline(1000), 1) };
            assert!(reply > 0, "bounded read: {reply}");
            assert_eq!(unsafe { crate::abi::as_bytes(reply) }.as_slice(), b"!");
            peer.shutdown(Shutdown::Write).unwrap();
            let eof = unsafe { cinch_net_read_until(h, 1, deadline(1000), 1) };
            assert!(eof > 0, "EOF: {eof}");
            assert!(unsafe { crate::abi::as_bytes(eof) }.as_slice().is_empty());
            let host = bytes(ip.as_bytes());
            let expired = crate::platform::cinch_clock_monotonic_ns();
            for honor_cancel in [0, 1] {
                assert_eq!(unsafe { cinch_net_tcp_connect_until(host, 1, expired, honor_cancel) }, -TIMED_OUT);
                assert_eq!(unsafe { cinch_net_read_until(h, 1, expired, honor_cancel) }, -TIMED_OUT);
                assert_eq!(unsafe { cinch_net_write_until(h, data, expired, honor_cancel) }, -TIMED_OUT);
                assert_eq!(unsafe { cinch_net_read_until(h, 1, -1, honor_cancel) }, -INVALID_ARGUMENT);
            }
            for honor_cancel in [-1, 2] {
                assert_eq!(unsafe { cinch_net_tcp_connect_until(host, 1, deadline(1000), honor_cancel) }, -INVALID_ARGUMENT);
                assert_eq!(unsafe { cinch_net_read_until(h, 1, deadline(1000), honor_cancel) }, -INVALID_ARGUMENT);
                assert_eq!(unsafe { cinch_net_write_until(h, data, deadline(1000), honor_cancel) }, -INVALID_ARGUMENT);
            }
            assert_eq!(unsafe { cinch_net_read_until(h, 0, deadline(1000), 1) }, -INVALID_ARGUMENT);
            assert_eq!(cinch_net_close(h), 0);
            assert_eq!(unsafe { cinch_net_read_until(h, 1, deadline(1000), 1) }, -INVALID_ARGUMENT);
            assert_eq!(unsafe { cinch_net_write_until(h, data, deadline(1000), 1) }, -INVALID_ARGUMENT);
        }
        assert_eq!(unsafe { cinch_net_tcp_connect_until(bytes(b"localhost"), 1, deadline(1000), 1) }, -INVALID_ARGUMENT);
        assert_eq!(unsafe { cinch_net_tcp_connect_until(bytes(b"127.0.0.1"), -1, deadline(1000), 1) }, -INVALID_ARGUMENT);
        assert_eq!(unsafe { cinch_net_tcp_connect_until(bytes(b"127.0.0.1"), 1, -1, 1) }, -INVALID_ARGUMENT);
    }

    #[test]
    fn until_stalled_read_does_not_serialize_other_sockets() {
        let (h, _held_peer) = pair("127.0.0.1");
        let (ready_tx, ready_rx) = mpsc::channel();
        WAITING.lock().unwrap().insert(h, ready_tx);
        let reader = std::thread::spawn(move || unsafe { cinch_net_read_until(h, 1, deadline(250), 1) });
        ready_rx.recv_timeout(ACK_TIMEOUT).expect("reader reached readiness wait");
        let (other, mut peer) = pair("127.0.0.1");
        peer.write_all(b"x").unwrap();
        let word = unsafe { cinch_net_read_until(other, 1, deadline(100), 1) };
        assert!(word > 0, "independent socket read: {word}");
        assert_eq!(unsafe { crate::abi::as_bytes(word) }.as_slice(), b"x");
        assert_eq!(cinch_net_close(other), 0);
        assert_eq!(reader.join().unwrap(), -TIMED_OUT);
        assert_eq!(cinch_net_close(h), 0);
    }

    #[test]
    fn until_partial_write_spends_one_absolute_budget() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        // The receive window is inherited from the listener, so no race
        // with a post-connect socket-option change can enlarge this test.
        assert_eq!(crate::sys::tcp_buffer(i64::from(listener.as_raw_fd()), false, 4096), (0, 0));
        let host = bytes(b"127.0.0.1");
        let h = unsafe { cinch_net_tcp_connect_until(host,
            i64::from(listener.local_addr().unwrap().port()), deadline(1000), 1) };
        assert!(h > 0, "connect: {h}");
        let (mut peer, _) = listener.accept().unwrap();
        let s = dup(h).unwrap();
        let LiveStream::Tcp(ref stream) = *s else {
            panic!("expected tcp stream");
        };
        assert_eq!(crate::sys::tcp_buffer(i64::from(stream.as_raw_fd()), true, 4096), (0, 0));
        drop(s);
        let payload = vec![0x5au8; 1024 * 1024];
        let word = bytes(&payload);
        let budget = deadline(100);
        assert_eq!(unsafe { cinch_net_write_until(h, word, budget, 1) }, -TIMED_OUT);
        // Reusing the same budget cannot grant even a one-byte retry.
        assert_eq!(unsafe { cinch_net_write_until(h, bytes(b"x"), budget, 1) }, -TIMED_OUT);
        assert_eq!(cinch_net_close(h), 0);
        peer.set_read_timeout(Some(ACK_TIMEOUT)).unwrap();
        let mut received = Vec::new();
        peer.read_to_end(&mut received).unwrap();
        assert!(!received.is_empty(), "no successful partial transfer");
        assert!(received.len() < payload.len(), "write unexpectedly completed");
        assert!(received.iter().all(|&byte| byte == 0x5a));
    }

    #[test]
    fn close_interrupts_a_live_legacy_dup_read() {
        let (h, _held_peer) = pair("127.0.0.1");
        // Hold an actual Arc handle reference and synchronize on its WouldBlock/readiness
        // wait before closing. A raw nonblocking read alone would return
        // EAGAIN immediately and would not test the legacy blocking API.
        let s = dup(h).unwrap();
        assert!(matches!(*s, LiveStream::Tcp(_)), "expected tcp stream");
        let (entered_tx, entered_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        WAITING.lock().unwrap().insert(h, entered_tx);
        let reader = std::thread::spawn(move || {
            let LiveStream::Tcp(ref stream) = *s else { unreachable!() };
            let mut buf = [0u8; 1];
            let result = read_blocking(stream, &mut buf, h);
            done_tx.send(result).unwrap();
        });
        entered_rx.recv_timeout(ACK_TIMEOUT).unwrap();
        assert_eq!(cinch_net_close(h), 0);
        let result = done_rx.recv_timeout(ACK_TIMEOUT).expect("shutdown woke dup read");
        assert!(matches!(result, Ok(0) | Err(_)), "shutdown read returned {result:?}");
        reader.join().unwrap();
        assert_eq!(cinch_net_close(h), -INVALID_ARGUMENT);
    }

    #[test]
    fn bounded_write_reports_closed_socket_without_sigpipe() {
        let (h, _held_peer) = pair("127.0.0.1");
        dup(h).unwrap().shutdown(Shutdown::Both).unwrap();
        let result = unsafe { cinch_net_write_until(h, bytes(b"x"), deadline(1000), 1) };
        assert!(result < 0 && result != -TIMED_OUT && result != -CANCELLED,
            "closed socket must report a named I/O error: {result}");
        assert_eq!(cinch_net_close(h), 0);
    }

    // A genuine Cinch apply-stub ABI closure. Only an uncounted socket
    // handle is saved: no Rust closure capture, native pointer payload or
    // closure transmute crosses the structured-task boundary.
    unsafe extern "C" fn cancel_and_cleanup(closure: i64, _argc: i64, _argv: *mut i64) -> i64 {
        let h = unsafe { *((closure as *const i64).add(3)) };
        unsafe { crate::rc::cinch_drop(closure) };
        let sender = OUTCOMES.lock().unwrap_or_else(|e| e.into_inner()).remove(&h);
        let mut observed = Vec::new();
        observed.push(unsafe { cinch_net_read_until(h, 1, i64::MAX, 1) });
        observed.push(unsafe { cinch_net_read_until(h, 1, i64::MAX, 1) });
        observed.push(unsafe { cinch_net_write_until(h, bytes(b"not sent"), i64::MAX, 1) });
        observed.push(unsafe { cinch_net_tcp_connect_until(bytes(b"127.0.0.1"), 1, i64::MAX, 1) });
        let cleanup_deadline = deadline(1000);
        observed.push(unsafe { cinch_net_write_until(h, bytes(b"leave"), cleanup_deadline, 0) });
        let ack = unsafe { cinch_net_read_until(h, 1, cleanup_deadline, 0) };
        let ack_matches = ack > 0 && unsafe { crate::abi::as_bytes(ack) }.as_slice() == b"!";
        observed.push(if ack_matches { 1 } else { ack });
        let expired = crate::platform::cinch_clock_monotonic_ns();
        observed.push(unsafe { cinch_net_read_until(h, 1, expired, 0) });
        observed.push(unsafe { cinch_net_write_until(h, bytes(b"x"), expired, 0) });
        observed.push(unsafe { cinch_net_tcp_connect_until(bytes(b"127.0.0.1"), 1, expired, 0) });
        if let Some(sender) = sender {
            let report = if ack > 0 && !ack_matches {
                Err("deadline-only cleanup returned the wrong acknowledgment byte")
            } else {
                Ok(observed)
            };
            // A failed test may already have dropped its receiver. Never
            // unwind a Rust panic through the extern-C task/fiber boundary.
            let _ = sender.send(report);
        }
        task_result()
    }

    #[test]
    fn scope_cancel_interrupts_wait_and_joins_deadline_only_cleanup() {
        let (h, mut peer) = pair("127.0.0.1");
        let (ready_tx, ready_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        WAITING.lock().unwrap().insert(h, ready_tx);
        OUTCOMES.lock().unwrap().insert(h, done_tx);
        let peer_thread = std::thread::spawn(move || {
            peer.set_read_timeout(Some(ACK_TIMEOUT)).unwrap();
            let mut leave = [0u8; 5];
            peer.read_exact(&mut leave).unwrap();
            assert_eq!(&leave, b"leave");
            peer.write_all(b"!").unwrap();
        });
        let scope = crate::abi::cinch_scope_open();
        let closure = task_closure(cancel_and_cleanup, h);
        unsafe { crate::abi::cinch_task_spawn(scope, closure) };
        let readiness = ready_rx.recv_timeout(ACK_TIMEOUT);
        // Always cancel and join, including a setup/ready failure: every
        // spawned body runs, even if cancellation reaches it before entry.
        let closed_scope = unsafe { crate::abi::cinch_scope_close(scope) };
        let outcome = done_rx.recv_timeout(ACK_TIMEOUT);
        let peer_result = peer_thread.join();
        let closed_socket = cinch_net_close(h);
        assert_eq!(closed_scope, 0);
        readiness.expect("task stalled in actual socket wait");
        assert_eq!(outcome.expect("task reported after scope join")
            .expect("task cleanup diagnostic"),
            vec![-CANCELLED, -CANCELLED, -CANCELLED, -CANCELLED, 5, 1,
                -TIMED_OUT, -TIMED_OUT, -TIMED_OUT]);
        peer_result.expect("cleanup peer acknowledged");
        assert_eq!(closed_socket, 0);
    }

    unsafe extern "C" fn cancel_stalled_write(closure: i64, _argc: i64, _argv: *mut i64) -> i64 {
        let h = unsafe { *((closure as *const i64).add(3)) };
        unsafe { crate::rc::cinch_drop(closure) };
        let sender = OUTCOMES.lock().unwrap_or_else(|e| e.into_inner()).remove(&h);
        let payload = crate::abi::box_bytes(crate::bytes::Bytes::from(vec![0x5au8; 1024 * 1024]));
        let status = unsafe { cinch_net_write_until(h, payload, i64::MAX, 1) };
        if let Some(sender) = sender {
            let _ = sender.send(Ok(vec![status]));
        }
        task_result()
    }

    #[test]
    fn scope_cancel_interrupts_a_partially_written_socket() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        assert_eq!(crate::sys::tcp_buffer(i64::from(listener.as_raw_fd()), false, 4096), (0, 0));
        let h = unsafe { cinch_net_tcp_connect_until(bytes(b"127.0.0.1"),
            i64::from(listener.local_addr().unwrap().port()), deadline(1000), 1) };
        assert!(h > 0, "connect: {h}");
        let (_held_peer, _) = listener.accept().unwrap();
        let s = dup(h).unwrap();
        let LiveStream::Tcp(ref stream) = *s else {
            panic!("expected tcp stream");
        };
        assert_eq!(crate::sys::tcp_buffer(i64::from(stream.as_raw_fd()), true, 4096), (0, 0));
        drop(s);
        let (ready_tx, ready_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        WAITING.lock().unwrap().insert(h, ready_tx);
        OUTCOMES.lock().unwrap().insert(h, done_tx);
        let scope = crate::abi::cinch_scope_open();
        let closure = task_closure(cancel_stalled_write, h);
        unsafe { crate::abi::cinch_task_spawn(scope, closure) };
        let readiness = ready_rx.recv_timeout(ACK_TIMEOUT);
        let closed_scope = unsafe { crate::abi::cinch_scope_close(scope) };
        let outcome = done_rx.recv_timeout(ACK_TIMEOUT);
        let closed_socket = cinch_net_close(h);
        assert_eq!(closed_scope, 0);
        readiness.expect("write reached kernel backpressure");
        assert_eq!(outcome.expect("task reported after scope join")
            .expect("task write diagnostic"), vec![-CANCELLED]);
        assert_eq!(closed_socket, 0);
    }

    #[test]
    fn legacy_write_blocks_through_backpressure_then_until_read_still_works() {
        const LEN: usize = 1024 * 1024;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        assert_eq!(crate::sys::tcp_buffer(i64::from(listener.as_raw_fd()), false, 4096), (0, 0));
        // Exercise publication through the legacy connector too, not only
        // the socket born nonblocking in connect_until.
        let h = unsafe { cinch_net_tcp_connect(bytes(b"127.0.0.1"),
            i64::from(listener.local_addr().unwrap().port())) };
        assert!(h > 0, "legacy connect: {h}");
        let (mut peer, _) = listener.accept().unwrap();
        let s = dup(h).unwrap();
        let LiveStream::Tcp(ref stream) = *s else {
            panic!("expected tcp stream");
        };
        assert_eq!(crate::sys::tcp_buffer(i64::from(stream.as_raw_fd()), true, 4096), (0, 0));
        drop(s);
        let payload = crate::abi::box_bytes(crate::bytes::Bytes::from(vec![0x5au8; LEN]));
        let (ready_tx, ready_rx) = mpsc::channel();
        WAITING.lock().unwrap().insert(h, ready_tx);
        let writer = std::thread::spawn(move || unsafe { cinch_net_write(h, payload) });
        let readiness = ready_rx.recv_timeout(ACK_TIMEOUT);
        let peer_thread = std::thread::spawn(move || {
            peer.set_read_timeout(Some(ACK_TIMEOUT)).unwrap();
            let mut received = vec![0u8; LEN];
            peer.read_exact(&mut received).unwrap();
            assert!(received.iter().all(|&byte| byte == 0x5a));
            peer.write_all(b"!").unwrap();
        });
        let written = writer.join().unwrap();
        let reply = unsafe { cinch_net_read_until(h, 1, deadline(1000), 1) };
        let closed = cinch_net_close(h);
        let peer_result = peer_thread.join();
        readiness.expect("legacy write waited for kernel backpressure");
        assert_eq!(written, LEN as i64);
        assert!(reply > 0, "Until read after legacy write: {reply}");
        assert_eq!(unsafe { crate::abi::as_bytes(reply) }.as_slice(), b"!");
        assert_eq!(closed, 0);
        peer_result.expect("peer received every legacy-written byte");
    }
}

/// Raw OS filesystem path from a `Bytes` word.
unsafe fn path_of(word: i64) -> Option<std::path::PathBuf> {
    let bytes = unsafe { crate::abi::as_bytes(word) }.as_slice();
    if bytes.is_empty() || bytes.contains(&0) {
        return None;
    }
    Some(std::path::PathBuf::from(std::ffi::OsString::from_vec(bytes.to_vec())))
}

/// Decode a millisecond timeout (`0` clears timeout, negative is invalid).
fn timeout_of(ms: i64) -> Option<Option<Duration>> {
    if ms < 0 {
        None
    } else if ms == 0 {
        Some(None)
    } else {
        Some(Some(Duration::from_millis(ms as u64)))
    }
}

/// Connect to `host` (a `Bytes` word of UTF-8 host text) at `port`
/// (0..=65535) over TCP: a live socket handle, or the negated error
/// code. The name goes through the platform resolver
/// (`std::net::TcpStream::connect` over `(host, port)`), so a name that
/// does not resolve and a connection the peer refuses are reported as
/// errors. This legacy API is explicitly blocking, including resolution.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_tcp_connect(host: i64, port: i64) -> i64 {
    #[cfg(not(target_family = "wasm"))]
    if let Some(res) = crate::waker::try_call_driver_hook(crate::waker::DRIVER_SLOT_TCP_CONNECT, host, port, 0) {
        return res;
    }
    let Some(name) = (unsafe { host_of(host) }) else {
        return -INVALID_ARGUMENT;
    };
    let Some(port) = port_of(port) else {
        return -INVALID_ARGUMENT;
    };
    match TcpStream::connect((name, port)) {
        Ok(s) => insert(LiveStream::Tcp(s)),
        Err(e) => -io_code(&e),
    }
}

/// Connect to `host` at `port` over TCP with a connect timeout in milliseconds
/// (`0` disables timeout): a live socket handle, or the negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_tcp_connect_timeout(host: i64, port: i64, timeout_ms: i64) -> i64 {
    let Some(name) = (unsafe { host_of(host) }) else {
        return -INVALID_ARGUMENT;
    };
    let Some(port) = port_of(port) else {
        return -INVALID_ARGUMENT;
    };
    let Some(dur_opt) = timeout_of(timeout_ms) else {
        return -INVALID_ARGUMENT;
    };
    let Some(dur) = dur_opt else {
        return match TcpStream::connect((name, port)) {
            Ok(s) => insert(LiveStream::Tcp(s)),
            Err(e) => -io_code(&e),
        };
    };
    let addrs: Vec<std::net::SocketAddr> = match (name, port).to_socket_addrs() {
        Ok(it) => it.collect(),
        Err(e) => return -io_code(&e),
    };
    if addrs.is_empty() {
        return -INVALID_ARGUMENT;
    }
    let mut last_err = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, dur) {
            Ok(s) => return insert(LiveStream::Tcp(s)),
            Err(e) => last_err = Some(e),
        }
    }
    match last_err {
        Some(e) => -io_code(&e),
        None => -INVALID_ARGUMENT,
    }
}

/// Set the read timeout in milliseconds (`0` clears) on a TCP, Unix stream,
/// or UDP socket handle: 0, or the negated error code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_net_set_read_timeout(h: i64, timeout_ms: i64) -> i64 {
    let Some(dur) = timeout_of(timeout_ms) else {
        return -INVALID_ARGUMENT;
    };
    if let Some(s) = dup(h) {
        if let LiveStream::Tcp(_) = *s {
            tcp_timeouts_table().entry(h).or_default().0 = dur;
        }
        return match s.set_read_timeout(dur) {
            Ok(()) => 0,
            Err(e) => -io_code(&e),
        };
    }
    if let Some(u) = dup_udp(h) {
        return match u.set_read_timeout(dur) {
            Ok(()) => 0,
            Err(e) => -io_code(&e),
        };
    }
    -INVALID_ARGUMENT
}

/// Set the write timeout in milliseconds (`0` clears) on a TCP, Unix stream,
/// or UDP socket handle: 0, or the negated error code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_net_set_write_timeout(h: i64, timeout_ms: i64) -> i64 {
    let Some(dur) = timeout_of(timeout_ms) else {
        return -INVALID_ARGUMENT;
    };
    if let Some(s) = dup(h) {
        if let LiveStream::Tcp(_) = *s {
            tcp_timeouts_table().entry(h).or_default().1 = dur;
        }
        return match s.set_write_timeout(dur) {
            Ok(()) => 0,
            Err(e) => -io_code(&e),
        };
    }
    if let Some(u) = dup_udp(h) {
        return match u.set_write_timeout(dur) {
            Ok(()) => 0,
            Err(e) => -io_code(&e),
        };
    }
    -INVALID_ARGUMENT
}

/// Bind a TCP listener on `host` (UTF-8 host text) and `port` (0..=65535,
/// with 0 requesting an OS-assigned ephemeral port): a live listener handle
/// or the negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_tcp_listen(host: i64, port: i64) -> i64 {
    #[cfg(not(target_family = "wasm"))]
    if let Some(res) = crate::waker::try_call_driver_hook(crate::waker::DRIVER_SLOT_TCP_LISTEN, host, port, 0) {
        return res;
    }
    let Some(name) = (unsafe { host_of(host) }) else {
        return -INVALID_ARGUMENT;
    };
    let Some(port) = port_of(port) else {
        return -INVALID_ARGUMENT;
    };
    match TcpListener::bind((name, port)) {
        Ok(l) => insert_listener(LiveListener::Tcp(l)),
        Err(e) => -io_code(&e),
    }
}

/// Accept one incoming connection on TCP or Unix listener handle `h`: a live
/// socket handle (usable with `cinch_net_read`, `cinch_net_write`, and
/// `cinch_net_close`), or the negated error code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_net_tcp_accept(h: i64) -> i64 {
    #[cfg(not(target_family = "wasm"))]
    if let Some(res) = crate::waker::try_call_driver_hook(crate::waker::DRIVER_SLOT_TCP_ACCEPT, h, 0, 0) {
        return res;
    }
    let Some(l) = dup_listener(h) else {
        return -INVALID_ARGUMENT;
    };
    #[cfg(not(target_family = "wasm"))]
    if crate::sched::is_fiber_context() {
        let fd = l.raw_fd();
        loop {
            let (ready, err) = crate::sys::tcp_wait(fd, false, 0);
            if ready > 0 {
                break;
            }
            if ready < 0 && err != crate::sys::EINTR {
                return -io_code_errno(err);
            }
            if let Err(code) = crate::sched::reactor::wait_ready(fd, false, None, true) {
                return code;
            }
        }
    }
    match *l {
        LiveListener::Tcp(ref tl) => match tl.accept() {
            Ok((stream, _peer)) => insert(LiveStream::Tcp(stream)),
            Err(e) => -io_code(&e),
        },
        LiveListener::Unix(ref ul) => match ul.accept() {
            Ok((stream, _peer)) => insert(LiveStream::Unix(stream)),
            Err(e) => -io_code(&e),
        },
    }
}

/// Return the bound local address of listener handle `h` (`<ip>:<port>` for
/// TCP, socket path for Unix) as a fresh `Bytes` word, or the negated error code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_net_listener_addr(h: i64) -> i64 {
    let Some(l) = dup_listener(h) else {
        return -INVALID_ARGUMENT;
    };
    match *l {
        LiveListener::Tcp(ref tl) => match tl.local_addr() {
            Ok(addr) => crate::abi::box_bytes(crate::bytes::Bytes::from(addr.to_string().into_bytes())),
            Err(e) => -io_code(&e),
        },
        LiveListener::Unix(ref ul) => match ul.local_addr() {
            Ok(addr) => {
                let bytes = addr
                    .as_pathname()
                    .map(|p| p.as_os_str().as_bytes().to_vec())
                    .unwrap_or_default();
                crate::abi::box_bytes(crate::bytes::Bytes::from(bytes))
            }
            Err(e) => -io_code(&e),
        },
    }
}

/// Close a TCP or Unix listener handle: 0, or `-INVALID_ARGUMENT` if not live.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_net_listener_close(h: i64) -> i64 {
    #[cfg(not(target_family = "wasm"))]
    if let Some(res) = crate::waker::try_call_driver_hook(crate::waker::DRIVER_SLOT_NET_LISTENER_CLOSE, h, 0, 0) {
        return res;
    }
    match listener_table().remove(&h) {
        Some(listener) => {
            #[cfg(not(target_family = "wasm"))]
            crate::sched::reactor::notify_fd_closed(listener.raw_fd());
            drop(listener);
            0
        }
        None => -INVALID_ARGUMENT,
    }
}

/// Send one UDP datagram containing `data` to `(host, port)`: the number of
/// bytes sent, or the negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_udp_send(host: i64, port: i64, data: i64) -> i64 {
    let Some(name) = (unsafe { host_of(host) }) else {
        return -INVALID_ARGUMENT;
    };
    let Some(port) = port_of(port) else {
        return -INVALID_ARGUMENT;
    };
    let payload = unsafe { crate::abi::as_bytes(data) }.as_slice();
    let addr = match (name, port).to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(a) => a,
            None => return -INVALID_ARGUMENT,
        },
        Err(e) => return -io_code(&e),
    };
    let bind_addr = if addr.is_ipv6() { "[::]:0" } else { "0.0.0.0:0" };
    let sock = match UdpSocket::bind(bind_addr) {
        Ok(s) => s,
        Err(e) => return -io_code(&e),
    };
    match sock.send_to(payload, addr) {
        Ok(n) => i64::try_from(n).unwrap_or(i64::MAX),
        Err(e) => -io_code(&e),
    }
}

/// Bind a UDP socket on `(host, port)` (`port == 0` picks an ephemeral port):
/// a live UDP handle, or the negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_udp_bind(host: i64, port: i64) -> i64 {
    let Some(name) = (unsafe { host_of(host) }) else {
        return -INVALID_ARGUMENT;
    };
    let Some(port) = port_of(port) else {
        return -INVALID_ARGUMENT;
    };
    match UdpSocket::bind((name, port)) {
        Ok(s) => insert_udp(s),
        Err(e) => -io_code(&e),
    }
}

/// Receive one UDP datagram on handle `h` (up to `max` payload bytes), returning
/// `<peer_ip>:<peer_port>\n<payload>` as a fresh `Bytes` word, or negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_udp_recv_from(h: i64, max: i64) -> i64 {
    let Ok(max) = usize::try_from(max) else {
        return -INVALID_ARGUMENT;
    };
    if max == 0 {
        return -INVALID_ARGUMENT;
    }
    let Some(sock) = dup_udp(h) else {
        return -INVALID_ARGUMENT;
    };
    let mut buf = vec![0u8; max];
    loop {
        #[cfg(not(target_family = "wasm"))]
        if crate::sched::is_fiber_context() {
            let fd = i64::from(sock.as_raw_fd());
            let (ready, err) = crate::sys::tcp_wait(fd, false, 0);
            if ready <= 0 {
                if ready < 0 && err != crate::sys::EINTR {
                    return -io_code_errno(err);
                }
                if let Err(code) = crate::sched::reactor::wait_ready(fd, false, None, true) {
                    return code;
                }
                continue;
            }
        }
        match sock.recv_from(&mut buf) {
            Ok((n, peer)) => {
                let peer_str = peer.to_string();
                let mut out = Vec::with_capacity(peer_str.len() + 1 + n);
                out.extend_from_slice(peer_str.as_bytes());
                out.push(b'\n');
                out.extend_from_slice(&buf[..n]);
                return crate::abi::box_bytes(crate::bytes::Bytes::from(out));
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return -io_code(&e),
        }
    }
}

/// Send one UDP datagram from bound UDP handle `h` to `(host, port)`: bytes
/// sent, or the negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_udp_send_to(h: i64, host: i64, port: i64, data: i64) -> i64 {
    let Some(name) = (unsafe { host_of(host) }) else {
        return -INVALID_ARGUMENT;
    };
    let Some(port) = port_of(port) else {
        return -INVALID_ARGUMENT;
    };
    let payload = unsafe { crate::abi::as_bytes(data) }.as_slice();
    let Some(sock) = dup_udp(h) else {
        return -INVALID_ARGUMENT;
    };
    let addr = match (name, port).to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(a) => a,
            None => return -INVALID_ARGUMENT,
        },
        Err(e) => return -io_code(&e),
    };
    match sock.send_to(payload, addr) {
        Ok(n) => i64::try_from(n).unwrap_or(i64::MAX),
        Err(e) => -io_code(&e),
    }
}

/// Return the bound local `<ip>:<port>` address of UDP handle `h` as a fresh
/// `Bytes` word, or the negated error code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_net_udp_addr(h: i64) -> i64 {
    let Some(sock) = dup_udp(h) else {
        return -INVALID_ARGUMENT;
    };
    match sock.local_addr() {
        Ok(addr) => crate::abi::box_bytes(crate::bytes::Bytes::from(addr.to_string().into_bytes())),
        Err(e) => -io_code(&e),
    }
}

/// Close bound UDP socket handle `h`: 0, or `-INVALID_ARGUMENT` if not live.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_net_udp_close(h: i64) -> i64 {
    match udp_table().remove(&h) {
        Some(sock) => {
            #[cfg(not(target_family = "wasm"))]
            crate::sched::reactor::notify_fd_closed(i64::from(sock.as_raw_fd()));
            drop(sock);
            0
        }
        None => -INVALID_ARGUMENT,
    }
}

/// Connect to a Unix domain stream socket at `path`: a live socket handle
/// (in the shared `SOCKETS` table), or the negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_unix_connect(path: i64) -> i64 {
    let Some(p) = (unsafe { path_of(path) }) else {
        return -INVALID_ARGUMENT;
    };
    match UnixStream::connect(&p) {
        Ok(s) => insert(LiveStream::Unix(s)),
        Err(e) => -io_code(&e),
    }
}

/// Bind a Unix domain stream listener at `path`: a live listener handle
/// (usable with `cinch_net_tcp_accept`, `cinch_net_listener_addr`, and
/// `cinch_net_listener_close`), or the negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_unix_listen(path: i64) -> i64 {
    let Some(p) = (unsafe { path_of(path) }) else {
        return -INVALID_ARGUMENT;
    };
    match UnixListener::bind(&p) {
        Ok(l) => insert_listener(LiveListener::Unix(l)),
        Err(e) => -io_code(&e),
    }
}

/// Send one Unix domain datagram containing `data` to socket `path` (e.g.
/// `/dev/log`): bytes sent, or the negated error code.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_unix_dgram_send(path: i64, data: i64) -> i64 {
    let Some(p) = (unsafe { path_of(path) }) else {
        return -INVALID_ARGUMENT;
    };
    let payload = unsafe { crate::abi::as_bytes(data) }.as_slice();
    let sock = match UnixDatagram::unbound() {
        Ok(s) => s,
        Err(e) => return -io_code(&e),
    };
    match sock.send_to(payload, &p) {
        Ok(n) => i64::try_from(n).unwrap_or(i64::MAX),
        Err(e) => -io_code(&e),
    }
}

/// Read the next bytes of a TCP or Unix stream socket into a fresh `Bytes` word:
/// what one platform call produced (at most `max` bytes, empty at EOF), or the
/// negated error code (including `-TIMED_OUT` when a read timeout expires).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_read(h: i64, max: i64) -> i64 {
    #[cfg(not(target_family = "wasm"))]
    if let Some(res) = crate::waker::try_call_driver_hook(crate::waker::DRIVER_SLOT_NET_READ, h, max, 0) {
        return res;
    }
    let Ok(max) = usize::try_from(max) else {
        return -INVALID_ARGUMENT;
    };
    if max == 0 {
        return -INVALID_ARGUMENT;
    }
    let Some(s) = dup(h) else {
        return -INVALID_ARGUMENT;
    };
    let mut buf = vec![0u8; max];
    match *s {
        LiveStream::Tcp(ref tcp) => match read_blocking(tcp, &mut buf, h) {
            Ok(n) => {
                buf.truncate(n);
                crate::abi::box_bytes(crate::bytes::Bytes::from(buf))
            }
            Err(error) => error,
        },
        LiveStream::Unix(_) => loop {
            match s.read_once(&mut buf) {
                Ok(n) => {
                    buf.truncate(n);
                    return crate::abi::box_bytes(crate::bytes::Bytes::from(buf));
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return -io_code(&e),
            }
        },
    }
}

/// Write a `Bytes` word's content to a TCP or Unix stream socket: the byte
/// count (the whole buffer is written, and the call blocks until it is), or
/// the negated error code for a handle that is not live or a stream failure.
/// The legacy signal discipline is described in the module header.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_write(h: i64, data: i64) -> i64 {
    #[cfg(not(target_family = "wasm"))]
    if let Some(res) = crate::waker::try_call_driver_hook(crate::waker::DRIVER_SLOT_NET_WRITE, h, data, 0) {
        return res;
    }
    let data = unsafe { crate::abi::as_bytes(data) }.as_slice();
    let Some(s) = dup(h) else {
        return -INVALID_ARGUMENT;
    };
    match *s {
        LiveStream::Tcp(ref tcp) => {
            let deadline_ns = tcp_timeouts_table()
                .get(&h)
                .and_then(|t| t.1)
                .map(|d| {
                    crate::platform::cinch_clock_monotonic_ns()
                        .saturating_add(i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
                });
            let mut written = 0;
            while written < data.len() {
                match (&*tcp).write(&data[written..]) {
                    Ok(0) => return -crate::platform::IO_ERROR,
                    Ok(n) => written += n,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        #[cfg(test)]
                        deadline_tests::notify_wait(h);
                        let wait_res = match deadline_ns {
                            Some(dl) => wait_with_timeout(i64::from(tcp.as_raw_fd()), true, dl),
                            None => wait_blocking(i64::from(tcp.as_raw_fd()), true),
                        };
                        if let Err(error) = wait_res {
                            return error;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(error) => return -io_code(&error),
                }
            }
            i64::try_from(written).unwrap_or(i64::MAX)
        }
        LiveStream::Unix(_) => match s.write_all_bytes(data) {
            Ok(()) => i64::try_from(data.len()).unwrap_or(i64::MAX),
            Err(e) => -io_code(&e),
        },
    }
}

/// Close a socket: 0, or the negated `InvalidArgument` code for a
/// handle that is not live. Closing twice is the second case, an error
/// rather than a no-op: the handle word is gone.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_net_close(h: i64) -> i64 {
    #[cfg(not(target_family = "wasm"))]
    if let Some(res) = crate::waker::try_call_driver_hook(crate::waker::DRIVER_SLOT_NET_CLOSE, h, 0, 0) {
        return res;
    }
    let stream = table().remove(&h);
    tcp_timeouts_table().remove(&h);
    match stream {
        Some(stream) => {
            #[cfg(not(target_family = "wasm"))]
            crate::sched::reactor::notify_fd_closed(stream.raw_fd());
            // shutdown affects the underlying socket, not only this dup.
            // Never hold the registry mutex across even this OS operation.
            let _ = stream.shutdown(Shutdown::Both);
            0
        }
        None => -INVALID_ARGUMENT,
    }
}

/// Resolve `host` (a `Bytes` word of UTF-8 host text) at `port`
/// (0..=65535): a fresh `Bytes` holding one `<ip>:<port>` line per
/// resolved address (the module header's format), or the negated error
/// code. A name that resolves to nothing is an empty `Bytes`, not an
/// error: the resolver answered.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_net_resolve(host: i64, port: i64) -> i64 {
    let Some(name) = (unsafe { host_of(host) }) else {
        return -INVALID_ARGUMENT;
    };
    let Some(port) = port_of(port) else {
        return -INVALID_ARGUMENT;
    };
    match (name, port).to_socket_addrs() {
        Ok(addrs) => {
            let mut out: Vec<u8> = Vec::new();
            for a in addrs {
                out.extend_from_slice(a.to_string().as_bytes());
                out.push(b'\n');
            }
            crate::abi::box_bytes(crate::bytes::Bytes::from(out))
        }
        Err(e) => -io_code(&e),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    /// One `Bytes` word holding `s`'s bytes.
    fn bytes_of(s: &str) -> i64 {
        crate::abi::box_bytes(crate::bytes::Bytes::from(s.as_bytes().to_vec()))
    }

    /// A `Bytes` word's content as text.
    fn text_of(word: i64) -> String {
        String::from_utf8(unsafe { crate::abi::as_bytes(word) }.as_slice().to_vec())
            .expect("utf-8")
    }

    const IO_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

    /// A listener on a loopback port with a peer thread that echoes one
    /// line and then closes its side (so the client reaches the end of
    /// the stream).
    fn echoing_peer() -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let port = listener.local_addr().expect("local addr").port();
        std::thread::spawn(move || {
            let Ok((mut s, _)) = listener.accept() else {
                return;
            };
            let _ = s.set_read_timeout(Some(IO_TIMEOUT));
            let _ = s.set_write_timeout(Some(IO_TIMEOUT));
            let mut line = Vec::new();
            let mut b = [0u8; 1];
            while s.read(&mut b).unwrap_or(0) == 1 {
                line.push(b[0]);
                if b[0] == b'\n' {
                    break;
                }
            }
            let mut reply = b"echo:".to_vec();
            reply.extend_from_slice(&line);
            let _ = s.write_all(&reply);
            let _ = s.flush();
            // Dropping the stream closes the peer's side: the client's
            // next read is the end of the stream.
        });
        port
    }

    /// A loopback port with nothing listening on it (bound, then
    /// dropped; the race a repeated bind would lose is acceptable for a
    /// refused-connection probe).
    fn dead_port() -> u16 {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let port = l.local_addr().expect("local addr").port();
        drop(l);
        port
    }

    /// The standing runtime rule: every `cinch_*` export is a global
    /// text symbol in the built runtime artifact (`nm`-verified, as in
    /// `crate::text`).
    #[test]
    fn net_exports_are_global_text_symbols() {
        let candidates = crate::test_artifacts::runtime_archives();
        let syms = [
            "cinch_net_tcp_connect",
            "cinch_net_tcp_connect_until",
            "cinch_net_read_until",
            "cinch_net_write_until",
            "cinch_net_tcp_connect_timeout",
            "cinch_net_set_read_timeout",
            "cinch_net_set_write_timeout",
            "cinch_net_tcp_listen",
            "cinch_net_tcp_accept",
            "cinch_net_listener_addr",
            "cinch_net_listener_close",
            "cinch_net_udp_send",
            "cinch_net_udp_bind",
            "cinch_net_udp_recv_from",
            "cinch_net_udp_send_to",
            "cinch_net_udp_addr",
            "cinch_net_udp_close",
            "cinch_net_unix_connect",
            "cinch_net_unix_listen",
            "cinch_net_unix_dgram_send",
            "cinch_net_read",
            "cinch_net_write",
            "cinch_net_close",
            "cinch_net_resolve",
        ];
        for archive in &candidates {
            let out = std::process::Command::new("nm")
                .arg(archive)
                .output()
                .expect("run nm on the runtime artifact");
            let listing = String::from_utf8_lossy(&out.stdout);
            let all_present = syms.iter().all(|sym| {
                listing.lines().any(|line| {
                    let fields: Vec<&str> = line.split_whitespace().collect();
                    // `nm` prints `address T name` (GNU) or `address T
                    // _name` (Mach-O); `U` marks an undefined
                    // reference, which is not an export.
                    fields.len() >= 3
                        && fields[1] == "T"
                        && (fields[2] == *sym || fields[2] == format!("_{sym}"))
                })
            });
            if all_present {
                return;
            }
        }
        panic!(
            "the cinch_net exports are not global text symbols in any runtime artifact ({candidates:?})"
        );
    }

    /// A real loopback round trip: connect, write a line, read the
    /// peer's echo back, read the end of the stream as an empty buffer,
    /// and a closed or invented handle as the named error.
    #[test]
    fn socket_round_trip_eof_and_named_errors() {
        let port = echoing_peer();
        let host = bytes_of("127.0.0.1");
        let h = unsafe { cinch_net_tcp_connect(host, i64::from(port)) };
        assert!(h > 0, "connect: {h} (port {port})");
        assert_eq!(cinch_net_set_read_timeout(h, 2000), 0);
        assert_eq!(cinch_net_set_write_timeout(h, 2000), 0);
        let line = bytes_of("hello\n");
        assert_eq!(unsafe { cinch_net_write(h, line) }, 6);
        let reply = unsafe { cinch_net_read(h, 1024) };
        assert!(reply > 0, "read: {reply}");
        assert_eq!(text_of(reply), "echo:hello\n");
        // The peer closed its side: the next read is the end of the
        // stream, an empty buffer rather than an error.
        let eof = unsafe { cinch_net_read(h, 1024) };
        assert!(eof > 0, "eof read: {eof}");
        assert_eq!(unsafe { crate::abi::cinch_bytes_len(eof) }, 0);
        assert_eq!(cinch_net_close(h), 0);
        // A closed handle is the named error, on a read and on a second
        // close alike.
        assert_eq!(unsafe { cinch_net_read(h, 1024) }, -INVALID_ARGUMENT);
        assert_eq!(cinch_net_close(h), -INVALID_ARGUMENT);
        assert_eq!(unsafe { cinch_net_read(4096, 1024) }, -INVALID_ARGUMENT);
        // A refused connection is an error, not a hang and not a panic.
        // The probe frees a port before connecting to it, so the OS can
        // re-hand that port to somebody else in between (observed as a
        // rare flake on a loaded machine); each attempt takes a fresh
        // port, and only a port nobody took can answer the refusal.
        let mut dead = 0;
        for _ in 0..8 {
            dead = unsafe { cinch_net_tcp_connect(host, i64::from(dead_port())) };
            if dead < 0 {
                break;
            }
        }
        assert!(dead < 0, "connect to a freed port never reported an error");
        // The resolver answers at least one address line for the local
        // name, in the documented `<ip>:<port>` shape.
        let localhost = bytes_of("localhost");
        let lines = unsafe { cinch_net_resolve(localhost, i64::from(port)) };
        assert!(lines > 0, "resolve: {lines}");
        let text = text_of(lines);
        assert!(text.ends_with('\n'), "resolve did not newline-terminate: {text:?}");
        assert!(
            text.lines().all(|l| l.contains(':') && l.ends_with(&port.to_string())),
            "resolve lines are not <ip>:<port>: {text:?}"
        );
        // A malformed host or port is the named argument error.
        assert_eq!(unsafe { cinch_net_tcp_connect(localhost, 70000) }, -INVALID_ARGUMENT);
        assert_eq!(unsafe { cinch_net_resolve(host, -1) }, -INVALID_ARGUMENT);
    }

    #[test]
    fn listener_accept_addr_close_and_udp_send_round_trip() {
        let host = bytes_of("127.0.0.1");
        let l = unsafe { cinch_net_tcp_listen(host, 0) };
        assert!(l > 0, "listen: {l}");
        let addr_word = cinch_net_listener_addr(l);
        assert!(addr_word > 0, "addr: {addr_word}");
        let addr_text = text_of(addr_word);
        let port: u16 = addr_text
            .rsplit(':')
            .next()
            .expect("port")
            .parse()
            .expect("numeric port");
        assert!(port > 0);
        // Connect synchronously on the test thread before calling blocking
        // `cinch_net_tcp_accept`: if loopback `connect` is refused (e.g. under
        // a network-restricted sandbox), fail immediately instead of blocking
        // forever in `accept` while a background client thread panics.
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        let mut client = match TcpStream::connect_timeout(&addr, IO_TIMEOUT) {
            Ok(s) => s,
            Err(e) => {
                let _ = cinch_net_listener_close(l);
                panic!("connect to loopback listener 127.0.0.1:{port} failed: {e}");
            }
        };
        client.set_read_timeout(Some(IO_TIMEOUT)).expect("client read timeout");
        client.set_write_timeout(Some(IO_TIMEOUT)).expect("client write timeout");
        let client_thread = std::thread::spawn(move || {
            client.write_all(b"ping").expect("write");
            let mut buf = [0u8; 4];
            std::io::Read::read_exact(&mut client, &mut buf).expect("read");
            assert_eq!(&buf, b"pong");
        });
        let accepted = cinch_net_tcp_accept(l);
        assert!(accepted > 0, "accept: {accepted}");
        assert_eq!(cinch_net_set_read_timeout(accepted, 2000), 0);
        assert_eq!(cinch_net_set_write_timeout(accepted, 2000), 0);
        let got = unsafe { cinch_net_read(accepted, 16) };
        assert!(got > 0);
        assert_eq!(text_of(got), "ping");
        assert_eq!(unsafe { cinch_net_write(accepted, bytes_of("pong")) }, 4);
        assert_eq!(cinch_net_close(accepted), 0);
        client_thread.join().expect("client join");
        assert_eq!(cinch_net_listener_close(l), 0);
        assert_eq!(cinch_net_listener_close(l), -INVALID_ARGUMENT);
        assert_eq!(cinch_net_tcp_accept(l), -INVALID_ARGUMENT);
        assert_eq!(cinch_net_listener_addr(l), -INVALID_ARGUMENT);
        // UDP datagram loopback round trip.
        let udp_rx = UdpSocket::bind("127.0.0.1:0").expect("bind udp");
        udp_rx.set_read_timeout(Some(IO_TIMEOUT)).expect("udp read timeout");
        let udp_port = udp_rx.local_addr().expect("udp addr").port();
        let sent = unsafe { cinch_net_udp_send(host, i64::from(udp_port), bytes_of("syslog!")) };
        assert_eq!(sent, 7);
        let mut rx_buf = [0u8; 32];
        let (n, _) = udp_rx.recv_from(&mut rx_buf).expect("udp recv");
        assert_eq!(&rx_buf[..n], b"syslog!");
    }

    #[test]
    fn udp_unix_and_timeout_round_trips() {
        use crate::platform::TIMED_OUT;
        let host = bytes_of("127.0.0.1");

        // Bound UDP bind / addr / send_to / recv_from / read_timeout / close
        let u1 = unsafe { cinch_net_udp_bind(host, 0) };
        let u2 = unsafe { cinch_net_udp_bind(host, 0) };
        assert!(u1 > 0 && u2 > 0);
        assert_eq!(cinch_net_set_read_timeout(u1, 2000), 0);
        let addr1 = text_of(cinch_net_udp_addr(u1));
        let port1: u16 = addr1.rsplit(':').next().unwrap().parse().unwrap();
        assert_eq!(unsafe { cinch_net_udp_send_to(u2, host, i64::from(port1), bytes_of("dgram-hi")) }, 8);
        let got = unsafe { cinch_net_udp_recv_from(u1, 64) };
        assert!(got > 0);
        let got_text = text_of(got);
        let (peer, payload) = got_text.split_once('\n').expect("peer\\npayload");
        assert!(peer.starts_with("127.0.0.1:"));
        assert_eq!(payload, "dgram-hi");
        // Timeout on idle UDP socket returns -TIMED_OUT
        assert_eq!(cinch_net_set_read_timeout(u1, 30), 0);
        assert_eq!(unsafe { cinch_net_udp_recv_from(u1, 64) }, -TIMED_OUT);
        assert_eq!(cinch_net_udp_close(u1), 0);
        assert_eq!(cinch_net_udp_close(u2), 0);

        // Unix domain stream listener / connect / accept / read / write / timeout
        let sock_path = std::env::temp_dir().join(format!("cinch_unix_stream_{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&sock_path);
        let sock_w = bytes_of(&sock_path.display().to_string());
        let ul = unsafe { cinch_net_unix_listen(sock_w) };
        assert!(ul > 0, "unix listen: {ul}");
        assert_eq!(text_of(cinch_net_listener_addr(ul)), sock_path.display().to_string());
        // Connect synchronously before calling blocking `cinch_net_tcp_accept`
        // so a connect failure fails immediately instead of hanging in accept.
        let mut client = match UnixStream::connect(&sock_path) {
            Ok(c) => c,
            Err(e) => {
                let _ = cinch_net_listener_close(ul);
                let _ = std::fs::remove_file(&sock_path);
                panic!("unix connect to {} failed: {e}", sock_path.display());
            }
        };
        client.set_read_timeout(Some(IO_TIMEOUT)).expect("unix client read timeout");
        client.set_write_timeout(Some(IO_TIMEOUT)).expect("unix client write timeout");
        let t = std::thread::spawn(move || {
            client.write_all(b"unix-ping").expect("write");
            let mut buf = [0u8; 9];
            client.read_exact(&mut buf).expect("read");
            assert_eq!(&buf, b"unix-pong");
        });
        let acc = cinch_net_tcp_accept(ul);
        assert!(acc > 0, "unix accept: {acc}");
        assert_eq!(cinch_net_set_read_timeout(acc, 2000), 0);
        assert_eq!(cinch_net_set_write_timeout(acc, 2000), 0);
        let msg = unsafe { cinch_net_read(acc, 64) };
        assert!(msg > 0);
        assert_eq!(text_of(msg), "unix-ping");
        assert_eq!(unsafe { cinch_net_write(acc, bytes_of("unix-pong")) }, 9);
        assert_eq!(cinch_net_close(acc), 0);
        t.join().expect("unix client");
        assert_eq!(cinch_net_listener_close(ul), 0);
        let _ = std::fs::remove_file(&sock_path);

        // Unix domain datagram send (syslog /dev/log transport)
        let dgram_path = std::env::temp_dir().join(format!("cinch_unix_dgram_{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&dgram_path);
        let rx = UnixDatagram::bind(&dgram_path).expect("bind unix dgram");
        rx.set_read_timeout(Some(IO_TIMEOUT)).expect("unix dgram read timeout");
        let sent = unsafe {
            cinch_net_unix_dgram_send(bytes_of(&dgram_path.display().to_string()), bytes_of("<14>hi"))
        };
        assert_eq!(sent, 6);
        let mut dbuf = [0u8; 32];
        let dn = rx.recv(&mut dbuf).expect("recv unix dgram");
        assert_eq!(&dbuf[..dn], b"<14>hi");
        let _ = std::fs::remove_file(&dgram_path);
    }
}
