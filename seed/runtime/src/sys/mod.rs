//! The syscall layer: the one place in this crate that names the
//! operating system.
//!
//! # The rule
//!
//! This directory is the only one allowed to declare a foreign
//! function. `sys/tests.rs` walks `seed/runtime/src` and fails when
//! any other file does, so the whole surface the runtime borrows from
//! the OS is auditable here (design/base-as-a-package.md section 5). A
//! `#[unsafe(no_mangle)] pub extern "C" fn` DEFINITION, which is what
//! every `cinch_*` export is, is not a declaration and stays where it
//! lives; only a declaration of somebody else's symbol has to move.
//!
//! # The interface
//!
//! Words and bytes only: `i64` descriptors, counts and addresses,
//! `&[u8]` names and buffers, `i32` flags and signal numbers. No
//! `std::io`, no `io::Error`, no C types, so a failure is data the
//! caller maps onto the named vocabulary of [`crate::platform`].
//!
//! Every call that can fail answers `(result, errno)`:
//!
//! * `result` is the call's own value on success (a byte count, a
//!   descriptor, an address) and `-1` on failure. One convention for
//!   both targets, so a caller never has to know whether the kernel
//!   answered `-errno` (the Linux `syscall` convention) or `-1` with
//!   `errno` set (the C library's).
//! * `errno` is the platform's positive error number (`ENOENT` 2,
//!   `EACCES` 13, `EISDIR` 21, `EINVAL` 22, ...) and 0 when the call
//!   succeeded. The numbers stay the platform's own: [`crate::platform`]
//!   maps the six POSIX-fixed ones onto the named codes and everything
//!   else onto `IO_ERROR`.
//!
//! A call with no failure mode answers a plain value instead: a
//! `getpagesize` or `getpid` number, or the `Option` of
//! `this_thread_stack` and `thread_key_create`.
//!
//! # The two backends
//!
//! * `linux` issues the `syscall` instruction with numbers pinned per
//!   architecture in its own table (x86_64 and aarch64), because those
//!   numbers are a stable ABI and pinning them is what will let a static
//!   binary drop the C library.
//! * `darwin` calls `libSystem` symbols declared in that module,
//!   because Darwin's syscall numbers are not a stable ABI and move
//!   between releases. Go makes the same choice for the same reason.
//!
//! # What is still the C library, on purpose
//!
//! Linux has no syscall for the pthread ABI, for the signal-disposition
//! structs, for the page size, for `getenv`/`atexit`, or for the
//! pseudo-terminal allocation (`grantpt` issues its own control calls).
//! Those stay C library calls, declared in the marked section of
//! `linux`, so the "one auditable place" property holds even where a
//! syscall route does not exist yet. Darwin declares them beside the
//! rest because every call there is a `libSystem` symbol anyway.
//!
//! The pointer arguments `sigaction`, `sigaltstack`, `ioctl` and
//! `posix_openpt` take are opaque to this module: the struct layouts
//! are data, not entry points, and the caller that owns the layout
//! ([`crate::stack`] for the signal structs, [`crate::pty`] for the
//! window size) keeps it. When the stack trap becomes its own seam
//! (design section 5.1) those layouts move in here too.
//!
//! # What is still `std`
//!
//! Allocation, threads, mutexes, subprocesses and name resolution stay
//! `std`, which links the C library regardless. "No libc at all"
//! (`#![no_std]`, our allocator, our `_start`) is a later rung of the
//! same design, and this module is the seam it will grow from.

pub(crate) mod atomic;
#[cfg(target_os = "linux")]
pub(crate) mod linux;
pub(crate) mod profile;
#[cfg(target_os = "macos")]
pub(crate) mod darwin;
#[cfg(any(
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
    target_os = "illumos",
    target_os = "solaris",
    target_os = "aix"
))]
pub(crate) mod unix_libc;
#[cfg(target_os = "windows")]
pub(crate) mod windows;
#[cfg(target_os = "unknown")]
pub(crate) mod wasm;

