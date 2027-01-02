//! The Linux backend: the `syscall` instruction, with the numbers
//! pinned per architecture in this module's own table.
//!
//! Linux syscall numbers are a stable ABI: a number a kernel accepted in
//! 2010 is the same number today, and a raw `syscall` needs no C library
//! at all, which is what will let a static Cinch binary drop glibc
//! (design/base-as-a-package.md section 5).
//!
//! # Coverage
//!
//! The table supports `x86_64`, `aarch64` and 32-bit `x86`. The entropy
//! syscall path has been executed on x86_64 through isolated provider,
//! runtime ABI and public consumer checks. That evidence does not
//! qualify every operation in this module. The aarch64 and x86 entropy
//! numbers have been checked against kernel UAPI tables, with no new
//! runtime execution claim for those targets.
//!
//! # The two sections
//!
//! The first section issues raw syscalls and converts the kernel's
//! negative-`errno` convention into `sys`'s `(result, errno)` pair. The
//! second declares C library functions for the calls Linux has no
//! nameable syscall for (the pthread ABI, the signal-disposition
//! structs, the page size, `getenv`/`atexit`, and the pseudo-terminal
//! allocation, whose `grantpt` issues its own control calls). Both are
//! here, in `sys/`, so that this directory stays the one place a foreign
//! symbol is named.

use std::ffi::c_void;
use std::ptr::null_mut;

use super::EINVAL;

/// `pthread_key_t` on Linux is `unsigned int`.
pub(crate) type Key = u32;

/// `PATH_MAX` on Linux: the longest name a path may be, terminator
/// excluded.
pub(crate) const PATH_MAX: usize = 4096;

/// `AT_FDCWD`: the "relative to the working directory" descriptor
/// `openat` takes.
const AT_FDCWD: i64 = -100;

/// `O_CLOEXEC`: the descriptor must not survive an `exec`.
const O_CLOEXEC: i32 = 0o2000000;

/// `PROT_NONE`.
const PROT_NONE: i32 = 0;
/// `PROT_READ`.
const PROT_READ: i32 = 1;
/// `PROT_WRITE`.
const PROT_WRITE: i32 = 2;
/// `MAP_PRIVATE`.
const MAP_PRIVATE: i32 = 2;
/// `MAP_ANONYMOUS` (the same value on every Linux architecture).
const MAP_ANONYMOUS: i32 = 0x20;
/// `MAP_NORESERVE` (the same value on x86_64 and aarch64).
const MAP_NORESERVE: i32 = 0x4000;

// ---------------------------------------------------------------------------
// The pinned numbers
// ---------------------------------------------------------------------------

/// The syscall numbers, from the x86_64 table (`arch/x86/entry/syscalls`).
#[cfg(target_arch = "x86_64")]
mod nr {
    pub(super) const READ: i64 = 0;
    pub(super) const WRITE: i64 = 1;
    pub(super) const CLOSE: i64 = 3;
    pub(super) const SOCKET: i64 = 41;
    pub(super) const CONNECT: i64 = 42;
    pub(super) const SENDTO: i64 = 44;
    pub(super) const RECVFROM: i64 = 45;
    pub(super) const SETSOCKOPT: i64 = 54;
    pub(super) const GETSOCKOPT: i64 = 55;
    pub(super) const PPOLL: i64 = 271;
    /// Blocking kernel cryptographic entropy (`getrandom`).
    pub(super) const GETRANDOM: i64 = 318;
    pub(super) const MMAP: i64 = 9;
    pub(super) const MPROTECT: i64 = 10;
    pub(super) const MUNMAP: i64 = 11;
    pub(super) const IOCTL: i64 = 16;
    pub(super) const GETPID: i64 = 39;
    pub(super) const GETTID: i64 = 186;
    pub(super) const FUTEX: i64 = 202;
    pub(super) const KILL: i64 = 62;
    pub(super) const RT_SIGSUSPEND: i64 = 130;
    pub(super) const EXIT_GROUP: i64 = 231;
    pub(super) const INOTIFY_ADD_WATCH: i64 = 254;
    pub(super) const INOTIFY_RM_WATCH: i64 = 255;
    pub(super) const OPENAT: i64 = 257;
    pub(super) const PIPE2: i64 = 293;
    pub(super) const INOTIFY_INIT1: i64 = 294;
    pub(super) const EPOLL_CTL: i64 = 233;
    pub(super) const EPOLL_PWAIT: i64 = 281;
    pub(super) const EVENTFD2: i64 = 290;
    pub(super) const EPOLL_CREATE1: i64 = 291;
    pub(super) const PREADV2: i64 = 327;
    pub(super) const PWRITEV2: i64 = 328;
    pub(super) const IO_URING_SETUP: i64 = 425;
    pub(super) const IO_URING_ENTER: i64 = 426;
    pub(super) const IO_URING_REGISTER: i64 = 427;
}

