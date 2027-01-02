//! Arena-delimited $O(1)$ prompt escape (`Effect.Arena`).
//!
//! [`cinch_arena_escape_run`] enters a fresh bump arena (with an optional byte
//! budget), saves a lightweight [`EscapeFrame`] on the current stack, and runs
//! a pure region-scoped computation. Inside the extent:
//!
//! * Normal completion leaves the arena and invokes `on_ok(result)`.
//! * [`cinch_arena_escape_abort`] (or exceeding the arena's byte budget inside
//!   [`crate::arena`]) jumps straight back to [`cinch_escape_call`] in $O(1)$
//!   via naked assembly on `x86_64` (System V) and `aarch64` (AAPCS64), tears
//!   down the arena (freeing all chunks, `served` heap children, and any
//!   `escape_owned` heap allocations skipped by the jump), restores the
//!   fiber's effect evidence stack, and invokes `on_err(payload)` or
//!   `on_exhausted(0)`.
//!
//! On `wasm32` or other architectures without naked-asm support, an arena
//! escape falls back cleanly to cooperative unwinding via [`crate::effects`].
//!
//! Safety relies on static compiler invariants checked in both `seed/` and
//! `compiler/`: return and error types are `Copy`/scalar (no arena pointer
//! escapes region `r`), no `%1` linear binder is captured across the jump, and
//! no `Async`/`Spawn` runs inside the jump extent.

use std::cell::Cell;

use crate::arena::{self, Arena};
use crate::effects::{self, EvEntry};

pub(crate) const STATUS_OK: i64 = 0;
pub(crate) const STATUS_ABORT: i64 = 1;
pub(crate) const STATUS_EXHAUSTED: i64 = 2;

thread_local! {
    /// Nesting depth of active [`EscapeFrame`] prompts on the current
    /// thread/fiber (`try-with-heap`, arena escape).
    static ESCAPE_DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// Whether the current thread/fiber is executing inside an active
/// [`EscapeFrame`] prompt (`try-with-heap` / arena escape).
///
/// Checked by [`crate::par`] (`wants_work()`) so pure work-stealing runs
/// sequentially while an OOM `longjmp` prompt is active, preventing an escape
/// jump from orphaning worker threads or freeing bump chunks under them.
#[inline]
pub(crate) fn escape_frame_active() -> bool {
    ESCAPE_DEPTH.try_with(|d| d.get() > 0).unwrap_or(false)
}

/// Exchange the current thread's [`ESCAPE_DEPTH`] (used on fiber context
/// switch so a yielding fiber never leaks escape prompt depth).
#[inline(never)]
pub(crate) fn swap_escape_depth(depth: usize) -> usize {
    ESCAPE_DEPTH.with(|d| d.replace(depth))
}

type ApplyStub = unsafe extern "C" fn(i64, i64, *mut i64) -> i64;

#[inline]
unsafe fn apply1(clo: i64, arg: i64) -> i64 {
    let code = unsafe { *(clo as usize as *const i64) };
    let stub: ApplyStub = unsafe { std::mem::transmute(code as usize) };
    let mut argv = [arg];
    unsafe { stub(clo, 1, argv.as_mut_ptr()) }
}

/// Saved prompt state for $O(1)$ stack escape.
///
/// Field offsets are pinned for the naked assembly in [`cinch_escape_call_raw`]
/// and [`cinch_escape_jump`] and verified by compile-time assertions below.
#[cfg(target_arch = "x86_64")]
#[repr(C, align(16))]
pub struct EscapeFrame {
    pub rbx: u64,        // +0
    pub rbp: u64,        // +8
    pub r12: u64,        // +16
    pub r13: u64,        // +24
    pub r14: u64,        // +32
    pub r15: u64,        // +40
    pub rsp: u64,        // +48
    pub rip: u64,        // +56
    pub mxcsr: u32,      // +64
    pub fcw: u32,        // +68
    pub status: i64,     // +72
    pub payload: i64,    // +80
    pub arena: *mut Arena,
    pub saved_ev_head: *mut EvEntry,
    pub saved_yielding: u8,
}

#[cfg(target_arch = "x86_64")]
const _: () = {
    assert!(core::mem::offset_of!(EscapeFrame, rbx) == 0);
    assert!(core::mem::offset_of!(EscapeFrame, rbp) == 8);
    assert!(core::mem::offset_of!(EscapeFrame, r12) == 16);
    assert!(core::mem::offset_of!(EscapeFrame, r13) == 24);
    assert!(core::mem::offset_of!(EscapeFrame, r14) == 32);
    assert!(core::mem::offset_of!(EscapeFrame, r15) == 40);
    assert!(core::mem::offset_of!(EscapeFrame, rsp) == 48);
    assert!(core::mem::offset_of!(EscapeFrame, rip) == 56);
    assert!(core::mem::offset_of!(EscapeFrame, mxcsr) == 64);
    assert!(core::mem::offset_of!(EscapeFrame, fcw) == 68);
    assert!(core::mem::offset_of!(EscapeFrame, status) == 72);
    assert!(core::mem::offset_of!(EscapeFrame, payload) == 80);
};

#[cfg(target_arch = "aarch64")]
#[repr(C, align(16))]
pub struct EscapeFrame {
    pub x19_x28: [u64; 10], // +0..80
    pub x29: u64,           // +80
    pub x30: u64,           // +88
    pub sp: u64,            // +96
    pub d8_d15: [u64; 8],   // +104..168
    pub status: i64,        // +168
    pub payload: i64,       // +176
    pub arena: *mut Arena,
    pub saved_ev_head: *mut EvEntry,
    pub saved_yielding: u8,
}

#[cfg(target_arch = "aarch64")]
const _: () = {
    assert!(core::mem::offset_of!(EscapeFrame, x29) == 80);
    assert!(core::mem::offset_of!(EscapeFrame, x30) == 88);
    assert!(core::mem::offset_of!(EscapeFrame, sp) == 96);
    assert!(core::mem::offset_of!(EscapeFrame, d8_d15) == 104);
    assert!(core::mem::offset_of!(EscapeFrame, status) == 168);
    assert!(core::mem::offset_of!(EscapeFrame, payload) == 176);
};

#[cfg(target_arch = "riscv64")]
#[repr(C, align(16))]
pub struct EscapeFrame {
    pub s0_s11: [u64; 12],   // +0..96
    pub ra: u64,             // +96
    pub sp: u64,             // +104
    pub fs0_fs11: [u64; 12], // +112..208
    pub status: i64,         // +208
    pub payload: i64,        // +216
    pub arena: *mut Arena,
    pub saved_ev_head: *mut EvEntry,
    pub saved_yielding: u8,
}

#[cfg(target_arch = "riscv64")]
const _: () = {
    assert!(core::mem::offset_of!(EscapeFrame, s0_s11) == 0);
    assert!(core::mem::offset_of!(EscapeFrame, ra) == 96);
    assert!(core::mem::offset_of!(EscapeFrame, sp) == 104);
    assert!(core::mem::offset_of!(EscapeFrame, fs0_fs11) == 112);
    assert!(core::mem::offset_of!(EscapeFrame, status) == 208);
    assert!(core::mem::offset_of!(EscapeFrame, payload) == 216);
};

#[cfg(target_arch = "riscv32")]
#[repr(C, align(16))]
pub struct EscapeFrame {
    pub s0_s11: [u32; 12],   // +0..48
    pub ra: u32,             // +48
    pub sp: u32,             // +52
    pub fs0_fs11: [u64; 12], // +56..152
    pub status: i64,         // +152
    pub payload: i64,        // +160
    pub arena: *mut Arena,
    pub saved_ev_head: *mut EvEntry,
    pub saved_yielding: u8,
}

#[cfg(target_arch = "riscv32")]
const _: () = {
    assert!(core::mem::offset_of!(EscapeFrame, s0_s11) == 0);
    assert!(core::mem::offset_of!(EscapeFrame, ra) == 48);
    assert!(core::mem::offset_of!(EscapeFrame, sp) == 52);
    assert!(core::mem::offset_of!(EscapeFrame, fs0_fs11) == 56);
    assert!(core::mem::offset_of!(EscapeFrame, status) == 152);
    assert!(core::mem::offset_of!(EscapeFrame, payload) == 160);
};

#[cfg(all(
    target_arch = "arm",
    any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
))]
#[repr(C, align(8))]
pub struct EscapeFrame {
    pub r4_r11: [u32; 8], // +0..32
    pub sp: u32,          // +32
    pub lr: u32,          // +36
    pub d8_d15: [u64; 8], // +40..104
    pub status: i64,      // +104
    pub payload: i64,     // +112
    pub arena: *mut Arena,
    pub saved_ev_head: *mut EvEntry,
    pub saved_yielding: u8,
}

