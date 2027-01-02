//! The Darwin backend: `libSystem` symbols, declared here.
//!
//! Darwin's syscall numbers are not a stable ABI. They are generated per
//! release and Apple documents the C library as the interface, so a raw
//! `syscall` instruction on this target is a bet on one OS build. Go
//! reaches Darwin the same way, and so does this module: the entry
//! points are `libSystem` symbols declared below, which is the only
//! route available here (design/base-as-a-package.md section 5).
//!
//! The declarations are ours and the error number is still data: every
//! call answers `sys`'s `(result, errno)` pair, with the number read
//! from `__error()`, this platform's per-thread `errno` slot, right
//! after the call that set it.
//!
//! This module is the one the project actually runs on: the development
//! machine is macOS arm64, so the test in [`super::tests`] exercises
//! these bindings (and [`super::getpid`] checks one against `std`).

use std::ffi::c_void;
use std::ptr::null_mut;

/// `pthread_key_t` on Darwin is `unsigned long`.
pub(crate) type Key = usize;

/// `PATH_MAX` on Darwin: the longest name a path may be, terminator
/// excluded.
pub(crate) const PATH_MAX: usize = 1024;

/// `PROT_NONE`.
const PROT_NONE: i32 = 0;
/// `PROT_READ`.
const PROT_READ: i32 = 1;
/// `PROT_WRITE`.
const PROT_WRITE: i32 = 2;
/// `MAP_PRIVATE`.
const MAP_PRIVATE: i32 = 2;
/// `MAP_ANON`.
const MAP_ANON: i32 = 0x1000;

// ---------------------------------------------------------------------------
// The declarations
// ---------------------------------------------------------------------------
//
// Everything the runtime asks of the OS on this target, in one block:
// the descriptor calls, the process calls, the memory calls, the signal
// and thread calls, the terminal calls, and the environment. All of
// them are `libSystem`.

mod c {
    use std::ffi::c_void;

    use super::Key;

    unsafe extern "C" {
        pub(super) fn CC_SHA256(data: *const c_void, len: u32, digest: *mut u8) -> *mut u8;
        pub(super) fn write(fd: i32, buf: *const u8, n: usize) -> isize;
        pub(super) fn read(fd: i32, buf: *mut u8, n: usize) -> isize;
        pub(super) fn close(fd: i32) -> i32;
        pub(super) fn socket(domain: i32, kind: i32, protocol: i32) -> i32;
        pub(super) fn connect(fd: i32, addr: *const u8, len: u32) -> i32;
        pub(super) fn recv(fd: i32, buf: *mut u8, len: usize, flags: i32) -> isize;
        pub(super) fn send(fd: i32, buf: *const u8, len: usize, flags: i32) -> isize;
        pub(super) fn poll(fds: *mut super::super::PollFd, count: u32, timeout_ms: i32) -> i32;
        pub(super) fn pipe(fds: *mut i32) -> i32;
        pub(super) fn kqueue() -> i32;
        pub(super) fn kevent(
            kq: i32,
            changelist: *const super::Kevent,
            nchanges: i32,
            eventlist: *mut super::Kevent,
            nevents: i32,
            timeout: *const super::Timespec,
        ) -> i32;
        pub(super) fn getsockopt(fd: i32, level: i32, name: i32, value: *mut i32, len: *mut u32) -> i32;
        pub(super) fn setsockopt(fd: i32, level: i32, name: i32, value: *const i32, len: u32) -> i32;
        pub(super) fn fcntl(fd: i32, command: i32, ...) -> i32;
        // Variadic, and it must be declared that way: Apple's arm64 ABI
        // passes variadic arguments on the stack, so a fixed-argument
        // declaration would put the mode (and `ioctl`'s argument) in a
        // register the callee never reads.
        pub(super) fn open(path: *const u8, flags: i32, ...) -> i32;
        pub(super) fn _exit(code: i32) -> !;
        pub(super) fn getpid() -> i32;
        /// Return the virtual-address slide of the indexed loaded Mach-O image.
        pub(super) fn _dyld_get_image_vmaddr_slide(index: u32) -> isize;
        pub(super) fn kill(pid: i32, sig: i32) -> i32;
        pub(super) fn pause() -> i32;
        pub(super) fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            off: i64,
        ) -> *mut c_void;
        pub(super) fn munmap(addr: *mut c_void, len: usize) -> i32;
        pub(super) fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
        pub(super) fn ioctl(fd: i32, request: u64, ...) -> i32;
        pub(super) fn getpagesize() -> i32;
        pub(super) fn sigaction(sig: i32, act: *const c_void, old: *mut c_void) -> i32;
        pub(super) fn sigaltstack(ss: *const c_void, old: *mut c_void) -> i32;
        pub(super) fn pthread_self() -> usize;
        pub(super) fn pthread_key_create(
            key: *mut Key,
            dtor: Option<unsafe extern "C" fn(*mut c_void)>,
        ) -> i32;
        pub(super) fn pthread_getspecific(key: Key) -> *mut c_void;
        pub(super) fn pthread_setspecific(key: Key, value: *const c_void) -> i32;
        pub(super) fn pthread_get_stackaddr_np(thread: usize) -> *mut c_void;
        pub(super) fn pthread_get_stacksize_np(thread: usize) -> usize;
        pub(super) fn posix_openpt(flags: i32) -> i32;
        pub(super) fn grantpt(fd: i32) -> i32;
        pub(super) fn unlockpt(fd: i32) -> i32;
        pub(super) fn ptsname_r(fd: i32, buf: *mut u8, len: usize) -> i32;
        pub(super) fn getenv(name: *const u8) -> *const u8;
        pub(super) fn atexit(f: extern "C" fn()) -> i32;
        pub(super) fn dlopen(path: *const u8, mode: i32) -> *mut c_void;
        pub(super) fn dlsym(handle: *mut c_void, symbol: *const u8) -> *mut c_void;
        pub(super) fn dlclose(handle: *mut c_void) -> i32;
        pub(super) fn sysctlbyname(
            name: *const u8,
            oldp: *mut c_void,
            oldlenp: *mut usize,
            newp: *const c_void,
            newlen: usize,
        ) -> i32;
        // This platform's per-thread `errno` slot (`__errno_location`
        // elsewhere).
        pub(super) fn __error() -> *mut i32;
    }
}


