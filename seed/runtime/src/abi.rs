//! The `extern "C"` ABI surface consumed by generated Cinch code.
//!
//! Every entry point takes and returns `i64` words (see the crate docs for
//! the word and heap block representation). Faults at this layer terminate
//! the process with a defined exit code after writing a message to stderr;
//! the safe Rust API in [`crate::nat`] and [`crate::int`] returns
//! [`crate::error::Error`] instead so callers (and tests) can observe them.

use crate::error::{Error, Result};
use crate::int::Int;
use crate::nat::Nat;

/// Exit code of the `BlackHole` fault (`cinch_blackhole`).
///
/// Must stay in sync with the code generator: `seed/src/codegen.rs`
/// emits `__cinch_blackhole` calling `exit(i32 70)` directly. Both are
/// the same defined fault seen from two call sites.
pub const EXIT_BLACKHOLE: i32 = 70;

/// Exit code of the generic fault path (`cinch_panic` and every runtime
/// error that is not `BlackHole` or `Exhausted`, including the
/// compiler-bug traps).
pub const EXIT_PANIC: i32 = 71;

/// Exit code of the `Exhausted` outcome (`design/no-faults.md` sections 4
/// and 7): the program ran out of a resource, which every program's
/// declared outcome at `main` includes. One code for every resource; the
/// stderr line [`exhausted`] writes names which one. It keeps the code the
/// heap cap already had, since the heap cap was the one resource exit
/// before and stays its most common cause.
pub const EXIT_EXHAUSTED: i32 = 73;

/// The resource an `Exhausted` exit ran out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    /// The heap, carrying the live heap bytes the program would have
    /// held: past the `CINCH_HEAP_LIMIT` cap, or refused by the system
    /// allocator ([`crate::heap`]).
    Heap(u64),
    /// A thread's stack ([`crate::stack`]), or the evaluator's nesting
    /// bound ([`crate::eval::MAX_NESTING`]), which stands in for it.
    Stack,
    /// The OS refused a thread (the program's own thread or a task's).
    Threads,
}

/// Set by the first `Exhausted` exit: allocation stops being capped (the
/// exit path may allocate) and a second thread reaching an `Exhausted`
/// exit waits for the first instead of racing it through `exit`.
static EXHAUSTING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether an `Exhausted` exit is under way.
pub(crate) fn exhausting() -> bool {
    EXHAUSTING.load(std::sync::atomic::Ordering::Relaxed)
}

/// Claim the exit, or, when another thread already has, wait for it to
/// end the process.
fn claim_exhausted() {
    if EXHAUSTING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        loop {
            // `pause` returns only when a signal arrives, so this is a
            // wait for the other thread's exit, not a spin.
            crate::sys::pause();
        }
    }
}

/// Write `cinch: exhausted: <resource>` to stderr without allocating.
fn exhausted_line(r: Resource) {
    let mut line = crate::heap::Line::new();
    line.push(b"cinch: exhausted: ");
    match r {
        Resource::Heap(n) => {
            line.push(b"heap (");
            line.num(n);
            line.push(b" bytes)");
        }
        Resource::Stack => line.push(b"stack"),
        Resource::Threads => line.push(b"threads"),
    }
    line.push(b"\n");
    line.flush();
}

/// The `Exhausted` exit: write the line and leave through `exit`, so the
/// `atexit` handlers (the `CINCH_ALLOC_STATS` line) still run.
pub fn exhausted(r: Resource) -> ! {
    claim_exhausted();
    exhausted_line(r);
    crate::pool::deactivate_startup_pool();
    std::process::exit(EXIT_EXHAUSTED)
}

/// The `Exhausted` exit from a signal handler or from an allocator that
/// cannot allocate: the same line, then `crate::sys::exit`, the only
/// exit that is async-signal-safe and needs no memory.
pub(crate) fn exhausted_in_signal(r: Resource) -> ! {
    claim_exhausted();
    exhausted_line(r);
    crate::sys::exit(EXIT_EXHAUSTED)
}

/// Leave immediately with the `Exhausted` code: an allocation failed
/// while an `Exhausted` exit (whose line is already written or being
/// written) was running.
pub(crate) fn exhausted_again() -> ! {
    crate::sys::exit(EXIT_EXHAUSTED)
}

/// Exit code of a failed leak check (`CINCH_LEAK_CHECK=1`,
/// [`crate::rc::cinch_exit_check`]): live mortal blocks remained when
/// `main` returned. An opt-in diagnostic of the compiler's reclamation,
/// not a program fault, so it sits after the runtime's codes 70-73 rather
/// than among them.
pub const EXIT_LEAK: i32 = 74;

/// Box `value` in a header block of `header_kind` and count `rc`. A box is
/// the bare payload: its kind is the header's, so it carries no in-block
/// kind word. The [`crate::bytes::Bytes`] payload is a stable
/// `#[repr(C)]` length-and-pointer pair (read-only data-section buffers
/// are the same shape, `KIND_BYTES_STATIC`); the `Nat`/`Int` payloads are
/// Rust values whose internal `Vec<u32>` header is a standard library
/// implementation detail: generated code treats those blocks as opaque
/// and only passes the word back to this runtime.
fn boxed<T>(header_kind: u8, rc: i64, value: T) -> i64 {
    crate::block::allocate_value(header_kind, rc, value) as usize as i64
}

fn box_nat(v: Nat) -> i64 {
    boxed(crate::block::KIND_NAT, crate::block::RC_FRESH, v)
}

fn box_int(v: Int) -> i64 {
    boxed(crate::block::KIND_INT, crate::block::RC_FRESH, v)
}

pub(crate) fn box_bytes(v: crate::bytes::Bytes) -> i64 {
    boxed(crate::block::KIND_BYTES, crate::block::RC_FRESH, v)
}

/// Allocate a `KIND_BYTES` block with `len` bytes stored inline immediately
/// after the `{ len, data }` `Bytes` header (16 bytes), in a single runtime
/// block allocation (ABI 10 compatible; small buffers `<= 232 B` fit in
/// `small::Heap` with zero secondary `Box<[u8]>` allocation or free).
pub(crate) fn box_bytes_inline(len: usize, zeroed: bool) -> i64 {
    let payload = match std::mem::size_of::<crate::bytes::Bytes>().checked_add(len) {
        Some(n) => n,
        None => crate::heap::request_too_large(len),
    };
    // Small buffers need at most two stores. Don't memset the descriptor
    // that we immediately overwrite, or force large calloc-backed buffers
    // to fault in every page here.
    let small_zero = zeroed && len <= 32;
    let p = unsafe {
        crate::block::allocate(payload, crate::block::KIND_BYTES, crate::block::RC_FRESH, zeroed && !small_zero)
    };
    let data = if len == 0 {
        std::ptr::NonNull::<u8>::dangling().as_ptr()
    } else {
        unsafe { p.add(std::mem::size_of::<crate::bytes::Bytes>()) }
    };
    unsafe {
        if small_zero && len != 0 {
            // Block payloads are rounded up to whole 8-byte words. At
            // 17..32 bytes the two stores can overlap, but never overrun.
            if len <= 8 {
                data.write_bytes(0, 8);
            } else {
                data.write_bytes(0, 16);
                if len > 16 {
                    data.add(len - 16).write_bytes(0, 16);
                }
            }
        }
        p.cast::<crate::bytes::Bytes>()
            .write(crate::bytes::Bytes::from_raw_parts(len as i64, data));
    }
    p as usize as i64
}

/// Allocate a single-block inline `KIND_BYTES` initialized with a copy of `slice`.
pub(crate) fn box_bytes_copy_slice(slice: &[u8]) -> i64 {
    let word = box_bytes_inline(slice.len(), false);
    if !slice.is_empty() {
        let p = word as usize as *mut u8;
        unsafe {
            let dst = p.add(std::mem::size_of::<crate::bytes::Bytes>());
            std::ptr::copy_nonoverlapping(slice.as_ptr(), dst, slice.len());
        }
    }
    word
}

/// Allocate a single-block inline `KIND_BYTES` with payload pointer `data`
/// aligned to `align.max(8)` and physical grant tail padded to `align` (for DMA
/// cache-line isolation). When `target` is `Some(alloc)`, allocates directly in
/// `alloc` (`null` = root depth 0); when `fallible` is true, returns `0` on OOM
/// or invalid alignment instead of exiting `Exhausted`.
pub(crate) fn box_bytes_inline_aligned(
    target: Option<*mut crate::allocator::ScopedAllocator>,
    len: usize,
    align: usize,
    zeroed: bool,
    fallible: bool,
) -> i64 {
    if i64::try_from(len).is_err() {
        if fallible {
            return 0;
        }
        crate::heap::request_too_large(len);
    }
    let align = align.max(8);
    if !align.is_power_of_two() {
        if fallible {
            return 0;
        }
        raise(Error::OutOfBounds);
    }
    let hdr_bytes = std::mem::size_of::<crate::bytes::Bytes>();
    let (payload, req_align) = if align <= 8 {
        let Some(n) = hdr_bytes.checked_add(len) else {
            if fallible {
                return 0;
            }
            crate::heap::request_too_large(len);
        };
        (n, 8usize)
    } else {
        // Tail-pad the physical grant to `align` for DMA cache-line isolation,
        // and reserve `hdr_bytes + align` head room so `data` lands on an
        // `align` boundary strictly after `BytesPayload` regardless of prefix.
        let padded_len = if len == 0 {
            align
        } else {
            match len.checked_next_multiple_of(align) {
                Some(n) => n,
                None => {
                    if fallible {
                        return 0;
                    }
                    crate::heap::request_too_large(len);
                }
            }
        };
        let Some(n) = hdr_bytes
            .checked_add(align)
            .and_then(|h| h.checked_add(padded_len))
        else {
            if fallible {
                return 0;
            }
            crate::heap::request_too_large(len);
        };
        (n, align)
    };

    let p = if fallible {
        unsafe {
            crate::block::try_allocate_aligned_in(
                target,
                payload,
                req_align,
                crate::block::KIND_BYTES,
                crate::block::RC_FRESH,
                zeroed,
            )
        }
    } else if req_align > 8 || target.is_some() {
        unsafe {
            crate::block::allocate_aligned_in(
                target,
                payload,
                req_align,
                crate::block::KIND_BYTES,
                crate::block::RC_FRESH,
                zeroed,
            )
        }
    } else {
        return box_bytes_inline(len, zeroed);
    };
    if p.is_null() {
        return 0;
    }
    let data = if len == 0 && req_align <= 8 {
        std::ptr::NonNull::<u8>::dangling().as_ptr()
    } else if req_align <= 8 {
        unsafe { p.add(hdr_bytes) }
    } else {
        let p_addr = crate::sys::untag_addr(p as usize);
        let aligned_addr = (p_addr + hdr_bytes).next_multiple_of(req_align);
        let delta = aligned_addr - p_addr;
        p.wrapping_add(delta)
    };
    unsafe {
        p.cast::<crate::bytes::Bytes>()
            .write(crate::bytes::Bytes::from_raw_parts(len as i64, data));
    }
    p as usize as i64
}

/// Map a verified file extent as an owned read-only `Bytes` word.
/// A negative error signals an unavailable mapping. The descriptor remains
/// open at its original position so the compiler can read through it.
///
/// # Safety
///
/// A successful mapping requires an open, stable file with at least
/// `length` bytes. Publishers replace the file with a new inode.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_map_package_bytes(fd: i64, length: i64) -> i64 {
    #[cfg(not(target_os = "unknown"))]
    {
        if length <= 0 || length > i64::from(u32::MAX) || i32::try_from(fd).is_err() {
            return -crate::sys::EINVAL;
        }
        let Ok(size) = usize::try_from(length) else {
            return -crate::sys::EINVAL;
        };
        let (address, error) = crate::sys::mmap_file_readonly(fd, size);
        if error != 0 {
            return -error;
        }
        let bytes = unsafe { crate::bytes::Bytes::from_mapping(address, length) };
        boxed(crate::block::KIND_BYTES_MAPPED, crate::block::RC_FRESH, bytes)
    }
    #[cfg(target_os = "unknown")]
    {
        let _ = (fd, length);
        -crate::sys::EINVAL
    }
}

/// Check a string span and return a fresh `String` word, or a negative
/// error code. Immutable bytes can be retained as a view, while mutable
/// buffers are copied once so no later write can change the string.
///
/// # Safety
///
/// `owner` is a live byte buffer, with no concurrent mutation during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_package_text(owner: i64, offset: i64, length: i64) -> i64 {
    use crate::block::{KIND_BYTES_MAPPED, KIND_BYTES_STATIC, KIND_BYTES_VIEW, RC_FRESH};
    let (Ok(start), Ok(length)) = (usize::try_from(offset), usize::try_from(length)) else {
        return -crate::sys::EINVAL;
    };
    let Some(end) = start.checked_add(length) else {
        return -crate::sys::EINVAL;
    };
    let source = unsafe { as_bytes(owner) };
    let Some(span) = source.as_slice().get(start..end) else {
        return -crate::sys::EINVAL;
    };
    if std::str::from_utf8(span).is_err() {
        return -crate::sys::EINVAL;
    }
    let bytes = if !span.is_empty()
        && matches!(unsafe { box_kind(owner) }, KIND_BYTES_MAPPED | KIND_BYTES_STATIC | KIND_BYTES_VIEW)
    {
        boxed(KIND_BYTES_VIEW, RC_FRESH, unsafe { crate::bytes::ByteView::new(span, owner) })
    } else {
        box_bytes_copy_slice(span)
    };
    // Data.String.StrBuf is the sole constructor, with a counted Bytes field.
    let string = unsafe { crate::block::allocate_ctor(8, crate::block::shape_field(0, 1), false) };
    unsafe { string.cast::<i64>().write(bytes) };
    string as usize as i64
}

/// Box one interned name cell (the cell is handed out once per name and
/// never freed, so its word is the name's identity): an immortal block.
pub(crate) fn box_sym(v: crate::sym::SymCell) -> i64 {
    boxed(crate::block::KIND_SYM, crate::block::RC_IMMORTAL, v)
}

