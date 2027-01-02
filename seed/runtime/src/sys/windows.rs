//! Windows UCRT / Win32 backend for the runtime syscall layer.
//!
//! Covers `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`, and
//! `i686-pc-windows-msvc`. Uses UCRT (`_read`, `_write`, `_open`, `_close`,
//! `_exit`, `_getpid`, `_errno`), kernel32 (`VirtualAlloc`, `VirtualFree`,
//! `VirtualProtect`, `LoadLibraryA`, `GetProcAddress`, `FreeLibrary`,
//! `TlsAlloc`, `TlsGetValue`, `TlsSetValue`), and Winsock2 (`socket`,
//! `connect`, `recv`, `send`, `WSAPoll`, `getsockopt`, `setsockopt`).

use std::ffi::c_void;
use std::ptr::null_mut;

use super::EINVAL;

pub(crate) type Key = u32;
pub(crate) const PATH_MAX: usize = 260;

pub(crate) const EWOULDBLOCK: i64 = 10035; // WSAEWOULDBLOCK
pub(crate) const EINPROGRESS: i64 = 10036; // WSAEINPROGRESS

const _O_BINARY: i32 = 0x8000;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_READONLY: u32 = 0x02;
const PAGE_READWRITE: u32 = 0x04;
const TLS_OUT_OF_INDEXES: u32 = 0xFFFF_FFFF;

unsafe extern "C" {
    fn _errno() -> *mut i32;
    fn _write(fd: i32, buf: *const u8, count: u32) -> i32;
    fn _read(fd: i32, buf: *mut u8, count: u32) -> i32;
    fn _close(fd: i32) -> i32;
    fn _open(path: *const u8, oflag: i32, ...) -> i32;
    fn getenv(name: *const u8) -> *const u8;
    fn _exit(code: i32) -> !;
    fn _getpid() -> i32;
    fn atexit(f: extern "C" fn()) -> i32;
}

unsafe extern "system" {
    fn VirtualAlloc(addr: *mut c_void, size: usize, alloc_type: u32, protect: u32) -> *mut c_void;
    fn VirtualFree(addr: *mut c_void, size: usize, free_type: u32) -> i32;
    fn VirtualProtect(addr: *mut c_void, size: usize, new_protect: u32, old_protect: *mut u32) -> i32;
    fn TlsAlloc() -> u32;
    fn TlsGetValue(index: u32) -> *mut c_void;
    fn TlsSetValue(index: u32, value: *const c_void) -> i32;
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, sym: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
    fn Sleep(ms: u32);
}

fn last_errno() -> i64 {
    unsafe { i64::from(*_errno()) }
}

fn check_i32(r: i32) -> (i64, i64) {
    if r < 0 { (-1, last_errno()) } else { (i64::from(r), 0) }
}

pub(crate) fn write(fd: i64, buf: &[u8]) -> (i64, i64) {
    let n = buf.len().min(u32::MAX as usize) as u32;
    check_i32(unsafe { _write(fd as i32, buf.as_ptr(), n) })
}

pub(crate) fn read(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    let n = buf.len().min(u32::MAX as usize) as u32;
    check_i32(unsafe { _read(fd as i32, buf.as_mut_ptr(), n) })
}

pub(crate) fn close(fd: i64) -> (i64, i64) {
    check_i32(unsafe { _close(fd as i32) })
}

pub(crate) fn open(name: &[u8], flags: i32) -> (i64, i64) {
    check_i32(unsafe { _open(name.as_ptr(), flags | _O_BINARY, 0i32) })
}

pub(crate) fn getenv(name: &[u8]) -> *const u8 {
    unsafe { getenv(name.as_ptr()) }
}

pub(crate) fn exit(code: i32) -> ! {
    unsafe { _exit(code) }
}

pub(crate) fn getpid() -> i64 {
    i64::from(unsafe { _getpid() })
}

pub(crate) fn kill(_pid: i64, _sig: i64) -> (i64, i64) {
    (-1, 38) // ENOSYS
}

pub(crate) fn pause() -> (i64, i64) {
    unsafe { Sleep(1000) };
    (-1, super::EINTR)
}

pub(crate) fn atexit(f: extern "C" fn()) -> (i64, i64) {
    check_i32(unsafe { atexit(f) })
}