/// The syscall numbers, from the generic table Linux uses on aarch64,
/// riscv64, and loongarch64 (`include/uapi/asm-generic/unistd.h`).
#[cfg(any(target_arch = "aarch64", target_arch = "riscv64", target_arch = "loongarch64"))]
mod nr {
    pub(super) const EVENTFD2: i64 = 19;
    pub(super) const EPOLL_CREATE1: i64 = 20;
    pub(super) const EPOLL_CTL: i64 = 21;
    pub(super) const EPOLL_PWAIT: i64 = 22;
    pub(super) const INOTIFY_INIT1: i64 = 26;
    pub(super) const INOTIFY_ADD_WATCH: i64 = 27;
    pub(super) const INOTIFY_RM_WATCH: i64 = 28;
    pub(super) const IOCTL: i64 = 29;
    pub(super) const OPENAT: i64 = 56;
    pub(super) const CLOSE: i64 = 57;
    pub(super) const PIPE2: i64 = 59;
    /// Blocking kernel cryptographic entropy (`getrandom`).
    pub(super) const GETRANDOM: i64 = 278;
    pub(super) const READ: i64 = 63;
    pub(super) const WRITE: i64 = 64;
    pub(super) const PPOLL: i64 = 73;
    pub(super) const EXIT_GROUP: i64 = 94;
    pub(super) const FUTEX: i64 = 98;
    pub(super) const KILL: i64 = 129;
    pub(super) const RT_SIGSUSPEND: i64 = 133;
    pub(super) const GETPID: i64 = 172;
    #[cfg(target_arch = "aarch64")]
    pub(super) const GETTID: i64 = 178;
    pub(super) const SOCKET: i64 = 198;
    pub(super) const CONNECT: i64 = 203;
    pub(super) const SENDTO: i64 = 206;
    pub(super) const RECVFROM: i64 = 207;
    pub(super) const SETSOCKOPT: i64 = 208;
    pub(super) const GETSOCKOPT: i64 = 209;
    pub(super) const MUNMAP: i64 = 215;
    pub(super) const MMAP: i64 = 222;
    pub(super) const MPROTECT: i64 = 226;
    pub(super) const PREADV2: i64 = 286;
    pub(super) const PWRITEV2: i64 = 287;
    pub(super) const IO_URING_SETUP: i64 = 425;
    pub(super) const IO_URING_ENTER: i64 = 426;
    pub(super) const IO_URING_REGISTER: i64 = 427;
}

/// The syscall numbers, from the 32-bit x86 table
/// (`arch/x86/entry/syscalls/syscall_32.tbl`). It is a table of its own:
/// `mmap2` is the page-granular mapping (there is no `mmap`), and the
/// numbers agree with neither 64-bit table.
#[cfg(target_arch = "x86")]
mod nr {
    pub(super) const READ: i64 = 3;
    pub(super) const WRITE: i64 = 4;
    pub(super) const CLOSE: i64 = 6;
    /// Blocking kernel cryptographic entropy (`getrandom`).
    pub(super) const GETRANDOM: i64 = 355;
    pub(super) const MMAP: i64 = 192;
    pub(super) const MPROTECT: i64 = 125;
    pub(super) const MUNMAP: i64 = 91;
    pub(super) const IOCTL: i64 = 54;
    pub(super) const GETPID: i64 = 20;
    pub(super) const KILL: i64 = 37;
    pub(super) const RT_SIGSUSPEND: i64 = 179;
    pub(super) const EXIT_GROUP: i64 = 252;
    pub(super) const FUTEX: i64 = 240;
    pub(super) const INOTIFY_ADD_WATCH: i64 = 292;
    pub(super) const INOTIFY_RM_WATCH: i64 = 293;
    pub(super) const OPENAT: i64 = 295;
    pub(super) const PIPE2: i64 = 331;
    pub(super) const INOTIFY_INIT1: i64 = 332;
    pub(super) const SOCKET: i64 = 359;
    pub(super) const CONNECT: i64 = 362;
    pub(super) const SENDTO: i64 = 369;
    pub(super) const RECVFROM: i64 = 371;
    pub(super) const SETSOCKOPT: i64 = 366;
    pub(super) const GETSOCKOPT: i64 = 365;
    pub(super) const PPOLL: i64 = 309;
}

#[cfg(target_arch = "arm")]
mod nr {
    pub(super) const READ: i64 = 3;
    pub(super) const WRITE: i64 = 4;
    pub(super) const CLOSE: i64 = 6;
    pub(super) const GETRANDOM: i64 = 384;
    pub(super) const MMAP: i64 = 192;
    pub(super) const MPROTECT: i64 = 125;
    pub(super) const MUNMAP: i64 = 91;
    pub(super) const IOCTL: i64 = 54;
    pub(super) const GETPID: i64 = 20;
    pub(super) const KILL: i64 = 37;
    pub(super) const RT_SIGSUSPEND: i64 = 179;
    pub(super) const EXIT_GROUP: i64 = 248;
    pub(super) const INOTIFY_ADD_WATCH: i64 = 317;
    pub(super) const INOTIFY_RM_WATCH: i64 = 318;
    pub(super) const OPENAT: i64 = 322;
    pub(super) const PIPE2: i64 = 359;
    pub(super) const INOTIFY_INIT1: i64 = 360;
    pub(super) const SOCKET: i64 = 281;
    pub(super) const CONNECT: i64 = 283;
    pub(super) const SENDTO: i64 = 290;
    pub(super) const RECVFROM: i64 = 292;
    pub(super) const SETSOCKOPT: i64 = 294;
    pub(super) const GETSOCKOPT: i64 = 295;
    pub(super) const PPOLL: i64 = 336;
}

#[cfg(target_arch = "powerpc64")]
mod nr {
    pub(super) const READ: i64 = 3;
    pub(super) const WRITE: i64 = 4;
    pub(super) const CLOSE: i64 = 6;
    pub(super) const GETRANDOM: i64 = 359;
    pub(super) const MMAP: i64 = 90;
    pub(super) const MPROTECT: i64 = 125;
    pub(super) const MUNMAP: i64 = 91;
    pub(super) const IOCTL: i64 = 54;
    pub(super) const GETPID: i64 = 20;
    pub(super) const KILL: i64 = 37;
    pub(super) const RT_SIGSUSPEND: i64 = 178;
    pub(super) const EXIT_GROUP: i64 = 234;
    pub(super) const INOTIFY_ADD_WATCH: i64 = 276;
    pub(super) const INOTIFY_RM_WATCH: i64 = 277;
    pub(super) const OPENAT: i64 = 286;
    pub(super) const PIPE2: i64 = 317;
    pub(super) const INOTIFY_INIT1: i64 = 318;
    pub(super) const SOCKET: i64 = 326;
    pub(super) const CONNECT: i64 = 328;
    pub(super) const SENDTO: i64 = 335;
    pub(super) const RECVFROM: i64 = 337;
    pub(super) const SETSOCKOPT: i64 = 339;
    pub(super) const GETSOCKOPT: i64 = 340;
    pub(super) const PPOLL: i64 = 281;
}

