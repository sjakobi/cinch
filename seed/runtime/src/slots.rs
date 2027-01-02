//! Mutable slot storage for `Data.Mutable.*` (`cinch.runtime.slots*`).
//!
//! A slot array is an ordinary `KIND_ARRAY` block with a word element
//! format (0 raw, 1 counted object, 2 counted-or-tagged), so every walk the
//! runtime already has (drop, free, mark-on-spawn, leak accounting) reads
//! it with the map `KIND_ARRAY` always had. What differs is who may write
//! it: the library modules that foreign-import these entries own the block
//! outright and never hand out an `Array` alias of it, so a write in place
//! is unobservable to anything but the container that made it.
//!
//! The one new state is the *hole*: a counted slot holding word 0. Every
//! count path already skips word 0 (`rc::is_block_word`), so a hole costs
//! nothing to drop, free or scan, and a block of holes is what
//! [`cinch_slots_new`] allocates. A hole is never a value: the containers
//! track which slots are written (a length, a ring range, control bytes),
//! and the inline read and take paths the compiler emits trap on a counted
//! hole as defence in depth, because reading one would hand out a null
//! block word.
//!
//! The inline paths (length, read, write, take) are emitted by the
//! compiler (`seed/src/slots.rs`) and only fall back here to report a
//! violated invariant. The bulk entries below move references between
//! slots without touching a count: a moved word is owned by exactly one
//! slot before and after, so the move itself is the whole ownership
//! transfer.
use crate::{abi, arrays, block, rc};

fn corrupt() -> ! {
    abi::panic_exit(b"compiler bug: corrupt mutable slot array")
}

/// The payload pointer of a word-format slot array, or a trap.
unsafe fn words(a: i64) -> (*mut i64, i64, i64) {
    if a == 0 || a & 7 != 0 {
        corrupt();
    }
    let p = a as usize as *mut u8;
    if block::kind(unsafe { block::read_header(p) }) != block::KIND_ARRAY {
        corrupt();
    }
    let p = p.cast::<i64>();
    let format = arrays::unpack_format(unsafe { p.read() });
    if !(0..=2).contains(&format) {
        corrupt();
    }
    let len = unsafe { p.add(1).read() };
    (unsafe { p.add(2) }, len, format)
}

fn in_range(start: i64, n: i64, len: i64) -> bool {
    start >= 0 && n >= 0 && start.checked_add(n).is_some_and(|end| end <= len)
}

/// `n` holes of the element format `f` (the element class's scan code).
/// The allocation is zero-filled, which is what makes every slot a hole.
///
/// # Safety
///
/// `f` is a word format (0, 1 or 2).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_new(n: i64, f: i64) -> i64 {
    if !(0..=2).contains(&f) {
        corrupt();
    }
    unsafe { arrays::array(n, f) }
}

/// Inline write barrier for counted (`Obj`/`TObj`) `slotsWrite`: gated by
/// generated code behind one predicted-zero load of `@CINCH_SCOPED_HEAPS_ACTIVE`.
///
/// Consumes `val` (the value being stored into `arr`) and returns the owned word
/// to store: unchanged when `depth(val) <= horizon(arr)`, or promoted into
/// `horizon(arr)`'s allocator (dropping the consumed `val` if mortal) otherwise.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_write_barrier(arr: i64, val: i64) -> i64 {
    if val == 0 || (val & 1) == 1 || !crate::allocator::has_active_scoped_heaps() {
        return val;
    }
    let f = unsafe { arrays::format(arr) };
    if !arrays::counted(f) {
        return val;
    }
    unsafe { crate::allocator::promote_for_array_store(arr, val, f) }
}