/// Release any external resources owned by a runtime box before its
/// block is deallocated.
///
/// # Safety
///
/// `p` is the payload pointer of a live block whose header kind is
/// `header_kind`, and is not read again.
#[inline(always)]
pub(crate) unsafe fn drop_box_payload(p: *mut u8, header_kind: u8) {
    use crate::block::{KIND_BYTES as B, KIND_INT as I, KIND_NAT as N};
    match header_kind {
        N => unsafe { std::ptr::drop_in_place(p.cast::<Nat>()) },
        I => unsafe { std::ptr::drop_in_place(p.cast::<Int>()) },
        B => unsafe { (*p.cast::<crate::bytes::Bytes>()).release() },
        crate::block::KIND_BYTES_MAPPED => unsafe { (*p.cast::<crate::bytes::Bytes>()).unmap() },
        crate::block::KIND_MVAR => unsafe { std::ptr::drop_in_place(p.cast::<crate::mvar::MVar>()) },
        crate::block::KIND_RWLOCK => unsafe { std::ptr::drop_in_place(p.cast::<crate::rwlock::RwLockBox>()) },
        crate::block::KIND_CHANNEL => unsafe { std::ptr::drop_in_place(p.cast::<crate::channel::ChannelBox>()) },
        crate::block::KIND_SELECT => unsafe { std::ptr::drop_in_place(p.cast::<crate::channel::SelectBuilder>()) },
        _ => {}
    }
}

/// The header kind of the block behind `word`, faulting on null. A
/// corrupt word faults here instead of being misinterpreted.
unsafe fn box_kind(word: i64) -> u8 {
    if word == 0 {
        raise(Error::CorruptValue);
    }
    crate::block::kind(unsafe { crate::block::read_header(word as usize as *const u8) })
}

/// Read a `Symbol` word, faulting on null or wrong-kind blocks.
pub(crate) unsafe fn as_sym<'a>(word: i64) -> &'a crate::sym::SymCell {
    if unsafe { box_kind(word) } != crate::block::KIND_SYM {
        raise(Error::CorruptValue);
    }
    unsafe { &*(word as usize as *const crate::sym::SymCell) }
}

/// Fault through the `cinch_panic` path: write `msg` to stderr and exit 71.
pub(crate) fn panic_exit(msg: &[u8]) -> ! {
    use std::io::Write;
    let mut err = std::io::stderr();
    let _ = err.write_all(b"cinchruntime: ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    // The trace is opt-in (`CINCH_BACKTRACE=1`): the message above is the
    // program's contract, and a test that asserts on it must not also
    // have to expect a stack. The walk itself is the runtime's own frame
    // chain (`crate::trace`), so it works whether or not the fault path
    // has CFI.
    if crate::trace::enabled() {
        let _ = crate::trace::render(&mut err);
    }
    std::process::exit(EXIT_PANIC)
}

/// Map a Rust API error onto its defined runtime exit. A zero divisor
/// ([`Error::DivByZero`]) is a compiler-bug trap here: every divisor is a
/// `NonZero` by its type, so well-typed code never reaches it, and it
/// exits through the panic path with a `compiler bug:` message.
pub(crate) fn raise(err: Error) -> ! {
    match err {
        Error::NestingTooDeep => exhausted(Resource::Stack),
        _ => panic_exit(err.to_string().as_bytes()),
    }
}

// Small `Nat`/`Int` immediates (design/reclamation.md section 2.6). Heap
// blocks are 8-aligned, so a word whose low bit is 1 is never a pointer:
// it is the immediate `v << 1 | 1`. Every entry point returns the
// immediate whenever the value fits (the canonical form), so a box only
// ever holds a value outside the immediate range and two words of the
// same small value are the same word.
//
// The payload follows the pointer width, not the 8-byte slot a word is
// stored in. Generated code passes a proved `Nat` or `Int` at the
// target's `csize` (design/narrow-value-representation.md section 4), so
// an immediate has to survive that crossing: a `Nat` word zero-extends
// back into its slot and an `Int` word sign-extends, and both are exact
// only when the encoded word fits `csize` bits. On a 64-bit target this is
// the whole slot.

/// The largest `Nat` immediate, `2^(csize - 1) - 1`: every payload bit of
/// a `csize` word. On a 64-bit target it is also `i64::MAX`, so every `Nat`
/// an `i64` can carry is an immediate.
pub(crate) const NAT_IMMEDIATE_MAX: u64 = (1 << (usize::BITS - 1)) - 1;

/// The smallest `Int` immediate, `-2^(csize - 2)`.
pub(crate) const INT_IMMEDIATE_MIN: i64 = -(1 << (usize::BITS - 2));

/// The largest `Int` immediate, `2^(csize - 2) - 1`. With
/// [`INT_IMMEDIATE_MIN`] this is the two's complement payload of a `csize`
/// word less its tag bit, decoded by one arithmetic shift; a wider range
/// would need a second tag bit.
pub(crate) const INT_IMMEDIATE_MAX: i64 = (1 << (usize::BITS - 2)) - 1;

/// Whether a `Nat`/`Int` word is an immediate (and so not a pointer).
#[inline]
pub(crate) fn is_immediate(word: i64) -> bool {
    word & 1 != 0
}

#[inline]
fn nat_immediate(v: u64) -> i64 {
    debug_assert!(v <= NAT_IMMEDIATE_MAX);
    ((v << 1) | 1) as i64
}

#[inline]
fn nat_immediate_value(word: i64) -> u64 {
    (word as u64) >> 1
}

#[inline]
fn int_immediate(v: i64) -> i64 {
    debug_assert!((INT_IMMEDIATE_MIN..=INT_IMMEDIATE_MAX).contains(&v));
    (v << 1) | 1
}

#[inline]
fn int_immediate_value(word: i64) -> i64 {
    word >> 1
}

/// The canonical word of a machine-range `Nat` value.
fn nat_word_u128(v: u128) -> i64 {
    if v <= u128::from(NAT_IMMEDIATE_MAX) {
        nat_immediate(v as u64)
    } else {
        box_nat(Nat::from_u128(v))
    }
}

/// The canonical word of a `Nat`: the immediate when it fits, else a box.
pub(crate) fn nat_word(v: Nat) -> i64 {
    match v.to_u64() {
        Some(u) if u <= NAT_IMMEDIATE_MAX => nat_immediate(u),
        _ => box_nat(v),
    }
}

/// The canonical word of a machine-range `Int` value.
fn int_word_i128(v: i128) -> i64 {
    if (i128::from(INT_IMMEDIATE_MIN)..=i128::from(INT_IMMEDIATE_MAX)).contains(&v) {
        int_immediate(v as i64)
    } else {
        box_int(Int::from_i128(v))
    }
}

/// The canonical word of an `Int`: the immediate when it fits, else a box.
pub(crate) fn int_word(v: Int) -> i64 {
    match v.to_i64() {
        Ok(i) if (INT_IMMEDIATE_MIN..=INT_IMMEDIATE_MAX).contains(&i) => int_immediate(i),
        _ => box_int(v),
    }
}

/// Read a boxed `Nat` word, faulting on null or wrong-kind blocks. The
/// caller has already ruled out an immediate.
unsafe fn as_nat<'a>(word: i64) -> &'a Nat {
    if unsafe { box_kind(word) } != crate::block::KIND_NAT {
        raise(Error::CorruptValue);
    }
    unsafe { &*(word as usize as *const Nat) }
}

/// Read a boxed `Int` word, faulting on null or wrong-kind blocks. The
/// caller has already ruled out an immediate.
unsafe fn as_int<'a>(word: i64) -> &'a Int {
    if unsafe { box_kind(word) } != crate::block::KIND_INT {
        raise(Error::CorruptValue);
    }
    unsafe { &*(word as usize as *const Int) }
}

/// The magnitude of any `Nat` word: an immediate's lands in `scratch`.
unsafe fn nat_limbs<'a>(word: i64, scratch: &'a mut [u32; 2]) -> &'a [u32] {
    if is_immediate(word) {
        crate::nat::small_limbs(nat_immediate_value(word), scratch)
    } else {
        unsafe { as_nat(word) }.limbs()
    }
}

/// The sign and magnitude of any `Int` word: an immediate's magnitude
/// lands in `scratch`.
unsafe fn int_parts<'a>(word: i64, scratch: &'a mut [u32; 2]) -> (bool, &'a [u32]) {
    if is_immediate(word) {
        let v = int_immediate_value(word);
        (v < 0, crate::nat::small_limbs(v.unsigned_abs(), scratch))
    } else {
        unsafe { as_int(word) }.parts()
    }
}

/// The bignum path of a binary `Nat` operation (at least one operand is
/// boxed), returning the canonical word of the resulting magnitude.
unsafe fn nat_slow(a: i64, b: i64, op: impl FnOnce(&[u32], &[u32]) -> Result<Vec<u32>>) -> i64 {
    let (mut sa, mut sb) = ([0u32; 2], [0u32; 2]);
    let x = unsafe { nat_limbs(a, &mut sa) };
    let y = unsafe { nat_limbs(b, &mut sb) };
    match op(x, y) {
        Ok(limbs) => nat_word(Nat::from_limbs(limbs)),
        Err(e) => raise(e),
    }
}

/// The bignum path of a binary `Int` operation (at least one operand is
/// boxed), returning the canonical word of the result.
unsafe fn int_slow(
    a: i64,
    b: i64,
    op: impl FnOnce(bool, &[u32], bool, &[u32]) -> Result<Int>,
) -> i64 {
    let (mut sa, mut sb) = ([0u32; 2], [0u32; 2]);
    let (an, x) = unsafe { int_parts(a, &mut sa) };
    let (bn, y) = unsafe { int_parts(b, &mut sb) };
    match op(an, x, bn, y) {
        Ok(v) => int_word(v),
        Err(e) => raise(e),
    }
}

fn ordering_word(o: std::cmp::Ordering) -> i64 {
    o as i64
}

/// Read a byte buffer, constant, or owned file mapping.
pub(crate) unsafe fn as_bytes<'a>(word: i64) -> &'a crate::bytes::Bytes {
    use crate::block::{KIND_BYTES, KIND_BYTES_MAPPED, KIND_BYTES_STATIC, KIND_BYTES_VIEW};
    if !matches!(unsafe { box_kind(word) }, KIND_BYTES | KIND_BYTES_STATIC | KIND_BYTES_MAPPED | KIND_BYTES_VIEW) {
        raise(Error::CorruptValue);
    }
    unsafe { &*(word as usize as *const crate::bytes::Bytes) }
}

/// Read a byte buffer for mutation. Generated code sequences all writes,
/// and read-only buffers take the defined fault.
unsafe fn as_bytes_mut<'a>(word: i64) -> &'a mut crate::bytes::Bytes {
    match unsafe { box_kind(word) } {
        crate::block::KIND_BYTES => unsafe { &mut *(word as usize as *mut crate::bytes::Bytes) },
        crate::block::KIND_BYTES_STATIC | crate::block::KIND_BYTES_MAPPED | crate::block::KIND_BYTES_VIEW => raise(Error::ReadOnly),
        _ => raise(Error::CorruptValue),
    }
}

/// Borrow a byte slice from a raw pointer and length.
unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> Result<&'a [u8]> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err(Error::CorruptValue);
    }
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

// ---------------------------------------------------------------------------
// Faults
// ---------------------------------------------------------------------------

/// The `BlackHole` fault: demanding a memo cell that is already being
/// evaluated (or any other defined black hole). Exits with code 70, in sync
/// with `__cinch_blackhole` in the code generator.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_blackhole() -> ! {
    std::process::exit(EXIT_BLACKHOLE)
}

/// Generic fault: write `msg` to stderr and exit with code 71. A null
/// pointer or zero length writes no message.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_panic(msg: *const u8, len: usize) -> ! {
    match unsafe { bytes(msg, len) } {
        Ok(m) => panic_exit(m),
        Err(_) => panic_exit(b"compiler bug: panic with corrupt message pointer"),
    }
}

// ---------------------------------------------------------------------------
// Allocation
// ---------------------------------------------------------------------------

/// Validate an allocation request's size and header kind. The shaped
/// kinds (constructors, closures, dictionaries) need a descriptor, so
/// they go through [`cinch_alloc_ctor`] and [`cinch_alloc_shaped`].
fn alloc_request(size: i64, kind: i64, negative: &[u8], bad_kind: &[u8]) -> (usize, u8) {
    if size < 0 {
        panic_exit(negative);
    }
    if !(1..=i64::from(crate::block::KIND_LAST)).contains(&kind) || crate::block::kind_has_shape(kind as u8) {
        panic_exit(bad_kind);
    }
    (size as usize, kind as u8)
}

/// Allocate a zero-filled heap block of `size` bytes with header kind
/// `kind` (a `KIND_*` of [`crate::block`]) and return it as a word.
///
/// The size is rounded up to a whole number of 64-bit words (minimum one
/// word). A negative size or an unknown kind is a compiler-bug trap
/// (generated code passes constant sizes and kinds); allocation failure
/// is the heap `Exhausted` exit.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc(size: i64, kind: i64) -> i64 {
    let (size, kind) = alloc_request(
        size,
        kind,
        b"compiler bug: cinch_alloc called with negative size",
        b"compiler bug: cinch_alloc called with an unknown block kind",
    );
    (unsafe { crate::block::allocate(size, kind, crate::block::RC_FRESH, true) }) as usize as i64
}