#[cfg(all(
    target_arch = "arm",
    any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
))]
const _: () = {
    assert!(core::mem::offset_of!(EscapeFrame, r4_r11) == 0);
    assert!(core::mem::offset_of!(EscapeFrame, sp) == 32);
    assert!(core::mem::offset_of!(EscapeFrame, lr) == 36);
    assert!(core::mem::offset_of!(EscapeFrame, d8_d15) == 40);
    assert!(core::mem::offset_of!(EscapeFrame, status) == 104);
    assert!(core::mem::offset_of!(EscapeFrame, payload) == 112);
};

#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "riscv64",
    target_arch = "riscv32",
    all(
        target_arch = "arm",
        any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
    )
)))]
#[repr(C)]
pub struct EscapeFrame {
    pub status: i64,
    pub payload: i64,
    pub arena: *mut Arena,
    pub saved_ev_head: *mut EvEntry,
    pub saved_yielding: u8,
}

impl EscapeFrame {
    pub(crate) fn zeroed() -> Self {
        // SAFETY: all fields are integers or raw pointers where 0 is valid.
        unsafe { core::mem::zeroed() }
    }
}

/// Save callee-saved state into `frame`, invoke `body(frame, ctx)` with
/// [`escape_frame_active`] returning `true`, and return `STATUS_OK` on normal
/// return or the jump `status` on [`cinch_escape_jump`].
#[inline(never)]
pub unsafe extern "C" fn cinch_escape_call(
    frame: *mut EscapeFrame,
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
) -> i64 {
    let saved_depth = ESCAPE_DEPTH.with(|d| {
        let prev = d.get();
        d.set(prev.saturating_add(1));
        prev
    });
    let status = unsafe { cinch_escape_call_raw(frame, body, ctx) };
    // Restore exact pre-call depth so nested escape jumps skipping inner
    // `cinch_escape_call` epilogues leave no stale depth behind.
    ESCAPE_DEPTH.with(|d| d.set(saved_depth));
    status
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_raw(
    frame: *mut EscapeFrame,
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
) -> i64 {
    core::arch::naked_asm!(
        "mov [rdi + 0], rbx",
        "mov [rdi + 8], rbp",
        "mov [rdi + 16], r12",
        "mov [rdi + 24], r13",
        "mov [rdi + 32], r14",
        "mov [rdi + 40], r15",
        "mov [rdi + 48], rsp",
        "mov rax, [rsp]",
        "mov [rdi + 56], rax",
        "stmxcsr [rdi + 64]",
        "fnstcw [rdi + 68]",
        "sub rsp, 8",
        "mov rbx, rdi",
        "mov rax, rsi",
        "mov rsi, rdx",
        "call rax",
        "mov qword ptr [rbx + 72], 0",
        "mov [rbx + 80], rax",
        "xor eax, eax",
        "add rsp, 8",
        "mov rbx, [rbx + 0]",
        "ret",
    )
}

/// Restore callee-saved state from `frame` and return `status` directly to
/// [`cinch_escape_call`]'s caller in $O(1)$.
#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
pub unsafe extern "C" fn cinch_escape_jump(
    frame: *mut EscapeFrame,
    status: i64,
    payload: i64,
) -> ! {
    core::arch::naked_asm!(
        "mov [rdi + 72], rsi",
        "mov [rdi + 80], rdx",
        "mov rbx, [rdi + 0]",
        "mov rbp, [rdi + 8]",
        "mov r12, [rdi + 16]",
        "mov r13, [rdi + 24]",
        "mov r14, [rdi + 32]",
        "mov r15, [rdi + 40]",
        "ldmxcsr [rdi + 64]",
        "fldcw [rdi + 68]",
        "mov rsp, [rdi + 48]",
        "mov rcx, [rdi + 56]",
        "add rsp, 8",
        "mov rax, rsi",
        "jmp rcx",
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_raw(
    frame: *mut EscapeFrame,
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
) -> i64 {
    core::arch::naked_asm!(
        "stp x19, x20, [x0, #0]",
        "stp x21, x22, [x0, #16]",
        "stp x23, x24, [x0, #32]",
        "stp x25, x26, [x0, #48]",
        "stp x27, x28, [x0, #64]",
        "stp x29, x30, [x0, #80]",
        "mov x9, sp",
        "str x9, [x0, #96]",
        "stp d8, d9, [x0, #104]",
        "stp d10, d11, [x0, #120]",
        "stp d12, d13, [x0, #136]",
        "stp d14, d15, [x0, #152]",
        "mov x19, x0",
        "mov x9, x1",
        "mov x1, x2",
        "blr x9",
        "str xzr, [x19, #168]",
        "str x0, [x19, #176]",
        "mov x0, #0",
        "ldp x29, x30, [x19, #80]",
        "ldr x19, [x19, #0]",
        "ret",
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
pub unsafe extern "C" fn cinch_escape_jump(
    frame: *mut EscapeFrame,
    status: i64,
    payload: i64,
) -> ! {
    core::arch::naked_asm!(
        "str x1, [x0, #168]",
        "str x2, [x0, #176]",
        "ldp x19, x20, [x0, #0]",
        "ldp x21, x22, [x0, #16]",
        "ldp x23, x24, [x0, #32]",
        "ldp x25, x26, [x0, #48]",
        "ldp x27, x28, [x0, #64]",
        "ldp x29, x30, [x0, #80]",
        "ldr x9, [x0, #96]",
        "mov sp, x9",
        "ldp d8, d9, [x0, #104]",
        "ldp d10, d11, [x0, #120]",
        "ldp d12, d13, [x0, #136]",
        "ldp d14, d15, [x0, #152]",
        "mov x0, x1",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv64", target_feature = "d"))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_raw(
    frame: *mut EscapeFrame,
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
) -> i64 {
    core::arch::naked_asm!(
        "sd s0, 0(a0)",
        "sd s1, 8(a0)",
        "sd s2, 16(a0)",
        "sd s3, 24(a0)",
        "sd s4, 32(a0)",
        "sd s5, 40(a0)",
        "sd s6, 48(a0)",
        "sd s7, 56(a0)",
        "sd s8, 64(a0)",
        "sd s9, 72(a0)",
        "sd s10, 80(a0)",
        "sd s11, 88(a0)",
        "sd ra, 96(a0)",
        "sd sp, 104(a0)",
        "fsd fs0, 112(a0)",
        "fsd fs1, 120(a0)",
        "fsd fs2, 128(a0)",
        "fsd fs3, 136(a0)",
        "fsd fs4, 144(a0)",
        "fsd fs5, 152(a0)",
        "fsd fs6, 160(a0)",
        "fsd fs7, 168(a0)",
        "fsd fs8, 176(a0)",
        "fsd fs9, 184(a0)",
        "fsd fs10, 192(a0)",
        "fsd fs11, 200(a0)",
        "mv s0, a0",
        "mv t0, a1",
        "mv a1, a2",
        "jalr ra, t0, 0",
        "sd zero, 208(s0)",
        "sd a0, 216(s0)",
        "li a0, 0",
        "ld ra, 96(s0)",
        "ld s0, 0(s0)",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv64", target_feature = "d"))]
#[unsafe(naked)]
pub unsafe extern "C" fn cinch_escape_jump(
    frame: *mut EscapeFrame,
    status: i64,
    payload: i64,
) -> ! {
    core::arch::naked_asm!(
        "sd a1, 208(a0)",
        "sd a2, 216(a0)",
        "ld s0, 0(a0)",
        "ld s1, 8(a0)",
        "ld s2, 16(a0)",
        "ld s3, 24(a0)",
        "ld s4, 32(a0)",
        "ld s5, 40(a0)",
        "ld s6, 48(a0)",
        "ld s7, 56(a0)",
        "ld s8, 64(a0)",
        "ld s9, 72(a0)",
        "ld s10, 80(a0)",
        "ld s11, 88(a0)",
        "ld ra, 96(a0)",
        "ld sp, 104(a0)",
        "fld fs0, 112(a0)",
        "fld fs1, 120(a0)",
        "fld fs2, 128(a0)",
        "fld fs3, 136(a0)",
        "fld fs4, 144(a0)",
        "fld fs5, 152(a0)",
        "fld fs6, 160(a0)",
        "fld fs7, 168(a0)",
        "fld fs8, 176(a0)",
        "fld fs9, 184(a0)",
        "fld fs10, 192(a0)",
        "fld fs11, 200(a0)",
        "mv a0, a1",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv64", target_feature = "f", not(target_feature = "d")))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_raw(
    frame: *mut EscapeFrame,
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
) -> i64 {
    core::arch::naked_asm!(
        "sd s0, 0(a0)",
        "sd s1, 8(a0)",
        "sd s2, 16(a0)",
        "sd s3, 24(a0)",
        "sd s4, 32(a0)",
        "sd s5, 40(a0)",
        "sd s6, 48(a0)",
        "sd s7, 56(a0)",
        "sd s8, 64(a0)",
        "sd s9, 72(a0)",
        "sd s10, 80(a0)",
        "sd s11, 88(a0)",
        "sd ra, 96(a0)",
        "sd sp, 104(a0)",
        "fsw fs0, 112(a0)",
        "fsw fs1, 120(a0)",
        "fsw fs2, 128(a0)",
        "fsw fs3, 136(a0)",
        "fsw fs4, 144(a0)",
        "fsw fs5, 152(a0)",
        "fsw fs6, 160(a0)",
        "fsw fs7, 168(a0)",
        "fsw fs8, 176(a0)",
        "fsw fs9, 184(a0)",
        "fsw fs10, 192(a0)",
        "fsw fs11, 200(a0)",
        "mv s0, a0",
        "mv t0, a1",
        "mv a1, a2",
        "jalr ra, t0, 0",
        "sd zero, 208(s0)",
        "sd a0, 216(s0)",
        "li a0, 0",
        "ld ra, 96(s0)",
        "ld s0, 0(s0)",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv64", target_feature = "f", not(target_feature = "d")))]
#[unsafe(naked)]
pub unsafe extern "C" fn cinch_escape_jump(
    frame: *mut EscapeFrame,
    status: i64,
    payload: i64,
) -> ! {
    core::arch::naked_asm!(
        "sd a1, 208(a0)",
        "sd a2, 216(a0)",
        "ld s0, 0(a0)",
        "ld s1, 8(a0)",
        "ld s2, 16(a0)",
        "ld s3, 24(a0)",
        "ld s4, 32(a0)",
        "ld s5, 40(a0)",
        "ld s6, 48(a0)",
        "ld s7, 56(a0)",
        "ld s8, 64(a0)",
        "ld s9, 72(a0)",
        "ld s10, 80(a0)",
        "ld s11, 88(a0)",
        "ld ra, 96(a0)",
        "ld sp, 104(a0)",
        "flw fs0, 112(a0)",
        "flw fs1, 120(a0)",
        "flw fs2, 128(a0)",
        "flw fs3, 136(a0)",
        "flw fs4, 144(a0)",
        "flw fs5, 152(a0)",
        "flw fs6, 160(a0)",
        "flw fs7, 168(a0)",
        "flw fs8, 176(a0)",
        "flw fs9, 184(a0)",
        "flw fs10, 192(a0)",
        "flw fs11, 200(a0)",
        "mv a0, a1",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv64", not(target_feature = "f")))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_raw(
    frame: *mut EscapeFrame,
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
) -> i64 {
    core::arch::naked_asm!(
        "sd s0, 0(a0)",
        "sd s1, 8(a0)",
        "sd s2, 16(a0)",
        "sd s3, 24(a0)",
        "sd s4, 32(a0)",
        "sd s5, 40(a0)",
        "sd s6, 48(a0)",
        "sd s7, 56(a0)",
        "sd s8, 64(a0)",
        "sd s9, 72(a0)",
        "sd s10, 80(a0)",
        "sd s11, 88(a0)",
        "sd ra, 96(a0)",
        "sd sp, 104(a0)",
        "mv s0, a0",
        "mv t0, a1",
        "mv a1, a2",
        "jalr ra, t0, 0",
        "sd zero, 208(s0)",
        "sd a0, 216(s0)",
        "li a0, 0",
        "ld ra, 96(s0)",
        "ld s0, 0(s0)",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv64", not(target_feature = "f")))]
#[unsafe(naked)]
pub unsafe extern "C" fn cinch_escape_jump(
    frame: *mut EscapeFrame,
    status: i64,
    payload: i64,
) -> ! {
    core::arch::naked_asm!(
        "sd a1, 208(a0)",
        "sd a2, 216(a0)",
        "ld s0, 0(a0)",
        "ld s1, 8(a0)",
        "ld s2, 16(a0)",
        "ld s3, 24(a0)",
        "ld s4, 32(a0)",
        "ld s5, 40(a0)",
        "ld s6, 48(a0)",
        "ld s7, 56(a0)",
        "ld s8, 64(a0)",
        "ld s9, 72(a0)",
        "ld s10, 80(a0)",
        "ld s11, 88(a0)",
        "ld ra, 96(a0)",
        "ld sp, 104(a0)",
        "mv a0, a1",
        "ret",
    )
}

/// Pointer-sized argument bridge for 32-bit architectures (`riscv32`, `arm`)
/// so the naked register save/restore assembly never depends on 64-bit
/// register-pair alignment rules.
#[cfg(any(
    target_arch = "riscv32",
    all(
        target_arch = "arm",
        any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
    )
))]
#[repr(C)]
struct CallArgs32 {
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
}

#[cfg(any(
    target_arch = "riscv32",
    all(
        target_arch = "arm",
        any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
    )
))]
unsafe extern "C" fn call_trampoline_32(frame: *mut EscapeFrame, args: *const CallArgs32) {
    let r = unsafe { ((*args).body)(frame, (*args).ctx) };
    unsafe {
        (*frame).status = STATUS_OK;
        (*frame).payload = r;
    }
}

#[cfg(any(
    target_arch = "riscv32",
    all(
        target_arch = "arm",
        any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
    )
))]
unsafe extern "C" fn cinch_escape_call_raw(
    frame: *mut EscapeFrame,
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
) -> i64 {
    let args = CallArgs32 { body, ctx };
    let _ = unsafe { cinch_escape_call_ptr(frame, call_trampoline_32, &raw const args) };
    unsafe { (*frame).status }
}

#[cfg(any(
    target_arch = "riscv32",
    all(
        target_arch = "arm",
        any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
    )
))]
pub unsafe extern "C" fn cinch_escape_jump(
    frame: *mut EscapeFrame,
    status: i64,
    payload: i64,
) -> ! {
    unsafe {
        (*frame).status = status;
        (*frame).payload = payload;
        cinch_escape_jump_ptr(frame)
    }
}

#[cfg(all(target_arch = "riscv32", target_feature = "d"))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_ptr(
    frame: *mut EscapeFrame,
    trampoline: unsafe extern "C" fn(*mut EscapeFrame, *const CallArgs32),
    args: *const CallArgs32,
) -> usize {
    core::arch::naked_asm!(
        "sw s0, 0(a0)",
        "sw s1, 4(a0)",
        "sw s2, 8(a0)",
        "sw s3, 12(a0)",
        "sw s4, 16(a0)",
        "sw s5, 20(a0)",
        "sw s6, 24(a0)",
        "sw s7, 28(a0)",
        "sw s8, 32(a0)",
        "sw s9, 36(a0)",
        "sw s10, 40(a0)",
        "sw s11, 44(a0)",
        "sw ra, 48(a0)",
        "sw sp, 52(a0)",
        "fsd fs0, 56(a0)",
        "fsd fs1, 64(a0)",
        "fsd fs2, 72(a0)",
        "fsd fs3, 80(a0)",
        "fsd fs4, 88(a0)",
        "fsd fs5, 96(a0)",
        "fsd fs6, 104(a0)",
        "fsd fs7, 112(a0)",
        "fsd fs8, 120(a0)",
        "fsd fs9, 128(a0)",
        "fsd fs10, 136(a0)",
        "fsd fs11, 144(a0)",
        "mv s0, a0",
        "mv t0, a1",
        "mv a1, a2",
        "jalr ra, t0, 0",
        "li a0, 0",
        "lw ra, 48(s0)",
        "lw s0, 0(s0)",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv32", target_feature = "d"))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_jump_ptr(frame: *mut EscapeFrame) -> ! {
    core::arch::naked_asm!(
        "lw s0, 0(a0)",
        "lw s1, 4(a0)",
        "lw s2, 8(a0)",
        "lw s3, 12(a0)",
        "lw s4, 16(a0)",
        "lw s5, 20(a0)",
        "lw s6, 24(a0)",
        "lw s7, 28(a0)",
        "lw s8, 32(a0)",
        "lw s9, 36(a0)",
        "lw s10, 40(a0)",
        "lw s11, 44(a0)",
        "lw ra, 48(a0)",
        "lw sp, 52(a0)",
        "fld fs0, 56(a0)",
        "fld fs1, 64(a0)",
        "fld fs2, 72(a0)",
        "fld fs3, 80(a0)",
        "fld fs4, 88(a0)",
        "fld fs5, 96(a0)",
        "fld fs6, 104(a0)",
        "fld fs7, 112(a0)",
        "fld fs8, 120(a0)",
        "fld fs9, 128(a0)",
        "fld fs10, 136(a0)",
        "fld fs11, 144(a0)",
        "li a0, 1",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv32", target_feature = "f", not(target_feature = "d")))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_ptr(
    frame: *mut EscapeFrame,
    trampoline: unsafe extern "C" fn(*mut EscapeFrame, *const CallArgs32),
    args: *const CallArgs32,
) -> usize {
    core::arch::naked_asm!(
        "sw s0, 0(a0)",
        "sw s1, 4(a0)",
        "sw s2, 8(a0)",
        "sw s3, 12(a0)",
        "sw s4, 16(a0)",
        "sw s5, 20(a0)",
        "sw s6, 24(a0)",
        "sw s7, 28(a0)",
        "sw s8, 32(a0)",
        "sw s9, 36(a0)",
        "sw s10, 40(a0)",
        "sw s11, 44(a0)",
        "sw ra, 48(a0)",
        "sw sp, 52(a0)",
        "fsw fs0, 56(a0)",
        "fsw fs1, 64(a0)",
        "fsw fs2, 72(a0)",
        "fsw fs3, 80(a0)",
        "fsw fs4, 88(a0)",
        "fsw fs5, 96(a0)",
        "fsw fs6, 104(a0)",
        "fsw fs7, 112(a0)",
        "fsw fs8, 120(a0)",
        "fsw fs9, 128(a0)",
        "fsw fs10, 136(a0)",
        "fsw fs11, 144(a0)",
        "mv s0, a0",
        "mv t0, a1",
        "mv a1, a2",
        "jalr ra, t0, 0",
        "li a0, 0",
        "lw ra, 48(s0)",
        "lw s0, 0(s0)",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv32", target_feature = "f", not(target_feature = "d")))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_jump_ptr(frame: *mut EscapeFrame) -> ! {
    core::arch::naked_asm!(
        "lw s0, 0(a0)",
        "lw s1, 4(a0)",
        "lw s2, 8(a0)",
        "lw s3, 12(a0)",
        "lw s4, 16(a0)",
        "lw s5, 20(a0)",
        "lw s6, 24(a0)",
        "lw s7, 28(a0)",
        "lw s8, 32(a0)",
        "lw s9, 36(a0)",
        "lw s10, 40(a0)",
        "lw s11, 44(a0)",
        "lw ra, 48(a0)",
        "lw sp, 52(a0)",
        "flw fs0, 56(a0)",
        "flw fs1, 64(a0)",
        "flw fs2, 72(a0)",
        "flw fs3, 80(a0)",
        "flw fs4, 88(a0)",
        "flw fs5, 96(a0)",
        "flw fs6, 104(a0)",
        "flw fs7, 112(a0)",
        "flw fs8, 120(a0)",
        "flw fs9, 128(a0)",
        "flw fs10, 136(a0)",
        "flw fs11, 144(a0)",
        "li a0, 1",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv32", not(target_feature = "f")))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_ptr(
    frame: *mut EscapeFrame,
    trampoline: unsafe extern "C" fn(*mut EscapeFrame, *const CallArgs32),
    args: *const CallArgs32,
) -> usize {
    core::arch::naked_asm!(
        "sw s0, 0(a0)",
        "sw s1, 4(a0)",
        "sw s2, 8(a0)",
        "sw s3, 12(a0)",
        "sw s4, 16(a0)",
        "sw s5, 20(a0)",
        "sw s6, 24(a0)",
        "sw s7, 28(a0)",
        "sw s8, 32(a0)",
        "sw s9, 36(a0)",
        "sw s10, 40(a0)",
        "sw s11, 44(a0)",
        "sw ra, 48(a0)",
        "sw sp, 52(a0)",
        "mv s0, a0",
        "mv t0, a1",
        "mv a1, a2",
        "jalr ra, t0, 0",
        "li a0, 0",
        "lw ra, 48(s0)",
        "lw s0, 0(s0)",
        "ret",
    )
}

#[cfg(all(target_arch = "riscv32", not(target_feature = "f")))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_jump_ptr(frame: *mut EscapeFrame) -> ! {
    core::arch::naked_asm!(
        "lw s0, 0(a0)",
        "lw s1, 4(a0)",
        "lw s2, 8(a0)",
        "lw s3, 12(a0)",
        "lw s4, 16(a0)",
        "lw s5, 20(a0)",
        "lw s6, 24(a0)",
        "lw s7, 28(a0)",
        "lw s8, 32(a0)",
        "lw s9, 36(a0)",
        "lw s10, 40(a0)",
        "lw s11, 44(a0)",
        "lw ra, 48(a0)",
        "lw sp, 52(a0)",
        "li a0, 1",
        "ret",
    )
}

#[cfg(all(
    target_arch = "arm",
    any(not(target_feature = "thumb-mode"), target_feature = "thumb2"),
    target_feature = "vfp2"
))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_ptr(
    frame: *mut EscapeFrame,
    trampoline: unsafe extern "C" fn(*mut EscapeFrame, *const CallArgs32),
    args: *const CallArgs32,
) -> usize {
    core::arch::naked_asm!(
        "stmia r0, {{r4-r11}}",
        "str sp, [r0, #32]",
        "str lr, [r0, #36]",
        "add r3, r0, #40",
        "vstmia r3, {{d8-d15}}",
        "mov r4, r0",
        "mov r3, r1",
        "mov r1, r2",
        "blx r3",
        "mov r0, #0",
        "ldr lr, [r4, #36]",
        "ldr r4, [r4, #0]",
        "bx lr",
    )
}

#[cfg(all(
    target_arch = "arm",
    any(not(target_feature = "thumb-mode"), target_feature = "thumb2"),
    target_feature = "vfp2"
))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_jump_ptr(frame: *mut EscapeFrame) -> ! {
    core::arch::naked_asm!(
        "ldmia r0, {{r4-r11}}",
        "ldr sp, [r0, #32]",
        "ldr lr, [r0, #36]",
        "add r3, r0, #40",
        "vldmia r3, {{d8-d15}}",
        "mov r0, #1",
        "bx lr",
    )
}

