//! POSIX C library backend for BSDs, illumos, Solaris, and AIX.
//!
//! Covers `freebsd`, `openbsd`, `netbsd`, `dragonfly`, `illumos`, `solaris`,
//! and `aix`. Every OS entry point goes through the platform's documented C
//! library (which OpenBSD strictly mandates via `pinsyscalls`), converting
//! `-1` + thread-local `errno` into `sys`'s `(result, errno)` convention.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use super::PollFd;

#[cfg(any(
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(crate) type Key = i32;

#[cfg(any(target_os = "illumos", target_os = "solaris", target_os = "aix"))]
pub(crate) type Key = u32;

pub(crate) const PATH_MAX: usize = 1024;

#[cfg(any(target_os = "illumos", target_os = "solaris", target_os = "aix"))]
pub(crate) const EWOULDBLOCK: i64 = 11;
#[cfg(not(any(target_os = "illumos", target_os = "solaris", target_os = "aix")))]
pub(crate) const EWOULDBLOCK: i64 = 35;

#[cfg(any(target_os = "illumos", target_os = "solaris"))]
pub(crate) const EINPROGRESS: i64 = 150;
#[cfg(target_os = "aix")]
pub(crate) const EINPROGRESS: i64 = 55;
#[cfg(not(any(target_os = "illumos", target_os = "solaris", target_os = "aix")))]
pub(crate) const EINPROGRESS: i64 = 36;

#[cfg(any(target_os = "illumos", target_os = "solaris"))]
const O_NONBLOCK: i32 = 0x0080;
#[cfg(not(any(target_os = "illumos", target_os = "solaris")))]
const O_NONBLOCK: i32 = 0x0004;

const F_GETFL: i32 = 3;
const F_SETFL: i32 = 4;
const F_SETFD: i32 = 2;
const FD_CLOEXEC: i32 = 1;

const PROT_NONE: i32 = 0;
const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const MAP_PRIVATE: i32 = 2;

#[cfg(any(target_os = "illumos", target_os = "solaris"))]
const MAP_ANON: i32 = 0x0100;
#[cfg(target_os = "aix")]
const MAP_ANON: i32 = 0x0010;
#[cfg(not(any(target_os = "illumos", target_os = "solaris", target_os = "aix")))]
const MAP_ANON: i32 = 0x1000;

const AF_INET: i32 = 2;
#[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
const AF_INET6: i32 = 28;
#[cfg(any(target_os = "openbsd", target_os = "netbsd", target_os = "aix"))]
const AF_INET6: i32 = 24;
#[cfg(any(target_os = "illumos", target_os = "solaris"))]
const AF_INET6: i32 = 26;

const SOCK_STREAM: i32 = 1;
const SOL_SOCKET: i32 = 0xffff;
const SO_ERROR: i32 = 0x1007;
const SO_SNDBUF: i32 = 0x1001;
const SO_RCVBUF: i32 = 0x1002;
const MSG_NOSIGNAL: i32 = {
    #[cfg(any(target_os = "freebsd", target_os = "dragonfly", target_os = "openbsd"))]
    { 0x20000 }
    #[cfg(target_os = "netbsd")]
    { 0x0400 }
    #[cfg(any(target_os = "illumos", target_os = "solaris", target_os = "aix"))]
    { 0 }
};

const POLLIN: i16 = 0x0001;
const POLLOUT: i16 = 0x0004;
const RTLD_LAZY: i32 = 0x1;
const RTLD_LOCAL: i32 = 0x0;
const RTLD_GLOBAL: i32 = {
    #[cfg(any(target_os = "freebsd", target_os = "dragonfly", target_os = "openbsd", target_os = "netbsd"))]
    { 0x100 }
    #[cfg(any(target_os = "illumos", target_os = "solaris"))]
    { 0x100 }
    #[cfg(target_os = "aix")]
    { 0x10000 }
};