/// Allocate a block of `size` uninitialised bytes (8-byte aligned, minimum
/// one word) with header kind `kind` and return the payload pointer: the
/// allocator generated code calls in place of `malloc`, so every block it
/// builds is counted and capped by [`crate::heap`]. The header at offset -8
/// gets `rc = 1`, `kind`, and the payload size ([`crate::block`]). Every
/// call site initialises each word it reads, so the payload is not
/// zero-filled (the same contract as the `malloc` it replaces). Negative
/// sizes and an unknown kind are compiler-bug traps; size overflow and
/// allocation failure are the heap `Exhausted` exit.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_raw(size: i64, kind: i64) -> *mut u8 {
    let (size, kind) = alloc_request(
        size,
        kind,
        b"compiler bug: cinch_alloc_raw called with negative size",
        b"compiler bug: cinch_alloc_raw called with an unknown block kind",
    );
    unsafe { crate::block::allocate(size, kind, crate::block::RC_FRESH, false) }
}

/// Allocate a constructor block of `size` uninitialised payload bytes
/// whose layout field is `field` (its tag and the counted mask of its
/// fields, `block_kinds.rs`'s `shape_field`) and return the payload pointer.
/// The block gets `rc = 1` and kind `KIND_CTOR`; the payload is the fields
/// alone, with no tag word. A negative size is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_ctor(size: i64, field: i64) -> *mut u8 {
    if size < 0 {
        panic_exit(b"compiler bug: cinch_alloc_ctor called with negative size");
    }
    unsafe { crate::block::allocate_ctor(size as usize, field as u32, false) }
}

/// Specialized fast-path constructor allocators for 1-, 2-, and 3-word payloads.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_ctor_8(field: i64) -> *mut u8 {
    unsafe { crate::block::allocate_ctor_fixed::<8>(field as u32) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_ctor_16(field: i64) -> *mut u8 {
    unsafe { crate::block::allocate_ctor_fixed::<16>(field as u32) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_ctor_24(field: i64) -> *mut u8 {
    unsafe { crate::block::allocate_ctor_fixed::<24>(field as u32) }
}

/// [`cinch_alloc_ctor`] of an escaped constructor: its tag, size and
/// counted mask are in the static descriptor `desc` (`block_kinds.rs`'s
/// `DESC_*`), which goes in the word before the header.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_ctor_desc(size: i64, desc: *const u64) -> *mut u8 {
    if size < 0 {
        panic_exit(b"compiler bug: cinch_alloc_ctor_desc called with negative size");
    }
    unsafe { crate::block::allocate_ctor_desc(size as usize, desc, false) }
}

/// Allocate a constructor block of `size` payload bytes whose tag arrives at
/// run time (an enum lifted from canonical memory), with `mask` the counted
/// mask of its payload words: inline when the tag, mask and size fit the
/// header, otherwise escaped to a descriptor interned for the description.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_ctor_tagged(size: i64, tag: i64, mask: i64) -> *mut u8 {
    if size < 0 || tag < 0 {
        panic_exit(b"compiler bug: cinch_alloc_ctor_tagged called with a negative size or tag");
    }
    let (tag, mask) = (tag as u64, mask as u64);
    let words = (size as u64).div_ceil(8);
    if tag < crate::block::SHAPE_ESCAPED && mask >> crate::block::SHAPE_MASK_BITS == 0 && words <= crate::block::SHAPED_SMALL_WORDS {
        let field = crate::block::shape_field(tag, mask);
        return unsafe { crate::block::allocate_ctor(size as usize, field, false) };
    }
    let desc = crate::block::interned_descriptor(tag, words, mask);
    unsafe { crate::block::allocate_ctor_desc(size as usize, desc, false) }
}

/// The kind of a closure or dictionary allocation, or a compiler-bug trap.
fn shaped_kind(kind: i64) -> u8 {
    let closure = i64::from(crate::block::KIND_CLOSURE);
    let dict = i64::from(crate::block::KIND_DICT);
    if kind != closure && kind != dict {
        panic_exit(b"compiler bug: a shaped allocation of an unshaped block kind");
    }
    kind as u8
}

/// Allocate a closure (`KIND_CLOSURE`) or dictionary (`KIND_DICT`) block
/// of `size` uninitialised payload bytes whose layout field is `field`
/// (tag 0 and the counted mask of its saved words or slots), with `rc = 1`,
/// and return the payload pointer. A negative size or any other kind is
/// a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_shaped(size: i64, kind: i64, field: i64) -> *mut u8 {
    if size < 0 {
        panic_exit(b"compiler bug: cinch_alloc_shaped called with negative size");
    }
    let kind = shaped_kind(kind);
    if kind == crate::block::KIND_CLOSURE {
        if let Some(p) = crate::effects::take_replay_storage(size as usize, field as u32) {
            return p;
        }
    }
    unsafe { crate::block::allocate_shaped(size as usize, kind, field as u32, false) }
}

/// [`cinch_alloc_shaped`] of an escaped closure or dictionary, described by
/// the static descriptor `desc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_alloc_shaped_desc(size: i64, kind: i64, desc: *const u64) -> *mut u8 {
    if size < 0 {
        panic_exit(b"compiler bug: cinch_alloc_shaped_desc called with negative size");
    }
    unsafe { crate::block::allocate_shaped_desc(size as usize, shaped_kind(kind), desc, false) }
}

/// Can a small block go straight to the allocator after its children
/// have been released? Exclude escape words and any pending destructor.
///
/// # Safety
/// `p` is a dead heap block with original header `h` and intact box payload.
#[inline(always)]
pub(crate) unsafe fn can_free_directly(p: *mut u8, h: u64) -> bool {
    use crate::block;
    let k = block::kind(h);
    if block::kind_has_shape(k) {
        return k != block::KIND_FINALIZED && !block::shape_escaped(block::layout(h));
    }
    k == block::KIND_BYTES
        && block::layout(h) != block::LAYOUT_BIG
        && unsafe { (*p.cast::<crate::bytes::Bytes>()).is_inline() }
}

/// Deallocate the header block behind `word`: the raw release of a block
/// whose count has reached zero. It does not visit the block's children
/// (that is [`crate::rc::cinch_drop_slow`]); it only releases what a
/// runtime box owns outside its block (a `Nat`'s limbs, a heap buffer's
/// data), then returns the block to the allocator with the size its
/// header records (a shaped block's from the small heap or its descriptor).
///
/// An immediate word (low bit 1), the null word, an immortal block
/// (`rc == 0`: static blocks and interned `Symbol` cells) and a frame block
/// (either frame marker: memory the stack owns, and `cinch_frame_release`
/// owns its release) are ignored. Any other word must be a live heap block
/// allocated by this runtime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_free(word: i64) {
    if word == 0 || word & 1 != 0 {
        return;
    }
    let p = word as usize as *mut u8;
    let h = unsafe { crate::block::read_header(p) };
    if matches!(
        crate::block::rc(h),
        crate::block::RC_IMMORTAL | crate::block::RC_FRAME | crate::block::RC_FRAME_RELEASED
    ) {
        return;
    }
    let k = crate::block::kind(h);
    if !crate::heap::rc_debug()
        && unsafe { can_free_directly(p, h) }
        && unsafe {
            crate::heap::try_free_small_fast(crate::small::local(), p.sub(crate::block::HEADER_BYTES), None)
        }
    {
        return;
    }
    if k == crate::block::KIND_FINALIZED {
        unsafe { crate::finalized::finalize_block(p, h) };
    }
    unsafe {
        drop_box_payload(p, k);
        crate::block::free(p);
    }
}

// ---------------------------------------------------------------------------
// Nat
// ---------------------------------------------------------------------------

/// An `i64` as a `Nat` word: an immediate on a 64-bit target, where every
/// non-negative `i64` fits, and a box above [`NAT_IMMEDIATE_MAX`] on a
/// narrower one. Well-typed code proves `0 <= v` (`nat-from-i64`'s
/// obligation), so a negative input is a compiler-bug trap.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_nat_from_i64(v: i64) -> i64 {
    if v < 0 {
        raise(Error::NegativeInput);
    }
    nat_word_u128(v as u128)
}

/// The value of a `Nat` word as an `i64`. Well-typed code proves the
/// value fits (`nat-to-i64`'s obligation), so one that does not is a
/// compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_to_i64(word: i64) -> i64 {
    if is_immediate(word) {
        return nat_immediate_value(word) as i64;
    }
    match unsafe { as_nat(word) }.to_i64() {
        Ok(v) => v,
        Err(e) => raise(e),
    }
}

/// A `u128` (`U128`) as a `Nat` word (design/wide-scalars.md section 5).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_nat_from_u128(v: u128) -> i64 {
    nat_word_u128(v)
}

/// The value of a `Nat` word as a `u128`. Well-typed code proves the
/// value fits (`nat-to-u128`'s obligation), so one that does not is a
/// compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_to_u128(word: i64) -> u128 {
    if is_immediate(word) {
        return nat_immediate_value(word) as u128;
    }
    match unsafe { as_nat(word) }.to_u128_exact() {
        Ok(v) => v,
        Err(e) => raise(e),
    }
}

/// The low 64 bits of a boxed `Nat` (the value modulo 2^64): the slow path
/// of `slotsFoldNat`, which folds an immediate inline. Total: every `Nat`
/// has low bits, so this is how a `Hash` digest of any size becomes the
/// machine word a mutable table indexes by.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_low_word(word: i64) -> i64 {
    if is_immediate(word) {
        return nat_immediate_value(word) as i64;
    }
    unsafe { as_nat(word) }.low_u64() as i64
}

// Keep the runtime's limb width and Vec layout private. The public radix
// is always 2^64, even on targets with 32-bit pointers.
fn magnitude_word(limbs: &[u32], index: i64) -> u64 {
    if index < 0 || index as u64 >= limbs.len().div_ceil(2) as u64 {
        return 0;
    }
    let i = index as usize * 2;
    u64::from(limbs[i]) | (u64::from(limbs.get(i + 1).copied().unwrap_or(0)) << 32)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_word_count(word: i64) -> i64 {
    if is_immediate(word) {
        return i64::from(nat_immediate_value(word) != 0);
    }
    unsafe { as_nat(word) }.limbs().len().div_ceil(2) as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_word_count(word: i64) -> i64 {
    if is_immediate(word) {
        return int_immediate_value(word).signum();
    }
    let (neg, limbs) = unsafe { as_int(word) }.parts();
    let count = limbs.len().div_ceil(2) as i64;
    if neg { -count } else { count }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_word_at(word: i64, index: i64) -> u64 {
    if is_immediate(word) {
        return if index == 0 { nat_immediate_value(word) } else { 0 };
    }
    magnitude_word(unsafe { as_nat(word) }.limbs(), index)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_word_at(word: i64, index: i64) -> u64 {
    if is_immediate(word) {
        return if index == 0 { int_immediate_value(word).unsigned_abs() } else { 0 };
    }
    magnitude_word(unsafe { as_int(word) }.parts().1, index)
}

/// 1 when the `Nat` word fits in an `i64`, else 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_fits_i64(word: i64) -> i64 {
    if is_immediate(word) {
        return 1;
    }
    i64::from(unsafe { as_nat(word) }.fits_i64())
}

/// `a + b` for `Nat` words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_add(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        let sum = u128::from(nat_immediate_value(a)) + u128::from(nat_immediate_value(b));
        return nat_word_u128(sum);
    }
    unsafe { nat_slow(a, b, |x, y| Ok(crate::limbs::add_limbs(x, y))) }
}

/// `a - b` for `Nat` words. Well-typed code proves `b <= a`, so a
/// negative result is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_sub(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        return match nat_immediate_value(a).checked_sub(nat_immediate_value(b)) {
            Some(d) => nat_immediate(d),
            None => raise(Error::NegativeResult),
        };
    }
    unsafe { nat_slow(a, b, crate::nat::sub_mag) }
}

/// `a * b` for `Nat` words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_mul(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        let product = u128::from(nat_immediate_value(a)) * u128::from(nat_immediate_value(b));
        return nat_word_u128(product);
    }
    unsafe { nat_slow(a, b, |x, y| Ok(crate::limbs::mul_limbs(x, y))) }
}

/// `a / b` for `Nat` words (the quotient; the remainder is available
/// through [`cinch_nat_rem`]). The divisor is a `NonZero Nat` by its
/// type; a zero here is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_div(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        return match nat_immediate_value(a).checked_div(nat_immediate_value(b)) {
            Some(q) => nat_immediate(q),
            None => raise(Error::DivByZero),
        };
    }
    unsafe { nat_slow(a, b, |x, y| crate::nat::div_rem_mag(x, y).map(|(q, _)| q)) }
}

/// `a % b` for `Nat` words; a zero divisor is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_rem(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        return match nat_immediate_value(a).checked_rem(nat_immediate_value(b)) {
            Some(r) => nat_immediate(r),
            None => raise(Error::DivByZero),
        };
    }
    unsafe { nat_slow(a, b, crate::nat::rem_mag) }
}

/// Three-way comparison of `Nat` words: -1, 0 or 1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_cmp(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        return ordering_word(nat_immediate_value(a).cmp(&nat_immediate_value(b)));
    }
    let (mut sa, mut sb) = ([0u32; 2], [0u32; 2]);
    let x = unsafe { nat_limbs(a, &mut sa) };
    let y = unsafe { nat_limbs(b, &mut sb) };
    ordering_word(crate::limbs::cmp_limbs(x, y))
}

// Both code generators pass literal lengths as i64, including on wasm32.
// Keep the Rust parsing API in bytes indexed by usize.
#[cfg(target_pointer_width = "32")]
mod literal_abi {
    use super::{raise, Error};