pub(crate) fn sha256(data: &[u8]) -> Option<[u8; 32]> {
    let len = u32::try_from(data.len()).ok()?;
    let mut digest = [0; 32];
    // CommonCrypto reads exactly len bytes and writes 32 bytes to digest.
    let result = unsafe { c::CC_SHA256(data.as_ptr().cast(), len, digest.as_mut_ptr()) };
    (!result.is_null()).then_some(digest)
}


/// The error number of a call that answered `last`: 0 when the answer is
/// a value, and `__error()`'s number when it is negative. Every call
/// declared above answers a count, a descriptor or an address on
/// success, so a negative answer is a failure on all of them (and a
/// successful `mmap` on this target is always below `2^47`).
fn errno_of(last: i64) -> i64 {
    if last < 0 {
        i64::from(unsafe { *c::__error() })
    } else {
        0
    }
}

/// `(result, errno)` for a call that has just returned `last`.
fn pair(last: i64) -> (i64, i64) {
    (last, errno_of(last))
}

// ---------------------------------------------------------------------------
// Handles and bytes
// ---------------------------------------------------------------------------

pub(crate) fn write(fd: i64, buf: &[u8]) -> (i64, i64) {
    let r = unsafe { c::write(fd as i32, buf.as_ptr(), buf.len()) };
    pair(r as i64)
}

pub(crate) fn read(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    let r = unsafe { c::read(fd as i32, buf.as_mut_ptr(), buf.len()) };
    pair(r as i64)
}

pub(super) const EWOULDBLOCK: i64 = 35;
pub(super) const EINPROGRESS: i64 = 36;

pub(super) fn tcp_socket(ipv6: bool) -> (i64, i64) {
    let (fd, err) = pair(i64::from(unsafe { c::socket(if ipv6 { 30 } else { 2 }, 1, 0) }));
    if fd < 0 {
        return (fd, err);
    }
    // fcntl is variadic on Darwin arm64 as well: its third argument
    // must use the C varargs ABI, not a fixed-register declaration.
    let (flags, err) = pair(i64::from(unsafe { c::fcntl(fd as i32, 3) })); // F_GETFL
    if flags < 0 {
        close(fd);
        return (-1, err);
    }
    let result = pair(i64::from(unsafe { c::fcntl(fd as i32, 4, flags as i32 | 4) })); // F_SETFL O_NONBLOCK
    if result.0 < 0 {
        close(fd);
        return result;
    }
    let result = pair(i64::from(unsafe { c::fcntl(fd as i32, 2, 1i32) })); // F_SETFD FD_CLOEXEC
    if result.0 < 0 {
        close(fd);
        return result;
    }
    (fd, 0)
}