/// Move `n` words from `src[si..]` to `dst[di..]`, with `memmove`
/// semantics when the two are the same block. Each reference ends up owned
/// by exactly one slot:
///
/// 1. a counted word in the destination range is dropped first, unless the
///    same slot is also a source slot (its word is about to be carried away,
///    not overwritten);
/// 2. the words are copied (enforcing `dst`'s horizon barrier when moving from
///    a deeper-horizon array into a shallower-horizon array);
/// 3. every source slot that is not also a destination slot becomes a hole.
///
/// So a move never duplicates or loses a reference, whatever the overlap.
/// Out-of-range arguments are a library bug and trap.
///
/// # Safety
///
/// `dst` and `src` are word-format slot arrays of the same element format.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_move(dst: i64, di: i64, src: i64, si: i64, n: i64) -> i64 {
    let (dp, dlen, df) = unsafe { words(dst) };
    let (sp, slen, sf) = unsafe { words(src) };
    if df != sf || !in_range(di, n, dlen) || !in_range(si, n, slen) {
        corrupt();
    }
    if n == 0 {
        return 0;
    }
    let same = dst == src;
    let overlaps_src = |slot: i64| same && slot >= si && slot < si + n;
    let overlaps_dst = |slot: i64| same && slot >= di && slot < di + n;
    if arrays::counted(df) {
        for k in di..di + n {
            if !overlaps_src(k) {
                unsafe { rc::cinch_drop(dp.add(k as usize).read()) };
            }
        }
    }
    let need_barrier = !same
        && arrays::counted(df)
        && crate::allocator::has_active_scoped_heaps()
        && unsafe { arrays::array_horizon(dst) < arrays::array_horizon(src) };
    if need_barrier {
        for k in 0..n {
            let w = unsafe { sp.add((si + k) as usize).read() };
            unsafe { sp.add((si + k) as usize).write(0) };
            let promoted = unsafe { crate::allocator::promote_for_array_store(dst, w, df) };
            unsafe { dp.add((di + k) as usize).write(promoted) };
        }
    } else {
        unsafe { std::ptr::copy(sp.add(si as usize), dp.add(di as usize), n as usize) };
        for k in si..si + n {
            if !overlaps_dst(k) {
                unsafe { sp.add(k as usize).write(0) };
            }
        }
    }
    0
}

/// Drop the words in `a[i..i + n]` and leave holes behind: the bulk form of
/// a take whose results are discarded (`clear`, `truncate`).
///
/// # Safety
///
/// `a` is a word-format slot array.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_clear(a: i64, i: i64, n: i64) -> i64 {
    let (p, len, f) = unsafe { words(a) };
    if !in_range(i, n, len) {
        corrupt();
    }
    for k in i..i + n {
        let slot = unsafe { p.add(k as usize) };
        let w = unsafe { slot.read() };
        unsafe { slot.write(0) };
        if arrays::counted(f) {
            unsafe { rc::cinch_drop(w) };
        }
    }
    0
}

/// Copy `n` words from `src[si..]` to `dst[di..]` without consuming `src`,
/// with `memmove` semantics when `dst == src`. Counted source references are
/// duplicated before overwritten destination references are dropped, so
/// overlapping and aliased copies are always sound.
///
/// # Safety
///
/// `dst` and `src` are word-format slot arrays of the same element format.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_copy(dst: i64, di: i64, src: i64, si: i64, n: i64) -> i64 {
    let (dp, dlen, df) = unsafe { words(dst) };
    let (sp, slen, sf) = unsafe { words(src) };
    if df != sf || !in_range(di, n, dlen) || !in_range(si, n, slen) {
        corrupt();
    }
    if n == 0 {
        return 0;
    }
    let need_barrier = dst != src
        && arrays::counted(df)
        && crate::allocator::has_active_scoped_heaps()
        && unsafe { arrays::array_horizon(dst) < arrays::array_horizon(src) };
    if need_barrier {
        for k in 0..n {
            let w = unsafe { sp.add((si + k) as usize).read() };
            unsafe { rc::cinch_dup(w) };
            let promoted = unsafe { crate::allocator::promote_for_array_store(dst, w, df) };
            let old = unsafe { dp.add((di + k) as usize).read() };
            unsafe { dp.add((di + k) as usize).write(promoted) };
            unsafe { rc::cinch_drop(old) };
        }
        return 0;
    }
    if arrays::counted(df) {
        for k in si..si + n {
            unsafe { rc::cinch_dup(sp.add(k as usize).read()) };
        }
        for k in di..di + n {
            unsafe { rc::cinch_drop(dp.add(k as usize).read()) };
        }
    }
    unsafe { std::ptr::copy(sp.add(si as usize), dp.add(di as usize), n as usize) };
    0
}