    fn length(len: u64) -> usize {
        usize::try_from(len).unwrap_or_else(|_| raise(Error::CorruptValue))
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn cinch_integer_literal(
        slot: *const std::sync::atomic::AtomicI64,
        ptr: *const u8,
        len: u64,
        natural: i64,
    ) -> i64 {
        unsafe { super::cinch_integer_literal(slot, ptr, length(len), natural) }
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn cinch_nat_from_decimal(ptr: *const u8, len: u64) -> i64 {
        unsafe { super::cinch_nat_from_decimal(ptr, length(len)) }
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn cinch_int_from_decimal(ptr: *const u8, len: u64) -> i64 {
        unsafe { super::cinch_int_from_decimal(ptr, length(len)) }
    }
}

/// Materialize a non-immediate integer literal once per generated site.
/// The compiler cannot emit the Rust-owned limb vector as a static block.
///
/// # Safety
/// `slot` is a private, zero-initialized, eight-byte-aligned static dedicated
/// to this literal. `ptr` addresses `len` valid decimal bytes for its lifetime.
/// The value must be outside the selected type's immediate range.
#[cfg_attr(target_pointer_width = "64", unsafe(no_mangle))]
pub unsafe extern "C" fn cinch_integer_literal(
    slot: *const std::sync::atomic::AtomicI64,
    ptr: *const u8,
    len: usize,
    natural: i64,
) -> i64 {
    use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
    const INITIALIZING: i64 = -1;
    let slot = unsafe { &*slot };
    let cached = slot.load(Acquire);
    if cached != 0 && cached != INITIALIZING {
        return cached;
    }
    // Never spin on an initializer: another thread may be in an allocator
    // callback or absent in a forked process. Only the winner owns a permanent
    // box; racing readers get ordinary, independently counted words.
    if slot.compare_exchange(0, INITIALIZING, Relaxed, Relaxed).is_err() {
        return if natural != 0 {
            unsafe { cinch_nat_from_decimal(ptr, len) }
        } else {
            unsafe { cinch_int_from_decimal(ptr, len) }
        };
    }
    let text = unsafe { std::slice::from_raw_parts(ptr, len) };
    let word = if natural != 0 {
        let n = Nat::from_decimal(text).unwrap_or_else(|e| raise(e));
        boxed(crate::block::KIND_NAT, crate::block::RC_IMMORTAL, n)
    } else {
        let n = Int::from_decimal(text).unwrap_or_else(|e| raise(e));
        boxed(crate::block::KIND_INT, crate::block::RC_IMMORTAL, n)
    };
    slot.store(word, Release);
    word
}

/// Parse ASCII decimal digits at `ptr` into a `Nat` word, faulting on
/// malformed input.
#[cfg_attr(target_pointer_width = "64", unsafe(no_mangle))]
pub unsafe extern "C" fn cinch_nat_from_decimal(ptr: *const u8, len: usize) -> i64 {
    let text = match unsafe { bytes(ptr, len) } {
        Ok(t) => t,
        Err(e) => raise(e),
    };
    if let Some(v) = crate::nat::parse_small(text) {
        return nat_word_u128(u128::from(v));
    }
    match Nat::from_decimal(text) {
        Ok(v) => nat_word(v),
        Err(e) => raise(e),
    }
}

/// Write the decimal digits of a `Nat` word into `buf`, returning the
/// length written. Faults when `cap` is smaller than the digits (the
/// buffer is then untouched).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_to_decimal(word: i64, buf: *mut u8, cap: usize) -> usize {
    let len = unsafe { cinch_nat_decimal_len(word) };
    if buf.is_null() {
        raise(Error::CorruptValue);
    }
    if cap < len {
        raise(Error::BufferTooSmall);
    }
    let dst = unsafe { std::slice::from_raw_parts_mut(buf, cap) };
    let written = if is_immediate(word) {
        crate::nat::write_u64_decimal(nat_immediate_value(word), false, dst)
    } else {
        unsafe { as_nat(word) }.to_decimal(dst)
    };
    match written {
        Ok(n) => n,
        Err(e) => raise(e),
    }
}

/// Number of ASCII bytes [`cinch_nat_to_decimal`] would write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_decimal_len(word: i64) -> usize {
    if is_immediate(word) {
        return crate::nat::u64_decimal_len(nat_immediate_value(word), false);
    }
    unsafe { as_nat(word) }.decimal_len()
}

// ---------------------------------------------------------------------------
// Int
// ---------------------------------------------------------------------------

/// An `i64` as an `Int` word (an immediate inside the immediate range).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_int_from_i64(v: i64) -> i64 {
    int_word_i128(i128::from(v))
}

/// The value of an `Int` word as an `i64`. Well-typed code proves the
/// value fits (`int-to-i64`'s obligation), so one that does not is a
/// compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_to_i64(word: i64) -> i64 {
    if is_immediate(word) {
        return int_immediate_value(word);
    }
    match unsafe { as_int(word) }.to_i64() {
        Ok(v) => v,
        Err(e) => raise(e),
    }
}

/// An `i128` (`I128`) as an `Int` word (design/wide-scalars.md section 5):
/// an immediate inside the immediate range, a box above it.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_int_from_i128(v: i128) -> i64 {
    int_word_i128(v)
}

/// The value of an `Int` word as an `i128`. Well-typed code proves the
/// value fits (`int-to-i128`'s obligation), so one that does not is a
/// compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_to_i128(word: i64) -> i128 {
    if is_immediate(word) {
        return i128::from(int_immediate_value(word));
    }
    match unsafe { as_int(word) }.to_i128() {
        Ok(v) => v,
        Err(e) => raise(e),
    }
}

/// 1 when the `Int` word fits in an `i64`, else 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_fits_i64(word: i64) -> i64 {
    if is_immediate(word) {
        return 1;
    }
    i64::from(unsafe { as_int(word) }.fits_i64())
}

/// A `Nat` word as the `Int` of the same value (total).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_from_nat(word: i64) -> i64 {
    if is_immediate(word) {
        return int_word_i128(i128::from(nat_immediate_value(word)));
    }
    int_word(crate::int::Int::from_parts(false, unsafe { as_nat(word) }.limbs().to_vec()))
}

/// A non-negative `Int` word as the `Nat` of the same value. Well-typed
/// code proves `0 <= x` (`int-to-nat`'s obligation), so a negative input
/// is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_to_nat(word: i64) -> i64 {
    if is_immediate(word) {
        if word < 0 {
            raise(Error::NegativeInput);
        }
        return word;
    }
    let mut scratch = [0u32; 2];
    let (negative, limbs) = unsafe { int_parts(word, &mut scratch) };
    if negative {
        raise(Error::NegativeInput);
    }
    nat_word(Nat::from_limbs(limbs.to_vec()))
}

/// `a + b` for `Int` words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_add(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        let sum = i128::from(int_immediate_value(a)) + i128::from(int_immediate_value(b));
        return int_word_i128(sum);
    }
    unsafe { int_slow(a, b, |an, x, bn, y| Ok(crate::int::add_parts(an, x, bn, y))) }
}

/// `a - b` for `Int` words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_sub(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        let diff = i128::from(int_immediate_value(a)) - i128::from(int_immediate_value(b));
        return int_word_i128(diff);
    }
    unsafe { int_slow(a, b, |an, x, bn, y| Ok(crate::int::add_parts(an, x, !bn, y))) }
}

/// `a * b` for `Int` words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_mul(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        let product = i128::from(int_immediate_value(a)) * i128::from(int_immediate_value(b));
        return int_word_i128(product);
    }
    unsafe { int_slow(a, b, |an, x, bn, y| Ok(crate::int::mul_parts(an, x, bn, y))) }
}

/// `a / b` for `Int` words, truncated toward zero. The divisor is a
/// `NonZero Int` by its type; a zero here is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_div(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        // `-2^62 / -1` is the one quotient that leaves the immediate
        // range; `int_word_i128` boxes it.
        let (x, y) = (int_immediate_value(a), int_immediate_value(b));
        return match i128::from(x).checked_div(i128::from(y)) {
            Some(q) => int_word_i128(q),
            None => raise(Error::DivByZero),
        };
    }
    unsafe { int_slow(a, b, |an, x, bn, y| crate::int::div_rem_parts(an, x, bn, y).map(|(q, _)| q)) }
}

/// `a % b` for `Int` words, with the sign of the dividend; a zero
/// divisor is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_rem(a: i64, b: i64) -> i64 {
    if is_immediate(a & b) {
        return match int_immediate_value(a).checked_rem(int_immediate_value(b)) {
            Some(r) => int_immediate(r),
            None => raise(Error::DivByZero),
        };
    }
    unsafe { int_slow(a, b, |an, x, _, y| crate::int::rem_parts(an, x, y)) }
}

/// `-a` for an `Int` word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_neg(a: i64) -> i64 {
    if is_immediate(a) {
        return int_word_i128(-i128::from(int_immediate_value(a)));
    }
    // A box can negate into the immediate range (`2^62` to `-2^62`).
    int_word(unsafe { as_int(a) }.neg())
}

/// Three-way comparison of `Int` words: -1, 0 or 1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_cmp(a: i64, b: i64) -> i64 {
    // Canonical boxes lie outside the entire immediate interval. Their
    // sign alone decides a mixed comparison, including the negative edge.
    match (is_immediate(a), is_immediate(b)) {
        (true, true) => ordering_word(a.cmp(&b)),
        (true, false) => if unsafe { as_int(b) }.is_negative() { 1 } else { -1 },
        (false, true) => if unsafe { as_int(a) }.is_negative() { -1 } else { 1 },
        (false, false) => {
            let (an, x) = unsafe { as_int(a) }.parts();
            let (bn, y) = unsafe { as_int(b) }.parts();
            ordering_word(crate::int::cmp_parts(an, x, bn, y))
        }
    }
}

/// Parse an optionally signed ASCII decimal numeral at `ptr` into an `Int`
/// word, faulting on malformed input.
#[cfg_attr(target_pointer_width = "64", unsafe(no_mangle))]
pub unsafe extern "C" fn cinch_int_from_decimal(ptr: *const u8, len: usize) -> i64 {
    let text = match unsafe { bytes(ptr, len) } {
        Ok(t) => t,
        Err(e) => raise(e),
    };
    let (negative, digits) = match text.split_first() {
        Some((b'-', rest)) => (true, rest),
        Some((b'+', rest)) => (false, rest),
        _ => (false, text),
    };
    if let Some(m) = crate::nat::parse_small(digits) {
        let v = i128::from(m);
        return int_word_i128(if negative { -v } else { v });
    }
    match Int::from_decimal(text) {
        Ok(v) => int_word(v),
        Err(e) => raise(e),
    }
}

/// Write the decimal representation of an `Int` word (sign included) into
/// `buf`, returning the length written. Faults when `cap` is too small
/// (the buffer is then untouched).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_to_decimal(word: i64, buf: *mut u8, cap: usize) -> usize {
    let len = unsafe { cinch_int_decimal_len(word) };
    if buf.is_null() {
        raise(Error::CorruptValue);
    }
    if cap < len {
        raise(Error::BufferTooSmall);
    }
    let dst = unsafe { std::slice::from_raw_parts_mut(buf, cap) };
    let written = if is_immediate(word) {
        let v = int_immediate_value(word);
        crate::nat::write_u64_decimal(v.unsigned_abs(), v < 0, dst)
    } else {
        unsafe { as_int(word) }.to_decimal(dst)
    };
    match written {
        Ok(n) => n,
        Err(e) => raise(e),
    }
}

/// Number of ASCII bytes [`cinch_int_to_decimal`] would write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_int_decimal_len(word: i64) -> usize {
    if is_immediate(word) {
        let v = int_immediate_value(word);
        return crate::nat::u64_decimal_len(v.unsigned_abs(), v < 0);
    }
    unsafe { as_int(word) }.decimal_len()
}

/// A zeroed `Bytes` block of `len` bytes. Generated code passes a length
/// through [`cinch_nat_to_len`], so it is never negative (a negative one
/// is the compiler-bug trap); a length no allocation can hold is the heap
/// `Exhausted` exit, through the allocator.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_new(len: i64) -> i64 {
    if len < 0 {
        raise(Error::OutOfBounds);
    }
    let Ok(n) = usize::try_from(len) else {
        raise(Error::OutOfBounds);
    };
    box_bytes_inline(n, true)
}

/// An uninitialized single-allocation `Bytes` block of `len` bytes for
/// builders/concatenation that immediately overwrite all `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_new_uninit(len: i64) -> i64 {
    if len < 0 {
        raise(Error::OutOfBounds);
    }
    let Ok(n) = usize::try_from(len) else {
        raise(Error::OutOfBounds);
    };
    box_bytes_inline(n, false)
}

/// Ensure a `Bytes` value is backed by a uniquely owned (`RC_FRESH`) mutable
/// `KIND_BYTES` heap block, consuming `b`.
/// - If `b` is already `KIND_BYTES` with `rc == RC_FRESH`: returns `b` with zero copy.
/// - Otherwise (shared, static read-only, mapped, or view): allocates a fresh
///   `KIND_BYTES` buffer, copies the bytes, drops `b`, and returns the fresh buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_ensure_unique(b: i64) -> i64 {
    let p = b as usize as *const u8;
    let hdr = unsafe { crate::block::read_header(p) };
    if crate::block::kind(hdr) == crate::block::KIND_BYTES
        && crate::block::rc(hdr) == crate::block::RC_FRESH
    {
        return b;
    }
    let src = unsafe { as_bytes(b) };
    let out = box_bytes_copy_slice(src.as_slice());
    unsafe { crate::rc::cinch_drop(b) };
    out
}

/// Allocate a zeroed `KIND_BYTES` buffer of `len` bytes whose payload `data`
/// pointer is aligned to `align.max(8)` AND whose physical grant tail is padded
/// to `align` for DMA cache-line isolation (`bytes/new-aligned`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_new_aligned(len: usize, align: usize) -> i64 {
    box_bytes_inline_aligned(None, len, align, true, false)
}

/// Fallible zeroed `KIND_BYTES` allocation (`bytes/try-new`): returns `0` on
/// OOM instead of exiting `Exhausted` or longjmping.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_try_new(len: usize) -> i64 {
    box_bytes_inline_aligned(None, len, 8, true, true)
}

/// Fallible aligned zeroed `KIND_BYTES` allocation (`bytes/try-new-aligned`):
/// returns `0` on OOM or invalid alignment instead of exiting `Exhausted`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_try_new_aligned(len: usize, align: usize) -> i64 {
    box_bytes_inline_aligned(None, len, align, true, true)
}