#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
    target_os = "illumos",
    target_os = "solaris",
    target_os = "aix",
    target_os = "windows",
    target_os = "unknown"
)))]
compile_error!(
    "the syscall layer has backends for linux, darwin, BSDs, illumos, solaris, aix, windows, and wasm; \
     another target needs its own module here (design/base-as-a-package.md section 5)"
);

#[cfg(target_os = "linux")]
use linux as back;
#[cfg(target_os = "macos")]
use darwin as back;
#[cfg(any(
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
    target_os = "illumos",
    target_os = "solaris",
    target_os = "aix"
))]
use unix_libc as back;
#[cfg(target_os = "windows")]
use windows as back;
#[cfg(target_os = "unknown")]
use wasm as back;

#[cfg(test)]
mod tests;

use std::ffi::c_void;

/// `EINTR`: 4 on both targets, fixed by POSIX. A caller that loops on a
/// short read or write compares the `errno` of a `-1` result with it.
pub(crate) const EINTR: i64 = 4;

/// `EINVAL`: 22 on both targets, fixed by POSIX. `open` and
/// `open_read` answer it for a name this interface cannot spell.
pub(crate) const EINVAL: i64 = 22;

/// A thread-specific key, as wide as the platform's `pthread_key_t`:
/// `unsigned int` on Linux, `unsigned long` on Darwin.
pub(crate) type Key = back::Key;

/// Return the main executable's Mach-O slide through the platform boundary.
#[cfg(target_os = "macos")]
pub(crate) fn main_image_slide() -> usize {
    back::main_image_slide()
}

// ---------------------------------------------------------------------------
// Handles and bytes
// ---------------------------------------------------------------------------

/// Write up to `buf.len()` bytes to `fd`: the count written, or `-1`
/// and the error number. One kernel call, no retry: a caller that wants
/// the whole buffer written loops on the count (and on `EINTR`).
pub(crate) fn write(fd: i64, buf: &[u8]) -> (i64, i64) {
    back::write(fd, buf)
}

/// Read up to `buf.len()` bytes from `fd`: the count read (0 at the end
/// of the stream), or `-1` and the error number. One kernel call, no
/// retry, for the same reason as `write`.
pub(crate) fn read(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    back::read(fd, buf)
}

/// Draw cryptographic bytes from the initialized Linux kernel generator.
/// One blocking syscall, with no retries: the count, or `-1` and errno.
#[cfg(target_os = "linux")]
pub(crate) fn getrandom(buf: &mut [u8]) -> (i64, i64) {
    back::getrandom(buf)
}

/// Close `fd`: 0, or `-1` and the error number.
pub(crate) fn close(fd: i64) -> (i64, i64) {
    back::close(fd)
}

// ---------------------------------------------------------------------------
// Nonblocking TCP. The caller fixes descriptor mode before publication.
// ---------------------------------------------------------------------------

pub(crate) const EWOULDBLOCK: i64 = back::EWOULDBLOCK;
pub(crate) const EINPROGRESS: i64 = back::EINPROGRESS;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct PollFd {
    pub fd: i32,
    pub events: i16,
    pub revents: i16,
}

/// One nonblocking, close-on-exec TCP socket, owned by the caller.
pub(crate) fn tcp_socket(ipv6: bool) -> (i64, i64) {
    back::tcp_socket(ipv6)
}

/// Start one connection to numeric IP octets, without name resolution.
pub(crate) fn tcp_connect(fd: i64, ip: &[u8], port: u16) -> (i64, i64) {
    let len = match ip.len() {
        4 => 16,
        16 => 28,
        _ => return (-1, EINVAL),
    };
    let mut addr = [0u8; 28];
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "aix"
    ))]
    {
        addr[0] = len as u8;
        let af6: u8 = if cfg!(target_os = "macos") {
            30
        } else if cfg!(any(target_os = "freebsd", target_os = "dragonfly")) {
            28
        } else {
            24
        };
        addr[1] = if ip.len() == 4 { 2 } else { af6 };
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "aix"
    )))]
    {
        let af6: u16 = if cfg!(any(target_os = "illumos", target_os = "solaris")) {
            26
        } else if cfg!(target_os = "windows") {
            23
        } else {
            10
        };
        addr[..2].copy_from_slice(&(if ip.len() == 4 { 2u16 } else { af6 }).to_ne_bytes());
    }
    addr[2..4].copy_from_slice(&port.to_be_bytes());
    let offset = if ip.len() == 4 { 4 } else { 8 };
    addr[offset..offset + ip.len()].copy_from_slice(ip);
    back::tcp_connect(fd, &addr[..len])
}