unsafe extern "C" {
    #[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
    #[link_name = "__error"]
    fn errno_location() -> *mut i32;
    #[cfg(any(target_os = "openbsd", target_os = "netbsd"))]
    #[link_name = "__errno"]
    fn errno_location() -> *mut i32;
    #[cfg(any(target_os = "illumos", target_os = "solaris"))]
    #[link_name = "___errno"]
    fn errno_location() -> *mut i32;
    #[cfg(target_os = "aix")]
    #[link_name = "_Errno"]
    fn errno_location() -> *mut i32;

    fn write(fd: i32, buf: *const u8, count: usize) -> isize;
    fn read(fd: i32, buf: *mut u8, count: usize) -> isize;
    fn close(fd: i32) -> i32;
    fn open(path: *const u8, oflag: i32, ...) -> i32;
    fn fcntl(fd: i32, cmd: i32, ...) -> i32;
    fn getenv(name: *const u8) -> *const u8;
    fn _exit(code: i32) -> !;
    fn getpid() -> i32;
    fn kill(pid: i32, sig: i32) -> i32;
    fn pause() -> i32;
    fn atexit(f: extern "C" fn()) -> i32;
    fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> isize;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
    fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
    fn getpagesize() -> i32;
    fn sigaction(sig: i32, act: *const c_void, old: *mut c_void) -> i32;
    fn sigaltstack(ss: *const c_void, old: *mut c_void) -> i32;
    fn pthread_key_create(key: *mut Key, dtor: *const c_void) -> i32;
    fn pthread_getspecific(key: Key) -> *mut c_void;
    fn pthread_setspecific(key: Key, value: *const c_void) -> i32;
    fn posix_openpt(flags: i32) -> i32;
    fn grantpt(fd: i32) -> i32;
    fn unlockpt(fd: i32) -> i32;
    fn ptsname(fd: i32) -> *const u8;
    fn ioctl(fd: i32, request: usize, ...) -> i32;
    fn dlopen(path: *const u8, mode: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, sym: *const u8) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> i32;
    fn socket(domain: i32, ty: i32, proto: i32) -> i32;
    fn connect(fd: i32, addr: *const u8, len: u32) -> i32;
    fn recv(fd: i32, buf: *mut u8, len: usize, flags: i32) -> isize;
    fn send(fd: i32, buf: *const u8, len: usize, flags: i32) -> isize;
    fn poll(fds: *mut PollFd, nfds: usize, timeout_ms: i32) -> i32;
    fn getsockopt(fd: i32, level: i32, name: i32, val: *mut c_void, len: *mut u32) -> i32;
    fn setsockopt(fd: i32, level: i32, name: i32, val: *const c_void, len: u32) -> i32;
    fn pipe(fds: *mut i32) -> i32;
}

fn last_errno() -> i64 {
    unsafe { i64::from(*errno_location()) }
}

fn check_i32(r: i32) -> (i64, i64) {
    if r < 0 { (-1, last_errno()) } else { (i64::from(r), 0) }
}

fn check_isize(r: isize) -> (i64, i64) {
    if r < 0 { (-1, last_errno()) } else { (r as i64, 0) }
}

pub(crate) fn write(fd: i64, buf: &[u8]) -> (i64, i64) {
    check_isize(unsafe { write(fd as i32, buf.as_ptr(), buf.len()) })
}

pub(crate) fn read(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    check_isize(unsafe { read(fd as i32, buf.as_mut_ptr(), buf.len()) })
}

pub(crate) fn close(fd: i64) -> (i64, i64) {
    check_i32(unsafe { close(fd as i32) })
}

pub(crate) fn open(name: &[u8], flags: i32) -> (i64, i64) {
    check_i32(unsafe { open(name.as_ptr(), flags, 0i32) })
}

pub(crate) fn getenv(name: &[u8]) -> *const u8 {
    unsafe { getenv(name.as_ptr()) }
}

pub(crate) fn exit(code: i32) -> ! {
    unsafe { _exit(code) }
}

pub(crate) fn getpid() -> i64 {
    i64::from(unsafe { getpid() })
}

pub(crate) fn kill(pid: i64, sig: i64) -> (i64, i64) {
    check_i32(unsafe { kill(pid as i32, sig as i32) })
}

pub(crate) fn pause() -> (i64, i64) {
    check_i32(unsafe { pause() })
}

pub(crate) fn atexit(f: extern "C" fn()) -> (i64, i64) {
    check_i32(unsafe { atexit(f) })
}

pub(crate) fn mmap_anon(size: usize) -> (i64, i64) {
    let r = unsafe { mmap(null_mut(), size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0) };
    if r == -1 { (-1, last_errno()) } else { (r as i64, 0) }
}