/// Grow/resize a `Bytes` buffer to `new_cap` bytes, shifting existing contents
/// to byte offset `shift` (0 for append, > 0 for prepend headroom).
///
/// **Ownership:** Consumes `old_bytes` and returns an owned `KIND_BYTES` word.
/// Preserves `old_bytes`'s birth allocator `owner` and extends in place in $O(1)$
/// at the tip of `Bump`/`Fixed`/`TLSF`/`Slab`/`Raw` when uniquely owned (`RC_FRESH`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_grow(old_bytes: i64, new_cap: usize, shift: usize) -> i64 {
    let p = old_bytes as usize as *mut u8;
    let hdr = unsafe { crate::block::read_header(p) };
    let k = crate::block::kind(hdr);
    let old_b = unsafe { as_bytes(old_bytes) };
    let old_len = old_b.len() as usize;
    let old_data = old_b.data_ptr();
    let inline_ptr = unsafe { p.add(std::mem::size_of::<crate::bytes::Bytes>()) };
    let is_plain_inline = k == crate::block::KIND_BYTES
        && (old_len == 0
            || crate::sys::untag_addr(old_data as usize)
                == crate::sys::untag_addr(inline_ptr as usize));

    if is_plain_inline && crate::block::rc(hdr) == crate::block::RC_FRESH {
        if new_cap == old_len && shift == 0 {
            return old_bytes;
        }
        if new_cap > old_len && unsafe { crate::allocator::try_resize_bytes_in_place(old_bytes, new_cap) }
        {
            let data = unsafe { p.add(std::mem::size_of::<crate::bytes::Bytes>()) };
            if old_len > 0 && shift > 0 {
                let copy_n = old_len.min(new_cap.saturating_sub(shift));
                if copy_n > 0 {
                    unsafe { std::ptr::copy(data, data.add(shift), copy_n) };
                }
            }
            unsafe {
                p.cast::<crate::bytes::Bytes>()
                    .write(crate::bytes::Bytes::from_raw_parts(new_cap as i64, data));
            }
            return old_bytes;
        }
    }

    // Slow path: allocate in `old_bytes`'s birth allocator (or root if read-only/static).
    let birth_owner = if k == crate::block::KIND_BYTES {
        unsafe { crate::allocator::owner_of_block(p) }
    } else {
        std::ptr::null_mut()
    };
    let out = box_bytes_inline_aligned(Some(birth_owner), new_cap, 8, false, false);
    let copy_n = old_len.min(new_cap.saturating_sub(shift));
    if copy_n > 0 {
        let out_data = unsafe { as_bytes(out) }.data_ptr();
        unsafe { std::ptr::copy_nonoverlapping(old_data, out_data.add(shift), copy_n) };
    }
    unsafe { crate::rc::cinch_drop(old_bytes) };
    out
}

/// A `Nat` word as a buffer length or read count: its value, or
/// `i64::MAX` for a bignum. No buffer that large can be allocated, so the
/// request it feeds takes the heap `Exhausted` exit, the outcome a
/// too-large allocation has, rather than an `i64` conversion fault.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_nat_to_len(word: i64) -> i64 {
    if is_immediate(word) {
        return nat_immediate_value(word) as i64;
    }
    unsafe { as_nat(word) }.to_i64().unwrap_or(i64::MAX)
}

/// The length in bytes of a `Bytes` word.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_len(word: i64) -> i64 {
    unsafe { as_bytes(word) }.len()
}

/// The byte (0..=255) at `index`. The index carries evidence that it is
/// below the length, so the bounds check is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_get(word: i64, index: i64) -> i64 {
    match unsafe { as_bytes(word) }.get(index) {
        Ok(v) => v,
        Err(e) => raise(e),
    }
}

/// Write `value` (0..=255) at `index`; returns 0 (the Unit word). The
/// index carries evidence that it is in bounds and the value is an
/// `InRange 0 255 Nat`, so both checks are compiler-bug traps, as is a
/// read-only `word` (a string literal's backing is never a `Bytes`
/// value).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_set(word: i64, index: i64, value: i64) -> i64 {
    match unsafe { as_bytes_mut(word) }.set(index, value) {
        Ok(()) => 0,
        Err(e) => raise(e),
    }
}

/// Copy `n` bytes of `src` from `si` into `dst` at `di` (one `memmove`:
/// the two words may be the same buffer and the ranges may overlap);
/// returns 0 (the Unit word). Both ranges carry evidence that they end
/// inside their buffers, so the range check is a compiler-bug trap, as
/// is a read-only `dst`. A zero count is a no-op, as the Cinch-level loop
/// it replaces was.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_copy(dst: i64, src: i64, di: i64, si: i64, n: i64) -> i64 {
    if n == 0 {
        return 0;
    }
    // Each borrow ends before the next begins: `dst` and `src` may name
    // one buffer, and only raw pointers cross into the copy.
    let (dp, dl) = {
        let d = unsafe { as_bytes_mut(dst) };
        (d.data_ptr(), d.len())
    };
    let (sp, sl) = {
        let s = unsafe { as_bytes(src) };
        (s.data_ptr(), s.len())
    };
    match unsafe { crate::bytes::copy_range(dp, dl, di, sp, sl, si, n) } {
        Ok(()) => 0,
        Err(e) => raise(e),
    }
}

/// The lexicographic order of two `Bytes` words' contents: -1, 0 or 1,
/// read in place (no copy, no allocation).
///
/// Short prefixes (`< 16` bytes, the common case for compiler identifiers)
/// compare via unaligned big-endian loads with overlapping tails; longer
/// prefixes (`>= 16` bytes) dispatch to architecture SIMD (NEON on AArch64,
/// AVX2/SSE2 on x86_64). Two words over one region are equal without reading
/// a byte, and lengths break a prefix tie.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_compare(a: i64, b: i64) -> i64 {
    let a = unsafe { as_bytes(a) };
    let b = unsafe { as_bytes(b) };
    compare_bytes(a.as_slice(), b.as_slice())
}

/// Fast-path `Bytes` equality returning `1` if equal or `0` otherwise.
///
/// Inspired by Daniel Lemire ("Faster string equality", lemire.me),
/// Wojciech Muła (0x80.pl SIMD string algorithms), and Travis Downs
/// (avoiding unnecessary cache loads and mispredicted branches): checks
/// pointer identity and byte length *before* reading payload bytes,
/// uses branchless native-endian overlapping XOR for `1..16` bytes, and
/// SIMD XOR/OR (NEON `veorq_u8`+`vorrq_u8`+`vmaxvq_u8`, AVX2
/// `vpxor`+`vptest`, SSE2 `pcmpeqb`+`pmovmskb`) without lexicographic
/// first-diff localization for larger buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_eq(a: i64, b: i64) -> i64 {
    let a_bytes = unsafe { as_bytes(a) };
    if a == b {
        return 1;
    }
    let b_bytes = unsafe { as_bytes(b) };
    i64::from(eq_bytes(a_bytes.as_slice(), b_bytes.as_slice()))
}

/// Length-first, pointer-aliasing, branchless XOR/SIMD byte-slice equality.
#[inline]
pub(crate) fn eq_bytes(x: &[u8], y: &[u8]) -> bool {
    let n = x.len();
    if n != y.len() {
        return false;
    }
    if n == 0 {
        return true;
    }
    let xp = x.as_ptr();
    let yp = y.as_ptr();
    if std::ptr::eq(xp, yp) {
        return true;
    }
    if n < 16 {
        unsafe { eq_bytes_short(xp, yp, n) }
    } else {
        unsafe { eq_bytes_simd(xp, yp, n) }
    }
}

/// Branchless overlapping native-endian XOR equality for `1 <= n < 16` bytes.
#[inline]
unsafe fn eq_bytes_short(xp: *const u8, yp: *const u8, n: usize) -> bool {
    if n >= 8 {
        let d0 = unsafe { xp.cast::<u64>().read_unaligned() ^ yp.cast::<u64>().read_unaligned() };
        let off = n - 8;
        let d1 = unsafe {
            xp.add(off).cast::<u64>().read_unaligned()
                ^ yp.add(off).cast::<u64>().read_unaligned()
        };
        return (d0 | d1) == 0;
    }
    if n >= 4 {
        let d0 = unsafe { xp.cast::<u32>().read_unaligned() ^ yp.cast::<u32>().read_unaligned() };
        let off = n - 4;
        let d1 = unsafe {
            xp.add(off).cast::<u32>().read_unaligned()
                ^ yp.add(off).cast::<u32>().read_unaligned()
        };
        return (d0 | d1) == 0;
    }
    if n >= 2 {
        let d0 = unsafe { xp.cast::<u16>().read_unaligned() ^ yp.cast::<u16>().read_unaligned() };
        let off = n - 2;
        let d1 = unsafe {
            xp.add(off).cast::<u16>().read_unaligned()
                ^ yp.add(off).cast::<u16>().read_unaligned()
        };
        return (d0 | d1) == 0;
    }
    unsafe { *xp == *yp }
}

/// AArch64 NEON XOR/OR equality for `n >= 16` bytes.
#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn eq_bytes_simd(xp: *const u8, yp: *const u8, n: usize) -> bool {
    use std::arch::aarch64::{veorq_u8, vld1q_u8, vmaxvq_u8, vorrq_u8};
    let mut i = 0usize;
    while i + 64 <= n {
        let d0 = unsafe { veorq_u8(vld1q_u8(xp.add(i)), vld1q_u8(yp.add(i))) };
        let d1 = unsafe { veorq_u8(vld1q_u8(xp.add(i + 16)), vld1q_u8(yp.add(i + 16))) };
        let d2 = unsafe { veorq_u8(vld1q_u8(xp.add(i + 32)), vld1q_u8(yp.add(i + 32))) };
        let d3 = unsafe { veorq_u8(vld1q_u8(xp.add(i + 48)), vld1q_u8(yp.add(i + 48))) };
        let d01 = unsafe { vorrq_u8(d0, d1) };
        let d23 = unsafe { vorrq_u8(d2, d3) };
        if unsafe { vmaxvq_u8(vorrq_u8(d01, d23)) } != 0 {
            return false;
        }
        i += 64;
    }
    while i + 16 <= n {
        let d = unsafe { veorq_u8(vld1q_u8(xp.add(i)), vld1q_u8(yp.add(i))) };
        if unsafe { vmaxvq_u8(d) } != 0 {
            return false;
        }
        i += 16;
    }
    if i < n {
        let off = n - 16;
        let d = unsafe { veorq_u8(vld1q_u8(xp.add(off)), vld1q_u8(yp.add(off))) };
        if unsafe { vmaxvq_u8(d) } != 0 {
            return false;
        }
    }
    true
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn eq_bytes_avx2(xp: *const u8, yp: *const u8, n: usize) -> bool {
    use std::arch::x86_64::{__m256i, _mm256_loadu_si256, _mm256_testz_si256, _mm256_xor_si256};
    let mut i = 0usize;
    while i + 32 <= n {
        let a = unsafe { _mm256_loadu_si256(xp.add(i).cast::<__m256i>()) };
        let b = unsafe { _mm256_loadu_si256(yp.add(i).cast::<__m256i>()) };
        let diff = _mm256_xor_si256(a, b);
        if _mm256_testz_si256(diff, diff) == 0 {
            return false;
        }
        i += 32;
    }
    if i < n {
        let off = n - 32;
        let a = unsafe { _mm256_loadu_si256(xp.add(off).cast::<__m256i>()) };
        let b = unsafe { _mm256_loadu_si256(yp.add(off).cast::<__m256i>()) };
        let diff = _mm256_xor_si256(a, b);
        if _mm256_testz_si256(diff, diff) == 0 {
            return false;
        }
    }
    true
}

#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn eq_bytes_sse2(xp: *const u8, yp: *const u8, n: usize) -> bool {
    use std::arch::x86_64::{__m128i, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8};
    let mut i = 0usize;
    while i + 16 <= n {
        let a = unsafe { _mm_loadu_si128(xp.add(i).cast::<__m128i>()) };
        let b = unsafe { _mm_loadu_si128(yp.add(i).cast::<__m128i>()) };
        let mask = unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(a, b)) } as u32;
        if mask != 0xFFFF {
            return false;
        }
        i += 16;
    }
    if i < n {
        let off = n - 16;
        let a = unsafe { _mm_loadu_si128(xp.add(off).cast::<__m128i>()) };
        let b = unsafe { _mm_loadu_si128(yp.add(off).cast::<__m128i>()) };
        let mask = unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(a, b)) } as u32;
        if mask != 0xFFFF {
            return false;
        }
    }
    true
}

/// x86_64 equality for `n >= 16` bytes: AVX2 when available and `n >= 32`, else SSE2.
#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn eq_bytes_simd(xp: *const u8, yp: *const u8, n: usize) -> bool {
    if n >= 32 && std::arch::is_x86_feature_detected!("avx2") {
        return unsafe { eq_bytes_avx2(xp, yp, n) };
    }
    unsafe { eq_bytes_sse2(xp, yp, n) }
}

/// Portable 8-byte unaligned XOR fallback for other targets.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[inline]
unsafe fn eq_bytes_simd(xp: *const u8, yp: *const u8, n: usize) -> bool {
    let mut i = 0usize;
    while i + 8 <= n {
        let d = unsafe {
            xp.add(i).cast::<u64>().read_unaligned() ^ yp.add(i).cast::<u64>().read_unaligned()
        };
        if d != 0 {
            return false;
        }
        i += 8;
    }
    if i < n {
        let off = n - 8;
        let d = unsafe {
            xp.add(off).cast::<u64>().read_unaligned() ^ yp.add(off).cast::<u64>().read_unaligned()
        };
        if d != 0 {
            return false;
        }
    }
    true
}