/// One receive on a nonblocking descriptor; 0 means EOF/local shutdown.
pub(crate) fn tcp_recv(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    back::tcp_recv(fd, buf)
}

/// Set the socket's signal discipline before bounded sends.
pub(crate) fn tcp_prepare_write(fd: i64) -> (i64, i64) {
    back::tcp_prepare_write(fd)
}

/// One send on a nonblocking descriptor, with SIGPIPE suppressed.
pub(crate) fn tcp_send(fd: i64, buf: &[u8]) -> (i64, i64) {
    back::tcp_send(fd, buf)
}

/// Kernel readiness wait: positive `timeout_ns` bounds the wait; -1 is
/// the explicit unbounded legacy wait. HUP/ERR are readiness too: the
/// following receive/send/SO_ERROR observes the cause.
pub(crate) fn tcp_wait(fd: i64, write: bool, timeout_ns: i64) -> (i64, i64) {
    back::tcp_wait(fd, write, timeout_ns)
}

/// Interruptible readiness wait over `(fd, cancel_fd)`.
/// Returns `(1, 0)` ready, `(2, 0)` cancelled, `(0, 0)` timeout, `(-1, errno)` error.
pub(crate) fn poll_wait_interruptible(
    fd: i64,
    write: bool,
    cancel_fd: i64,
    timeout_ns: i64,
) -> (i64, i64) {
    back::poll_wait_interruptible(fd, write, cancel_fd, timeout_ns)
}

#[cfg(target_os = "linux")]
pub(crate) use back::{eventfd_nonblock, EpollEvent, epoll_create1, epoll_ctl, epoll_pwait, pread_nowait, io_uring_setup, io_uring_enter, mmap_shared_fd};

#[cfg(target_os = "macos")]
pub(crate) use back::{Kevent, pipe_nonblock, kqueue_create, kevent_call};

/// Pending connection's SO_ERROR (0 means connected), or -1 and errno.
pub(crate) fn tcp_error(fd: i64) -> (i64, i64) {
    back::tcp_error(fd)
}

/// Bound kernel buffering for deterministic loopback backpressure tests.
#[cfg(all(test, not(target_os = "unknown")))]
pub(crate) fn tcp_buffer(fd: i64, send: bool, size: i32) -> (i64, i64) {
    back::tcp_buffer(fd, send, size)
}

/// Open `path` with `flags` (the platform's own flag bits, which the
/// caller names): a descriptor, or `-1` and the error number. The name
/// is bytes without a NUL; a name longer than `PATH_MAX` or carrying a
/// NUL of its own is `EINVAL`.
pub(crate) fn open(path: &[u8], flags: i32) -> (i64, i64) {
    with_name(path, |name| back::open(name, flags)).unwrap_or_else(|e| (-1, e))
}

/// The environment entry `name` names (bytes without a NUL), or `None`
/// when it is unset. The answer borrows the environment block, which
/// lives as long as the process, and costs no allocation: this is what
/// the allocator itself reads its settings through.
pub(crate) fn getenv(name: &[u8]) -> Option<&'static [u8]> {
    let p = with_name(name, back::getenv).ok()?;
    if p.is_null() {
        return None;
    }
    Some(unsafe { std::ffi::CStr::from_ptr(p.cast()) }.to_bytes())
}

// ---------------------------------------------------------------------------
// This process
// ---------------------------------------------------------------------------