pub(crate) fn mmap_file_readonly(fd: i64, size: usize) -> (i64, i64) {
    let r = unsafe { mmap(null_mut(), size, PROT_READ, MAP_PRIVATE, fd as i32, 0) };
    if r == -1 { (-1, last_errno()) } else { (r as i64, 0) }
}

pub(crate) fn mmap_reserve(size: usize) -> (i64, i64) {
    let r = unsafe { mmap(null_mut(), size, PROT_NONE, MAP_PRIVATE | MAP_ANON, -1, 0) };
    if r == -1 { (-1, last_errno()) } else { (r as i64, 0) }
}

pub(crate) fn munmap(addr: i64, size: usize) -> (i64, i64) {
    check_i32(unsafe { munmap(addr as usize as *mut c_void, size) })
}

pub(crate) fn mprotect(addr: i64, size: usize, prot: i32) -> (i64, i64) {
    check_i32(unsafe { mprotect(addr as usize as *mut c_void, size, prot) })
}

pub(crate) fn getpagesize() -> usize {
    let p = unsafe { getpagesize() };
    if p > 0 { p as usize } else { 4096 }
}

pub(crate) unsafe fn sigaction(sig: i32, act: *const c_void, old: *mut c_void) -> (i64, i64) {
    check_i32(unsafe { sigaction(sig, act, old) })
}

pub(crate) unsafe fn sigaltstack(ss: *const c_void, old: *mut c_void) -> (i64, i64) {
    check_i32(unsafe { sigaltstack(ss, old) })
}

pub(crate) fn this_thread_stack() -> Option<(usize, usize)> {
    None
}

pub(crate) fn thread_key_create() -> Option<Key> {
    let mut k: Key = 0;
    if unsafe { pthread_key_create(&mut k, null()) } == 0 {
        Some(k)
    } else {
        None
    }
}

pub(crate) unsafe fn pthread_getspecific(key: Key) -> *mut c_void {
    unsafe { pthread_getspecific(key) }
}

pub(crate) unsafe fn pthread_setspecific(key: Key, value: *const c_void) -> (i64, i64) {
    let r = unsafe { pthread_setspecific(key, value) };
    if r == 0 { (0, 0) } else { (-1, i64::from(r)) }
}

pub(crate) unsafe fn posix_openpt(flags: i32) -> (i64, i64) {
    check_i32(unsafe { posix_openpt(flags) })
}

pub(crate) unsafe fn grantpt(fd: i64) -> (i64, i64) {
    check_i32(unsafe { grantpt(fd as i32) })
}

pub(crate) unsafe fn unlockpt(fd: i64) -> (i64, i64) {
    check_i32(unsafe { unlockpt(fd as i32) })
}

pub(crate) fn ptsname(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    let p = unsafe { ptsname(fd as i32) };
    if p.is_null() {
        return (-1, last_errno());
    }
    let s = unsafe { std::ffi::CStr::from_ptr(p.cast()) }.to_bytes_with_nul();
    if s.len() > buf.len() {
        return (-1, 34); // ERANGE
    }
    buf[..s.len()].copy_from_slice(s);
    (0, 0)
}

pub(crate) fn ioctl(fd: i64, request: u64, arg: *const u8) -> (i64, i64) {
    check_i32(unsafe { ioctl(fd as i32, request as usize, arg) })
}

pub(crate) fn dlopen(path_nul: &[u8]) -> *mut c_void {
    unsafe { dlopen(path_nul.as_ptr(), RTLD_LAZY | RTLD_GLOBAL) }
}

pub(crate) fn dlopen_local(path_nul: &[u8]) -> *mut c_void {
    unsafe { dlopen(path_nul.as_ptr(), RTLD_LAZY | RTLD_LOCAL) }
}

pub(crate) fn dlsym(handle: *mut c_void, sym_nul: &[u8]) -> *mut c_void {
    unsafe { dlsym(handle, sym_nul.as_ptr()) }
}

pub(crate) fn dlclose(handle: *mut c_void) -> i32 {
    unsafe { dlclose(handle) }
}