/// Lexicographic byte comparison returning `-1`, `0`, or `1`.
#[inline]
pub(crate) fn compare_bytes(x: &[u8], y: &[u8]) -> i64 {
    let xlen = x.len();
    let ylen = y.len();
    let xp = x.as_ptr();
    let yp = y.as_ptr();
    if std::ptr::eq(xp, yp) && xlen == ylen {
        return 0;
    }
    let n = xlen.min(ylen);
    if n < 16 {
        let ord = unsafe { compare_bytes_short(xp, yp, n) };
        if ord != 0 {
            return ord;
        }
    } else {
        let ord = unsafe { compare_bytes_simd(xp, yp, n) };
        if ord != 0 {
            return ord;
        }
    }
    match xlen.cmp(&ylen) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// Fast lexicographic prefix compare for `n < 16` bytes using unaligned
/// big-endian loads and overlapping tails (zero byte loops).
#[inline]
unsafe fn compare_bytes_short(xp: *const u8, yp: *const u8, n: usize) -> i64 {
    if n >= 8 {
        let a0 = u64::from_be(unsafe { xp.cast::<u64>().read_unaligned() });
        let b0 = u64::from_be(unsafe { yp.cast::<u64>().read_unaligned() });
        if a0 != b0 {
            return if a0 < b0 { -1 } else { 1 };
        }
        if n > 8 {
            let off = n - 8;
            let a1 = u64::from_be(unsafe { xp.add(off).cast::<u64>().read_unaligned() });
            let b1 = u64::from_be(unsafe { yp.add(off).cast::<u64>().read_unaligned() });
            if a1 != b1 {
                return if a1 < b1 { -1 } else { 1 };
            }
        }
        return 0;
    }
    if n >= 4 {
        let a0 = u32::from_be(unsafe { xp.cast::<u32>().read_unaligned() });
        let b0 = u32::from_be(unsafe { yp.cast::<u32>().read_unaligned() });
        if a0 != b0 {
            return if a0 < b0 { -1 } else { 1 };
        }
        if n > 4 {
            let off = n - 4;
            let a1 = u32::from_be(unsafe { xp.add(off).cast::<u32>().read_unaligned() });
            let b1 = u32::from_be(unsafe { yp.add(off).cast::<u32>().read_unaligned() });
            if a1 != b1 {
                return if a1 < b1 { -1 } else { 1 };
            }
        }
        return 0;
    }
    if n >= 2 {
        let a0 = u16::from_be(unsafe { xp.cast::<u16>().read_unaligned() });
        let b0 = u16::from_be(unsafe { yp.cast::<u16>().read_unaligned() });
        if a0 != b0 {
            return if a0 < b0 { -1 } else { 1 };
        }
        if n == 3 {
            let a2 = unsafe { *xp.add(2) };
            let b2 = unsafe { *yp.add(2) };
            if a2 != b2 {
                return if a2 < b2 { -1 } else { 1 };
            }
        }
        return 0;
    }
    if n == 1 {
        let a0 = unsafe { *xp };
        let b0 = unsafe { *yp };
        if a0 != b0 {
            return if a0 < b0 { -1 } else { 1 };
        }
    }
    0
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn compare_diff_16(xp: *const u8, yp: *const u8) -> i64 {
    let a0 = u64::from_be(unsafe { xp.cast::<u64>().read_unaligned() });
    let b0 = u64::from_be(unsafe { yp.cast::<u64>().read_unaligned() });
    if a0 != b0 {
        return if a0 < b0 { -1 } else { 1 };
    }
    let a1 = u64::from_be(unsafe { xp.add(8).cast::<u64>().read_unaligned() });
    let b1 = u64::from_be(unsafe { yp.add(8).cast::<u64>().read_unaligned() });
    if a1 < b1 { -1 } else { 1 }
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn compare_diff_32(xp: *const u8, yp: *const u8) -> i64 {
    for off in [0usize, 8, 16] {
        let a = u64::from_be(unsafe { xp.add(off).cast::<u64>().read_unaligned() });
        let b = u64::from_be(unsafe { yp.add(off).cast::<u64>().read_unaligned() });
        if a != b {
            return if a < b { -1 } else { 1 };
        }
    }
    let a = u64::from_be(unsafe { xp.add(24).cast::<u64>().read_unaligned() });
    let b = u64::from_be(unsafe { yp.add(24).cast::<u64>().read_unaligned() });
    if a < b { -1 } else { 1 }
}

/// AArch64 NEON prefix comparison for `n >= 16` bytes.
#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn compare_bytes_simd(xp: *const u8, yp: *const u8, n: usize) -> i64 {
    use std::arch::aarch64::{vandq_u8, vceqq_u8, vld1q_u8, vminvq_u8};
    let mut i = 0usize;
    while i + 64 <= n {
        let eq0 = unsafe { vceqq_u8(vld1q_u8(xp.add(i)), vld1q_u8(yp.add(i))) };
        let eq1 = unsafe { vceqq_u8(vld1q_u8(xp.add(i + 16)), vld1q_u8(yp.add(i + 16))) };
        let eq2 = unsafe { vceqq_u8(vld1q_u8(xp.add(i + 32)), vld1q_u8(yp.add(i + 32))) };
        let eq3 = unsafe { vceqq_u8(vld1q_u8(xp.add(i + 48)), vld1q_u8(yp.add(i + 48))) };
        let eq01 = unsafe { vandq_u8(eq0, eq1) };
        let eq23 = unsafe { vandq_u8(eq2, eq3) };
        if unsafe { vminvq_u8(vandq_u8(eq01, eq23)) } != 0xFF {
            if unsafe { vminvq_u8(eq01) } != 0xFF {
                return unsafe { compare_diff_32(xp.add(i), yp.add(i)) };
            }
            return unsafe { compare_diff_32(xp.add(i + 32), yp.add(i + 32)) };
        }
        i += 64;
    }
    while i + 16 <= n {
        let eq = unsafe { vceqq_u8(vld1q_u8(xp.add(i)), vld1q_u8(yp.add(i))) };
        if unsafe { vminvq_u8(eq) } != 0xFF {
            return unsafe { compare_diff_16(xp.add(i), yp.add(i)) };
        }
        i += 16;
    }
    if i < n {
        let off = n - 16;
        let eq = unsafe { vceqq_u8(vld1q_u8(xp.add(off)), vld1q_u8(yp.add(off))) };
        if unsafe { vminvq_u8(eq) } != 0xFF {
            return unsafe { compare_diff_16(xp.add(off), yp.add(off)) };
        }
    }
    0
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn compare_bytes_avx2(xp: *const u8, yp: *const u8, n: usize) -> i64 {
    use std::arch::x86_64::{
        __m256i, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8,
    };
    let mut i = 0usize;
    while i + 32 <= n {
        let a = unsafe { _mm256_loadu_si256(xp.add(i).cast::<__m256i>()) };
        let b = unsafe { _mm256_loadu_si256(yp.add(i).cast::<__m256i>()) };
        let mask = _mm256_movemask_epi8(_mm256_cmpeq_epi8(a, b)) as u32;
        if mask != u32::MAX {
            let diff = (!mask).trailing_zeros() as usize;
            let ba = unsafe { *xp.add(i + diff) };
            let bb = unsafe { *yp.add(i + diff) };
            return if ba < bb { -1 } else { 1 };
        }
        i += 32;
    }
    if i < n {
        let off = n - 32;
        let a = unsafe { _mm256_loadu_si256(xp.add(off).cast::<__m256i>()) };
        let b = unsafe { _mm256_loadu_si256(yp.add(off).cast::<__m256i>()) };
        let mask = _mm256_movemask_epi8(_mm256_cmpeq_epi8(a, b)) as u32;
        if mask != u32::MAX {
            let diff = (!mask).trailing_zeros() as usize;
            let ba = unsafe { *xp.add(off + diff) };
            let bb = unsafe { *yp.add(off + diff) };
            return if ba < bb { -1 } else { 1 };
        }
    }
    0
}

#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn compare_bytes_sse2(xp: *const u8, yp: *const u8, n: usize) -> i64 {
    use std::arch::x86_64::{__m128i, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8};
    let mut i = 0usize;
    while i + 16 <= n {
        let a = unsafe { _mm_loadu_si128(xp.add(i).cast::<__m128i>()) };
        let b = unsafe { _mm_loadu_si128(yp.add(i).cast::<__m128i>()) };
        let mask = unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(a, b)) } as u32;
        if mask != 0xFFFF {
            let diff = ((!mask) & 0xFFFF).trailing_zeros() as usize;
            let ba = unsafe { *xp.add(i + diff) };
            let bb = unsafe { *yp.add(i + diff) };
            return if ba < bb { -1 } else { 1 };
        }
        i += 16;
    }
    if i < n {
        let off = n - 16;
        let a = unsafe { _mm_loadu_si128(xp.add(off).cast::<__m128i>()) };
        let b = unsafe { _mm_loadu_si128(yp.add(off).cast::<__m128i>()) };
        let mask = unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(a, b)) } as u32;
        if mask != 0xFFFF {
            let diff = ((!mask) & 0xFFFF).trailing_zeros() as usize;
            let ba = unsafe { *xp.add(off + diff) };
            let bb = unsafe { *yp.add(off + diff) };
            return if ba < bb { -1 } else { 1 };
        }
    }
    0
}

/// x86_64 prefix comparison for `n >= 16` bytes: AVX2 when available and
/// `n >= 32`, otherwise SSE2.
#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn compare_bytes_simd(xp: *const u8, yp: *const u8, n: usize) -> i64 {
    if n >= 32 && std::arch::is_x86_feature_detected!("avx2") {
        return unsafe { compare_bytes_avx2(xp, yp, n) };
    }
    unsafe { compare_bytes_sse2(xp, yp, n) }
}

/// Portable 8-byte unaligned big-endian fallback for other targets.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[inline]
unsafe fn compare_bytes_simd(xp: *const u8, yp: *const u8, n: usize) -> i64 {
    let mut i = 0usize;
    while i + 8 <= n {
        let a = u64::from_be(unsafe { xp.add(i).cast::<u64>().read_unaligned() });
        let b = u64::from_be(unsafe { yp.add(i).cast::<u64>().read_unaligned() });
        if a != b {
            return if a < b { -1 } else { 1 };
        }
        i += 8;
    }
    if i < n {
        let off = n - 8;
        let a = u64::from_be(unsafe { xp.add(off).cast::<u64>().read_unaligned() });
        let b = u64::from_be(unsafe { yp.add(off).cast::<u64>().read_unaligned() });
        if a != b {
            return if a < b { -1 } else { 1 };
        }
    }
    0
}

/// The data pointer of a `Bytes` word: how buffer contents cross to
/// pointer-and-length interfaces (the UTF-8 intrinsics and the canonical
/// ABI glue). The pointer is valid as long as the word lives; words are
/// never freed (see the module docs).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_data(word: i64) -> i64 {
    unsafe { as_bytes(word) }.as_slice().as_ptr() as usize as i64
}

/// A fresh `Bytes` word holding a copy of `len` bytes at `ptr` (the
/// canonical ABI copies its lists and strings; zero-copy needs its own
/// sharing arrangement). The pointer and length come from generated
/// code (a constant's data, a canonical-ABI list), so a negative length
/// or a null pointer with a positive length is a compiler-bug trap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_bytes_from_data(ptr: *const u8, len: i64) -> i64 {
    let Ok(n) = usize::try_from(len) else {
        raise(Error::CorruptValue)
    };
    let slice: &[u8] = if n == 0 {
        &[]
    } else if ptr.is_null() {
        raise(Error::CorruptValue)
    } else {
        unsafe { std::slice::from_raw_parts(ptr, n) }
    };
    box_bytes_copy_slice(slice)
}

// ------------------------------------------------------------ structured concurrency (P12)
//
// The scope word points at a boxed `Arc<crate::task::Scope>` (one
// reference consumed by `cinch_scope_close`); a handle word is an
// `Arc<TaskState>` reference (never freed twice; see the module docs of
// `crate::task`). The task outcome and closure ABI conventions are
// documented in `crate::task`.

/// Open a structured scope: the `withScope` entry (concurrency
/// specification section 2).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_scope_open() -> i64 {
    let scope = std::sync::Arc::new(crate::task::Scope::new());
    Box::into_raw(Box::new(scope)) as usize as i64
}

/// Scope exit: cancel every unjoined child, wait for each cleanup
/// acknowledgment, and release the scope.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_scope_close(scope: i64) -> i64 {
    let owned = unsafe { Box::from_raw(scope as *mut std::sync::Arc<crate::task::Scope>) };
    owned.close();
    drop(owned);
    0
}

/// Spawn the body closure as a task of `scope`; returns the task handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_task_spawn(scope: i64, closure: i64) -> i64 {
    let scope = unsafe { &*(scope as *const std::sync::Arc<crate::task::Scope>) };
    scope.spawn(closure)
}

/// Spawn a body closure whose counted captures are all statically `DeepUnique`
/// (`%1`/`%aff` with zero `%many` heap descendants), bypassing `cinch_mark_mt`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_task_spawn_unique(scope: i64, closure: i64) -> i64 {
    let scope = unsafe { &*(scope as *const std::sync::Arc<crate::task::Scope>) };
    scope.spawn_unique(closure)
}

/// `joinAllOrCancel` over the `n` handles at `handles`: wait for every
/// member, then hand the results over as `crate::task::join_failed` and
/// `crate::task::join_succeeded` describe (a negative return is a
/// failure, with its `Err` block in `out[0]`; the first failure cancels
/// the siblings).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_task_join_all_or_cancel(
    scope: i64,
    handles: i64,
    n: i64,
    out: i64,
) -> i64 {
    // `n` is the handle count the code generator emits for the call.
    if n < 0 {
        raise(Error::CorruptValue);
    }
    let scope = unsafe { &*(scope as *const std::sync::Arc<crate::task::Scope>) };
    unsafe {
        scope.join_all_or_cancel(
            handles as *const i64,
            n as usize,
            out as *mut i64,
        )
    }
}

/// The cancellation observation point (section 4): 1 once cancellation
/// has been requested for the running task, else 0. It is a yield point
/// as well: a task that polls in a loop lets the tasks queued behind it
/// run first, so a request made by one of them is observed at this same
/// point, and one worker thread is enough for the loop to end.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_task_poll_cancel() -> i64 {
    crate::sched::yield_now();
    i64::from(crate::task::current_task_canceled())
}