#[cfg(all(
    target_arch = "arm",
    any(not(target_feature = "thumb-mode"), target_feature = "thumb2"),
    not(target_feature = "vfp2")
))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_call_ptr(
    frame: *mut EscapeFrame,
    trampoline: unsafe extern "C" fn(*mut EscapeFrame, *const CallArgs32),
    args: *const CallArgs32,
) -> usize {
    core::arch::naked_asm!(
        "stmia r0, {{r4-r11}}",
        "str sp, [r0, #32]",
        "str lr, [r0, #36]",
        "mov r4, r0",
        "mov r3, r1",
        "mov r1, r2",
        "blx r3",
        "mov r0, #0",
        "ldr lr, [r4, #36]",
        "ldr r4, [r4, #0]",
        "bx lr",
    )
}

#[cfg(all(
    target_arch = "arm",
    any(not(target_feature = "thumb-mode"), target_feature = "thumb2"),
    not(target_feature = "vfp2")
))]
#[unsafe(naked)]
unsafe extern "C" fn cinch_escape_jump_ptr(frame: *mut EscapeFrame) -> ! {
    core::arch::naked_asm!(
        "ldmia r0, {{r4-r11}}",
        "ldr sp, [r0, #32]",
        "ldr lr, [r0, #36]",
        "mov r0, #1",
        "bx lr",
    )
}

