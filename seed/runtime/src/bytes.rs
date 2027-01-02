//! Byte buffers backing the language-level `Bytes` type.
//!
//! A buffer is a fixed-length byte region behind an `i64` word: the
//! runtime block is a `KIND_BYTES` header block whose payload is this
//! (`seed/runtime/src/abi.rs`), a stable `#[repr(C)]` pair of length and data
//! pointer, so a read-only data-section buffer (a string literal's
//! constant backing) is the same block shape generated code can emit
//! directly. The region is owned (heap buffers are allocated here and
//! released only when `cinch_free` frees their block, [`Bytes::release`])
//! or read-only data (a static constant or a private file mapping).
//! Mutation attempts against either read-only kind fault. Indexing is bounds-checked; out-of-range indices,
//! negative lengths, and byte values outside `0..=255` are
//! [`Error::OutOfBounds`], never undefined behaviour. For generated
//! code every one of these checks is a compiler-bug trap: a `Bytes`
//! index carries evidence that it is below the length, a copy range
//! evidence that it ends inside both buffers, a byte value is an
//! `InRange 0 255 Nat`, and a read-only buffer is only ever a `String`'s
//! backing, which no conversion hands out. A buffer's length is fixed
//! when it is made: `len` is private and only [`Bytes::release`] clears
//! it, as the block is freed, which is what lets the compiler keep
//! facts over `bytes-len b` across writes to `b`.

use crate::error::{Error, Result};
use std::fmt;

// These are the actual shared ABI types, not layout replicas. Both runtime
// access and compiler observations use block_kinds.rs's single definitions.
pub use crate::block::BytesPayload as Bytes;
pub(crate) use crate::block::BytesViewPayload as ByteView;

impl ByteView {
    /// Construct a span into a stable buffer with a counted owner.
    ///
    /// # Safety
    ///
    /// `span` is immutable and remains valid while `owner` is live.
    pub(crate) unsafe fn new(span: &[u8], owner: i64) -> Self {
        unsafe { crate::rc::cinch_dup(owner) };
        Self {
            bytes: Bytes { len: span.len() as i64, data: span.as_ptr().cast_mut() },
            owner,
        }
    }
}

impl Bytes {
    /// A zeroed buffer of `len` bytes; `len` must be non-negative.
    pub fn new(len: i64) -> Result<Bytes> {
        if len < 0 {
            return Err(Error::OutOfBounds);
        }
        let len = usize::try_from(len).map_err(|_| Error::OutOfBounds)?;
        Ok(Bytes::from(vec![0u8; len]))
    }

    /// The buffer length in bytes (always representable in an `i64`).
    pub fn len(&self) -> i64 {
        self.len
    }

    /// Whether the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The byte at `index` (0..=255).
    pub fn get(&self, index: i64) -> Result<i64> {
        let i = usize::try_from(index).map_err(|_| Error::OutOfBounds)?;
        if i >= self.len as usize {
            return Err(Error::OutOfBounds);
        }
        Ok(i64::from(unsafe { *self.data.add(i) }))
    }

    /// Write `value` (0..=255) at `index`.
    ///
    /// The caller (`abi::as_bytes_mut`) hands out a mutable borrow only
    /// for heap buffers. Read-only buffers fault before reaching here.
    pub fn set(&mut self, index: i64, value: i64) -> Result<()> {
        let i = usize::try_from(index).map_err(|_| Error::OutOfBounds)?;
        let v = u8::try_from(value).map_err(|_| Error::OutOfBounds)?;
        if i >= self.len as usize {
            return Err(Error::OutOfBounds);
        }
        unsafe { *self.data.add(i) = v };
        Ok(())
    }

    /// Adopt a read-only mapping for a `KIND_BYTES_MAPPED` block.
    ///
    /// # Safety
    ///
    /// The mapping starts at `data` and spans `len` bytes. Its file stays
    /// immutable while the mapping is owned, with replacements published
    /// by renaming a new file.
    #[cfg(not(target_os = "unknown"))]
    pub(crate) unsafe fn from_mapping(data: i64, len: i64) -> Self {
        Bytes { len, data: data as usize as *mut u8 }
    }