/// Leave the process at once with `code`: `_exit(2)` semantics, so no
/// `atexit` handler and no buffered output runs. This is the only exit
/// a signal handler or an allocator may take, and it is what the
/// `Exhausted` fault path leaves through.
pub(crate) fn exit(code: i32) -> ! {
    back::exit(code)
}

/// This process's own id. The one call here with no failure mode.
///
/// No runtime path needs it yet (the language side signals through
/// `cinch_signal_send` and reads a child's id from `cinch_pipe_pid`),
/// so it is `allow(dead_code)` and the layer's test is its only caller.
/// It stays because the process-control seam of the design (section
/// 5.1) is where it lands, and a pinned number with a test is cheaper
/// than the second binding it would take to add it later.
#[allow(dead_code)]
pub(crate) fn getpid() -> i64 {
    back::getpid()
}

/// Send signal `sig` to process `pid` (the platform's signal numbers):
/// 0, or `-1` and the error number.
pub(crate) fn kill(pid: i64, sig: i64) -> (i64, i64) {
    back::kill(pid, sig)
}

/// Sleep until a signal arrives: `-1` and `EINTR` on the ordinary
/// path, and never a success value. Used to park a thread that has
/// lost an exit race, so returning at all only ever means another
/// signal arrived.
pub(crate) fn pause() -> (i64, i64) {
    back::pause()
}

/// Register `f` to run when the process exits normally: 0, or `-1` and
/// the error number. Not a kernel entry point (the C library keeps the
/// list), but the allocator's `CINCH_ALLOC_STATS` line needs it before
/// any allocation can happen.
pub(crate) fn atexit(f: extern "C" fn()) -> (i64, i64) {
    back::atexit(f)
}

// ---------------------------------------------------------------------------
// Memory
// ---------------------------------------------------------------------------

/// `size` bytes of read/write private anonymous memory: the address, or
/// `-1` and the error number. Anonymous memory is what the stack guard
/// and the alternate signal stack are made of.
pub(crate) fn mmap_anon(size: usize) -> (i64, i64) {
    back::mmap_anon(size)
}

/// Reserve `size` bytes of private anonymous address space with no
/// access, committing nothing: the address, or `-1` and the error
/// number. [`mprotect`] makes parts of it usable. The small-object
/// allocator ([`crate::small`]) carves its pages from one such range.
pub(crate) fn mmap_reserve(size: usize) -> (i64, i64) {
    back::mmap_reserve(size)
}

/// Create a private read-only mapping of the first `size` bytes of a file.
#[cfg(not(target_os = "unknown"))]
pub(crate) fn mmap_file_readonly(fd: i64, size: usize) -> (i64, i64) {
    back::mmap_file_readonly(fd, size)
}

/// Release a mapping: 0, or `-1` and the error number.
pub(crate) fn munmap(addr: i64, size: usize) -> (i64, i64) {
    back::munmap(addr, size)
}

/// Set the access protection of `size` bytes at `addr` (the platform's
/// `PROT_*` bits, which the caller names): 0, or `-1` and the error
/// number.
pub(crate) fn mprotect(addr: i64, size: usize, prot: i32) -> (i64, i64) {
    back::mprotect(addr, size, prot)
}

/// A word that identifies the calling thread among the live threads, read
/// from the thread register in one instruction: the thread's TSD base
/// (`TPIDRRO_EL0`, low bits masked) on Darwin arm64, the thread pointer
/// (`TPIDR_EL0`, or the TCB self pointer at `fs:0`) on Linux. A thread
/// that has exited may have its word reused by a later thread. Targets
/// without such a register answer [`NO_THREAD_WORD`], which no thread
/// matches. Not a system call: it is here because the registers are the
/// platform's ABI.
#[inline(always)]
pub(crate) fn thread_word() -> usize {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        let w: usize;
        // SAFETY: reading the read-only thread register has no effects.
        unsafe { std::arch::asm!("mrs {}, tpidrro_el0", out(reg) w, options(nomem, nostack, preserves_flags)) };
        w & !7
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        let w: usize;
        // SAFETY: as above.
        unsafe { std::arch::asm!("mrs {}, tpidr_el0", out(reg) w, options(nomem, nostack, preserves_flags)) };
        w
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let w: usize;
        // SAFETY: `fs:0` is the TCB's pointer to itself on x86_64 Linux,
        // readable by its thread at any time.
        unsafe { std::arch::asm!("mov {}, fs:0", out(reg) w, options(nostack, preserves_flags, readonly)) };
        w
    }
    #[cfg(not(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "linux", any(target_arch = "aarch64", target_arch = "x86_64"))
    )))]
    {
        NO_THREAD_WORD
    }
}