#[cfg(target_arch = "s390x")]
mod nr {
    pub(super) const READ: i64 = 3;
    pub(super) const WRITE: i64 = 4;
    pub(super) const CLOSE: i64 = 6;
    pub(super) const GETRANDOM: i64 = 349;
    pub(super) const MMAP: i64 = 90;
    pub(super) const MPROTECT: i64 = 125;
    pub(super) const MUNMAP: i64 = 91;
    pub(super) const IOCTL: i64 = 54;
    pub(super) const GETPID: i64 = 20;
    pub(super) const KILL: i64 = 37;
    pub(super) const RT_SIGSUSPEND: i64 = 179;
    pub(super) const EXIT_GROUP: i64 = 248;
    pub(super) const INOTIFY_ADD_WATCH: i64 = 285;
    pub(super) const INOTIFY_RM_WATCH: i64 = 286;
    pub(super) const OPENAT: i64 = 288;
    pub(super) const PIPE2: i64 = 325;
    pub(super) const INOTIFY_INIT1: i64 = 324;
    pub(super) const SOCKET: i64 = 359;
    pub(super) const CONNECT: i64 = 362;
    pub(super) const SENDTO: i64 = 369;
    pub(super) const RECVFROM: i64 = 371;
    pub(super) const SETSOCKOPT: i64 = 366;
    pub(super) const GETSOCKOPT: i64 = 365;
    pub(super) const PPOLL: i64 = 302;
}

#[cfg(target_arch = "mips")]
mod nr {
    pub(super) const READ: i64 = 4003;
    pub(super) const WRITE: i64 = 4004;
    pub(super) const CLOSE: i64 = 4006;
    pub(super) const GETRANDOM: i64 = 4353;
    pub(super) const MMAP: i64 = 4210;
    pub(super) const MPROTECT: i64 = 4125;
    pub(super) const MUNMAP: i64 = 4091;
    pub(super) const IOCTL: i64 = 4054;
    pub(super) const GETPID: i64 = 4020;
    pub(super) const KILL: i64 = 4037;
    pub(super) const RT_SIGSUSPEND: i64 = 4199;
    pub(super) const EXIT_GROUP: i64 = 4246;
    pub(super) const INOTIFY_ADD_WATCH: i64 = 4285;
    pub(super) const INOTIFY_RM_WATCH: i64 = 4286;
    pub(super) const OPENAT: i64 = 4288;
    pub(super) const PIPE2: i64 = 4328;
    pub(super) const INOTIFY_INIT1: i64 = 4329;
    pub(super) const SOCKET: i64 = 4183;
    pub(super) const CONNECT: i64 = 4170;
    pub(super) const SENDTO: i64 = 4180;
    pub(super) const RECVFROM: i64 = 4176;
    pub(super) const SETSOCKOPT: i64 = 4181;
    pub(super) const GETSOCKOPT: i64 = 4172;
    pub(super) const PPOLL: i64 = 4302;
}

#[cfg(target_arch = "mips64")]
mod nr {
    pub(super) const READ: i64 = 5000;
    pub(super) const WRITE: i64 = 5001;
    pub(super) const CLOSE: i64 = 5003;
    pub(super) const GETRANDOM: i64 = 5313;
    pub(super) const MMAP: i64 = 5009;
    pub(super) const MPROTECT: i64 = 5010;
    pub(super) const MUNMAP: i64 = 5011;
    pub(super) const IOCTL: i64 = 5015;
    pub(super) const GETPID: i64 = 5038;
    pub(super) const KILL: i64 = 5060;
    pub(super) const RT_SIGSUSPEND: i64 = 5128;
    pub(super) const EXIT_GROUP: i64 = 5205;
    pub(super) const INOTIFY_ADD_WATCH: i64 = 5244;
    pub(super) const INOTIFY_RM_WATCH: i64 = 5245;
    pub(super) const OPENAT: i64 = 5247;
    pub(super) const PIPE2: i64 = 5287;
    pub(super) const INOTIFY_INIT1: i64 = 5288;
    pub(super) const SOCKET: i64 = 5040;
    pub(super) const CONNECT: i64 = 5041;
    pub(super) const SENDTO: i64 = 5043;
    pub(super) const RECVFROM: i64 = 5044;
    pub(super) const SETSOCKOPT: i64 = 5053;
    pub(super) const GETSOCKOPT: i64 = 5054;
    pub(super) const PPOLL: i64 = 5261;
}

#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "x86",
    target_arch = "arm",
    target_arch = "riscv64",
    target_arch = "loongarch64",
    target_arch = "powerpc64",
    target_arch = "s390x",
    target_arch = "mips",
    target_arch = "mips64"
)))]
compile_error!(
    "the Linux syscall numbers are pinned for x86_64, aarch64, x86, arm, riscv64, loongarch64, powerpc64, s390x, mips and mips64; \
     another architecture needs its own column in this table"
);

// ---------------------------------------------------------------------------
// The instruction
// ---------------------------------------------------------------------------