    /// Release the mapping after the last reference to the block is gone.
    ///
    /// # Safety
    ///
    /// This block owns the mapping and its payload is never read again.
    pub(crate) unsafe fn unmap(&mut self) {
        let (result, _) = crate::sys::munmap(self.data as usize as i64, self.len as usize);
        if result != 0 {
            crate::abi::panic_exit(b"compiler bug: cannot release mapped bytes");
        }
        self.len = 0;
    }

    /// Borrow the contents.
    pub fn as_slice(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.data, self.len as usize) }
    }

    /// The data pointer, for the overlap-safe range copy, which must not
    /// hold a `&` and a `&mut` to one buffer at once.
    pub(crate) fn data_ptr(&self) -> *mut u8 {
        self.data
    }

    /// Construct a `Bytes` header pointing at an inline or external buffer.
    ///
    /// # Safety
    ///
    /// `data` must be valid for `len` bytes for the lifetime of the `Bytes`
    /// block (or dangling when `len == 0`).
    #[inline(always)]
    pub(crate) const unsafe fn from_raw_parts(len: i64, data: *mut u8) -> Self {
        Bytes { len, data }
    }

    /// Inline buffers keep their bytes immediately after this descriptor.
    #[inline(always)]
    pub(crate) fn is_inline(&self) -> bool {
        std::ptr::eq(self.data, std::ptr::from_ref(self).wrapping_add(1).cast::<u8>())
    }

    /// Free an owned region (a heap buffer's data, never a read-only
    /// constant one or an inline single-allocation `KIND_BYTES` buffer).
    ///
    /// # Safety
    ///
    /// `self` owns its region (its block kind is `KIND_BYTES`) and is not
    /// used again.
    pub(crate) unsafe fn release(&mut self) {
        if self.len > 0 && !self.is_inline() {
            let p = self as *mut Bytes as *const u8;
            let base_addr = crate::sys::untag_addr(p as usize);
            let inline_lo = base_addr + std::mem::size_of::<Bytes>();
            let data_addr = crate::sys::untag_addr(self.data as usize);
            let aligned_inline = if let Some((payload_bytes, _)) =
                unsafe { crate::block::payload_bytes(p, crate::block::read_header(p)) }
            {
                let inline_hi = base_addr + payload_bytes;
                data_addr >= inline_lo && data_addr < inline_hi
            } else {
                data_addr == inline_lo
            };
            if !aligned_inline {
                let region = std::ptr::slice_from_raw_parts_mut(self.data, self.len as usize);
                drop(unsafe { Box::from_raw(region) });
            }
        }
        self.len = 0;
    }
}

/// Copy `n` bytes from the `src` region (`src_len` long) at `si` into the
/// `dst` region (`dst_len` long) at `di`, as `memmove`: the two regions
/// may be the same buffer and may overlap. A negative index or count, or
/// a range past either end, is [`Error::OutOfBounds`] and copies nothing.
///
/// # Safety
///
/// `dst` must be valid for `dst_len` writable bytes and `src` for
/// `src_len` readable bytes.
pub(crate) unsafe fn copy_range(
    dst: *mut u8,
    dst_len: i64,
    di: i64,
    src: *const u8,
    src_len: i64,
    si: i64,
    n: i64,
) -> Result<()> {
    if di < 0 || si < 0 || n < 0 {
        return Err(Error::OutOfBounds);
    }
    let fits = |at: i64, len: i64| at.checked_add(n).is_some_and(|end| end <= len);
    if !fits(di, dst_len) || !fits(si, src_len) {
        return Err(Error::OutOfBounds);
    }
    if n > 0 {
        unsafe { std::ptr::copy(src.add(si as usize), dst.add(di as usize), n as usize) };
    }
    Ok(())
}

impl From<Vec<u8>> for Bytes {
    /// Take ownership of the vector's region until [`Bytes::release`].
    /// The vector is shrunk to its length so
    /// `len` and the region agree exactly.
    fn from(mut buf: Vec<u8>) -> Bytes {
        buf.shrink_to_fit();
        let len = buf.len() as i64;
        let data = if buf.is_empty() {
            std::ptr::NonNull::<u8>::dangling().as_ptr()
        } else {
            Box::into_raw(buf.into_boxed_slice()) as *mut u8
        };
        Bytes { len, data }
    }
}