/// Cooperative fallback for targets without naked-asm (e.g. `wasm32`, `thumbv6m`).
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "riscv64",
    target_arch = "riscv32",
    all(
        target_arch = "arm",
        any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
    )
)))]
unsafe extern "C" fn cinch_escape_call_raw(
    frame: *mut EscapeFrame,
    body: unsafe extern "C" fn(*mut EscapeFrame, i64) -> i64,
    ctx: i64,
) -> i64 {
    let r = unsafe { body(frame, ctx) };
    let status = unsafe { (*frame).status };
    if status == STATUS_OK {
        unsafe { (*frame).payload = r };
    }
    status
}

#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "riscv64",
    target_arch = "riscv32",
    all(
        target_arch = "arm",
        any(not(target_feature = "thumb-mode"), target_feature = "thumb2")
    )
)))]
pub unsafe extern "C" fn cinch_escape_jump(
    frame: *mut EscapeFrame,
    status: i64,
    payload: i64,
) -> ! {
    unsafe {
        (*frame).status = status;
        (*frame).payload = payload;
    }
    crate::abi::panic_exit(b"arena escape jump is unavailable on this target without cooperative check")
}

/// Trigger an $O(1)$ budget-exhaustion escape to `frame` from inside
/// [`crate::arena`].
pub(crate) unsafe fn jump_budget_exhausted(frame: *mut EscapeFrame) -> ! {
    unsafe { cinch_escape_jump(frame, STATUS_EXHAUSTED, 0) }
}