/// The `syscall` instruction: number in `rax`, arguments in `rdi`,
/// `rsi`, `rdx`, `r10`, `r8`, `r9`, result in `rax`. `rcx` and `r11`
/// are the instruction's own scratch registers and are declared
/// clobbered.
///
/// # Safety
///
/// The number and the arguments must be a call this process may make,
/// with pointer arguments pointing at memory the kernel may read or
/// write as that call requires.
#[cfg(target_arch = "x86_64")]
unsafe fn syscall(n: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let ret: i64;
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") n => ret,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            in("r10") a4,
            in("r8") a5,
            in("r9") a6,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack, preserves_flags)
        );
    }
    ret
}

/// The `syscall` instruction: number in `x8`, arguments in `x0` to `x5`,
/// result in `x0`.
///
/// # Safety
///
/// The number and the arguments must be a call this process may make,
/// with pointer arguments pointing at memory the kernel may read or
/// write as that call requires.
#[cfg(target_arch = "aarch64")]
unsafe fn syscall(n: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let ret: i64;
    unsafe {
        core::arch::asm!(
            "svc 0",
            inlateout("x0") a1 => ret,
            in("x1") a2,
            in("x2") a3,
            in("x3") a4,
            in("x4") a5,
            in("x5") a6,
            in("x8") n,
            options(nostack, preserves_flags)
        );
    }
    ret
}

/// The `int 0x80` trap: number in `eax`, arguments in `ebx`, `ecx`,
/// `edx`, `esi`, `edi`, `ebp`, result in `eax`.
///
/// The sixth argument register is `ebp`, which the compiler keeps as the
/// frame pointer, so the trap saves and restores it around the call: the
/// kernel reads the argument from `ebp` and the frame pointer is put back
/// before any code that could need it runs. Every register is 32 bits, so
/// the words are truncated on the way in and sign-extended on the way
/// out, which is what the kernel's `-errno` convention needs to survive.
///
/// # Safety
///
/// The number and the arguments must be a call this process may make,
/// with pointer arguments pointing at memory the kernel may read or
/// write as that call requires.
#[cfg(target_arch = "x86")]
unsafe fn syscall(n: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let ret: i32;
    // `esi` cannot be an inline-asm operand on i686 (LLVM reserves it), so
    // the two registers it shares with the frame pointer travel through
    // memory: the trap loads them after the compiler has finished with
    // them.
    let through_memory: [i32; 2] = [a4 as i32, a6 as i32];
    unsafe {
        core::arch::asm!(
            "push ebp",
            "mov ebp, [{args} + 4]",
            "mov esi, [{args}]",
            "int 0x80",
            "pop ebp",
            args = in(reg) through_memory.as_ptr(),
            inlateout("eax") n as i32 => ret,
            in("ebx") a1 as i32,
            in("ecx") a2 as i32,
            in("edx") a3 as i32,
            in("edi") a5 as i32,
            options(nostack, preserves_flags)
        );
    }
    i64::from(ret)
}

#[cfg(target_arch = "riscv64")]
unsafe fn syscall(n: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let ret: i64;
    unsafe {
        core::arch::asm!(
            "ecall",
            inlateout("a0") a1 => ret,
            in("a1") a2,
            in("a2") a3,
            in("a3") a4,
            in("a4") a5,
            in("a5") a6,
            in("a7") n,
            options(nostack, preserves_flags)
        );
    }
    ret
}

#[cfg(target_arch = "loongarch64")]
unsafe fn syscall(n: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let ret: i64;
    unsafe {
        core::arch::asm!(
            "syscall 0",
            inlateout("$a0") a1 => ret,
            in("$a1") a2,
            in("$a2") a3,
            in("$a3") a4,
            in("$a4") a5,
            in("$a5") a6,
            in("$a7") n,
            options(nostack, preserves_flags)
        );
    }
    ret
}

#[cfg(target_arch = "arm")]
unsafe fn syscall(n: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let ret: i32;
    unsafe {
        core::arch::asm!(
            "svc 0",
            inlateout("r0") a1 as i32 => ret,
            in("r1") a2 as i32,
            in("r2") a3 as i32,
            in("r3") a4 as i32,
            in("r4") a5 as i32,
            in("r5") a6 as i32,
            in("r7") n as i32,
            options(nostack, preserves_flags)
        );
    }
    i64::from(ret)
}

#[cfg(any(
    target_arch = "powerpc64",
    target_arch = "s390x",
    target_arch = "mips",
    target_arch = "mips64"
))]
unsafe fn syscall(n: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    unsafe extern "C" {
        #[link_name = "syscall"]
        fn libc_syscall(num: isize, ...) -> isize;
        fn __errno_location() -> *mut i32;
    }
    let r = unsafe {
        libc_syscall(
            n as isize,
            a1 as isize,
            a2 as isize,
            a3 as isize,
            a4 as isize,
            a5 as isize,
            a6 as isize,
        )
    };
    if r == -1 {
        -i64::from(unsafe { *__errno_location() })
    } else {
        r as i64
    }
}

/// The kernel's convention, made `sys`'s: a result in `-4095..=-1` is
/// `-errno`, so it becomes `(-1, errno)`; anything else is the value
/// itself with no error. No address or count this interface returns can
/// land in that band (`0xffff_ffff_ffff_f001` and up is not a canonical
/// user address on either architecture).
fn split(raw: i64) -> (i64, i64) {
    if (-4095..=-1).contains(&raw) {
        (-1, -raw)
    } else {
        (raw, 0)
    }
}

// ---------------------------------------------------------------------------
// Raw syscalls
// ---------------------------------------------------------------------------