/// Core grow implementation shared by [`cinch_slots_grow`] and [`cinch_slots_try_grow`].
/// Preserves `old_slots`'s birth allocator `owner`, element format, and `horizon`,
/// attempting $O(1)$ in-place tip/TLSF resize when uniquely owned (`RC_FRESH`).
unsafe fn slots_grow_impl(old_slots: i64, new_cap: usize, fallible: bool) -> i64 {
    let (sp, old_cap_i64, f) = unsafe { words(old_slots) };
    let old_cap = old_cap_i64 as usize;
    let Ok(new_cap_i64) = i64::try_from(new_cap) else {
        if fallible {
            return 0;
        }
        crate::heap::request_too_large(usize::MAX);
    };
    let horizon = unsafe { arrays::array_horizon(old_slots) };
    let exclusive = block::rc(unsafe { block::read_header(old_slots as usize as *const u8) })
        == block::RC_FRESH;

    if exclusive {
        if new_cap == old_cap {
            return old_slots;
        }
        if new_cap > old_cap {
            // Try O(1) in-place tip resize on Bump / Fixed / TLSF / FromSlab / FromRaw!
            if unsafe { crate::allocator::try_resize_array_in_place(old_slots, new_cap) } {
                let base = old_slots as usize as *mut i64;
                unsafe {
                    base.add(1).write(new_cap_i64);
                    for k in old_cap..new_cap {
                        sp.add(k).write(0);
                    }
                }
                return old_slots;
            }
        }
    }

    // Allocate replacement in `old_slots`'s birth allocator with the exact same `horizon`.
    let birth_owner = unsafe { crate::allocator::owner_of_block(old_slots as usize as *const u8) };
    let out = unsafe { arrays::array_alloc_in(Some(birth_owner), new_cap_i64, f, horizon, true, fallible) };
    if out == 0 {
        // Fallible OOM: leave `old_slots` untouched and unconsumed.
        return 0;
    }
    let (dp, _, _) = unsafe { words(out) };
    let copy_n = old_cap.min(new_cap);
    if exclusive {
        if copy_n > 0 {
            unsafe { std::ptr::copy_nonoverlapping(sp, dp, copy_n) };
            for k in 0..copy_n {
                unsafe { sp.add(k).write(0) };
            }
        }
        unsafe { rc::cinch_drop(old_slots) };
    } else {
        if copy_n > 0 {
            unsafe { std::ptr::copy_nonoverlapping(sp, dp, copy_n) };
            if arrays::counted(f) {
                for k in 0..copy_n {
                    unsafe { rc::cinch_dup(dp.add(k).read()) };
                }
            }
        }
        unsafe { rc::cinch_drop(old_slots) };
    }
    out
}

/// Grow (or resize) `old_slots` to `new_cap` slots, consuming `old_slots`,
/// inheriting its birth allocator `owner` and `horizon`, and extending in place
/// at the tip of `Bump`/`Fixed`/`TLSF`/`Slab`/`Raw` when uniquely owned.
///
/// # Safety
///
/// `old_slots` is an owned word-format slot array.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_grow(old_slots: i64, new_cap: usize) -> i64 {
    unsafe { slots_grow_impl(old_slots, new_cap, false) }
}

/// Fallible [`cinch_slots_grow`] for `vec/try-reserve` / `vec/try-push`.
/// Returns `0` on OOM (leaving `old_slots` unconsumed and intact), or the new
/// slot array word (having consumed `old_slots`) on success.
///
/// # Safety
///
/// `old_slots` is an owned word-format slot array.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_try_grow(old_slots: i64, new_cap: usize) -> i64 {
    unsafe { slots_grow_impl(old_slots, new_cap, true) }
}

/// Allocate a fresh zeroed slot array of `new_cap` holes inheriting `old_slots`'s
/// element format, birth allocator `owner`, and `horizon` without consuming
/// `old_slots` (for `HashTable` / `IndexMap` table rehashing).
///
/// # Safety
///
/// `old_slots` is a live word-format slot array.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_new_like(old_slots: i64, new_cap: usize) -> i64 {
    let (_, _, f) = unsafe { words(old_slots) };
    let Ok(new_cap_i64) = i64::try_from(new_cap) else {
        crate::heap::request_too_large(usize::MAX);
    };
    let horizon = unsafe { arrays::array_horizon(old_slots) };
    let birth_owner = unsafe { crate::allocator::owner_of_block(old_slots as usize as *const u8) };
    unsafe { arrays::array_alloc_in(Some(birth_owner), new_cap_i64, f, horizon, true, false) }
}