unsafe extern "C" fn run_body_trampoline(frame: *mut EscapeFrame, body_clo: i64) -> i64 {
    let handle = frame as usize as i64;
    unsafe { apply1(body_clo, handle) }
}

/// Enter an escape-capable bump arena (with optional byte cap `budget`; `0` =
/// unlimited), invoke `body(token_handle)`, and dispatch the outcome through
/// `on_ok(result)`, `on_err(err_word)`, or `on_exhausted(0)`.
///
/// All four closure arguments are borrowed (the caller releases them after
/// `cinch_arena_escape_run` returns).
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_arena_escape_run(
    budget: i64,
    body: i64,
    on_ok: i64,
    on_err: i64,
    on_exhausted: i64,
) -> i64 {
    if budget < 0 {
        crate::abi::panic_exit(b"compiler bug: cinch_arena_escape_run called with a negative budget");
    }
    let mut frame = EscapeFrame::zeroed();
    let (ev_head, yielding) = effects::snapshot_for_escape();
    frame.saved_ev_head = ev_head;
    frame.saved_yielding = yielding;
    let initial = if budget > 0 { (budget as usize).min(64 << 10) } else { 64 << 10 };
    let arena_ptr = unsafe { arena::new_escape(initial, budget as usize, &raw mut frame) };
    frame.arena = arena_ptr;

    let status = unsafe { cinch_escape_call(&raw mut frame, run_body_trampoline, body) };
    let payload = frame.payload;

    if status == STATUS_OK {
        unsafe { arena::leave_escape_to(arena_ptr, false) };
        unsafe { apply1(on_ok, payload) }
    } else {
        effects::restore_after_escape(frame.saved_ev_head, frame.saved_yielding);
        unsafe { arena::leave_escape_to(arena_ptr, true) };
        if status == STATUS_EXHAUSTED {
            unsafe { apply1(on_exhausted, 0) }
        } else {
            unsafe { apply1(on_err, payload) }
        }
    }
}