pub(crate) fn write(fd: i64, buf: &[u8]) -> (i64, i64) {
    let raw = unsafe { syscall(nr::WRITE, fd, buf.as_ptr() as i64, buf.len() as i64, 0, 0, 0) };
    split(raw)
}

pub(crate) fn read(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    let raw = unsafe { syscall(nr::READ, fd, buf.as_mut_ptr() as i64, buf.len() as i64, 0, 0, 0) };
    split(raw)
}

pub(super) const EWOULDBLOCK: i64 = 11;
pub(super) const EINPROGRESS: i64 = 115;

pub(super) fn tcp_socket(ipv6: bool) -> (i64, i64) {
    // SOCK_STREAM | SOCK_NONBLOCK | SOCK_CLOEXEC, atomically at creation.
    split(unsafe { syscall(nr::SOCKET, if ipv6 { 10 } else { 2 }, 1 | 0x800 | 0x80000, 0, 0, 0, 0) })
}

pub(super) fn tcp_connect(fd: i64, addr: &[u8]) -> (i64, i64) {
    split(unsafe { syscall(nr::CONNECT, fd, addr.as_ptr() as i64, addr.len() as i64, 0, 0, 0) })
}

pub(super) fn tcp_recv(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    // MSG_DONTWAIT is per call; O_NONBLOCK on a dup would affect all dups.
    split(unsafe { syscall(nr::RECVFROM, fd, buf.as_mut_ptr() as i64, buf.len() as i64, 0x40, 0, 0) })
}

pub(super) fn tcp_prepare_write(_fd: i64) -> (i64, i64) {
    (0, 0) // MSG_NOSIGNAL is set on every send below.
}

pub(super) fn tcp_send(fd: i64, buf: &[u8]) -> (i64, i64) {
    // MSG_DONTWAIT | MSG_NOSIGNAL.
    split(unsafe { syscall(nr::SENDTO, fd, buf.as_ptr() as i64, buf.len() as i64, 0x40 | 0x4000, 0, 0) })
}

pub(super) fn tcp_wait(fd: i64, write: bool, timeout_ns: i64) -> (i64, i64) {
    let mut poll = super::PollFd { fd: fd as i32, events: if write { 4 } else { 1 }, revents: 0 };
    // ppoll's old timespec uses native longs, including on 32-bit x86.
    // Calls are cancellation quanta, not multi-year absolute deadlines.
    let timeout = [(timeout_ns / 1_000_000_000) as isize, (timeout_ns % 1_000_000_000) as isize];
    let timeout_ptr = if timeout_ns < 0 { 0 } else { timeout.as_ptr() as i64 };
    let result = split(unsafe {
        syscall(nr::PPOLL, &mut poll as *mut super::PollFd as i64, 1,
            timeout_ptr, 0, 0, 0)
    });
    if result.0 > 0 && poll.revents & 0x20 != 0 {
        (-1, 9) // POLLNVAL -> EBADF
    } else {
        result
    }
}

/// Interruptible poll wait over `(fd, cancel_fd)`. Returns:
/// * `(1, 0)` if `fd` is ready (or hung up / errored — caller reads cause),
/// * `(2, 0)` if `cancel_fd` fired,
/// * `(0, 0)` if timed out,
/// * `(-1, errno)` on error.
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
    let timeout = [(timeout_ns / 1_000_000_000) as isize, (timeout_ns % 1_000_000_000) as isize];
    let timeout_ptr = if timeout_ns < 0 { 0 } else { timeout.as_ptr() as i64 };
    let result = split(unsafe {
        syscall(nr::PPOLL, polls.as_mut_ptr() as i64, 2, timeout_ptr, 0, 0, 0)
    });
    if result.0 <= 0 {
        return result;
    }
    if polls[0].revents & 0x20 != 0 {
        return (-1, 9); // POLLNVAL -> EBADF
    }
    if polls[1].revents & 1 != 0 {
        return (2, 0);
    }
    if polls[0].revents != 0 {
        return (1, 0);
    }
    (0, 0)
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn eventfd_nonblock() -> (i64, i64) {
    // EFD_CLOEXEC (0o2000000) | EFD_NONBLOCK (0o4000)
    split(unsafe { syscall(nr::EVENTFD2, 0, 0o2004000, 0, 0, 0, 0) })
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub(crate) fn eventfd_nonblock() -> (i64, i64) {
    (-1, 38)
}

#[cfg(target_arch = "x86_64")]
#[repr(C, packed)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EpollEvent {
    pub events: u32,
    pub data: u64,
}