pub(crate) fn mmap_anon(size: usize) -> (i64, i64) {
    let p = unsafe { VirtualAlloc(null_mut(), size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    if p.is_null() { (-1, 12) } else { (p as usize as i64, 0) }
}

pub(crate) fn mmap_file_readonly(_fd: i64, _size: usize) -> (i64, i64) {
    (-1, 38)
}

pub(crate) fn mmap_reserve(size: usize) -> (i64, i64) {
    let p = unsafe { VirtualAlloc(null_mut(), size, MEM_RESERVE, PAGE_NOACCESS) };
    if p.is_null() { (-1, 12) } else { (p as usize as i64, 0) }
}

pub(crate) fn munmap(addr: i64, _size: usize) -> (i64, i64) {
    if unsafe { VirtualFree(addr as usize as *mut c_void, 0, MEM_RELEASE) } != 0 {
        (0, 0)
    } else {
        (-1, EINVAL)
    }
}

pub(crate) fn mprotect(addr: i64, size: usize, prot: i32) -> (i64, i64) {
    let win_prot = match prot {
        0 => PAGE_NOACCESS,
        1 => PAGE_READONLY,
        _ => PAGE_READWRITE,
    };
    let mut old = 0u32;
    let p = addr as usize as *mut c_void;
    if win_prot != PAGE_NOACCESS {
        let _ = unsafe { VirtualAlloc(p, size, MEM_COMMIT, win_prot) };
    }
    if unsafe { VirtualProtect(p, size, win_prot, &mut old) } != 0 {
        (0, 0)
    } else {
        (-1, EINVAL)
    }
}

pub(crate) fn getpagesize() -> usize {
    4096
}

pub(crate) unsafe fn sigaction(_sig: i32, _act: *const c_void, _old: *mut c_void) -> (i64, i64) {
    (-1, 38)
}

pub(crate) unsafe fn sigaltstack(_ss: *const c_void, _old: *mut c_void) -> (i64, i64) {
    (-1, 38)
}

pub(crate) fn this_thread_stack() -> Option<(usize, usize)> {
    None
}

pub(crate) fn thread_key_create() -> Option<Key> {
    let k = unsafe { TlsAlloc() };
    if k == TLS_OUT_OF_INDEXES { None } else { Some(k) }
}

pub(crate) unsafe fn pthread_getspecific(key: Key) -> *mut c_void {
    unsafe { TlsGetValue(key) }
}

pub(crate) unsafe fn pthread_setspecific(key: Key, value: *const c_void) -> (i64, i64) {
    if unsafe { TlsSetValue(key, value) } != 0 { (0, 0) } else { (-1, EINVAL) }
}

pub(crate) unsafe fn posix_openpt(_flags: i32) -> (i64, i64) { (-1, 38) }
pub(crate) unsafe fn grantpt(_fd: i64) -> (i64, i64) { (-1, 38) }
pub(crate) unsafe fn unlockpt(_fd: i64) -> (i64, i64) { (-1, 38) }
pub(crate) fn ptsname(_fd: i64, _buf: &mut [u8]) -> (i64, i64) { (-1, 38) }
pub(crate) fn ioctl(_fd: i64, _request: u64, _arg: *const u8) -> (i64, i64) { (-1, 38) }

pub(crate) fn dlopen(path_nul: &[u8]) -> *mut c_void {
    unsafe { LoadLibraryA(path_nul.as_ptr()) }
}

pub(crate) fn dlopen_local(path_nul: &[u8]) -> *mut c_void {
    unsafe { LoadLibraryA(path_nul.as_ptr()) }
}

pub(crate) fn dlsym(handle: *mut c_void, sym_nul: &[u8]) -> *mut c_void {
    unsafe { GetProcAddress(handle, sym_nul.as_ptr()) }
}

pub(crate) fn dlclose(handle: *mut c_void) -> i32 {
    if unsafe { FreeLibrary(handle) } != 0 { 0 } else { -1 }
}

pub(crate) fn tcp_socket(_ipv6: bool) -> (i64, i64) { (-1, 38) }
pub(crate) fn tcp_connect(_fd: i64, _addr: &[u8]) -> (i64, i64) { (-1, 38) }
pub(crate) fn tcp_recv(_fd: i64, _buf: &mut [u8]) -> (i64, i64) { (-1, 38) }
pub(crate) fn tcp_prepare_write(_fd: i64) -> (i64, i64) { (0, 0) }
pub(crate) fn tcp_send(_fd: i64, _buf: &[u8]) -> (i64, i64) { (-1, 38) }
pub(crate) fn tcp_wait(_fd: i64, _write: bool, _timeout_ns: i64) -> (i64, i64) { (-1, 38) }
pub(crate) fn poll_wait_interruptible(_fd: i64, _write: bool, _cancel_fd: i64, _timeout_ns: i64) -> (i64, i64) { (-1, 38) }
pub(crate) fn tcp_error(_fd: i64) -> (i64, i64) { (-1, 38) }
#[cfg(test)]
pub(crate) fn tcp_buffer(_fd: i64, _send: bool, _size: i32) -> (i64, i64) { (-1, 38) }