/// Write a `Bytes` word to the runtime's output sink (stdout), flushed so
/// an observer sees it immediately; returns 0 (the Unit word). A failed
/// write or flush (a closed pipe, a full device) is the operating
/// system's outcome, which no program can rule out: it exits through the
/// panic path as [`Error::OutputFailed`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_io_write(word: i64) -> i64 {
    use std::io::Write;
    let buf = unsafe { as_bytes(word) }.as_slice();
    let mut out = std::io::stdout();
    if out.write_all(buf).is_err() || out.flush().is_err() {
        raise(Error::OutputFailed);
    }
    0
}

/// Read up to `len` bytes from the runtime's input source (stdin): the
/// `Bytes` word, or 0 when the source is at end of input (`ioRead`'s
/// `None`). Generated code passes `len` through [`cinch_nat_to_len`], so
/// a negative one is the compiler-bug trap. The buffer grows with what
/// arrives rather than being sized to `len` up front, so a large request
/// over a short input allocates only what is read. The read blocks its
/// thread until input arrives, so it is a blocking region of
/// [`crate::sched`]: the other tasks keep running meanwhile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_io_read(len: i64) -> i64 {
    use std::io::Read;
    let Ok(want) = u64::try_from(len) else {
        raise(Error::CorruptValue)
    };
    let mut buf = Vec::new();
    // A read error ends the input as end of input did before; the bytes
    // already read stay in `buf`.
    let _ = crate::sched::blocking(|| std::io::stdin().lock().take(want).read_to_end(&mut buf));
    if buf.is_empty() {
        return 0;
    }
    box_bytes(crate::bytes::Bytes::from(buf))
}