#[cfg(not(target_arch = "x86_64"))]
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EpollEvent {
    pub events: u32,
    pub data: u64,
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn epoll_create1() -> (i64, i64) {
    // EPOLL_CLOEXEC = 0o2000000
    split(unsafe { syscall(nr::EPOLL_CREATE1, 0o2000000, 0, 0, 0, 0, 0) })
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn epoll_ctl(epfd: i64, op: i32, fd: i64, event: Option<&mut EpollEvent>) -> (i64, i64) {
    let ptr = match event {
        Some(ev) => ev as *mut EpollEvent as i64,
        None => 0,
    };
    split(unsafe { syscall(nr::EPOLL_CTL, epfd, i64::from(op), fd, ptr, 0, 0) })
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn epoll_pwait(epfd: i64, events: &mut [EpollEvent], timeout_ms: i32) -> (i64, i64) {
    split(unsafe {
        syscall(
            nr::EPOLL_PWAIT,
            epfd,
            events.as_mut_ptr() as i64,
            events.len() as i64,
            i64::from(timeout_ms),
            0,
            0,
        )
    })
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn pread_nowait(fd: i64, buf: &mut [u8], offset: i64) -> (i64, i64) {
    #[repr(C)]
    struct Iovec {
        iov_base: *mut u8,
        iov_len: usize,
    }
    let iov = Iovec { iov_base: buf.as_mut_ptr(), iov_len: buf.len() };
    // RWF_NOWAIT = 0x8. Linux preadv2 splits 64-bit offset into (lo, hi).
    let off_lo = (offset as u64 & 0xFFFF_FFFF) as i64;
    let off_hi = ((offset as u64) >> 32) as i64;
    split(unsafe {
        syscall(
            nr::PREADV2,
            fd,
            &iov as *const Iovec as i64,
            1,
            off_lo,
            off_hi,
            0x8,
        )
    })
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn io_uring_setup(entries: u32, params: *mut u8) -> (i64, i64) {
    split(unsafe { syscall(nr::IO_URING_SETUP, i64::from(entries), params as i64, 0, 0, 0, 0) })
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn io_uring_enter(fd: i64, to_submit: u32, min_complete: u32, flags: u32) -> (i64, i64) {
    split(unsafe {
        syscall(
            nr::IO_URING_ENTER,
            fd,
            i64::from(to_submit),
            i64::from(min_complete),
            i64::from(flags),
            0,
            0,
        )
    })
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn mmap_shared_fd(fd: i64, size: usize, offset: i64) -> (i64, i64) {
    // MAP_SHARED = 0x01, MAP_POPULATE = 0x08000
    let raw = unsafe {
        syscall(
            nr::MMAP,
            0,
            size as i64,
            i64::from(PROT_READ | PROT_WRITE),
            0x01 | 0x08000,
            fd,
            offset,
        )
    };
    split(raw)
}

pub(super) fn tcp_error(fd: i64) -> (i64, i64) {
    let mut error = 0i32;
    let mut len = size_of::<i32>() as u32;
    let result = split(unsafe {
        syscall(nr::GETSOCKOPT, fd, 1, 4, &mut error as *mut i32 as i64,
            &mut len as *mut u32 as i64, 0)
    });
    if result.0 < 0 { result } else { (i64::from(error), 0) }
}

#[cfg(test)]
pub(super) fn tcp_buffer(fd: i64, send: bool, size: i32) -> (i64, i64) {
    split(unsafe {
        syscall(nr::SETSOCKOPT, fd, 1, if send { 7 } else { 8 },
            &size as *const i32 as i64, size_of::<i32>() as i64, 0)
    })
}

/// Fill up to `buf.len()` bytes using the initialized kernel generator.
/// Flags are zero: block for initialization, with no insecure entropy mode.
pub(crate) fn getrandom(buf: &mut [u8]) -> (i64, i64) {
    let raw = unsafe {
        // SAFETY: the mutable slice is valid for the exact requested length;
        // the kernel writes only within that region before the call returns.
        syscall(nr::GETRANDOM, buf.as_mut_ptr() as i64, buf.len() as i64, 0, 0, 0, 0)
    };
    split(raw)
}

pub(crate) fn close(fd: i64) -> (i64, i64) {
    split(unsafe { syscall(nr::CLOSE, fd, 0, 0, 0, 0, 0) })
}

/// `openat` relative to the working directory: the syscall that carries
/// both a name and the flags, so one function covers every open.
pub(crate) fn open(name: &[u8], flags: i32) -> (i64, i64) {
    let raw = unsafe {
        syscall(
            nr::OPENAT,
            AT_FDCWD,
            name.as_ptr() as i64,
            i64::from(flags),
            0,
            0,
            0,
        )
    };
    split(raw)
}

pub(crate) fn exit(code: i32) -> ! {
    unsafe { syscall(nr::EXIT_GROUP, i64::from(code), 0, 0, 0, 0, 0) };
    // `exit_group` ends every thread of the process and does not return.
    unsafe { core::hint::unreachable_unchecked() }
}

#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
pub(crate) fn gettid() -> i64 {
    unsafe { syscall(nr::GETTID, 0, 0, 0, 0, 0, 0) }
}

pub(crate) fn getpid() -> i64 {
    unsafe { syscall(nr::GETPID, 0, 0, 0, 0, 0, 0) }
}

pub(crate) fn kill(pid: i64, sig: i64) -> (i64, i64) {
    split(unsafe { syscall(nr::KILL, pid, sig, 0, 0, 0, 0) })
}

/// `rt_sigsuspend` over an all-zero mask. Linux has no `pause` syscall;
/// a suspend on the empty mask is the same wait, with the one difference
/// that a signal the thread had blocked is deliverable while it waits.
/// That is the wait's whole purpose here (the process is already
/// leaving), and the caller loops anyway.
pub(crate) fn pause() -> (i64, i64) {
    let mask = [0u64; 1];
    let raw = unsafe { syscall(nr::RT_SIGSUSPEND, mask.as_ptr() as i64, 8, 0, 0, 0, 0) };
    split(raw)
}

pub(crate) fn mmap_anon(size: usize) -> (i64, i64) {
    let raw = unsafe {
        syscall(
            nr::MMAP,
            0,
            size as i64,
            i64::from(PROT_READ | PROT_WRITE),
            i64::from(MAP_PRIVATE | MAP_ANONYMOUS),
            -1,
            0,
        )
    };
    split(raw)
}

pub(crate) fn mmap_file_readonly(fd: i64, size: usize) -> (i64, i64) {
    let raw = unsafe {
        syscall(nr::MMAP, 0, size as i64, i64::from(PROT_READ), i64::from(MAP_PRIVATE), fd, 0)
    };
    split(raw)
}

pub(crate) fn mmap_reserve(size: usize) -> (i64, i64) {
    let raw = unsafe {
        syscall(
            nr::MMAP,
            0,
            size as i64,
            i64::from(PROT_NONE),
            i64::from(MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE),
            -1,
            0,
        )
    };
    split(raw)
}

pub(crate) fn munmap(addr: i64, size: usize) -> (i64, i64) {
    split(unsafe { syscall(nr::MUNMAP, addr, size as i64, 0, 0, 0, 0) })
}

pub(crate) fn mprotect(addr: i64, size: usize, prot: i32) -> (i64, i64) {
    let raw = unsafe { syscall(nr::MPROTECT, addr, size as i64, i64::from(prot), 0, 0, 0) };
    split(raw)
}

pub(crate) fn ioctl(fd: i64, request: u64, arg: *const u8) -> (i64, i64) {
    let raw = unsafe { syscall(nr::IOCTL, fd, request as i64, arg as i64, 0, 0, 0) };
    split(raw)
}

// ---------------------------------------------------------------------------
// C library, not a syscall
// ---------------------------------------------------------------------------
//
// Everything below is a C library function on Linux: the pthread ABI is
// the library's (the kernel has `clone`, `futex` and thread-local slots,
// not `pthread_create`), a signal disposition crosses as the library's
// `struct sigaction`, the page size comes from the auxiliary vector the
// library already parsed, `getenv` reads the library's `environ`, and
// `grantpt` runs its own control calls. Declared here so this directory
// stays the one place that names a foreign symbol.

/// The declarations themselves.
mod c {
    use std::ffi::c_void;

    use super::Key;

    unsafe extern "C" {
        pub(super) fn sigaction(sig: i32, act: *const c_void, old: *mut c_void) -> i32;
        pub(super) fn sigaltstack(ss: *const c_void, old: *mut c_void) -> i32;
        pub(super) fn pthread_self() -> usize;
        pub(super) fn pthread_key_create(
            key: *mut Key,
            dtor: Option<unsafe extern "C" fn(*mut c_void)>,
        ) -> i32;
        pub(super) fn pthread_getspecific(key: Key) -> *mut c_void;
        pub(super) fn pthread_setspecific(key: Key, value: *const c_void) -> i32;
        pub(super) fn pthread_getattr_np(thread: usize, attr: *mut Attr) -> i32;
        pub(super) fn pthread_attr_getstack(
            attr: *const Attr,
            addr: *mut *mut c_void,
            size: *mut usize,
        ) -> i32;
        pub(super) fn pthread_attr_destroy(attr: *mut Attr) -> i32;
        pub(super) fn getpagesize() -> i32;
        pub(super) fn posix_openpt(flags: i32) -> i32;
        pub(super) fn grantpt(fd: i32) -> i32;
        pub(super) fn unlockpt(fd: i32) -> i32;
        pub(super) fn ptsname_r(fd: i32, buf: *mut u8, len: usize) -> i32;
        pub(super) fn getenv(name: *const u8) -> *const u8;
        pub(super) fn atexit(f: extern "C" fn()) -> i32;
        pub(super) fn dlopen(path: *const u8, mode: i32) -> *mut c_void;
        pub(super) fn dlsym(handle: *mut c_void, symbol: *const u8) -> *mut c_void;
        pub(super) fn dlclose(handle: *mut c_void) -> i32;
        pub(super) fn getauxval(kind: usize) -> usize;
    }

    /// Storage for a `pthread_attr_t`: 56 bytes on glibc x86_64 and
    /// musl, 64 on glibc aarch64. Read only through the calls above.
    #[repr(C, align(16))]
    pub(super) struct Attr(pub(super) [u8; 128]);
}

pub(crate) unsafe fn sigaction(sig: i32, act: *const c_void, old: *mut c_void) -> (i64, i64) {
    split(i64::from(unsafe { c::sigaction(sig, act, old) }))
}

pub(crate) unsafe fn sigaltstack(ss: *const c_void, old: *mut c_void) -> (i64, i64) {
    split(i64::from(unsafe { c::sigaltstack(ss, old) }))
}

pub(crate) fn this_thread_stack() -> Option<(usize, usize)> {
    let mut attr = c::Attr([0; 128]);
    if unsafe { c::pthread_getattr_np(c::pthread_self(), &mut attr) } != 0 {
        return None;
    }
    let mut addr = null_mut();
    let mut size = 0usize;
    let ok = unsafe { c::pthread_attr_getstack(&attr, &mut addr, &mut size) } == 0;
    unsafe { c::pthread_attr_destroy(&mut attr) };
    ok.then_some((addr as usize, size))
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
    split(i64::from(unsafe { c::pthread_setspecific(key, value) }))
}

pub(crate) fn getpagesize() -> usize {
    let p = unsafe { c::getpagesize() };
    if p > 0 { p as usize } else { 4096 }
}

pub(crate) unsafe fn posix_openpt(flags: i32) -> (i64, i64) {
    split(i64::from(unsafe { c::posix_openpt(flags) }))
}

pub(crate) unsafe fn grantpt(fd: i64) -> (i64, i64) {
    split(i64::from(unsafe { c::grantpt(fd as i32) }))
}

pub(crate) unsafe fn unlockpt(fd: i64) -> (i64, i64) {
    split(i64::from(unsafe { c::unlockpt(fd as i32) }))
}

/// glibc's `ptsname_r` answers the error number itself rather than
/// `-1` with `errno` set, so a positive answer is the error.
pub(crate) fn ptsname(fd: i64, buf: &mut [u8]) -> (i64, i64) {
    let r = unsafe { c::ptsname_r(fd as i32, buf.as_mut_ptr(), buf.len()) };
    if r == 0 {
        (0, 0)
    } else if r > 0 {
        (-1, i64::from(r))
    } else {
        // No `errno` of our own to read on Linux (this module issues raw
        // syscalls and keeps no errno slot), so a `-1` answer can only
        // be reported as the invalid argument it would be.
        (-1, EINVAL)
    }
}

pub(crate) fn getenv(name: &[u8]) -> *const u8 {
    unsafe { c::getenv(name.as_ptr()) }
}

pub(crate) fn atexit(f: extern "C" fn()) -> (i64, i64) {
    split(i64::from(unsafe { c::atexit(f) }))
}

/// `RTLD_LAZY | RTLD_LOCAL` on Linux (`0x1`).
const RTLD_LAZY: i32 = 0x1;
/// `RTLD_NOW | RTLD_LOCAL` on Linux (`0x2`): resolve all symbols immediately
/// without polluting the global symbol namespace so coexisting hotpatch
/// bundles stay isolated.
const RTLD_NOW_LOCAL: i32 = 0x2;

pub(crate) fn dlopen(path_nul: &[u8]) -> *mut c_void {
    unsafe { c::dlopen(path_nul.as_ptr(), RTLD_LAZY) }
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

pub(crate) fn getauxval(kind: usize) -> usize {
    unsafe { c::getauxval(kind) }
}

// ---------------------------------------------------------------------------
// File watching (inotify + non-blocking wakeup pipe + ppoll)
// ---------------------------------------------------------------------------

/// `O_NONBLOCK` on Linux (`x86_64`, `aarch64`, `x86`).
const O_NONBLOCK: i32 = 0o0004000;

/// Kernel `struct timespec` for `ppoll`.
#[repr(C)]
#[derive(Copy, Clone)]
struct Timespec {
    tv_sec: isize,
    tv_nsec: isize,
}

/// Create a non-blocking, close-on-exec inotify instance.
pub(crate) fn inotify_init_nonblock() -> (i64, i64) {
    let flags = i64::from(O_NONBLOCK | O_CLOEXEC);
    split(unsafe { syscall(nr::INOTIFY_INIT1, flags, 0, 0, 0, 0, 0) })
}

/// Add a watch descriptor on `path_nul` with event `mask`.
pub(crate) fn inotify_add_watch(fd: i64, path_nul: &[u8], mask: u32) -> (i64, i64) {
    split(unsafe {
        syscall(
            nr::INOTIFY_ADD_WATCH,
            fd,
            path_nul.as_ptr() as i64,
            i64::from(mask),
            0,
            0,
            0,
        )
    })
}

/// Remove a watch descriptor `wd` from `fd`.
pub(crate) fn inotify_rm_watch(fd: i64, wd: i32) -> (i64, i64) {
    split(unsafe { syscall(nr::INOTIFY_RM_WATCH, fd, i64::from(wd), 0, 0, 0, 0) })
}

/// Create a non-blocking, close-on-exec pipe `(read_fd, write_fd)`.
pub(crate) fn pipe_nonblock() -> Result<(i64, i64), i64> {
    let mut fds = [0i32; 2];
    let flags = i64::from(O_NONBLOCK | O_CLOEXEC);
    let (r, e) = split(unsafe {
        syscall(nr::PIPE2, fds.as_mut_ptr() as i64, flags, 0, 0, 0, 0)
    });
    if r < 0 {
        Err(e)
    } else {
        Ok((i64::from(fds[0]), i64::from(fds[1])))
    }
}

/// Wait on `fds` with an optional millisecond timeout (`None` = wait forever).
pub(crate) fn ppoll_fds(fds: &mut [super::PollFd], timeout_ms: Option<u64>) -> (i64, i64) {
    let ts = timeout_ms.map(|ms| Timespec {
        tv_sec: (ms / 1000) as isize,
        tv_nsec: ((ms % 1000) * 1_000_000) as isize,
    });
    let ts_ptr = match &ts {
        Some(t) => (t as *const Timespec) as i64,
        None => 0,
    };
    split(unsafe {
        syscall(
            nr::PPOLL,
            fds.as_mut_ptr() as i64,
            fds.len() as i64,
            ts_ptr,
            0,
            0,
            0,
        )
    })
}

#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "riscv64",
    target_arch = "loongarch64",
    target_arch = "x86"
))]
const FUTEX_WAIT_PRIVATE: i64 = 128;
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "riscv64",
    target_arch = "loongarch64",
    target_arch = "x86"
))]
const FUTEX_WAKE_PRIVATE: i64 = 129;

/// Sleep until `word` no longer equals `expected` or a wake arrives.
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "riscv64",
    target_arch = "loongarch64",
    target_arch = "x86"
))]
pub(crate) fn futex_wait(word: &std::sync::atomic::AtomicU32, expected: u32) {
    let _ = unsafe {
        syscall(
            nr::FUTEX,
            word as *const std::sync::atomic::AtomicU32 as i64,
            FUTEX_WAIT_PRIVATE,
            i64::from(expected),
            0,
            0,
            0,
        )
    };
}

/// Wake up to `count` threads waiting on `word`.
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "riscv64",
    target_arch = "loongarch64",
    target_arch = "x86"
))]
pub(crate) fn futex_wake(word: &std::sync::atomic::AtomicU32, count: u32) {
    let _ = unsafe {
        syscall(
            nr::FUTEX,
            word as *const std::sync::atomic::AtomicU32 as i64,
            FUTEX_WAKE_PRIVATE,
            i64::from(count),
            0,
            0,
            0,
        )
    };
}