/// What [`thread_word`] answers where no thread register is read; no
/// thread's word is ever this value (a thread register holds an aligned
/// address).
pub(crate) const NO_THREAD_WORD: usize = 1;

/// The system page size in bytes. Cannot fail: the platform answers a
/// fixed power of two for the life of the process.
pub(crate) fn getpagesize() -> usize {
    back::getpagesize()
}

/// Cached OS page size in bytes (power-of-two, with 4096-byte fallback).
/// Supports 4 KiB Linux/x86, 16 KiB Apple Silicon / Android 15 / RPi 5,
/// and 64 KiB ARM64 RHEL / WebAssembly linear memory pages without repeated
/// libc calls on allocation paths.
#[inline]
pub(crate) fn page_size() -> usize {
    static CACHED: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    let cached = CACHED.load(core::sync::atomic::Ordering::Relaxed);
    if cached != 0 {
        return cached;
    }
    let raw = getpagesize();
    let ps = if raw >= 4096 && raw.is_power_of_two() {
        raw
    } else {
        4096
    };
    CACHED.store(ps, core::sync::atomic::Ordering::Relaxed);
    ps
}

/// Target D-cache / DMA coherence line size in bytes:
/// * `128` on Apple Silicon (`aarch64` Apple) and POWER (`powerpc` / `powerpc64`)
/// * `32` on bare-metal ARM microcontrollers (Cortex-M7)
/// * `64` on x86, x86_64, non-Apple ARM/AArch64, RISC-V, Wasm, and other targets
#[inline(always)]
pub(crate) const fn cache_line_bytes() -> usize {
    #[cfg(any(
        all(target_vendor = "apple", target_arch = "aarch64"),
        target_arch = "powerpc",
        target_arch = "powerpc64",
    ))]
    {
        128
    }
    #[cfg(all(target_arch = "arm", target_os = "none"))]
    {
        32
    }
    #[cfg(not(any(
        all(target_vendor = "apple", target_arch = "aarch64"),
        target_arch = "powerpc",
        target_arch = "powerpc64",
        all(target_arch = "arm", target_os = "none"),
    )))]
    {
        64
    }
}

/// Mask architectural top-byte / linear-address pointer tags solely for
/// address-range comparisons (`small::owns`, `OVERLAPPING_SCOPED_BASES`),
/// leaving the original pointer untouched for loads, stores, and frees.
///
/// * `aarch64` (TBI / MTE / PAC): sign-extends bit 55 across bits 56..63,
///   stripping userspace top-byte tags while preserving canonical kernel bits.
/// * `x86_64` (Intel LAM_U57): clears bits 57..62 on userspace addresses
///   (`bit 63 == 0`).
/// * Other targets: identity.
#[inline(always)]
pub(crate) const fn untag_addr(addr: usize) -> usize {
    #[cfg(target_arch = "aarch64")]
    {
        (((addr as isize) << 8) >> 8) as usize
    }
    #[cfg(target_arch = "x86_64")]
    {
        if (addr as isize) >= 0 {
            addr & !(0x3F_usize << 57)
        } else {
            addr
        }
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        addr
    }
}

/// Convenience wrapper around [`untag_addr`] for raw pointers.
#[inline(always)]
#[allow(dead_code)]
pub(crate) fn untag_ptr<T>(p: *const T) -> usize {
    untag_addr(p as usize)
}