/// Ensure a slot array holds a uniquely owned (`RC_FRESH`) backing block of at
/// least `max(len, min_cap)` slots with the active slice `[offset..offset+len)`
/// relocated to `[0..len)`.
///
/// **Ownership:** Consumes the caller's reference to `store` and returns an
/// owned reference to the unique result block.
///
/// - When `store` is already uniquely owned (`RC_FRESH`) and `cap >= new_cap`:
///   returns `store` in place (compacting `[offset..offset+len)` to `[0..len)`
///   without touching element refcounts if `offset > 0`).
/// - When `store` is uniquely owned (`RC_FRESH`) and `cap < new_cap`: grows in
///   place via tip resize when `offset == 0`, or allocates `new_cap` slots in
///   `store`'s birth allocator preserving `horizon`, **moves**
///   `[offset..offset+len)` without touching element refcounts, zeroes the
///   moved source range, and drops `store`.
/// - When `store` is shared (`rc != RC_FRESH`, atomic, or immortal): allocates
///   `new_cap` slots, copies `[offset..offset+len)` (duping counted elements),
///   and drops the caller's reference to `store`.
///
/// # Safety
///
/// `store` is an owned word-format slot array and `offset + len <= cap`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_slots_ensure_unique(
    store: i64,
    offset: i64,
    len: i64,
    min_cap: i64,
) -> i64 {
    let (sp, cap, f) = unsafe { words(store) };
    if offset < 0 || len < 0 || min_cap < 0 || !in_range(offset, len, cap) {
        corrupt();
    }
    let new_cap = if min_cap > len { min_cap } else { len };
    let horizon = unsafe { arrays::array_horizon(store) };
    let exclusive = block::rc(unsafe { block::read_header(store as usize as *const u8) }) == block::RC_FRESH;
    if exclusive {
        if cap >= new_cap {
            if offset == 0 {
                return store;
            }
            let end = offset + len;
            if arrays::counted(f) {
                for k in 0..offset {
                    let slot = unsafe { sp.add(k as usize) };
                    let w = unsafe { slot.read() };
                    unsafe { slot.write(0) };
                    unsafe { rc::cinch_drop(w) };
                }
                for k in end..cap {
                    let slot = unsafe { sp.add(k as usize) };
                    let w = unsafe { slot.read() };
                    unsafe { slot.write(0) };
                    unsafe { rc::cinch_drop(w) };
                }
            }
            if len > 0 {
                unsafe { std::ptr::copy(sp.add(offset as usize), sp, len as usize) };
            }
            for k in len..cap {
                unsafe { sp.add(k as usize).write(0) };
            }
            return store;
        }
        // Uniquely owned grow: try in-place tip resize if `offset == 0`, else
        // allocate in birth allocator preserving `horizon` and move with zero RC traffic.
        if offset == 0 && unsafe { crate::allocator::try_resize_array_in_place(store, new_cap as usize) } {
            let base = store as usize as *mut i64;
            unsafe {
                base.add(1).write(new_cap);
                for k in cap..new_cap {
                    sp.add(k as usize).write(0);
                }
            }
            return store;
        }
        let birth_owner = unsafe { crate::allocator::owner_of_block(store as usize as *const u8) };
        let out = unsafe { arrays::array_alloc_in(Some(birth_owner), new_cap, f, horizon, true, false) };
        let (dp, _, _) = unsafe { words(out) };
        if len > 0 {
            unsafe { std::ptr::copy_nonoverlapping(sp.add(offset as usize), dp, len as usize) };
            for k in offset..offset + len {
                unsafe { sp.add(k as usize).write(0) };
            }
        }
        unsafe { rc::cinch_drop(store) };
        return out;
    }
    // Shared (or atomic / immortal): allocate a fresh block and copy active range.
    let birth_owner = unsafe { crate::allocator::owner_of_block(store as usize as *const u8) };
    let out = unsafe { arrays::array_alloc_in(Some(birth_owner), new_cap, f, horizon, true, false) };
    let (dp, _, _) = unsafe { words(out) };
    if len > 0 {
        unsafe { std::ptr::copy_nonoverlapping(sp.add(offset as usize), dp, len as usize) };
        if arrays::counted(f) {
            for k in 0..len {
                unsafe { rc::cinch_dup(dp.add(k as usize).read()) };
            }
        }
    }
    unsafe { rc::cinch_drop(store) };
    out
}