pub(super) fn tcp_connect(fd: i64, addr: &[u8]) -> (i64, i64) {
    pair(i64::from(unsafe { c::connect(fd as i32, addr.as_ptr(), addr.len() as u32) }))
}

pub(super) fn tcp_recv(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    pair(unsafe { c::recv(fd as i32, buf.as_mut_ptr(), buf.len(), 0x80) } as i64) // MSG_DONTWAIT
}

pub(super) fn tcp_prepare_write(fd: i64) -> (i64, i64) {
    let enabled = 1i32;
    pair(i64::from(unsafe {
        c::setsockopt(fd as i32, 0xffff, 0x1022, &enabled, size_of::<i32>() as u32) // SO_NOSIGPIPE
    }))
}

pub(super) fn tcp_send(fd: i64, buf: &[u8]) -> (i64, i64) {
    // The descriptor must retain O_NONBLOCK: XNU's sosendcheck uses
    // SS_NBIO for send-buffer space; MSG_DONTWAIT only avoids its sb lock
    // wait. Never toggle a shared dup's descriptor mode around this call.
    pair(unsafe { c::send(fd as i32, buf.as_ptr(), buf.len(), 0x80) } as i64) // MSG_DONTWAIT
}

pub(super) fn tcp_wait(fd: i64, write: bool, timeout_ns: i64) -> (i64, i64) {
    let mut poll = super::PollFd { fd: fd as i32, events: if write { 4 } else { 1 }, revents: 0 };
    // Round up to the kernel's millisecond granularity, never to zero
    // (which would busy-spin during the final fraction of a millisecond).
    let ms = if timeout_ns < 0 { -1 } else {
        ((timeout_ns + 999_999) / 1_000_000).min(i64::from(i32::MAX)) as i32
    };
    let result = pair(i64::from(unsafe { c::poll(&mut poll, 1, ms) }));
    if result.0 > 0 && poll.revents & 0x20 != 0 {
        (-1, 9) // POLLNVAL -> EBADF
    } else {
        result
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Kevent {
    pub ident: usize,
    pub filter: i16,
    pub flags: u16,
    pub fflags: u32,
    pub data: isize,
    pub udata: usize,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Timespec {
    pub tv_sec: isize,
    pub tv_nsec: isize,
}

pub(super) fn poll_wait_interruptible(
    fd: i64,
    write: bool,
    cancel_fd: i64,
    timeout_ns: i64,
) -> (i64, i64) {
    let mut polls = [
        super::PollFd { fd: fd as i32, events: if write { 4 } else { 1 }, revents: 0 },
        super::PollFd { fd: cancel_fd as i32, events: 1, revents: 0 },
    ];
    let ms = if timeout_ns < 0 { -1 } else {
        ((timeout_ns + 999_999) / 1_000_000).min(i64::from(i32::MAX)) as i32
    };
    let result = pair(i64::from(unsafe { c::poll(polls.as_mut_ptr(), 2, ms) }));
    if result.0 <= 0 {
        return result;
    }
    if polls[0].revents & 0x20 != 0 {
        return (-1, 9);
    }
    if polls[1].revents & 1 != 0 {
        return (2, 0);
    }
    if polls[0].revents != 0 {
        return (1, 0);
    }
    (0, 0)
}

pub(crate) fn pipe_nonblock() -> Result<(i32, i32), i64> {
    let mut fds = [0i32; 2];
    let r = pair(i64::from(unsafe { c::pipe(fds.as_mut_ptr()) }));
    if r.0 < 0 {
        return Err(r.1);
    }
    for &fd in &fds {
        let fl = pair(i64::from(unsafe { c::fcntl(fd, 3, 0i32) }));
        if fl.0 >= 0 {
            let _ = unsafe { c::fcntl(fd, 4, fl.0 as i32 | 4) };
        }
        let _ = unsafe { c::fcntl(fd, 2, 1i32) };
    }
    Ok((fds[0], fds[1]))
}

pub(crate) fn kqueue_create() -> (i64, i64) {
    pair(i64::from(unsafe { c::kqueue() }))
}

pub(crate) fn kevent_call(
    kq: i64,
    changes: &[Kevent],
    events: &mut [Kevent],
    timeout_ns: Option<i64>,
) -> (i64, i64) {
    let ts = timeout_ns.map(|ns| {
        let clamped = ns.max(0);
        Timespec {
            tv_sec: (clamped / 1_000_000_000) as isize,
            tv_nsec: (clamped % 1_000_000_000) as isize,
        }
    });
    let ts_ptr = ts.as_ref().map_or(std::ptr::null(), |t| t as *const Timespec);
    pair(i64::from(unsafe {
        c::kevent(
            kq as i32,
            changes.as_ptr(),
            changes.len() as i32,
            events.as_mut_ptr(),
            events.len() as i32,
            ts_ptr,
        )
    }))
}

pub(super) fn tcp_error(fd: i64) -> (i64, i64) {
    let mut error = 0i32;
    let mut len = size_of::<i32>() as u32;
    let result = pair(i64::from(unsafe { c::getsockopt(fd as i32, 0xffff, 0x1007, &mut error, &mut len) }));
    if result.0 < 0 { result } else { (i64::from(error), 0) }
}

#[cfg(test)]
pub(super) fn tcp_buffer(fd: i64, send: bool, size: i32) -> (i64, i64) {
    pair(i64::from(unsafe {
        c::setsockopt(fd as i32, 0xffff, if send { 0x1001 } else { 0x1002 },
            &size, size_of::<i32>() as u32)
    }))
}

pub(crate) fn close(fd: i64) -> (i64, i64) {
    pair(i64::from(unsafe { c::close(fd as i32) }))
}

pub(crate) fn open(name: &[u8], flags: i32) -> (i64, i64) {
    // The mode is read only with `O_CREAT`, which no caller here sets.
    pair(i64::from(unsafe { c::open(name.as_ptr(), flags, 0i32) }))
}

pub(crate) fn getenv(name: &[u8]) -> *const u8 {
    unsafe { c::getenv(name.as_ptr()) }
}

// ---------------------------------------------------------------------------
// This process
// ---------------------------------------------------------------------------

pub(crate) fn exit(code: i32) -> ! {
    unsafe { c::_exit(code) }
}

pub(crate) fn getpid() -> i64 {
    i64::from(unsafe { c::getpid() })
}

/// Return the main executable's slide for file-relative stack-trace addresses.
pub(crate) fn main_image_slide() -> usize {
    unsafe { c::_dyld_get_image_vmaddr_slide(0) as usize }
}

pub(crate) fn kill(pid: i64, sig: i64) -> (i64, i64) {
    pair(i64::from(unsafe { c::kill(pid as i32, sig as i32) }))
}

/// `pause` answers `-1` with `EINTR` once a signal arrives, and never a
/// success value: the same contract as the Linux `rt_sigsuspend` route.
pub(crate) fn pause() -> (i64, i64) {
    pair(i64::from(unsafe { c::pause() }))
}

pub(crate) fn atexit(f: extern "C" fn()) -> (i64, i64) {
    pair(i64::from(unsafe { c::atexit(f) }))
}

// ---------------------------------------------------------------------------
// Memory
// ---------------------------------------------------------------------------

pub(crate) fn mmap_anon(size: usize) -> (i64, i64) {
    let p = unsafe {
        c::mmap(
            null_mut(),
            size,
            PROT_READ | PROT_WRITE,
            MAP_PRIVATE | MAP_ANON,
            -1,
            0,
        )
    };
    // `MAP_FAILED` is `-1`, so the answer needs no separate check.
    pair(p as i64)
}

pub(crate) fn mmap_file_readonly(fd: i64, size: usize) -> (i64, i64) {
    let Ok(fd) = i32::try_from(fd) else {
        return (-1, super::EINVAL);
    };
    let p = unsafe { c::mmap(null_mut(), size, PROT_READ, MAP_PRIVATE, fd, 0) };
    pair(p as i64)
}

pub(crate) fn mmap_reserve(size: usize) -> (i64, i64) {
    let p = unsafe { c::mmap(null_mut(), size, PROT_NONE, MAP_PRIVATE | MAP_ANON, -1, 0) };
    pair(p as i64)
}

pub(crate) fn munmap(addr: i64, size: usize) -> (i64, i64) {
    pair(i64::from(unsafe { c::munmap(addr as *mut c_void, size) }))
}

pub(crate) fn mprotect(addr: i64, size: usize, prot: i32) -> (i64, i64) {
    pair(i64::from(unsafe {
        c::mprotect(addr as *mut c_void, size, prot)
    }))
}

pub(crate) fn getpagesize() -> usize {
    let p = unsafe { c::getpagesize() };
    if p > 0 { p as usize } else { 4096 }
}

// ---------------------------------------------------------------------------
// Signals and threads
// ---------------------------------------------------------------------------

pub(crate) unsafe fn sigaction(sig: i32, act: *const c_void, old: *mut c_void) -> (i64, i64) {
    pair(i64::from(unsafe { c::sigaction(sig, act, old) }))
}

pub(crate) unsafe fn sigaltstack(ss: *const c_void, old: *mut c_void) -> (i64, i64) {
    pair(i64::from(unsafe { c::sigaltstack(ss, old) }))
}

/// `pthread_get_stackaddr_np` answers the HIGH end of the stack and
/// `pthread_get_stacksize_np` its size, so the low end is the
/// difference. Both are Darwin extensions, which is why this is a
/// per-target function rather than a caller's arithmetic.
pub(crate) fn this_thread_stack() -> Option<(usize, usize)> {
    let thread = unsafe { c::pthread_self() };
    let top = unsafe { c::pthread_get_stackaddr_np(thread) } as usize;
    let size = unsafe { c::pthread_get_stacksize_np(thread) };
    top.checked_sub(size).map(|low| (low, size))
}

pub(crate) fn thread_key_create() -> Option<Key> {
    let mut key: Key = 0;
    if unsafe { c::pthread_key_create(&mut key, None) } == 0 {
        Some(key)
    } else {
        None
    }
}

pub(crate) unsafe fn pthread_getspecific(key: Key) -> *mut c_void {
    unsafe { c::pthread_getspecific(key) }
}

pub(crate) unsafe fn pthread_setspecific(key: Key, value: *const c_void) -> (i64, i64) {
    pair(i64::from(unsafe { c::pthread_setspecific(key, value) }))
}

// ---------------------------------------------------------------------------
// Terminals
// ---------------------------------------------------------------------------

pub(crate) unsafe fn posix_openpt(flags: i32) -> (i64, i64) {
    pair(i64::from(unsafe { c::posix_openpt(flags) }))
}

pub(crate) unsafe fn grantpt(fd: i64) -> (i64, i64) {
    pair(i64::from(unsafe { c::grantpt(fd as i32) }))
}

pub(crate) unsafe fn unlockpt(fd: i64) -> (i64, i64) {
    pair(i64::from(unsafe { c::unlockpt(fd as i32) }))
}

/// Darwin's `ptsname_r` answers `-1` with `errno` set (glibc answers
/// the error number), and a positive answer is taken as the number too,
/// so both shapes land in the same pair.
pub(crate) fn ptsname(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    let r = unsafe { c::ptsname_r(fd as i32, buf.as_mut_ptr(), buf.len()) };
    if r == 0 {
        (0, 0)
    } else if r > 0 {
        (-1, i64::from(r))
    } else {
        (-1, errno_of(i64::from(r)))
    }
}

pub(crate) fn ioctl(fd: i64, request: u64, arg: *const u8) -> (i64, i64) {
    pair(i64::from(unsafe { c::ioctl(fd as i32, request, arg) }))
}

// ---------------------------------------------------------------------------
// Dynamic frameworks (Metal / Objective-C runtime on Darwin)
// ---------------------------------------------------------------------------

/// `RTLD_LAZY | RTLD_GLOBAL` on Darwin (`0x1 | 0x8`).
const RTLD_LAZY_GLOBAL: i32 = 0x1 | 0x8;
/// `RTLD_NOW | RTLD_LOCAL` on Darwin (`0x2 | 0x4`).
const RTLD_NOW_LOCAL: i32 = 0x2 | 0x4;

pub(crate) fn dlopen(path_nul: &[u8]) -> *mut c_void {
    unsafe { c::dlopen(path_nul.as_ptr(), RTLD_LAZY_GLOBAL) }
}

pub(crate) fn dlopen_local(path_nul: &[u8]) -> *mut c_void {
    unsafe { c::dlopen(path_nul.as_ptr(), RTLD_NOW_LOCAL) }
}

pub(crate) fn dlsym(handle: *mut c_void, sym_nul: &[u8]) -> *mut c_void {
    unsafe { c::dlsym(handle, sym_nul.as_ptr()) }
}

pub(crate) fn dlclose(handle: *mut c_void) -> i32 {
    if handle.is_null() {
        return 0;
    }
    unsafe { c::dlclose(handle) }
}

/// Query a boolean `sysctlbyname` flag (`i32 != 0`) using a NUL-terminated name.
pub(crate) fn sysctl_flag_nul(name_nul: &[u8]) -> bool {
    let mut val: i32 = 0;
    let mut len = std::mem::size_of::<i32>();
    let rc = unsafe {
        c::sysctlbyname(
            name_nul.as_ptr(),
            (&mut val as *mut i32).cast(),
            &mut len,
            std::ptr::null(),
            0,
        )
    };
    rc == 0 && val != 0
}