// ---------------------------------------------------------------------------
// Signals and threads
// ---------------------------------------------------------------------------

/// Replace the disposition of `sig`. `act` points at the target's
/// `struct sigaction` and `old`, when not null, receives the disposition
/// that was there: 0, or `-1` and the error number.
///
/// # Safety
///
/// Both pointers must be null or point at a live `struct sigaction`
/// with this target's layout ([`crate::stack`] owns it).
pub(crate) unsafe fn sigaction(sig: i32, act: *const c_void, old: *mut c_void) -> (i64, i64) {
    unsafe { back::sigaction(sig, act, old) }
}

/// Install or read the calling thread's alternate signal stack. `ss`
/// points at the target's `stack_t`, and `old`, when not null, receives
/// the one that was there: 0, or `-1` and the error number.
///
/// # Safety
///
/// Both pointers must be null or point at a live `stack_t` with this
/// target's layout ([`crate::stack`] owns it).
pub(crate) unsafe fn sigaltstack(ss: *const c_void, old: *mut c_void) -> (i64, i64) {
    unsafe { back::sigaltstack(ss, old) }
}

/// The calling thread's stack as `(low address, size)`, or `None` when
/// the platform cannot describe it.
pub(crate) fn this_thread_stack() -> Option<(usize, usize)> {
    back::this_thread_stack()
}

/// Create a thread-specific key with no destructor, or `None` when the
/// platform has no slot left. The signal handler reads its zone through
/// this key, and `pthread_getspecific` neither allocates nor takes a
/// lock, which is what makes the read safe inside the handler.
pub(crate) fn thread_key_create() -> Option<Key> {
    back::thread_key_create()
}

/// The value this thread stored under `key`, or null.
///
/// # Safety
///
/// The value is returned as it was stored, so the caller owns what it
/// points at (and a thread that never stored anything answers null).
pub(crate) unsafe fn pthread_getspecific(key: Key) -> *mut c_void {
    unsafe { back::pthread_getspecific(key) }
}

/// Store `value` under `key` for the calling thread: 0, or `-1` and the
/// error number.
///
/// # Safety
///
/// `value` must stay valid while any thread can read it through `key`.
pub(crate) unsafe fn pthread_setspecific(key: Key, value: *const c_void) -> (i64, i64) {
    unsafe { back::pthread_setspecific(key, value) }
}

// ---------------------------------------------------------------------------
// Terminals
// ---------------------------------------------------------------------------

/// Allocate the master end of a pseudo-terminal pair with `flags`: a
/// descriptor, or `-1` and the error number.
///
/// # Safety
///
/// A C library routine with no argument the caller owns beyond the
/// flags; declared `unsafe` because it is a foreign call.
pub(crate) unsafe fn posix_openpt(flags: i32) -> (i64, i64) {
    unsafe { back::posix_openpt(flags) }
}

/// Give the pair's slave to this user with a terminal's mode: 0, or `-1`
/// and the error number.
///
/// # Safety
///
/// `fd` must be a master `posix_openpt` returned.
pub(crate) unsafe fn grantpt(fd: i64) -> (i64, i64) {
    unsafe { back::grantpt(fd) }
}

/// Clear the slave's lock, so its path can be opened: 0, or `-1` and the
/// error number.
///
/// # Safety
///
/// `fd` must be a master `posix_openpt` returned.
pub(crate) unsafe fn unlockpt(fd: i64) -> (i64, i64) {
    unsafe { back::unlockpt(fd) }
}

/// Write the slave's device path for `fd` into `buf` (the answer is a
/// NUL-terminated name inside `buf`): 0, or `-1` and the error number
/// (`ERANGE` when `buf` is too short).
pub(crate) fn ptsname(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    back::ptsname(fd, buf)
}