pub(crate) fn tcp_socket(ipv6: bool) -> (i64, i64) {
    let domain = if ipv6 { AF_INET6 } else { AF_INET };
    let fd = unsafe { socket(domain, SOCK_STREAM, 0) };
    if fd < 0 {
        return (-1, last_errno());
    }
    let _ = unsafe { fcntl(fd, F_SETFD, FD_CLOEXEC) };
    let fl = unsafe { fcntl(fd, F_GETFL, 0) };
    if fl >= 0 {
        let _ = unsafe { fcntl(fd, F_SETFL, fl | O_NONBLOCK) };
    }
    (i64::from(fd), 0)
}

pub(crate) fn tcp_connect(fd: i64, addr: &[u8]) -> (i64, i64) {
    check_i32(unsafe { connect(fd as i32, addr.as_ptr(), addr.len() as u32) })
}

pub(crate) fn tcp_recv(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    check_isize(unsafe { recv(fd as i32, buf.as_mut_ptr(), buf.len(), 0) })
}

pub(crate) fn tcp_prepare_write(_fd: i64) -> (i64, i64) {
    (0, 0)
}

pub(crate) fn tcp_send(fd: i64, buf: &[u8]) -> (i64, i64) {
    check_isize(unsafe { send(fd as i32, buf.as_ptr(), buf.len(), MSG_NOSIGNAL) })
}

pub(crate) fn tcp_wait(fd: i64, write: bool, timeout_ns: i64) -> (i64, i64) {
    let mut pfd = PollFd {
        fd: fd as i32,
        events: if write { POLLOUT } else { POLLIN },
        revents: 0,
    };
    let timeout_ms = if timeout_ns < 0 {
        -1
    } else {
        ((timeout_ns + 999_999) / 1_000_000).min(i64::from(i32::MAX)) as i32
    };
    check_i32(unsafe { poll(&mut pfd, 1, timeout_ms) })
}

pub(crate) fn poll_wait_interruptible(
    fd: i64,
    write: bool,
    cancel_fd: i64,
    timeout_ns: i64,
) -> (i64, i64) {
    let mut pfds = [
        PollFd { fd: fd as i32, events: if write { POLLOUT } else { POLLIN }, revents: 0 },
        PollFd { fd: cancel_fd as i32, events: POLLIN, revents: 0 },
    ];
    let timeout_ms = if timeout_ns < 0 {
        -1
    } else {
        ((timeout_ns + 999_999) / 1_000_000).min(i64::from(i32::MAX)) as i32
    };
    let r = check_i32(unsafe { poll(pfds.as_mut_ptr(), 2, timeout_ms) });
    if r.0 <= 0 {
        return r;
    }
    if pfds[1].revents & POLLIN != 0 {
        return (2, 0);
    }
    if pfds[0].revents != 0 {
        return (1, 0);
    }
    (0, 0)
}

pub(crate) fn tcp_error(fd: i64) -> (i64, i64) {
    let mut err: i32 = 0;
    let mut len: u32 = std::mem::size_of::<i32>() as u32;
    let r = unsafe {
        getsockopt(
            fd as i32,
            SOL_SOCKET,
            SO_ERROR,
            (&mut err as *mut i32).cast(),
            &mut len,
        )
    };
    if r < 0 { (-1, last_errno()) } else { (i64::from(err), 0) }
}

#[cfg(test)]
pub(crate) fn tcp_buffer(fd: i64, send: bool, size: i32) -> (i64, i64) {
    let opt = if send { SO_SNDBUF } else { SO_RCVBUF };
    check_i32(unsafe {
        setsockopt(
            fd as i32,
            SOL_SOCKET,
            opt,
            (&size as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        )
    })
}

pub(crate) fn pipe_nonblock() -> Result<(i64, i64), i64> {
    let mut fds = [-1i32; 2];
    if unsafe { pipe(fds.as_mut_ptr()) } < 0 {
        return Err(last_errno());
    }
    for &fd in &fds {
        let _ = unsafe { fcntl(fd, F_SETFD, FD_CLOEXEC) };
        let fl = unsafe { fcntl(fd, F_GETFL, 0) };
        if fl >= 0 {
            let _ = unsafe { fcntl(fd, F_SETFL, fl | O_NONBLOCK) };
        }
    }
    Ok((i64::from(fds[0]), i64::from(fds[1])))
}