/// Sleep `millis` milliseconds as a suspension point: returns early with
/// 0 (the Unit word) once cancellation is requested for the running task
/// (concurrency specification section 4). The sleep is a timed park
/// ([`crate::park::park_timeout`]): a sleeping task holds no thread, the
/// program's thread runs tasks while it sleeps, and a cancellation
/// request ends the sleep at once because it resumes the task's context.
/// A sleep of 0 is a yield.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_io_sleep(millis: i64) -> i64 {
    let clamped_ms = millis.max(0);
    #[cfg(not(target_family = "wasm"))]
    if let Some(_res) = crate::waker::try_call_driver_hook(
        crate::waker::DRIVER_SLOT_SLEEP_NS,
        clamped_ms.saturating_mul(1_000_000),
        0,
        0,
    ) {
        return 0;
    }
    let wait = std::time::Duration::from_millis(clamped_ms as u64);
    if wait.is_zero() {
        crate::sched::yield_now();
        return 0;
    }
    let begun = std::time::Instant::now();
    while !crate::task::current_task_canceled() {
        let left = wait.saturating_sub(begun.elapsed());
        if left.is_zero() {
            break;
        }
        crate::park::park_timeout_for("sleep", left);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_inline_byte_storage_can_skip_the_destructor() {
        let inline = box_bytes_copy_slice(b"payload");
        let external = box_bytes(crate::bytes::Bytes::new(7).unwrap());
        let empty = box_bytes_inline(0, false);
        for (word, direct) in [(inline, true), (external, false), (empty, false)] {
            let p = word as usize as *mut u8;
            unsafe {
                assert_eq!(can_free_directly(p, crate::block::read_header(p)), direct);
                cinch_free(word);
            }
        }
    }

    #[cfg(not(target_os = "unknown"))]
    #[test]
    fn mapped_package_bytes_retain_the_inode_through_replacement() {
        use std::os::fd::AsRawFd;
        use std::sync::atomic::{AtomicU64, Ordering};

        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "cinch-mapped-bytes-{}-{}", std::process::id(), SEQUENCE.fetch_add(1, Ordering::Relaxed),
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("package");
        let replacement = directory.join("replacement");
        std::fs::write(&path, b"first").unwrap();
        let file = std::fs::File::open(&path).unwrap();
        let first = unsafe { cinch_map_package_bytes(i64::from(file.as_raw_fd()), 5) };
        assert!(first > 0);
        assert_eq!(unsafe { box_kind(first) }, crate::block::KIND_BYTES_MAPPED);
        drop(file);

        std::fs::write(&replacement, b"other").unwrap();
        std::fs::rename(&replacement, &path).unwrap();
        let file = std::fs::File::open(&path).unwrap();
        let second = unsafe { cinch_map_package_bytes(i64::from(file.as_raw_fd()), 5) };
        assert!(second > 0);
        drop(file);
        std::fs::remove_dir_all(directory).unwrap();

        unsafe {
            assert_eq!(as_bytes(first).as_slice(), b"first");
            assert_eq!(as_bytes(second).as_slice(), b"other");
            crate::rc::cinch_dup(first);
            crate::rc::cinch_drop(first);
            assert_eq!(as_bytes(first).as_slice(), b"first");
            let text = cinch_package_text(first, 1, 4);
            assert!(text > 0);
            let view = (text as usize as *const i64).read();
            assert_eq!(box_kind(view), crate::block::KIND_BYTES_VIEW);
            assert_eq!(as_bytes(view).data_ptr(), as_bytes(first).data_ptr().add(1));
            crate::rc::cinch_drop(first);
            crate::rc::cinch_drop(second);
            assert_eq!(as_bytes(view).as_slice(), b"irst");
            crate::rc::cinch_drop(text);
            assert!(cinch_map_package_bytes(-1, 5) < 0);
        }
    }

    #[test]
    fn package_text_copies_mutable_bytes_and_rejects_invalid_spans() {
        let source = box_bytes(vec![b'x', b'y', 0xff].into());
        unsafe {
            assert!(cinch_package_text(source, 2, 1) < 0);
            assert!(cinch_package_text(source, -1, 1) < 0);
            assert!(cinch_package_text(source, 2, 2) < 0);
            let text = cinch_package_text(source, 1, 1);
            assert!(text > 0);
            let bytes = (text as usize as *const i64).read();
            as_bytes_mut(source).set(1, i64::from(b'z')).unwrap();
            crate::rc::cinch_drop(source);
            assert_eq!(as_bytes(bytes).as_slice(), b"y");
            crate::rc::cinch_drop(text);
        }
    }

    #[test]
    fn exit_codes_match_the_documented_fault_table() {
        assert_eq!(EXIT_BLACKHOLE, 70);
        assert_eq!(EXIT_PANIC, 71);
        assert_eq!(EXIT_EXHAUSTED, 73);
        // The code generator emits exit(70) for the same fault; if that
        // constant moves, EXIT_BLACKHOLE must move with it.
        let codegen_blackhole_exit = 70;
        assert_eq!(EXIT_BLACKHOLE, codegen_blackhole_exit);
    }

    #[test]
    fn boxing_round_trips_through_the_word_api() {
        unsafe {
            let w = cinch_nat_from_i64(41);
            let sum = cinch_nat_add(w, w);
            assert_eq!(cinch_nat_to_i64(sum), 82);
            assert_eq!(cinch_nat_cmp(w, sum), -1);
            assert_eq!(cinch_nat_cmp(sum, w), 1);
            assert_eq!(cinch_nat_cmp(w, w), 0);

            let i = cinch_int_from_i64(-5);
            let j = cinch_int_mul(i, i);
            assert_eq!(cinch_int_to_i64(j), 25);
            assert_eq!(cinch_int_to_i64(cinch_int_neg(i)), 5);
        }
    }

    #[test]
    fn decimal_entry_points_round_trip() {
        unsafe {
            let text = b"123456789012345678901234567890";
            let w = cinch_nat_from_decimal(text.as_ptr(), text.len());
            assert_eq!(cinch_nat_decimal_len(w), text.len());
            let mut buf = [0u8; 32];
            let n = cinch_nat_to_decimal(w, buf.as_mut_ptr(), buf.len());
            assert_eq!(&buf[..n], text);

            let t2 = b"-42";
            let i = cinch_int_from_decimal(t2.as_ptr(), t2.len());
            assert_eq!(cinch_int_decimal_len(i), 3);
            let n = cinch_int_to_decimal(i, buf.as_mut_ptr(), buf.len());
            assert_eq!(&buf[..n], t2);
        }
    }

    fn nat_dec(s: &str) -> i64 {
        unsafe { cinch_nat_from_decimal(s.as_ptr(), s.len()) }
    }

    fn int_dec(s: &str) -> i64 {
        unsafe { cinch_int_from_decimal(s.as_ptr(), s.len()) }
    }

    fn nat_text(w: i64) -> String {
        let mut buf = [0u8; 64];
        let n = unsafe { cinch_nat_to_decimal(w, buf.as_mut_ptr(), buf.len()) };
        assert_eq!(n, unsafe { cinch_nat_decimal_len(w) });
        String::from_utf8(buf[..n].to_vec()).unwrap()
    }

    fn int_text(w: i64) -> String {
        let mut buf = [0u8; 64];
        let n = unsafe { cinch_int_to_decimal(w, buf.as_mut_ptr(), buf.len()) };
        assert_eq!(n, unsafe { cinch_int_decimal_len(w) });
        String::from_utf8(buf[..n].to_vec()).unwrap()
    }

    #[test]
    fn binary_magnitude_is_signed_by_count_and_zero_extended() {
        unsafe {
            for (s, words) in [
                ("0", &[][..]), ("9", &[9][..]),
                ("18446744073709551615", &[u64::MAX][..]),
                ("340282366920938463463374607431768211463", &[7, 0, 1][..]),
            ] {
                let n = nat_dec(s);
                let negative = int_dec(&format!("-{s}"));
                let len = words.len() as i64;
                assert_eq!(cinch_nat_word_count(n), len);
                assert_eq!(cinch_int_word_count(negative), -len);
                for i in [-1, 0, 1, 2, 3, i64::MAX] {
                    let expected = words.get(i as usize).copied().unwrap_or(0);
                    assert_eq!(cinch_nat_word_at(n, i), expected);
                    assert_eq!(cinch_int_word_at(negative, i), expected);
                }
                crate::rc::cinch_drop(n);
                crate::rc::cinch_drop(negative);
            }
        }
    }
    #[test]
    fn inline_buffers_zero_the_entire_reused_extent() {
        unsafe {
            for len in 0..=65 {
                let old = cinch_bytes_new(len);
                as_bytes(old).data.write_bytes(0xa5, len as usize);
                crate::rc::cinch_drop(old);
                let fresh = cinch_bytes_new(len);
                assert_eq!(as_bytes(fresh).as_slice(), &vec![0; len as usize]);
                crate::rc::cinch_drop(fresh);
            }
        }
    }
    #[test]
    fn boxed_literals_survive_concurrent_last_drops() {
        use std::sync::atomic::AtomicI64;
        static NAT: AtomicI64 = AtomicI64::new(0);
        static INT: AtomicI64 = AtomicI64::new(0);
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| unsafe {
                    for _ in 0..32 {
                        let digits = b"18446744073709551615";
                        let n = cinch_integer_literal(&NAT, digits.as_ptr(), digits.len(), 1);
                        assert_eq!(cinch_nat_to_u128(n), u64::MAX as u128);
                        crate::rc::cinch_drop(n);
                        let digits = b"-9223372036854775809";
                        let i = cinch_integer_literal(&INT, digits.as_ptr(), digits.len(), 0);
                        assert_eq!(cinch_int_to_i128(i), i64::MIN as i128 - 1);
                        crate::rc::cinch_drop(i);
                    }
                });
            }
        });
    }

    #[test]
    fn nat_words_are_canonical_across_the_immediate_edge() {
        unsafe {
            let top = cinch_nat_from_i64(i64::MAX);
            assert!(is_immediate(top), "2^63-1 is the largest immediate");
            assert_eq!(top, nat_dec("9223372036854775807"));
            let one = cinch_nat_from_i64(1);
            // Overflow promotes: 2^63 is a box, and so is 2^64.
            let edge = cinch_nat_add(top, one);
            assert!(!is_immediate(edge));
            assert_eq!(nat_text(edge), "9223372036854775808");
            assert_eq!(cinch_nat_fits_i64(edge), 0);
            let wide = cinch_nat_mul(edge, cinch_nat_from_i64(2));
            assert_eq!(nat_text(wide), "18446744073709551616");
            // Demotion: a box result back in range is the immediate word,
            // equal to the word every other path produces for that value.
            assert_eq!(cinch_nat_sub(edge, one), top);
            assert_eq!(cinch_nat_div(wide, edge), cinch_nat_from_i64(2));
            assert_eq!(cinch_nat_rem(wide, cinch_nat_from_i64(10)), cinch_nat_from_i64(6));
            // Mixed operands compare by value.
            assert_eq!(cinch_nat_cmp(edge, top), 1);
            assert_eq!(cinch_nat_cmp(top, edge), -1);
            assert_eq!(cinch_nat_cmp(edge, nat_dec("9223372036854775808")), 0);
            assert_eq!(nat_text(top), "9223372036854775807");
            assert_eq!(nat_text(cinch_nat_from_i64(0)), "0");
            assert_eq!(nat_dec("0000"), cinch_nat_from_i64(0));
        }
    }

    #[test]
    fn int_words_are_canonical_across_both_immediate_edges() {
        unsafe {
            let max = cinch_int_from_i64(INT_IMMEDIATE_MAX);
            let min = cinch_int_from_i64(INT_IMMEDIATE_MIN);
            assert!(is_immediate(max) && is_immediate(min));
            let one = cinch_int_from_i64(1);
            let above = cinch_int_add(max, one);
            let below = cinch_int_sub(min, one);
            assert!(!is_immediate(above) && !is_immediate(below));
            for immediate in [min, one, max] {
                assert_eq!(cinch_int_cmp(immediate, above), -1);
                assert_eq!(cinch_int_cmp(above, immediate), 1);
                assert_eq!(cinch_int_cmp(immediate, below), 1);
                assert_eq!(cinch_int_cmp(below, immediate), -1);
            }
            assert_eq!(cinch_int_to_i64(above), 1 << 62);
            assert_eq!(cinch_int_to_i64(below), -(1 << 62) - 1);
            assert_eq!(int_text(above), "4611686018427387904");
            assert_eq!(int_text(min), "-4611686018427387904");
            // Negation crosses the asymmetric edge both ways.
            let neg_min = cinch_int_neg(min);
            assert!(!is_immediate(neg_min));
            assert_eq!(cinch_int_cmp(neg_min, above), 0);
            assert_eq!(cinch_int_neg(above), min);
            assert_eq!(cinch_int_neg(max), cinch_int_add(min, one));
            assert_eq!(cinch_int_to_i64(cinch_int_div(min, cinch_int_from_i64(-1))), 1 << 62);
            assert_eq!(cinch_int_sub(above, one), max);
            assert_eq!(cinch_int_add(below, one), min);
            // The i64 edges are boxes and convert back exactly.
            for v in [i64::MIN, i64::MAX, i64::MIN + 1] {
                let w = cinch_int_from_i64(v);
                assert!(!is_immediate(w));
                assert_eq!(cinch_int_to_i64(w), v);
                assert_eq!(int_text(w), v.to_string());
                assert_eq!(cinch_int_cmp(w, int_dec(&v.to_string())), 0);
            }
            assert_eq!(int_dec("-0"), cinch_int_from_i64(0));
            assert_eq!(int_dec("+17"), cinch_int_from_i64(17));
            assert_eq!(cinch_int_rem(cinch_int_from_i64(-7), cinch_int_from_i64(3)), cinch_int_from_i64(-1));
            assert_eq!(cinch_int_cmp(below, min), -1);
            assert_eq!(cinch_int_cmp(min, below), 1);
        }
    }

    #[test]
    fn alloc_zero_fills_and_writes_a_fresh_header() {
        unsafe {
            let p = cinch_alloc(24, i64::from(crate::block::KIND_MEMO));
            assert_ne!(p, 0);
            let slice = std::slice::from_raw_parts(p as *const u8, 24);
            assert!(slice.iter().all(|&b| b == 0));
            let h = crate::block::read_header(p as *const u8);
            assert_eq!(crate::block::rc(h), 1);
            assert_eq!(crate::block::kind(h), crate::block::KIND_MEMO);
            assert_eq!(crate::block::layout(h), 3);
        }
    }

    /// `cinch_free` releases mortal blocks (including a bignum's limbs and a
    /// buffer's data, through the payload drop) and leaves immediates,
    /// immortal statics and interned symbols alone. The `freed` count is
    /// this thread's, so tests freeing beside it do not disturb it.
    #[test]
    fn free_releases_mortal_blocks_and_ignores_immortal_words() {
        let freed = crate::heap::thread_freed;
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            let before = freed();
            // A two-field constructor of tag 2 whose second field is
            // counted (an immediate here).
            let field = crate::block::shape_field(2, 0b10);
            let ctor = cinch_alloc_ctor(16, i64::from(field));
            assert_eq!(crate::block::ctor_tag_of(ctor), 2);
            ctor.cast::<i64>().write(1);
            ctor.cast::<i64>().add(1).write(42);
            cinch_free(ctor as usize as i64);
            let digits = b"123456789012345678901234567890123456789";
            cinch_free(cinch_nat_from_decimal(digits.as_ptr(), digits.len()));
            let buf = cinch_bytes_new(4096);
            cinch_bytes_set(buf, 4095, 7);
            cinch_free(buf);
            assert_eq!(freed() - before, 3);

            cinch_free(0);
            cinch_free(0x2b);
            static STATIC_BLK: [u64; 2] = [crate::block::static_header(crate::block::KIND_CTOR, 1), 0];
            cinch_free(STATIC_BLK.as_ptr().add(1) as usize as i64);
            let sym = crate::sym::intern(b"free-ignores-me").unwrap();
            cinch_free(sym);
            assert_eq!(as_sym(sym).name(), b"free-ignores-me");
            assert_eq!(crate::sym::intern(b"free-ignores-me").unwrap(), sym);
            assert_eq!(freed() - before, 3);

            // The payload drop really releases the box's out-of-block
            // memory: 64 MiB of buffers and bignum limbs churned through
            // `cinch_free` leave live bytes about where they were. Other
            // tests allocate concurrently, hence the slack.
            let live = || crate::heap::stats().2;
            let start = live();
            let huge = cinch_nat_mul(
                cinch_nat_from_decimal(digits.as_ptr(), digits.len()),
                cinch_nat_from_decimal(digits.as_ptr(), digits.len()),
            );
            for _ in 0..1024 {
                cinch_free(cinch_bytes_new(64 << 10));
                cinch_free(cinch_nat_mul(huge, huge));
            }
            assert!(live() < start + (16 << 20), "live {} -> {}", start, live());
        }
    }

    #[test]
    fn error_exit_codes_match_the_fault_paths() {
        // A zero divisor is a compiler-bug trap on the panic path: the
        // dedicated division exit is gone with the faulting division.
        assert_eq!(Error::DivByZero.exit_code(), EXIT_PANIC);
        assert_eq!(Error::NegativeResult.exit_code(), EXIT_PANIC);
    }

    #[test]
    fn compare_bytes_matches_slice_cmp_across_lengths_alignments_and_diffs() {
        fn ref_cmp(a: &[u8], b: &[u8]) -> i64 {
            match a.cmp(b) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }
        }

        // Base buffer large enough to slice at any alignment offset 0..32 with length up to 130.
        let mut buf_a = vec![0u8; 200];
        let mut buf_b = vec![0u8; 200];
        for (i, b) in buf_a.iter_mut().enumerate() {
            *b = ((i * 73 + 19) & 0xFF) as u8;
        }

        // 1. Exhaustive prefix lengths 0..=130 and first-differing-byte offsets 0..len,
        //    plus unsigned high-bit edge cases (0x7F vs 0x80, 0x00 vs 0xFF).
        for len in 0..=130usize {
            let off_a = len % 17;
            let off_b = (len * 5 + 3) % 17;
            buf_b[off_b..off_b + len].copy_from_slice(&buf_a[off_a..off_a + len]);
            let sa = &buf_a[off_a..off_a + len];
            let sb = &buf_b[off_b..off_b + len];
            // Equal content at distinct addresses and same address.
            assert_eq!(compare_bytes(sa, sb), 0, "eq len={len}");
            assert_eq!(compare_bytes(sa, sa), 0, "same ptr len={len}");
            // Prefix ties (different lengths, same pointer and different pointers).
            if len > 0 {
                assert_eq!(compare_bytes(&sa[..len - 1], sa), -1, "same ptr prefix len={len}");
                assert_eq!(compare_bytes(sa, &sa[..len - 1]), 1, "same ptr prefix rev len={len}");
                assert_eq!(compare_bytes(&sa[..len - 1], sb), -1, "diff ptr prefix len={len}");
                assert_eq!(compare_bytes(sa, &sb[..len - 1]), 1, "diff ptr prefix rev len={len}");
            }
            // Every first-differing-byte offset in 0..len.
            for diff in 0..len {
                let orig = buf_b[off_b + diff];
                // Make b > a (handling 0xFF wrap by testing both directions via high-bit values).
                for &(va, vb) in &[(0x00u8, 0x01u8), (0x7Fu8, 0x80u8), (0x00u8, 0xFFu8), (0xFEu8, 0xFFu8)] {
                    let saved_a = buf_a[off_a + diff];
                    buf_a[off_a + diff] = va;
                    buf_b[off_b + diff] = vb;
                    let a_sl = &buf_a[off_a..off_a + len];
                    let b_sl = &buf_b[off_b..off_b + len];
                    assert_eq!(
                        compare_bytes(a_sl, b_sl),
                        ref_cmp(a_sl, b_sl),
                        "len={len} diff={diff} va={va:#x} vb={vb:#x}"
                    );
                    assert_eq!(
                        compare_bytes(b_sl, a_sl),
                        ref_cmp(b_sl, a_sl),
                        "rev len={len} diff={diff} va={va:#x} vb={vb:#x}"
                    );
                    buf_a[off_a + diff] = saved_a;
                }
                buf_b[off_b + diff] = orig;
            }
        }

        // 2. Every alignment pair (0..16) x (0..16) across key lengths crossing 8/16/32/64 boundaries.
        for &len in &[0usize, 1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 128, 130] {
            for off_a in 0..16usize {
                for off_b in 0..16usize {
                    buf_b[off_b..off_b + len].copy_from_slice(&buf_a[off_a..off_a + len]);
                    let sa = &buf_a[off_a..off_a + len];
                    let sb = &buf_b[off_b..off_b + len];
                    assert_eq!(compare_bytes(sa, sb), 0);
                    if len > 0 {
                        let last = off_b + len - 1;
                        let saved = buf_b[last];
                        buf_b[last] = saved.wrapping_add(1);
                        let sb2 = &buf_b[off_b..off_b + len];
                        assert_eq!(compare_bytes(sa, sb2), ref_cmp(sa, sb2));
                        buf_b[last] = saved;
                    }
                }
            }
        }

        // 3. End-to-end through extern "C" cinch_bytes_compare.
        for &len in &[0usize, 1, 3, 7, 8, 15, 16, 31, 32, 64, 65, 129, 256] {
            let mut v1: Vec<u8> = (0..len).map(|i| ((i * 17 + 5) & 0xFF) as u8).collect();
            let mut v2 = v1.clone();
            unsafe {
                let w1 = cinch_bytes_from_data(v1.as_ptr(), v1.len() as i64);
                let w2 = cinch_bytes_from_data(v2.as_ptr(), v2.len() as i64);
                assert_eq!(cinch_bytes_compare(w1, w1), 0);
                assert_eq!(cinch_bytes_compare(w1, w2), 0);
                cinch_free(w1);
                cinch_free(w2);
                if len > 0 {
                    v1[len - 1] = 0x7F;
                    v2[len - 1] = 0x80;
                    let w1 = cinch_bytes_from_data(v1.as_ptr(), v1.len() as i64);
                    let w2 = cinch_bytes_from_data(v2.as_ptr(), v2.len() as i64);
                    assert_eq!(cinch_bytes_compare(w1, w2), -1);
                    assert_eq!(cinch_bytes_compare(w2, w1), 1);
                    cinch_free(w1);
                    cinch_free(w2);
                }
            }
        }
    }

    #[test]
    fn eq_bytes_matches_slice_eq_across_lengths_alignments_and_diffs() {
        let mut buf_a = vec![0u8; 220];
        let mut buf_b = vec![0u8; 220];
        for (i, b) in buf_a.iter_mut().enumerate() {
            *b = ((i * 73 + 19) & 0xFF) as u8;
        }

        // 1. Lengths 0..=160, length mismatches, pointer aliasing, and every differing offset.
        for len in 0..=160usize {
            let off_a = len % 17;
            let off_b = (len * 5 + 3) % 17;
            buf_b[off_b..off_b + len].copy_from_slice(&buf_a[off_a..off_a + len]);
            let sa = &buf_a[off_a..off_a + len];
            let sb = &buf_b[off_b..off_b + len];
            assert!(eq_bytes(sa, sb), "eq len={len}");
            assert!(eq_bytes(sa, sa), "same ptr len={len}");
            if len > 0 {
                assert!(!eq_bytes(&sa[..len - 1], sa), "len mismatch same ptr len={len}");
                assert!(!eq_bytes(sa, &sb[..len - 1]), "len mismatch diff ptr len={len}");
            }
            for diff in 0..len {
                let saved = buf_b[off_b + diff];
                buf_b[off_b + diff] = saved ^ 0x01;
                let sb_diff = &buf_b[off_b..off_b + len];
                assert!(!eq_bytes(sa, sb_diff), "diff len={len} diff={diff}");
                assert!(!eq_bytes(sb_diff, sa), "rev diff len={len} diff={diff}");
                buf_b[off_b + diff] = saved;
            }
        }

        // 2. Every alignment pair across 16/32/64 boundaries.
        for &len in &[0usize, 1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 128, 160] {
            for off_a in 0..16usize {
                for off_b in 0..16usize {
                    buf_b[off_b..off_b + len].copy_from_slice(&buf_a[off_a..off_a + len]);
                    let sa = &buf_a[off_a..off_a + len];
                    let sb = &buf_b[off_b..off_b + len];
                    assert!(eq_bytes(sa, sb));
                }
            }
        }

        // 3. End-to-end through extern "C" cinch_bytes_eq (equal, unequal content, unequal len, static, empty).
        for &len in &[0usize, 1, 3, 7, 8, 15, 16, 31, 32, 64, 65, 129, 256] {
            let v1: Vec<u8> = (0..len).map(|i| ((i * 17 + 5) & 0xFF) as u8).collect();
            let mut v2 = v1.clone();
            unsafe {
                let w1 = cinch_bytes_from_data(v1.as_ptr(), v1.len() as i64);
                let w2 = cinch_bytes_from_data(v2.as_ptr(), v2.len() as i64);
                assert_eq!(cinch_bytes_eq(w1, w1), 1);
                assert_eq!(cinch_bytes_eq(w1, w2), 1);
                let shorter = cinch_bytes_from_data(v1.as_ptr(), len.saturating_sub(1) as i64);
                assert_eq!(cinch_bytes_eq(w1, shorter), i64::from(len == 0));
                cinch_free(shorter);
                cinch_free(w1);
                cinch_free(w2);
                if len > 0 {
                    v2[len - 1] ^= 0x80;
                    let w1 = cinch_bytes_from_data(v1.as_ptr(), v1.len() as i64);
                    let w2 = cinch_bytes_from_data(v2.as_ptr(), v2.len() as i64);
                    assert_eq!(cinch_bytes_eq(w1, w2), 0);
                    assert_eq!(cinch_bytes_eq(w2, w1), 0);
                    cinch_free(w1);
                    cinch_free(w2);
                }
            }
        }
    }
}