/// The terminal control call: 0, or `-1` and the error number.
///
/// # Safety
///
/// `arg` must be null or point at the argument `request` expects
/// ([`crate::pty`] owns the window-size layout).
pub(crate) fn ioctl(fd: i64, request: u64, arg: *const u8) -> (i64, i64) {
    back::ioctl(fd, request, arg)
}

pub(crate) fn dlopen(path: &[u8]) -> *mut std::ffi::c_void {
    with_name(path, back::dlopen).unwrap_or(std::ptr::null_mut())
}

pub(crate) fn dlopen_local(path: &[u8]) -> *mut std::ffi::c_void {
    with_name(path, back::dlopen_local).unwrap_or(std::ptr::null_mut())
}

pub(crate) fn dlsym(handle: *mut std::ffi::c_void, sym: &[u8]) -> *mut std::ffi::c_void {
    with_name(sym, |s| back::dlsym(handle, s)).unwrap_or(std::ptr::null_mut())
}

pub(crate) fn dlclose(handle: *mut std::ffi::c_void) -> i32 {
    back::dlclose(handle)
}

/// Query a boolean Darwin `sysctlbyname` flag by NUL-terminated name.
#[cfg(target_os = "macos")]
pub(crate) fn sysctl_flag_nul(name_nul: &[u8]) -> bool {
    back::sysctl_flag_nul(name_nul)
}

/// Query a Linux ELF auxiliary vector entry (`AT_HWCAP`, `AT_HWCAP2`, ...).
#[cfg(target_os = "linux")]
pub(crate) fn getauxval(kind: usize) -> usize {
    back::getauxval(kind)
}

#[cfg(target_os = "linux")]
pub(crate) fn inotify_init_nonblock() -> (i64, i64) {
    back::inotify_init_nonblock()
}

#[cfg(target_os = "linux")]
pub(crate) fn inotify_add_watch(fd: i64, path: &[u8], mask: u32) -> (i64, i64) {
    match with_name(path, |p| back::inotify_add_watch(fd, p, mask)) {
        Ok(res) => res,
        Err(e) => (-1, e),
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn inotify_rm_watch(fd: i64, wd: i32) -> (i64, i64) {
    back::inotify_rm_watch(fd, wd)
}

#[cfg(target_os = "linux")]
pub(crate) fn ppoll_fds(fds: &mut [PollFd], timeout_ms: Option<u64>) -> (i64, i64) {
    back::ppoll_fds(fds, timeout_ms)
}

#[cfg(all(
    target_os = "linux",
    any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        target_arch = "riscv64",
        target_arch = "loongarch64",
        target_arch = "x86"
    )
))]
pub(crate) fn futex_wait(word: &std::sync::atomic::AtomicU32, expected: u32) {
    back::futex_wait(word, expected)
}

#[cfg(all(
    target_os = "linux",
    any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        target_arch = "riscv64",
        target_arch = "loongarch64",
        target_arch = "x86"
    )
))]
pub(crate) fn futex_wake(word: &std::sync::atomic::AtomicU32, count: u32) {
    back::futex_wake(word, count)
}

#[cfg(any(
    target_os = "linux",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
    target_os = "illumos",
    target_os = "solaris",
    target_os = "aix"
))]
pub(crate) fn pipe_nonblock() -> Result<(i64, i64), i64> {
    back::pipe_nonblock()
}

// ---------------------------------------------------------------------------
// Names
// ---------------------------------------------------------------------------

/// Run `f` with `bytes` as a NUL-terminated name, or answer `EINVAL`
/// when the name cannot be one: longer than `PATH_MAX`, or carrying a
/// NUL of its own (which the kernel would read as the end of the name,
/// silently opening a different file).
fn with_name<R>(bytes: &[u8], f: impl FnOnce(&[u8]) -> R) -> Result<R, i64> {
    let mut name = [0u8; back::PATH_MAX + 1];
    if bytes.len() > back::PATH_MAX || bytes.contains(&0) {
        return Err(EINVAL);
    }
    name[..bytes.len()].copy_from_slice(bytes);
    Ok(f(&name[..bytes.len() + 1]))
}