impl PartialEq for Bytes {
    /// Byte semantics: equal contents, whatever the backing.
    fn eq(&self, other: &Bytes) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for Bytes {}

impl fmt::Debug for Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Bytes").field(&self.as_slice()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_new_zeroes_and_lengths() {
        let b = Bytes::new(4).unwrap();
        assert_eq!(b.len(), 4);
        assert!(!b.is_empty());
        assert_eq!(b.as_slice(), &[0, 0, 0, 0]);
        let empty = Bytes::new(0).unwrap();
        assert_eq!(empty.len(), 0);
        assert!(empty.is_empty());
    }

    #[test]
    fn bytes_rejects_negative_length() {
        assert_eq!(Bytes::new(-1), Err(Error::OutOfBounds));
        assert_eq!(Bytes::new(i64::MIN), Err(Error::OutOfBounds));
    }

    #[test]
    fn bytes_get_and_set_round_trip() {
        let mut b = Bytes::new(3).unwrap();
        assert_eq!(b.set(1, 255), Ok(()));
        assert_eq!(b.get(1), Ok(255));
        assert_eq!(b.get(0), Ok(0));
        assert_eq!(b.as_slice(), &[0, 255, 0]);
    }

    #[test]
    fn bytes_bounds_and_value_checks() {
        let mut b = Bytes::new(2).unwrap();
        assert_eq!(b.get(-1), Err(Error::OutOfBounds));
        assert_eq!(b.get(2), Err(Error::OutOfBounds));
        assert_eq!(b.set(2, 1), Err(Error::OutOfBounds));
        assert_eq!(b.set(0, -1), Err(Error::OutOfBounds));
        assert_eq!(b.set(0, 256), Err(Error::OutOfBounds));
    }

    #[test]
    fn copy_range_moves_overlapping_and_checks_bounds() {
        let b = Bytes::from(vec![1, 2, 3, 4, 5]);
        let p = b.data_ptr();
        // Overlapping, forward: memmove semantics, not a byte-at-a-time smear.
        assert_eq!(unsafe { copy_range(p, 5, 1, p, 5, 0, 4) }, Ok(()));
        assert_eq!(b.as_slice(), &[1, 1, 2, 3, 4]);
        assert_eq!(unsafe { copy_range(p, 5, 0, p, 5, 1, 4) }, Ok(()));
        assert_eq!(b.as_slice(), &[1, 2, 3, 4, 4]);
        // Every out-of-range shape faults and leaves the buffer alone.
        for (di, si, n) in [(4, 0, 2), (0, 4, 2), (-1, 0, 1), (0, -1, 1), (0, 0, -1), (i64::MAX, 0, 1)] {
            assert_eq!(unsafe { copy_range(p, 5, di, p, 5, si, n) }, Err(Error::OutOfBounds));
        }
        assert_eq!(b.as_slice(), &[1, 2, 3, 4, 4]);
        assert_eq!(unsafe { copy_range(p, 5, 5, p, 5, 5, 0) }, Ok(()));
    }

    #[test]
    fn bytes_grow_shift_and_aligned_dma_release_cleanly() {
        unsafe {
            let b = crate::abi::cinch_bytes_new(4);
            for i in 0..4 {
                let _ = crate::abi::cinch_bytes_set(b, i, 10 + i);
            }
            // Grow with front shift = 4 (prepend headroom).
            let shifted = crate::abi::cinch_bytes_grow(b, 12, 4);
            assert_eq!(crate::abi::cinch_bytes_len(shifted), 12);
            for i in 0..4 {
                assert_eq!(crate::abi::cinch_bytes_get(shifted, 4 + i), 10 + i);
            }
            crate::rc::cinch_drop(shifted);

            // Aligned 64-byte DMA Bytes allocates & releases inline without Box::from_raw crash.
            let dma = crate::abi::cinch_bytes_new_aligned(33, 64);
            let bp = &*(dma as usize as *const Bytes);
            assert_eq!(bp.len(), 33);
            assert_eq!(crate::sys::untag_addr(bp.data_ptr() as usize) % 64, 0);
            crate::rc::cinch_drop(dma);
        }
    }
}