/// The trap behind the compiler's inline slot paths: an index at or past
/// the length (`code` 1) or a read or take of a counted hole (`code` 2).
/// Either is a bug in the container that issued it, never in its caller.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_slots_fault(code: i64) -> i64 {
    match code {
        1 => abi::panic_exit(b"compiler bug: mutable slot index out of range"),
        _ => abi::panic_exit(b"compiler bug: read of an empty mutable slot"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn put(a: i64, i: i64, w: i64) {
        let (p, _, _) = unsafe { words(a) };
        unsafe { p.add(i as usize).write(w) };
    }

    unsafe fn get(a: i64, i: i64) -> i64 {
        let (p, _, _) = unsafe { words(a) };
        unsafe { p.add(i as usize).read() }
    }

    #[test]
    fn new_slots_are_holes_of_the_given_length() {
        unsafe {
            let a = cinch_slots_new(5, 1);
            assert_eq!(arrays::cinch_array_len(a), 5);
            for i in 0..5 {
                assert_eq!(get(a, i), 0);
            }
            rc::cinch_drop(a);
        }
    }

    #[test]
    fn raw_move_between_blocks_and_within_one() {
        unsafe {
            let a = cinch_slots_new(6, 0);
            let b = cinch_slots_new(6, 0);
            for i in 0..6 {
                put(a, i, 10 + i);
            }
            cinch_slots_move(b, 1, a, 0, 3);
            assert_eq!((get(b, 0), get(b, 1), get(b, 2), get(b, 3)), (0, 10, 11, 12));
            assert_eq!((get(a, 0), get(a, 2), get(a, 3)), (0, 0, 13));
            // Overlapping, forward: [13, 14, 15] at 3.. moves to 2..
            cinch_slots_move(a, 2, a, 3, 3);
            assert_eq!((get(a, 2), get(a, 3), get(a, 4), get(a, 5)), (13, 14, 15, 0));
            // Overlapping, backward: 2..5 moves to 3..6.
            cinch_slots_move(a, 3, a, 2, 3);
            assert_eq!((get(a, 2), get(a, 3), get(a, 4), get(a, 5)), (0, 13, 14, 15));
            rc::cinch_drop(a);
            rc::cinch_drop(b);
        }
    }

    #[test]
    fn counted_move_keeps_every_reference_exactly_once() {
        unsafe {
            // Boxed elements: arrays of format 1 holding fresh array blocks.
            let a = cinch_slots_new(4, 1);
            let elems: Vec<i64> = (0..4).map(|_| cinch_slots_new(1, 0)).collect();
            for (i, e) in elems.iter().enumerate() {
                put(a, i as i64, *e);
            }
            // Shift left by one inside the block: slot 0's word is
            // dropped (it is overwritten), slot 3 becomes a hole.
            let victim = elems[0];
            rc::cinch_dup(victim);
            cinch_slots_move(a, 0, a, 1, 3);
            assert_eq!(block::rc(block::read_header(victim as usize as *const u8)), block::RC_FRESH);
            rc::cinch_drop(victim);
            assert_eq!((get(a, 0), get(a, 1), get(a, 2), get(a, 3)), (elems[1], elems[2], elems[3], 0));
            for k in 1..4 {
                assert_eq!(block::rc(block::read_header(elems[k] as usize as *const u8)), block::RC_FRESH);
            }
            cinch_slots_clear(a, 0, 4);
            for k in 0..4 {
                assert_eq!(get(a, k), 0);
            }
            rc::cinch_drop(a);
        }
    }

    #[test]
    fn ensure_unique_reuses_compacts_moves_and_clones_cleanly() {
        unsafe {
            // 1. Unique + enough cap + offset 0 -> same pointer, 0 element dup.
            let a = cinch_slots_new(4, 1);
            let e0 = cinch_slots_new(1, 0);
            let e1 = cinch_slots_new(1, 0);
            put(a, 0, e0);
            put(a, 1, e1);
            let same = cinch_slots_ensure_unique(a, 0, 2, 4);
            assert_eq!(same, a);
            assert_eq!(block::rc(block::read_header(e0 as usize as *const u8)), block::RC_FRESH);

            // 2. Unique grow -> new pointer, elements MOVED (rc stays RC_FRESH!).
            let grown = cinch_slots_ensure_unique(same, 0, 2, 8);
            assert_ne!(grown, a);
            assert_eq!(arrays::cinch_array_len(grown), 8);
            assert_eq!((get(grown, 0), get(grown, 1), get(grown, 2)), (e0, e1, 0));
            assert_eq!(block::rc(block::read_header(e0 as usize as *const u8)), block::RC_FRESH);
            assert_eq!(block::rc(block::read_header(e1 as usize as *const u8)), block::RC_FRESH);

            // 3. Unique slice compaction (offset 1, len 1, cap 8 -> same pointer, e0 dropped!).
            let e2 = cinch_slots_new(1, 0);
            put(grown, 2, e2);
            let compacted = cinch_slots_ensure_unique(grown, 1, 1, 4);
            assert_eq!(compacted, grown);
            assert_eq!((get(compacted, 0), get(compacted, 1), get(compacted, 2)), (e1, 0, 0));
            assert_eq!(block::rc(block::read_header(e1 as usize as *const u8)), block::RC_FRESH);

            // 4. Shared -> fresh clone, original untouched, e1 rc becomes 2.
            rc::cinch_dup(compacted);
            let cloned = cinch_slots_ensure_unique(compacted, 0, 1, 4);
            assert_ne!(cloned, compacted);
            assert_eq!(get(cloned, 0), e1);
            assert_eq!(block::rc(block::read_header(e1 as usize as *const u8)), 2);
            rc::cinch_drop(cloned);
            assert_eq!(block::rc(block::read_header(e1 as usize as *const u8)), block::RC_FRESH);
            rc::cinch_drop(compacted);
        }
    }

    #[test]
    fn copy_handles_overlapping_counted_ranges() {
        unsafe {
            let a = cinch_slots_new(4, 1);
            let e0 = cinch_slots_new(1, 0);
            let e1 = cinch_slots_new(1, 0);
            let e2 = cinch_slots_new(1, 0);
            put(a, 0, e0);
            put(a, 1, e1);
            put(a, 2, e2);
            // Copy [0..2) -> [1..3): [e0, e0, e1, 0] (e2 dropped, e0 rc=2, e1 rc=1).
            cinch_slots_copy(a, 1, a, 0, 2);
            assert_eq!((get(a, 0), get(a, 1), get(a, 2), get(a, 3)), (e0, e0, e1, 0));
            assert_eq!(block::rc(block::read_header(e0 as usize as *const u8)), 2);
            assert_eq!(block::rc(block::read_header(e1 as usize as *const u8)), block::RC_FRESH);
            rc::cinch_drop(a);
        }
    }

    #[test]
    fn slots_grow_try_grow_and_new_like_preserve_horizon_and_contents() {
        unsafe {
            let a = cinch_slots_new(2, 1);
            let e0 = cinch_slots_new(1, 0);
            let e1 = cinch_slots_new(1, 0);
            put(a, 0, e0);
            put(a, 1, e1);
            // Grow consumes `a` and moves elements with zero RC bumps.
            let g = cinch_slots_grow(a, 6);
            assert_eq!(arrays::cinch_array_len(g), 6);
            assert_eq!((get(g, 0), get(g, 1), get(g, 2)), (e0, e1, 0));
            assert_eq!(block::rc(block::read_header(e0 as usize as *const u8)), block::RC_FRESH);

            // Fallible `try_grow` succeeds on valid capacity and returns 0 on overflow leaving `g` intact.
            assert_eq!(cinch_slots_try_grow(g, usize::MAX), 0);
            assert_eq!(arrays::cinch_array_len(g), 6);
            let g2 = cinch_slots_try_grow(g, 10);
            assert_ne!(g2, 0);
            assert_eq!(arrays::cinch_array_len(g2), 10);
            assert_eq!((get(g2, 0), get(g2, 1)), (e0, e1));

            // `new_like` borrows `g2`, allocates fresh holes preserving format & horizon.
            let fresh = cinch_slots_new_like(g2, 4);
            assert_eq!(arrays::cinch_array_len(fresh), 4);
            assert_eq!(arrays::format(fresh), 1);
            assert_eq!(arrays::array_horizon(fresh), arrays::array_horizon(g2));
            assert_eq!(get(fresh, 0), 0);

            rc::cinch_drop(fresh);
            rc::cinch_drop(g2);
        }
    }
}