/// Escape in $O(1)$ from an active arena prompt `handle` with error word
/// `err_word`. Never returns on `x86_64` / `aarch64`.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_arena_escape_abort(handle: i64, err_word: i64) -> i64 {
    if handle == 0 {
        crate::abi::panic_exit(b"compiler bug: cinch_arena_escape_abort called with null handle");
    }
    let frame = handle as usize as *mut EscapeFrame;
    unsafe { cinch_escape_jump(frame, STATUS_ABORT, err_word) }
}

/// Invoke a borrowed `Unit ->{Mut r} a` closure, discharging the phantom
/// `{Mut r}` region capability after Rank-2 region isolation has verified
/// that no mutable container of region `r` can escape in `a`.
///
/// The closure's `.app` stub consumes its `self` argument, so we duplicate
/// `body` before invoking `apply1` to uphold the borrowed ABI contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_run_mut(body: i64) -> i64 {
    unsafe {
        crate::rc::cinch_dup(body);
        apply1(body, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn deep_abort(frame: *mut EscapeFrame, depth: i64) -> i64 {
        if depth <= 0 {
            unsafe { cinch_escape_jump(frame, STATUS_ABORT, 42) }
        }
        // Allocate a stack array to ensure callee-saved registers & frame
        // pointers are non-trivial across recursion.
        let buf = [depth; 16];
        let r = unsafe { deep_abort(frame, depth - 1) };
        buf[0].wrapping_add(r)
    }

    unsafe extern "C" fn normal_return(_frame: *mut EscapeFrame, x: i64) -> i64 {
        x * 2
    }

    #[test]
    fn escape_call_handles_normal_and_deep_abort() {
        let mut f1 = EscapeFrame::zeroed();
        let s1 = unsafe { cinch_escape_call(&raw mut f1, normal_return, 21) };
        assert_eq!(s1, STATUS_OK);
        assert_eq!(f1.payload, 42);

        let mut f2 = EscapeFrame::zeroed();
        let s2 = unsafe { cinch_escape_call(&raw mut f2, deep_abort, 200) };
        assert_eq!(s2, STATUS_ABORT);
        assert_eq!(f2.payload, 42);
    }

    unsafe extern "C" fn blow_budget(frame: *mut EscapeFrame, _ctx: i64) -> i64 {
        use crate::block::test_shapes::{field_of, CONS_T};
        use crate::block::allocate_ctor;
        let desc = CONS_T;
        let mut acc: i64 = 0;
        for i in 0..10_000i64 {
            let p = unsafe { allocate_ctor(16, field_of(desc), false) }.cast::<i64>();
            unsafe {
                p.write((i << 1) | 1);
                p.add(1).write(0);
            }
            acc = acc.wrapping_add(p as usize as i64);
        }
        let _ = frame;
        acc
    }

    #[test]
    fn budgeted_arena_escapes_cleanly_on_exhaustion_with_zero_leaks() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        crate::block::install_test_layouts();
        let (_, _, chunks0, chunk_bytes0) = arena::stats();
        let mut frame = EscapeFrame::zeroed();
        let arena_ptr = unsafe { arena::new_escape(4096, 4096, &raw mut frame) };
        frame.arena = arena_ptr;
        let status = unsafe { cinch_escape_call(&raw mut frame, blow_budget, 0) };
        assert_eq!(status, STATUS_EXHAUSTED);
        unsafe { arena::leave_escape_to(arena_ptr, true) };
        let (_, _, chunks1, chunk_bytes1) = arena::stats();
        assert_eq!(chunks1, chunks0);
        assert_eq!(chunk_bytes1, chunk_bytes0);
    }

    unsafe extern "C" fn inner_jump_to_outer(_inner: *mut EscapeFrame, outer_addr: i64) -> i64 {
        assert!(escape_frame_active());
        let outer = outer_addr as usize as *mut EscapeFrame;
        unsafe { cinch_escape_jump(outer, STATUS_ABORT, 99) }
    }

    unsafe extern "C" fn outer_nested_escape(outer: *mut EscapeFrame, _ctx: i64) -> i64 {
        assert!(escape_frame_active());
        let mut inner = EscapeFrame::zeroed();
        unsafe { cinch_escape_call(&raw mut inner, inner_jump_to_outer, outer as usize as i64) }
    }

    #[test]
    fn escape_frame_active_tracks_nesting_and_restores_on_jump() {
        assert!(!escape_frame_active());
        let mut f1 = EscapeFrame::zeroed();
        let s1 = unsafe { cinch_escape_call(&raw mut f1, normal_return, 7) };
        assert_eq!(s1, STATUS_OK);
        assert_eq!(f1.payload, 14);
        assert!(!escape_frame_active());

        let mut outer = EscapeFrame::zeroed();
        let s2 = unsafe { cinch_escape_call(&raw mut outer, outer_nested_escape, 0) };
        assert_eq!(s2, STATUS_ABORT);
        assert_eq!(outer.payload, 99);
        assert!(!escape_frame_active(), "jumping past an inner frame must restore depth to 0");
    }
}
