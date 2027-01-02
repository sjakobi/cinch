// Dictionary selection with an explicit inference store, reusable by index checks.
// Each resolver owns its inference store; term elaboration commits it explicitly.
#[derive(Clone)]
struct DictionaryTransfer {
    instance: usize,
    obligs: Vec<PropOblig>,
    container: Option<GlobalId>,
    wanted: ClassApp,
    subdicts: Vec<(String, Vec<Ty>)>,
    span: ast::Span,
}

/// 128-bit structural fingerprint for alpha-canonicalized goals and scopes.
/// Computed by streaming dual-lane FNV-1a / SplitMix64 mixing with zero heap allocation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct GoalKey128 {
    lo: u64,
    hi: u64,
}

impl GoalKey128 {
    #[inline(always)]
    fn combine(scope: GoalKey128, goal: GoalKey128) -> Self {
        let mut lo = scope.lo.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ goal.lo;
        let mut hi = scope.hi.wrapping_mul(0xbf58_476d_1ce4_e5b9) ^ goal.hi;
        lo ^= hi.rotate_left(29);
        lo = lo.wrapping_mul(0x94d0_49bb_1331_11eb);
        hi ^= lo.rotate_right(31);
        hi = hi.wrapping_mul(0x1000_0000_01b3);
        Self { lo, hi }
    }
}

/// Zero-allocation dual-lane 128-bit streaming hasher.
/// Implements `push`, `push_str`, and `std::fmt::Write` so `CanonState`
/// hashes arbitrary canonical types/rows/indices/props without allocating a `String`.
struct GoalHasher128 {
    lo: u64,
    hi: u64,
}

impl GoalHasher128 {
    #[inline(always)]
    fn new() -> Self {
        Self {
            lo: 0xcbf2_9ce4_8422_2325,
            hi: 0x9e37_79b9_7f4a_7c15,
        }
    }

    #[inline(always)]
    fn mix_byte(&mut self, b: u8) {
        self.lo = (self.lo ^ (b as u64)).wrapping_mul(0x1000_0000_01b3);
        self.hi = (self.hi.rotate_left(7) ^ (b as u64)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    }

    #[inline(always)]
    fn mix_u64(&mut self, v: u64) {
        self.lo = (self.lo ^ v).wrapping_mul(0x1000_0000_01b3);
        self.hi = (self.hi.rotate_left(13) ^ v.wrapping_mul(0x94d0_49bb_1331_11eb))
            .wrapping_mul(0xbf58_476d_1ce4_e5b9);
    }

    #[inline(always)]
    fn push(&mut self, c: char) {
        if c.is_ascii() {
            self.mix_byte(c as u8);
        } else {
            self.mix_u64(c as u64);
        }
    }

    #[inline(always)]
    fn push_str(&mut self, s: &str) {
        let bytes = s.as_bytes();
        let mut i = 0;
        while i + 8 <= bytes.len() {
            let chunk = u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
            self.mix_u64(chunk);
            i += 8;
        }
        while i < bytes.len() {
            self.mix_byte(bytes[i]);
            i += 1;
        }
        self.mix_byte(0xff);
    }

    #[inline(always)]
    fn finish(mut self) -> GoalKey128 {
        self.lo ^= self.lo >> 33;
        self.lo = self.lo.wrapping_mul(0xff51_afd7_ed55_8ccd);
        self.lo ^= self.lo >> 33;
        self.hi ^= self.hi >> 30;
        self.hi = self.hi.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        self.hi ^= self.hi >> 27;
        GoalKey128 {
            lo: self.lo,
            hi: self.hi,
        }
    }
}

impl std::fmt::Write for GoalHasher128 {
    #[inline(always)]
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.push_str(s);
        Ok(())
    }

    #[inline(always)]
    fn write_char(&mut self, c: char) -> std::fmt::Result {
        self.push(c);
        Ok(())
    }
}

trait ScopeBinderKey {
    fn feed_binder_hash(&self, h: &mut GoalHasher128);
}

impl ScopeBinderKey for LocalId {
    #[inline(always)]
    fn feed_binder_hash(&self, h: &mut GoalHasher128) {
        h.mix_byte(b'L');
        h.mix_u64(self.0 as u64);
    }
}

impl ScopeBinderKey for IndexDictionaryBinding {
    #[inline(always)]
    fn feed_binder_hash(&self, h: &mut GoalHasher128) {
        h.mix_byte(b'I');
        let _ = std::fmt::Write::write_fmt(h, format_args!("{:?}", self.0));
    }
}

/// Flat Structure-of-Arrays (SoA) active goal stack for SIMD-accelerated immediate cycle detection.
/// Cold `ClassApp` values are kept in a separate column and formatted only if a cycle is actually hit.
#[derive(Default)]
struct ActiveGoalStack {
    keys_lo: Vec<u64>,
    keys_hi: Vec<u64>,
    goals: Vec<ClassApp>,
}

impl ActiveGoalStack {
    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.keys_lo.is_empty() && self.keys_hi.is_empty() && self.goals.is_empty()
    }

    #[inline(always)]
    fn push(&mut self, key: GoalKey128, goal: ClassApp) {
        self.keys_lo.push(key.lo);
        self.keys_hi.push(key.hi);
        self.goals.push(goal);
    }

    #[inline(always)]
    fn pop(&mut self) {
        self.keys_lo.pop();
        self.keys_hi.pop();
        self.goals.pop();
    }

    /// SIMD-accelerated search over contiguous `keys_lo` column (NEON 2x u64 on ARM64).
    #[inline]
    fn position(&self, key: GoalKey128) -> Option<usize> {
        let len = self.keys_lo.len();
        let mut i = 0usize;
        #[cfg(target_arch = "aarch64")]
        unsafe {
            use core::arch::aarch64::{vceqq_u64, vdupq_n_u64, vld1q_u64, vmaxvq_u32, vreinterpretq_u32_u64};
            let needle = vdupq_n_u64(key.lo);
            let ptr = self.keys_lo.as_ptr();
            while i + 2 <= len {
                let v = vld1q_u64(ptr.add(i));
                let cmp = vceqq_u64(v, needle);
                if vmaxvq_u32(vreinterpretq_u32_u64(cmp)) != 0 {
                    if *self.keys_lo.get_unchecked(i) == key.lo && *self.keys_hi.get_unchecked(i) == key.hi {
                        return Some(i);
                    }
                    if *self.keys_lo.get_unchecked(i + 1) == key.lo && *self.keys_hi.get_unchecked(i + 1) == key.hi {
                        return Some(i + 1);
                    }
                }
                i += 2;
            }
        }
        while i < len {
            if self.keys_lo[i] == key.lo && self.keys_hi[i] == key.hi {
                return Some(i);
            }
            i += 1;
        }
        None
    }
}

// Slot order is first occurrence in the canonical goal. The substitution
// and every type in evidence/transfer payloads use the same namespace.
#[derive(Clone)]
struct OpenAnswer {
    slots: Vec<MetaId>,
    values: Vec<Ty>,
}

fn map_answer_types<B>(
    expr: &mut DictExpr<B>,
    transfers: &mut [DictionaryTransfer],
    span: ast::Span,
    f: &mut impl FnMut(&Ty) -> Option<Ty>,
) -> Option<()> {
    match expr {
        DictExpr::Instance(_, children, args) => {
            for arg in args { *arg = f(arg)?; }
            for child in children { map_answer_types(child, &mut [], span, f)?; }
        }
        DictExpr::Field(record, _, at) => {
            *record = f(record)?;
            *at = span;
        }
        DictExpr::Marker | DictExpr::Binder(_) => {}
        DictExpr::Getter(_) => return None,
    }
    for t in transfers {
        // Proof obligations can mention private inference variables.
        if !t.obligs.is_empty() { return None; }
        for arg in &mut t.wanted.args { *arg = f(arg)?; }
        for (_, args) in &mut t.subdicts {
            for arg in args { *arg = f(arg)?; }
        }
    }
    Some(())
}

#[derive(Clone)]
enum DictTableOutcome<B> {
    Solved {
        answer: Option<OpenAnswer>,
        expr: DictExpr<B>,
        transfers: Vec<DictionaryTransfer>,
        searches: Vec<(String, String)>,
    },
    Failed {
        message: String,
        searches: Vec<(String, String)>,
        cycle_root: Option<GoalKey128>,
    },
}

const CTRL_EMPTY: u8 = 0x00;

#[inline(always)]
fn h2_tag(hi: u64) -> u8 {
    0x80 | ((hi >> 57) as u8)
}

/// 16-way SIMD control-byte match (ARM64 NEON / x86-64 SSE2 / portable fallback).
/// Caller guarantees `ptr` has at least 16 readable bytes (guaranteed by `ctrl`'s 16-byte mirror tail).
#[inline(always)]
unsafe fn match_ctrl_16(ptr: *const u8, needle: u8) -> u16 {
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::{
            vaddv_u8, vandq_u8, vceqq_u8, vdupq_n_u8, vget_high_u8, vget_low_u8, vld1q_u8,
        };
        const WEIGHTS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        let group = vld1q_u8(ptr);
        let cmp = vceqq_u8(group, vdupq_n_u8(needle));
        let masked = vandq_u8(cmp, vld1q_u8(WEIGHTS.as_ptr()));
        let lo = vaddv_u8(vget_low_u8(masked)) as u16;
        let hi = vaddv_u8(vget_high_u8(masked)) as u16;
        return lo | (hi << 8);
    }
    #[cfg(target_arch = "x86_64")]
    {
        use core::arch::x86_64::{_mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_set1_epi8, __m128i};
        let group = _mm_loadu_si128(ptr as *const __m128i);
        let cmp = _mm_cmpeq_epi8(group, _mm_set1_epi8(needle as i8));
        return _mm_movemask_epi8(cmp) as u16;
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        let mut mask = 0u16;
        for lane in 0..16 {
            if *ptr.add(lane) == needle {
                mask |= 1u16 << lane;
            }
        }
        mask
    }
}

type DictTable<B = LocalId> = GoalIndex<DictTableOutcome<B>>;

/// Flat Structure-of-Arrays (SoA) SwissTable-style dictionary resolution table.
/// Uses 16-way SIMD control-byte probing over parallel `ctrl`, `keys_lo`, `keys_hi`, and `val_idx`
/// columns, indexing dense `outcomes` without heap-allocated `String` keys.
struct GoalIndex<T> {
    ctrl: Vec<u8>,
    keys_lo: Vec<u64>,
    keys_hi: Vec<u64>,
    val_idx: Vec<u32>,
    outcomes: Vec<T>,
    mask: usize,
    hits: usize,
}

impl<T> Default for GoalIndex<T> {
    fn default() -> Self {
        Self {
            ctrl: Vec::new(),
            keys_lo: Vec::new(),
            keys_hi: Vec::new(),
            val_idx: Vec::new(),
            outcomes: Vec::new(),
            mask: 0,
            hits: 0,
        }
    }
}

impl<T> GoalIndex<T> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.outcomes.len()
    }

    fn clear(&mut self) {
        self.ctrl.fill(CTRL_EMPTY);
        self.outcomes.clear();
        self.hits = 0;
    }

    fn reserve_for_insert(&mut self) {
        let cap = if self.mask == 0 { 0 } else { self.mask + 1 };
        if cap == 0 || (self.outcomes.len() + 1) * 8 >= cap * 7 {
            let new_cap = (cap * 2).max(32);
            self.rehash(new_cap);
        }
    }

    fn rehash(&mut self, new_cap: usize) {
        debug_assert!(new_cap.is_power_of_two() && new_cap >= 16);
        let new_mask = new_cap - 1;
        let mut new_ctrl = vec![CTRL_EMPTY; new_cap + 16];
        let mut new_lo = vec![0u64; new_cap];
        let mut new_hi = vec![0u64; new_cap];
        let mut new_val = vec![u32::MAX; new_cap];

        let old_cap = if self.mask == 0 { 0 } else { self.mask + 1 };
        for i in 0..old_cap {
            let tag = self.ctrl[i];
            if tag == CTRL_EMPTY {
                continue;
            }
            let lo = self.keys_lo[i];
            let hi = self.keys_hi[i];
            let v = self.val_idx[i];
            let mut pos = (lo as usize) & new_mask;
            loop {
                let empty_mask = unsafe { match_ctrl_16(new_ctrl.as_ptr().add(pos), CTRL_EMPTY) };
                if empty_mask != 0 {
                    let slot = (pos + empty_mask.trailing_zeros() as usize) & new_mask;
                    new_ctrl[slot] = tag;
                    if slot < 16 {
                        new_ctrl[new_cap + slot] = tag;
                    }
                    new_lo[slot] = lo;
                    new_hi[slot] = hi;
                    new_val[slot] = v;
                    break;
                }
                pos = (pos + 16) & new_mask;
            }
        }

        self.ctrl = new_ctrl;
        self.keys_lo = new_lo;
        self.keys_hi = new_hi;
        self.val_idx = new_val;
        self.mask = new_mask;
    }

    #[inline]
    fn get(&self, key: GoalKey128) -> Option<&T> {
        if self.mask == 0 {
            return None;
        }
        let tag = h2_tag(key.hi);
        let mut pos = (key.lo as usize) & self.mask;
        loop {
            let mut match_mask = unsafe { match_ctrl_16(self.ctrl.as_ptr().add(pos), tag) };
            while match_mask != 0 {
                let lane = match_mask.trailing_zeros() as usize;
                let slot = (pos + lane) & self.mask;
                if unsafe {
                    *self.keys_lo.get_unchecked(slot) == key.lo
                        && *self.keys_hi.get_unchecked(slot) == key.hi
                } {
                    let idx = unsafe { *self.val_idx.get_unchecked(slot) } as usize;
                    return self.outcomes.get(idx);
                }
                match_mask &= match_mask - 1;
            }
            let empty_mask = unsafe { match_ctrl_16(self.ctrl.as_ptr().add(pos), CTRL_EMPTY) };
            if empty_mask != 0 {
                return None;
            }
            pos = (pos + 16) & self.mask;
        }
    }

    fn insert(&mut self, key: GoalKey128, outcome: T) {
        self.reserve_for_insert();
        let tag = h2_tag(key.hi);
        let cap = self.mask + 1;
        let mut pos = (key.lo as usize) & self.mask;
        loop {
            let mut match_mask = unsafe { match_ctrl_16(self.ctrl.as_ptr().add(pos), tag) };
            while match_mask != 0 {
                let lane = match_mask.trailing_zeros() as usize;
                let slot = (pos + lane) & self.mask;
                if self.keys_lo[slot] == key.lo && self.keys_hi[slot] == key.hi {
                    let idx = self.val_idx[slot] as usize;
                    self.outcomes[idx] = outcome;
                    return;
                }
                match_mask &= match_mask - 1;
            }
            let empty_mask = unsafe { match_ctrl_16(self.ctrl.as_ptr().add(pos), CTRL_EMPTY) };
            if empty_mask != 0 {
                let slot = (pos + empty_mask.trailing_zeros() as usize) & self.mask;
                let idx = self.outcomes.len() as u32;
                self.outcomes.push(outcome);
                self.ctrl[slot] = tag;
                if slot < 16 {
                    self.ctrl[cap + slot] = tag;
                }
                self.keys_lo[slot] = key.lo;
                self.keys_hi[slot] = key.hi;
                self.val_idx[slot] = idx;
                return;
            }
            pos = (pos + 16) & self.mask;
        }
    }
}

#[derive(Default)]
struct CheckerDictTable {
    instance_count: usize,
    type_count: usize,
    type_alias_count: usize,
    self_instance: Option<usize>,
    collecting_declarations: bool,
    provisional_declarations: bool,
    cur_mod_params_len: usize,
    current_module: String,
    active_reprs_hash: u64,
    table: DictTable<LocalId>,
}

struct InternalSolveErr {
    error: Error,
    cycle_root: Option<GoalKey128>,
}

impl InternalSolveErr {
    fn plain(error: Error) -> Self {
        Self {
            error,
            cycle_root: None,
        }
    }

    fn cycle(error: Error, root: GoalKey128) -> Self {
        Self {
            error,
            cycle_root: Some(root),
        }
    }
}

impl From<Error> for InternalSolveErr {
    fn from(error: Error) -> Self {
        Self::plain(error)
    }
}

enum ResolverUni<'a> {
    Owned(Unifier),
    Shared(&'a CheckerUnifier),
}

impl ResolverUni<'_> {
    fn into_owned(self) -> Unifier {
        match self {
            ResolverUni::Owned(uni) => uni,
            ResolverUni::Shared(uni) => uni.clone_unifier(),
        }
    }

    fn with_ref<R>(&self, f: impl FnOnce(&Unifier) -> R) -> R {
        match self {
            ResolverUni::Owned(uni) => f(uni),
            ResolverUni::Shared(uni) => f(&uni.borrow()),
        }
    }

    fn with_mut<R>(&mut self, f: impl FnOnce(&mut Unifier) -> R) -> R {
        match self {
            ResolverUni::Owned(uni) => f(uni),
            ResolverUni::Shared(uni) => f(&mut uni.borrow_mut()),
        }
    }

    #[crate::grows_stack]
    fn zonk(&self, ty: &Ty) -> Ty { self.with_ref(|u| u.zonk(ty)) }
    fn zonk_class(&self, class: &ClassApp) -> ClassApp { self.with_ref(|u| u.zonk_class(class)) }
    fn zonk_row(&self, r: &EffRow) -> EffRow { self.with_ref(|u| u.zonk_row(r)) }
    #[crate::grows_stack]
    fn free_metas(&self, ty: &Ty) -> Vec<EitherMeta> { self.with_ref(|u| u.free_metas(ty)) }
    #[crate::grows_stack]
    fn resolve_prop(&self, p: &PTerm) -> PTerm { self.with_ref(|u| u.resolve_prop(p)) }
    fn snapshot(&mut self) -> crate::types::Snapshot { self.with_mut(|u| u.snapshot()) }
    fn commit(&mut self, s: crate::types::Snapshot) { self.with_mut(|u| u.commit(s)) }
    #[crate::grows_stack]
    fn rollback_to(&mut self, s: crate::types::Snapshot) { self.with_mut(|u| u.rollback_to(s)) }
    #[crate::grows_stack]
    fn unify(&mut self, a: &Ty, b: &Ty) -> std::result::Result<(), String> { self.with_mut(|u| u.unify(a, b)) }
    fn unify_rows(&mut self, a: &EffRow, b: &EffRow) -> std::result::Result<(), String> { self.with_mut(|u| u.unify_rows(a, b)) }
    #[crate::grows_stack]
    fn unify_idx(&mut self, a: &ITerm, b: &ITerm) -> std::result::Result<(), String> { self.with_mut(|u| u.unify_idx(a, b)) }
    fn fresh(&mut self) -> Ty { self.with_mut(|u| u.fresh()) }
    #[crate::grows_stack]
    fn fresh_idx(&mut self) -> Ty { self.with_mut(|u| u.fresh_idx()) }
    #[crate::grows_stack]
    fn fresh_prop(&mut self) -> Ty { self.with_mut(|u| u.fresh_prop()) }
    #[crate::grows_stack]
    fn fresh_row(&mut self) -> EffRow { self.with_mut(|u| u.fresh_row()) }
    #[crate::grows_stack]
    fn note_flex_region(&mut self, name: impl Into<crate::intern::Interned>) { self.with_mut(|u| u.note_flex_region(name)); }
    #[crate::grows_stack]
    fn defer_stuck_families(&self) -> bool { self.with_ref(|u| u.defer_stuck_families()) }
    #[crate::grows_stack]
    fn set_defer_stuck_families(&mut self, enabled: bool) { self.with_mut(|u| u.set_defer_stuck_families(enabled)); }
}

/// Tabled typeclass/dictionary resolver following Selsam, Ullrich, and de Moura,
/// "Tabled Typeclass Resolution" (2020, arXiv:2001.04301):
/// - Maintains an active-goal stack (`active`) of alpha-canonicalized goals for
///   immediate cycle detection (`A -> B -> A`) instead of exhausting depth bounds.
/// - Tables ground results and reusable open answers by scope and canonical
///   goal. Open failures and ambiguous trials must be retried after improvement.
struct DictionaryResolver<'a, B = LocalId> {
    checker: &'a Checker,
    uni: ResolverUni<'a>,
    transfers: Vec<DictionaryTransfer>,
    table: DictTable<B>,
    active: ActiveGoalStack,
    searches: Vec<(String, String)>,
}

/// A coherent instance head can produce at most one answer. A suspended
/// generator owns no unifier snapshot. Its consumers keep their original
/// evidence slots and resume against the caller's current substitution.
/// This table lives for one binding or one selected instance, never across
/// speculative rollbacks. Lexical and literal-dependent requests retry
/// independently, as their key would need the surrounding environment too.
#[derive(Default)]
struct WaitingGoals {
    generators: HashMap<GoalKey128, Vec<usize>>,
}

impl WaitingGoals {
    fn key(uni: &ResolverUni<'_>, goal: &ClassApp) -> Option<GoalKey128> {
        let current = uni.zonk_class(goal);
        let mut state = CanonState::new(uni);
        let mut hash = GoalHasher128::new();
        state.write_class_app(&current, &mut hash);
        (!state.is_ground && !state.flexible_region && !state.metas.is_empty()
            && state.metas.iter().all(|&(tag, _)| tag == b't')).then(|| hash.finish())
    }

    // A variant has one producer. Retain the consumers separately, since
    // different caller slots can become concrete at different times.
    fn attach(&mut self, uni: &ResolverUni<'_>, goal: &ClassApp, slot: usize) -> bool {
        if self.generators.is_empty() { return false; }
        let Some(key) = Self::key(uni, goal) else { return false };
        let Some(consumers) = self.generators.get_mut(&key) else { return false };
        consumers.push(slot);
        true
    }

    fn suspend(&mut self, uni: &ResolverUni<'_>, goal: &ClassApp, slot: usize) -> bool {
        let Some(key) = Self::key(uni, goal) else { return false };
        self.generators.entry(key).or_default().push(slot);
        true
    }

    // Only improved consumers re-enter search. Sort by source position
    // so hash iteration cannot affect instance selection or diagnostics.
    fn wake<'a>(&mut self, uni: &ResolverUni<'_>, goal: impl Fn(usize) -> &'a ClassApp, ready: &mut Vec<usize>) {
        self.generators.retain(|key, consumers| {
            consumers.retain(|&slot| {
                if Self::key(uni, goal(slot)) == Some(*key) { return true; }
                ready.push(slot);
                false
            });
            !consumers.is_empty()
        });
        ready.sort_unstable();
    }

    fn drain(&mut self, pending: &mut Vec<usize>) {
        for (_, consumers) in self.generators.drain() { pending.extend(consumers); }
        pending.sort_unstable();
    }

}

struct CanonState<'a> {
    uni: &'a ResolverUni<'a>,
    /// Compact flat list of `(tag_byte, meta_id)` — zero allocation for ground goals!
    metas: Vec<(u8, usize)>,
    is_ground: bool,
    flexible_region: bool,
}

impl<'a> CanonState<'a> {
    fn new(uni: &'a ResolverUni<'a>) -> Self {
        Self {
            uni,
            metas: Vec::new(),
            is_ground: true,
            flexible_region: false,
        }
    }

    fn intern_meta(&mut self, tag: &str, id: usize) -> usize {
        self.is_ground = false;
        let tb = tag.as_bytes().first().copied().unwrap_or(0);
        if let Some(slot) = self.metas.iter().position(|&(t, m)| t == tb && m == id) {
            slot
        } else {
            let slot = self.metas.len();
            self.metas.push((tb, id));
            slot
        }
    }

    fn check_region(&mut self, r: &crate::intern::Interned, out: &mut GoalHasher128) {
        let resolved = self.uni.with_ref(|u| u.resolve_region(*r));
        if self.uni.with_ref(|u| u.is_flex_region(resolved)) {
            self.is_ground = false;
            self.flexible_region = true;
        }
        out.push_str(resolved.as_str());
    }

    #[crate::grows_stack]
    fn write_row(&mut self, row: &EffRow, out: &mut GoalHasher128) {
        let rz = self.uni.zonk_row(row);
        out.push('{');
        for (i, l) in rz.labels.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(l.head.as_str());
            if let Some(arg) = &l.arg {
                out.push('(');
                self.check_region(arg, out);
                out.push(')');
            }
            if let Some(ty) = &l.ty_arg {
                out.push('[');
                self.write_ty(ty, out);
                out.push(']');
            }
        }
        out.push('|');
        match &rz.tail {
            RowTail::Join(parts) => {
                out.push('+');
                for tail in parts {
                    self.write_row(&EffRow { labels: vec![], tail: tail.clone() }, out);
                }
            }
            RowTail::Closed => out.push('.'),
            RowTail::Rigid(name) => {
                out.push('R');
                out.push_str(name.as_str());
            }
            RowTail::Meta(m) => {
                let slot = self.intern_meta("row", m.0);
                let _ = std::fmt::Write::write_fmt(out, format_args!("?r{slot}"));
            }
        }
        out.push('}');
    }

    #[crate::grows_stack]
    fn write_idx(&mut self, term: &ITerm, out: &mut GoalHasher128) {
        let tz = self.uni.with_ref(|u| u.resolve_idx(term));
        match &tz {
            ITerm::Var(v) => {
                out.push_str("V(");
                out.push_str(v.as_str());
                out.push(')');
            }
            ITerm::LocalValue(id) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("LV({})", id.0));
            }
            ITerm::Evidence(ev) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("EV({ev:?})"));
            }
            ITerm::Num(n) => {
                out.push_str("N(");
                out.push_str(n.as_str());
                out.push(')');
            }
            ITerm::Fn(f) => {
                out.push_str("Fn(");
                out.push_str(f.as_str());
                out.push(')');
            }
            ITerm::Inst(inst) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("Inst({:?}", inst.head));
                for t in inst.embedded_types() {
                    out.push(',');
                    self.write_ty(&t, out);
                }
                for t in inst.terms() {
                    out.push(',');
                    self.write_idx(t, out);
                }
                out.push(')');
            }
            ITerm::Lam(x, body) => {
                out.push_str("ILam(");
                out.push_str(x.as_str());
                out.push(',');
                self.write_idx(body, out);
                out.push(')');
            }
            ITerm::App(f, args) => {
                out.push_str("IApp(");
                self.write_idx(f, out);
                for a in args {
                    out.push(',');
                    self.write_idx(a, out);
                }
                out.push(')');
            }
            ITerm::Bin(op, a, b) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("IBin({op:?},"));
                self.write_idx(a, out);
                out.push(',');
                self.write_idx(b, out);
                out.push(')');
            }
            ITerm::TyFamily(f, args) => {
                out.push_str("ITF(");
                out.push_str(f.as_str());
                for a in args {
                    out.push(',');
                    self.write_ty(a, out);
                }
                out.push(')');
            }
            ITerm::Proj(b, f) => {
                out.push_str("IProj(");
                self.write_idx(b, out);
                out.push(',');
                out.push_str(f.as_str());
                out.push(')');
            }
            ITerm::Force(x) => {
                out.push_str("IForce(");
                self.write_idx(x, out);
                out.push(')');
            }
            ITerm::Delay(x) => {
                out.push_str("IDelay(");
                self.write_idx(x, out);
                out.push(')');
            }
            ITerm::Codata(n, fs) => {
                out.push_str("ICodata(");
                out.push_str(n.as_str());
                for (k, v) in fs {
                    out.push(',');
                    out.push_str(k.as_str());
                    out.push('=');
                    self.write_idx(v, out);
                }
                out.push(')');
            }
            ITerm::MVar(m) => {
                let slot = self.intern_meta("idx", *m);
                let _ = std::fmt::Write::write_fmt(out, format_args!("?i{slot}"));
            }
        }
    }

    #[crate::grows_stack]
    fn write_prop(&mut self, prop: &PTerm, out: &mut GoalHasher128) {
        let pz = self.uni.resolve_prop(prop);
        match &pz {
            PTerm::Lit(b) => out.push_str(if *b { "PTrue" } else { "PFalse" }),
            PTerm::Cmp(op, a, b) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("PCmp({op:?},"));
                self.write_idx(a, out);
                out.push(',');
                self.write_idx(b, out);
                out.push(')');
            }
            PTerm::Eq(a, b) => {
                out.push_str("PEq(");
                self.write_idx(a, out);
                out.push(',');
                self.write_idx(b, out);
                out.push(')');
            }
            PTerm::Bisim(ty, a, b) => {
                out.push_str("PBisim(");
                self.write_ty(ty, out);
                out.push(',');
                self.write_idx(a, out);
                out.push(',');
                self.write_idx(b, out);
                out.push(')');
            }
            PTerm::Not(p) => {
                out.push_str("PNot(");
                self.write_prop(p, out);
                out.push(')');
            }
            PTerm::And(a, b) => {
                out.push_str("PAnd(");
                self.write_prop(a, out);
                out.push(',');
                self.write_prop(b, out);
                out.push(')');
            }
            PTerm::Or(a, b) => {
                out.push_str("POr(");
                self.write_prop(a, out);
                out.push(',');
                self.write_prop(b, out);
                out.push(')');
            }
            PTerm::Implies(a, b) => {
                out.push_str("PImp(");
                self.write_prop(a, out);
                out.push(',');
                self.write_prop(b, out);
                out.push(')');
            }
            PTerm::Iff(a, b) => {
                out.push_str("PIff(");
                self.write_prop(a, out);
                out.push(',');
                self.write_prop(b, out);
                out.push(')');
            }
            PTerm::Forall(x, ty, body) => {
                out.push_str("PAll(");
                out.push_str(x);
                out.push(':');
                self.write_ty(ty, out);
                out.push(',');
                self.write_prop(body, out);
                out.push(')');
            }
            PTerm::Exists(x, ty, body) => {
                out.push_str("PEx(");
                out.push_str(x);
                out.push(':');
                self.write_ty(ty, out);
                out.push(',');
                self.write_prop(body, out);
                out.push(')');
            }
            PTerm::App(f, args) => {
                out.push_str("PApp(");
                out.push_str(f);
                for a in args {
                    out.push(',');
                    self.write_idx(a, out);
                }
                out.push(')');
            }
            PTerm::Pred(p, a) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("PPred({p:?},"));
                self.write_idx(a, out);
                out.push(')');
            }
            PTerm::Var(v) => {
                out.push_str("PV(");
                out.push_str(v);
                out.push(')');
            }
            PTerm::MVar(m) => {
                let slot = self.intern_meta("prp", *m);
                let _ = std::fmt::Write::write_fmt(out, format_args!("?p{slot}"));
            }
        }
    }

    #[crate::grows_stack]
    fn write_ty(&mut self, ty: &Ty, out: &mut GoalHasher128) {
        let tz = self.uni.zonk(ty);
        match &tz {
            Ty::Int => out.push_str("Int"),
            Ty::Nat => out.push_str("Nat"),
            Ty::Bool => out.push_str("Bool"),
            Ty::Unit => out.push_str("Unit"),
            Ty::Bytes => out.push_str("Bytes"),
            Ty::Sym => out.push_str("Sym"),
            Ty::Prim(s) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("Prim({s:?})"));
            }
            Ty::Param(p) => {
                out.push_str("Param(");
                out.push_str(p.as_str());
                out.push(')');
            }
            Ty::Region(r) => {
                out.push_str("Reg(");
                self.check_region(r, out);
                out.push(')');
            }
            Ty::Meta(m) => {
                let slot = self.intern_meta("ty", m.0);
                let _ = std::fmt::Write::write_fmt(out, format_args!("?t{slot}"));
            }
            Ty::Adt(n, args) => {
                out.push_str("Adt(");
                out.push_str(n.as_str());
                for a in args {
                    out.push(',');
                    self.write_ty(a, out);
                }
                out.push(')');
            }
            Ty::Tuple(args) => {
                out.push_str("Tup(");
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    self.write_ty(a, out);
                }
                out.push(')');
            }
            Ty::Fun(a, m, eff, b) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("Fun({m:?},"));
                self.write_ty(a, out);
                out.push(',');
                self.write_row(eff, out);
                out.push(',');
                self.write_ty(b, out);
                out.push(')');
            }
            Ty::Thunk { eff, inner } => {
                out.push_str("Thunk(");
                self.write_row(eff, out);
                out.push(',');
                self.write_ty(inner, out);
                out.push(')');
            }
            Ty::Row(eff) => {
                out.push_str("Row(");
                self.write_row(eff, out);
                out.push(')');
            }
            Ty::Later { clock, inner } => {
                out.push_str("Later(");
                if let Some(c) = clock {
                    self.check_region(c, out);
                }
                out.push(',');
                self.write_ty(inner, out);
                out.push(')');
            }
            Ty::Lazy { eff, region, inner } => {
                out.push_str("Lazy(");
                self.write_row(eff, out);
                out.push(',');
                self.check_region(region, out);
                out.push(',');
                self.write_ty(inner, out);
                out.push(')');
            }
            Ty::Ref(r, inner) => {
                out.push_str("Ref(");
                self.check_region(r, out);
                out.push(',');
                self.write_ty(inner, out);
                out.push(')');
            }
            Ty::Mut(r, inner) => {
                out.push_str("Mut(");
                self.check_region(r, out);
                out.push(',');
                self.write_ty(inner, out);
                out.push(')');
            }
            Ty::Handler {
                label,
                input,
                output,
                eff,
                resumption,
            } => {
                let _ = std::fmt::Write::write_fmt(
                    out,
                    format_args!("Handler({},{resumption:?},", label.head),
                );
                if let Some(arg) = &label.arg {
                    self.check_region(arg, out);
                }
                out.push(',');
                if let Some(ty) = &label.ty_arg {
                    self.write_ty(ty, out);
                }
                out.push(',');
                self.write_ty(input, out);
                out.push(',');
                self.write_ty(output, out);
                out.push(',');
                self.write_row(eff, out);
                out.push(')');
            }
            Ty::Sort(s) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("Sort({s:?})"));
            }
            Ty::Idx(term) => {
                out.push_str("Idx(");
                self.write_idx(term, out);
                out.push(')');
            }
            Ty::Prp(prop) => {
                out.push_str("Prp(");
                self.write_prop(prop, out);
                out.push(')');
            }
            Ty::Pi {
                var,
                dom,
                mult,
                eff,
                cod,
            } => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("Pi({var},{mult:?},"));
                self.write_ty(dom, out);
                out.push(',');
                self.write_row(eff, out);
                out.push(',');
                self.write_ty(cod, out);
                out.push(')');
            }
            Ty::Sigma { var, dom, cod } => {
                out.push_str("Sig(");
                out.push_str(var.as_str());
                out.push(',');
                self.write_ty(dom, out);
                out.push(',');
                self.write_ty(cod, out);
                out.push(')');
            }
            Ty::Ptr { role, pointee } => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("Ptr({role:?},"));
                self.write_ty(pointee, out);
                out.push(')');
            }
            Ty::App(f, args) => {
                out.push_str("App(");
                self.write_ty(f, out);
                for a in args {
                    out.push(',');
                    self.write_ty(a, out);
                }
                out.push(')');
            }
            Ty::Former(f) => {
                let _ = std::fmt::Write::write_fmt(out, format_args!("Former({f:?})"));
            }
            Ty::Forall(scheme) => {
                let _ = std::fmt::Write::write_fmt(
                    out,
                    format_args!(
                        "Forall({:?},{:?},{:?},{:?},",
                        scheme.params, scheme.row_params, scheme.region_params, scheme.ctx
                    ),
                );
                self.write_ty(&scheme.ty, out);
                out.push(')');
            }
            Ty::Qual(ctx, body) => {
                out.push_str("Qual(");
                for (_, c) in ctx {
                    self.write_class_app(c, out);
                    out.push(';');
                }
                self.write_ty(body, out);
                out.push(')');
            }
            Ty::Via(inner, inst) => {
                out.push_str("Via(");
                self.write_ty(inner, out);
                out.push(',');
                out.push_str(inst.as_str());
                out.push(')');
            }
        }
    }

    fn write_class_app(&mut self, wanted: &ClassApp, out: &mut GoalHasher128) {
        out.push_str(wanted.class.as_str());
        out.push('[');
        for (i, a) in wanted.args.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            self.write_ty(a, out);
        }
        out.push(']');
    }
}

fn canon_class_app(uni: &ResolverUni<'_>, wanted: &ClassApp) -> (GoalKey128, bool) {
    let mut state = CanonState::new(uni);
    let mut out = GoalHasher128::new();
    state.write_class_app(wanted, &mut out);
    (out.finish(), state.is_ground)
}

fn scope_cache_key<B: ScopeBinderKey>(uni: &ResolverUni<'_>, scope: &[(B, ClassApp)]) -> Option<GoalKey128> {
    if scope.is_empty() {
        return Some(GoalKey128::default());
    }
    let mut out = GoalHasher128::new();
    for (i, (b, c)) in scope.iter().enumerate() {
        if i > 0 {
            out.push(';');
        }
        b.feed_binder_hash(&mut out);
        out.push(':');
        let cz = uni.zonk_class(c);
        let (ckey, ground) = canon_class_app(uni, &cz);
        if !ground { return None; }
        out.mix_u64(ckey.lo);
        out.mix_u64(ckey.hi);
    }
    Some(out.finish())
}

impl<'a, B> DictionaryResolver<'a, B> {
    fn new(checker: &'a Checker, uni: ResolverUni<'a>) -> Self {
        Self::with_table(checker, uni, DictTable::default())
    }

    fn with_table(checker: &'a Checker, uni: ResolverUni<'a>, table: DictTable<B>) -> Self {
        Self {
            checker,
            uni,
            transfers: Vec::new(),
            table,
            active: ActiveGoalStack::default(),
            searches: Vec::new(),
        }
    }

    fn record_search(&mut self, class: &str, head: &str) {
        self.searches.push((class.to_string(), head.to_string()));
        self.checker.record_instance_search(class, head);
    }
}

// Coherent direct instances, then an explicitly supplied policy, then
// the implicit policy. Use the same order for choice and prefix apartness.
fn resolution_priority(inst: &InstanceInfo) -> (u8, usize) {
    if inst.resolve_ladder.is_none() { (0, 0) }
    else if inst.name.trim_start_matches("__fallback").starts_with("__selected__resolve_") { (1, inst.resolve_rank) }
    else { (2, inst.resolve_rank) }
}

impl<'a, B: Clone + From<LocalId> + ScopeBinderKey> DictionaryResolver<'a, B> {
    fn literal_metas(&self) -> Vec<EitherMeta> {
        let mut result = Vec::new();
        for pending in &self.checker.literal_pends {
            for meta in self.uni.free_metas(&pending.ty) {
                if !result.contains(&meta) {
                    result.push(meta);
                }
            }
        }
        for po in &self.checker.pending_optics {
            for ty in [&po.s_ty, &po.t_ty, &po.a_ty, &po.b_ty, &po.kind_ty, &po.is_ty] {
                for meta in self.uni.free_metas(ty) {
                    if !result.contains(&meta) {
                        result.push(meta);
                    }
                }
            }
        }
        result
    }

    fn lexical(&mut self, wanted: &ClassApp, scope: &[(B, ClassApp)]) -> Option<DictExpr<B>> {
        let wanted_z = self.uni.zonk_class(wanted);
        for (local, binder) in scope.iter().rev() {
            let binder_z = self.uni.zonk_class(binder);
            if binder_z.class == wanted_z.class {
                let trial = self.uni.snapshot();
                let ok = self.uni.unify(
                    &Ty::Adt(binder_z.class.clone().into(), binder_z.args.clone()),
                    &Ty::Adt(wanted_z.class.clone().into(), wanted_z.args.clone()),
                );
                if ok.is_ok() {
                    self.uni.commit(trial);
                    return Some(DictExpr::Binder(local.clone()));
                }
                self.uni.rollback_to(trial);
            }
        }
        None
    }

    fn solve(
        &mut self,
        wanted: &ClassApp,
        scope: &[(B, ClassApp)],
        depth: usize,
        span: ast::Span,
    ) -> Result<SolveOutcome<B>> {
        let outcome = self.solve_core(wanted, scope, depth, span).map_err(|e| e.error)?;
        if !matches!(outcome, Ambiguous) || !scope.is_empty() {
            return Ok(outcome);
        }
        let trial = self.uni.snapshot();
        if check_dictionary_answers::improve(self.checker, &mut self.uni, std::slice::from_ref(wanted), &mut self.searches) {
            let checked = self.solve_core(wanted, scope, depth, span);
            if matches!(checked, Ok(Solved(_))) {
                self.uni.commit(trial);
                return checked.map_err(|e| e.error);
            }
        }
        self.uni.rollback_to(trial);
        Ok(Ambiguous)
    }

    #[crate::grows_stack]
    fn solve_core(
        &mut self,
        wanted: &ClassApp,
        scope: &[(B, ClassApp)],
        depth: usize,
        span: ast::Span,
    ) -> std::result::Result<SolveOutcome<B>, InternalSolveErr> {
        let saved_defer = self.uni.defer_stuck_families();
        self.uni.set_defer_stuck_families(false);
        let res = self.solve_inner(wanted, scope, depth, span);
        self.uni.set_defer_stuck_families(saved_defer);
        res
    }

    fn ladder_context_possible(
        &self,
        scope: &[(B, ClassApp)],
        inst: &InstanceInfo,
        sub: &HashMap<String, Ty>,
        fresh_r: &HashMap<String, RowTail>,
        fresh_regs: &HashMap<String, String>,
    ) -> bool {
        for item in &inst.ctx {
            let InstCtx::Dict(_, class) = item else { continue };
            let goal = self.uni.zonk_class(&Checker::subst_full_class(class, sub, fresh_r, fresh_regs));
            if scope.iter().any(|(_, given)| given.class == goal.class
                && !self.uni.with_ref(|u| u.class_apart(&u.zonk_class(given), &[], &goal))) {
                continue;
            }
            let possible = self.checker.resolution_class_indices(&goal.class).is_some_and(|indices| {
                indices.iter().any(|&i| {
                    let other = &self.checker.resolution_instances()[i];
                    other.implicit && (!other.base || other.module == self.checker.current_module)
                        && !self.uni.with_ref(|u| u.class_apart(&other.target, &other.params, &goal))
                })
            });
            if !possible { return false; }
        }
        true
    }

    /// `HasField "f" r a` (surface syntax v2 section 4.6): undetermined
    /// while `r` is unknown, so the obligation waits for the binding's
    /// other constraints to fix it; a record type answers it with its
    /// field, whose type `a` takes; any other type needs a `HasField`
    /// constraint in scope. A record's evidence is never guessed from the
    /// field name, so records may share field names freely.
    fn solve_has_field(
        &mut self,
        wanted: &ClassApp,
        scope: &[(B, ClassApp)],
        span: ast::Span,
    ) -> Result<SolveOutcome<B>> {
        let [label, record, result] = wanted.args.as_slice() else {
            return Err(Error::at(span, crate::diagnostic!("HasField takes a field name, a record and its type, got {}", wanted)));
        };
        let field = match label {
            Ty::Adt(text, args) if args.is_empty() && text.as_str().len() >= 2 && text.as_str().starts_with('"') && text.as_str().ends_with('"') => {
                text.as_str()[1..text.as_str().len() - 1].to_string()
            }
            other => {
                return Err(Error::at(
                    span,
                    crate::diagnostic!("HasField's first argument is a field name, a string literal such as \"name\", not {}", other),
                ))
            }
        };
        match record {
            Ty::Meta(_) => Ok(Ambiguous),
            Ty::Adt(name, args) => {
                let info = self.checker.lookup_known_type(name).map_err(|e| Error::at(span, e.message))?;
                let Some(fields) = info.fields.as_ref() else {
                    return Err(Error::at(
                        span,
                        crate::diagnostic!(
                            "{} is not a record; it has no field {}",
                            crate::spelling::Nominal(name),
                            field
                        ),
                    ));
                };
                let Some(index) = fields.iter().position(|f| f == &field) else {
                    return Err(Error::at(
                        span,
                        crate::diagnostic!("unknown record field {} on {}", field, crate::spelling::Nominal(name)),
                    ));
                };
                let ctor = info.ctors.first().map(|(n, _)| n.as_str()).unwrap_or(&info.name);
                let field_ty = match self.checker.qualified.get(&(info.module.clone(), ctor.to_string())).map(|v| &v.kind) {
                    Some(ValueKind::Ctor { field_tys, ty_params, .. }) => {
                        let map: HashMap<String, Ty> = ty_params.iter().cloned().zip(args.iter().cloned()).collect();
                        Checker::subst_ty(&field_tys[index], &map)
                    }
                    _ => {
                        return Err(Error::at(
                            span,
                            crate::diagnostic!("{} has no constructor", crate::spelling::Nominal(name)),
                        ))
                    }
                };
                self.uni.unify(result, &field_ty).map_err(|m| Error::at(span, m))?;
                Ok(Solved(DictExpr::Field(record.clone(), field, span)))
            }
            _ => match self.lexical(wanted, scope) {
                Some(dictionary) => Ok(Solved(dictionary)),
                None => {
                    // A rigid parameter reads as its source name.
                    let shown = match record {
                        Ty::Param(name) => name.as_str().split('#').next().unwrap_or(name.as_str()).to_string(),
                        other => crate::diagnostic!("{}", other),
                    };
                    Err(Error::at(
                        span,
                        format!(
                            "{shown} has no field {field} here: a function that reads `.{field}` of a type parameter takes a `HasField \"{field}\" {shown} a` constraint"
                        ),
                    ))
                }
            },
        }
    }

    fn solve_inner(
        &mut self,
        wanted: &ClassApp,
        scope: &[(B, ClassApp)],
        depth: usize,
        span: ast::Span,
    ) -> std::result::Result<SolveOutcome<B>, InternalSolveErr> {
        let wanted_z = self.uni.zonk_class(wanted);
        // Long finite proofs can outlive the shallow path. Cycle checking
        // below is still mandatory. Limit term growth and unsupported kinds.
        if depth > 64 && !check_dictionary_answers::bounded(&self.uni, &wanted_z) {
            return Err(InternalSolveErr::plain(Error::at(
                span,
                "dictionary resolution too deep (recursive instance?)",
            )));
        }
        if wanted_z.class == "HasField" && !matches!(wanted_z.args.get(1), Some(Ty::Adt(..))) {
            return self.solve_has_field(&wanted_z, scope, span).map_err(InternalSolveErr::plain);
        }
        // The same lexical matcher serves term calls and law telescopes.
        if wanted_z.class != "HasField" {
            if let Some(dictionary) = self.lexical(&wanted_z, scope) { return Ok(Solved(dictionary)); }
        }
        // Runtime and user lexical capabilities are lexical evidence only:
        // there are no global instances (decision D21).
        if self.checker.is_capability(&wanted_z.class) {
            let hint = if wanted_z.class == "Runtime" {
                "supply one lexically with `with (rt = ...) in` or `f @{rt = ...}`, or take a `Runtime r =>` constraint"
            } else {
                "supply one lexically with `with (cap = ...) in` or `f @{cap = ...}`, or take it in a constraint"
            };
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("no {} capability in scope; {}", wanted_z, hint),
            )));
        }

        let mut canonical = CanonState::new(&self.uni);
        let mut hash = GoalHasher128::new();
        canonical.write_class_app(&wanted_z, &mut hash);
        let goal_key = hash.finish();
        let is_ground = canonical.is_ground;
        if let Some(pos) = self.active.position(goal_key) {
            let chain: String = self.active.goals[pos..]
                .iter()
                .map(|g| crate::diagnostic!("{}", g))
                .chain(std::iter::once(crate::diagnostic!("{}", wanted_z)))
                .collect::<Vec<_>>()
                .join(" -> ");
            return Err(InternalSolveErr::cycle(
                Error::at(
                    span,
                    format!("recursive instance cycle in dictionary resolution: {chain}"),
                ),
                goal_key,
            ));
        }

        let slots = if !is_ground && !canonical.flexible_region && scope.is_empty() {
            let literals = self.literal_metas();
            canonical.metas.iter().map(|&(tag, id)| {
                (tag == b't' && !literals.contains(&EitherMeta::Type(MetaId(id)))).then_some(MetaId(id))
            }).collect::<Option<Vec<_>>>().filter(|v| !v.is_empty())
        } else { None };
        let scope_key = if (is_ground || slots.is_some()) && !self.checker.provisional_declarations {
            scope_cache_key(&self.uni, scope)
        } else { None };
        let table_key = if let Some(scope_key) = scope_key {
            let k = if scope.is_empty() {
                goal_key
            } else {
                GoalKey128::combine(scope_key, goal_key)
            };
            if let Some(entry) = self.table.get(k).cloned() {
                match entry {
                    DictTableOutcome::Solved { answer, mut expr, mut transfers, searches } => {
                        let replayed = match (answer, &slots) {
                            (None, None) => {
                                if let DictExpr::Field(_, _, at) = &mut expr { *at = span; }
                                true
                            }
                            (Some(answer), Some(ids)) if ids.len() == answer.slots.len() => {
                                // Never zonk old slot IDs in the caller's store. They may
                                // already name unrelated types after a rollback.
                                let rename: HashMap<_, _> = answer.slots.into_iter()
                                    .zip(ids.iter().copied().map(Ty::Meta)).collect();
                                let empty = Unifier::new();
                                let snapshot = self.uni.snapshot();
                                let ok = ids.iter().zip(&answer.values).all(|(&id, value)| {
                                    self.uni.unify(&Ty::Meta(id), &empty.subst_metas(value, &rename)).is_ok()
                                }) && map_answer_types(&mut expr, &mut transfers, span,
                                    &mut |ty| Some(empty.subst_metas(ty, &rename))).is_some();
                                if ok { self.uni.commit(snapshot); } else { self.uni.rollback_to(snapshot); }
                                ok
                            }
                            _ => false,
                        };
                        if replayed {
                            self.table.hits += 1;
                            for (c, h) in &searches { self.record_search(c, h); }
                            for mut t in transfers {
                                t.span = span;
                                self.transfers.push(t);
                            }
                            return Ok(Solved(expr));
                        }
                    }
                    DictTableOutcome::Failed {
                        message,
                        searches,
                        cycle_root,
                    } => {
                        if cycle_root.is_none() || cycle_root == Some(goal_key) {
                            self.table.hits += 1;
                            for (c, h) in &searches {
                                self.record_search(c, h);
                            }
                            return Err(InternalSolveErr::plain(Error::at(span, message)));
                        }
                    }
                }
            }
            Some(k)
        } else {
            None
        };

        self.active.push(goal_key, wanted_z.clone());
        let transfers_start = self.transfers.len();
        let searches_start = self.searches.len();
        let res = self.solve_uncached(&wanted_z, scope, depth, span);
        self.active.pop();

        match res {
            Ok(Solved(expr)) => {
                if let Some(k) = table_key {
                    let mut saved = expr.clone();
                    let mut transfers = self.transfers[transfers_start..].to_vec();
                    let answer = slots.and_then(|slots| {
                        let mut freeze = |ty: &Ty| {
                            let ty = self.uni.zonk(ty);
                            let mut state = CanonState::new(&self.uni);
                            state.write_ty(&ty, &mut GoalHasher128::new());
                            let portable = state.is_ground || (!state.flexible_region && !state.metas.is_empty() &&
                                state.metas.iter().all(|&(tag, id)| tag == b't' && slots.contains(&MetaId(id))));
                            portable.then_some(ty)
                        };
                        let values = slots.iter().map(|&id| freeze(&Ty::Meta(id))).collect::<Option<Vec<_>>>()?;
                        map_answer_types(&mut saved, &mut transfers, span, &mut freeze)?;
                        Some(OpenAnswer { slots, values })
                    });
                    if is_ground || answer.is_some() {
                        self.table.insert(k, DictTableOutcome::Solved {
                            answer,
                            expr: saved,
                            transfers,
                            searches: self.searches[searches_start..].to_vec(),
                        });
                    }
                }
                Ok(Solved(expr))
            }
            Ok(Ambiguous) => {
                self.transfers.truncate(transfers_start);
                self.searches.truncate(searches_start);
                Ok(Ambiguous)
            }
            Err(mut err) => {
                self.transfers.truncate(transfers_start);
                let self_contained_cycle = err.cycle_root == Some(goal_key);
                if self_contained_cycle {
                    err.cycle_root = None;
                }
                if let Some(k) = table_key {
                    if is_ground && err.cycle_root.is_none() && !err.error.message.starts_with("dictionary resolution too deep") {
                        self.table.insert(
                            k,
                            DictTableOutcome::Failed {
                                message: err.error.message.clone(),
                                searches: self.searches[searches_start..].to_vec(),
                                cycle_root: None,
                            },
                        );
                    }
                }
                Err(err)
            }
        }
    }

    fn solve_uncached(
        &mut self,
        wanted_z: &ClassApp,
        scope: &[(B, ClassApp)],
        depth: usize,
        span: ast::Span,
    ) -> std::result::Result<SolveOutcome<B>, InternalSolveErr> {
        if wanted_z.class == "HasField" {
            return self.solve_has_field(wanted_z, scope, span).map_err(InternalSolveErr::plain);
        }
        let wanted = wanted_z;
        let class = wanted_z.class.clone();
        // The `Copy` class is compiler-known with structural instances
        // (ownership and usage design, section 3); there are no user
        // instances and its dictionary is a marker.
        if class == "Copy" {
            if let [t] = wanted_z.args.as_slice() {
                if !self.uni.free_metas(t).is_empty() {
                    // An undetermined literal may still fix the type.
                    return Ok(Ambiguous);
                }
                return if self.checker.copy_structural(t, scope, &mut Vec::new()) {
                    Ok(Solved(DictExpr::Marker))
                } else {
                    Err(InternalSolveErr::plain(Error::at(
                        span,
                        crate::diagnostic!(
                            "no Copy evidence for {} (copying needs a Copy type or a `Copy a =>` constraint)",
                            t
                        ),
                    )))
                };
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("Copy expects exactly one type argument, got {}", wanted_z),
            )));
        }
        if class == "Share" {
            if let [t] = wanted_z.args.as_slice() {
                if !self.uni.free_metas(t).is_empty() {
                    return Ok(Ambiguous);
                }
                return if self.checker.share_structural(t, scope, &mut Vec::new()) {
                    Ok(Solved(DictExpr::Marker))
                } else {
                    Err(InternalSolveErr::plain(Error::at(
                        span,
                        crate::diagnostic!(
                            "no Share evidence for {} (sharing across concurrent/abandoned workers requires a Share type or a `Share a =>` constraint)",
                            t
                        ),
                    )))
                };
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("Share expects exactly one type argument, got {}", wanted_z),
            )));
        }
        // `Nonempty a` is compiler-known with structural instances: a type
        // is inhabited when one of its constructors has every field
        // inhabited (surface syntax v2 section 7.7). `#[diverges]` states
        // it of its return type so `#[diverges] loop: False` is rejected.
        if class == "Nonempty" {
            if let [t] = wanted_z.args.as_slice() {
                if !self.uni.free_metas(t).is_empty() {
                    return Ok(Ambiguous);
                }
                return if !self.checker.type_is_uninhabited(t, &mut std::collections::HashSet::new()) {
                    Ok(Solved(DictExpr::Marker))
                } else {
                    Err(InternalSolveErr::plain(Error::at(
                        span,
                        crate::diagnostic!(
                            "no Nonempty evidence for {} (a `#[diverges]` return type must be provably inhabited)",
                            t
                        ),
                    )))
                };
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("Nonempty expects exactly one type argument, got {}", wanted_z),
            )));
        }
        if class == "Kernel" {
            if let [t] = wanted_z.args.as_slice() {
                if !self.uni.free_metas(t).is_empty() {
                    return Ok(Ambiguous);
                }
                return match self.checker.kernel_structural(t, scope) {
                    Ok(()) => Ok(Solved(DictExpr::Marker)),
                    Err(reason) => Err(InternalSolveErr::plain(Error::at(
                        span,
                        crate::diagnostic!("no Kernel evidence for {}: {}", t, reason),
                    ))),
                };
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("Kernel expects exactly one type argument, got {}", wanted_z),
            )));
        }
        if class == "Boxed" {
            if let [t] = wanted_z.args.as_slice() {
                if !self.uni.free_metas(t).is_empty() {
                    return Ok(Ambiguous);
                }
                return match self.checker.boxed_structural(t, scope) {
                    Ok(()) => Ok(Solved(DictExpr::Marker)),
                    Err(reason) => Err(InternalSolveErr::plain(Error::at(
                        span,
                        crate::diagnostic!("no Boxed evidence for {}: {}", t, reason),
                    ))),
                };
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("Boxed expects exactly one type argument, got {}", wanted_z),
            )));
        }
        if class == "Apart" {
            if let [s, t] = wanted_z.args.as_slice() {
                let sz = self.uni.zonk(s);
                let tz = self.uni.zonk(t);
                for (_, binder) in scope.iter().rev() {
                    let bz = self.uni.zonk_class(binder);
                    if bz.class == "Apart" && bz.args.len() == 2 {
                        let a0 = self.uni.zonk(&bz.args[0]);
                        let a1 = self.uni.zonk(&bz.args[1]);
                        if (a0 == sz && a1 == tz) || (a0 == tz && a1 == sz) {
                            return Ok(Solved(DictExpr::Marker));
                        }
                    }
                }
                if self.uni.with_ref(|u| u.tys_apart(&sz, &tz)) {
                    return Ok(Solved(DictExpr::Marker));
                }
                let s_base = self.checker.strip_outer_refine_ty(&sz);
                let t_base = self.checker.strip_outer_refine_ty(&tz);
                if (!self.uni.free_metas(&sz).is_empty() || !self.uni.free_metas(&tz).is_empty())
                    && s_base != t_base
                {
                    return Ok(Ambiguous);
                }
                return Err(InternalSolveErr::plain(Error::at(
                    span,
                    crate::diagnostic!(
                        "types `{}` and `{}` are not provably apart (`#`)",
                        sz,
                        tz
                    ),
                )));
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("Apart expects two type arguments, got {}", wanted_z),
            )));
        }
        if class == "ReprInto" {
            if let [a, b] = wanted_z.args.as_slice() {
                let az = self.uni.zonk(a);
                let bz = self.uni.zonk(b);
                if self
                    .uni
                    .with_ref(|u| self.checker.repr_into_holds(&az, &bz, scope, u, 16))
                {
                    return Ok(Solved(DictExpr::Marker));
                }
                if !self.uni.free_metas(&az).is_empty() || !self.uni.free_metas(&bz).is_empty() {
                    return Ok(Ambiguous);
                }
                return Err(InternalSolveErr::plain(Error::at(
                    span,
                    crate::diagnostic!(
                        "no `ReprInto` representation coercion from `{}` to `{}` in this module scope",
                        az,
                        bz
                    ),
                )));
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("ReprInto expects two type arguments, got {}", wanted_z),
            )));
        }
        if matches!(class.as_str(), "Direct" | "Concurrent" | "ParSafe") {
            if let [r] = wanted_z.args.as_slice() {
                if let Ty::Row(row) = r {
                    let rz = self.uni.zonk_row(row);
                    // Wait on unresolved meta tails unless already satisfied lexically in scope.
                    if rz.tail.parts().iter().any(|t| matches!(t, RowTail::Meta(_))) {
                        return Ok(Ambiguous);
                    }
                    // Also wait on type metas inside label type arguments (`State ?a`).
                    if rz.labels.iter().any(|l| {
                        l.ty_arg
                            .as_ref()
                            .is_some_and(|t| !self.uni.free_metas(t).is_empty())
                    }) {
                        return Ok(Ambiguous);
                    }
                }
                let res = match class.as_str() {
                    "Direct" => self.checker.direct_row_structural(r, scope),
                    "Concurrent" => self.checker.concurrent_row_structural(r, scope),
                    _ => self.checker.par_safe_row_structural(r, scope),
                };
                return match res {
                    Ok(()) => Ok(Solved(DictExpr::Marker)),
                    Err(reason) => Err(InternalSolveErr::plain(Error::at(
                        span,
                        crate::diagnostic!("no {} evidence for {}: {}", class, r, reason),
                    ))),
                };
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!("{} expects exactly one row argument, got {}", class, wanted_z),
            )));
        }
        if class == "Is" {
            if let [have, need] = wanted_z.args.as_slice() {
                let have_z = self.uni.zonk(have);
                let need_z = self.uni.zonk(need);
                if have_z == need_z {
                    return Ok(Solved(DictExpr::Marker));
                }
                if let Some(nn) = Checker::optic_kind_name(&need_z) {
                    for (_, binder) in scope.iter().rev() {
                        let bz = self.uni.zonk_class(binder);
                        if bz.class == "Is" {
                            if let [b_have, b_need] = bz.args.as_slice() {
                                if self.uni.zonk(b_have) == have_z {
                                    if let Some(bn) = Checker::optic_kind_name(&self.uni.zonk(b_need)) {
                                        if Checker::optic_is_subkind(bn, nn) {
                                            return Ok(Solved(DictExpr::Marker));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if !self.uni.free_metas(&have_z).is_empty() || !self.uni.free_metas(&need_z).is_empty() {
                    return Ok(Ambiguous);
                }
                if let (Some(h), Some(n)) = (
                    Checker::optic_kind_name(&have_z),
                    Checker::optic_kind_name(&need_z),
                ) {
                    if Checker::optic_is_subkind(h, n) {
                        return Ok(Solved(DictExpr::Marker));
                    }
                    let have_disp = Checker::optic_display_kind(h);
                    let need_disp = Checker::optic_display_kind(n);
                    if let Some((facts, _)) = self
                        .checker
                        .optic_span_provenances
                        .get(&(span.line(), span.col()))
                    {
                        if let Some(weak) = facts.iter().rfind(|f| !Checker::optic_is_subkind(f.new_kind, n)) {
                            return Err(InternalSolveErr::plain(Error::at(
                                weak.span,
                                format!(
                                    "optic has kind `{have_disp}`, not `{need_disp}`: `{}` ({})",
                                    weak.seg_text, weak.reason
                                ),
                            )));
                        }
                    }
                    return Err(InternalSolveErr::plain(Error::at(
                        span,
                        format!(
                            "optic has kind `{have_disp}`, which cannot be used as `{need_disp}`"
                        ),
                    )));
                }
                return Err(InternalSolveErr::plain(Error::at(
                    span,
                    crate::diagnostic!("optic kind `{}` does not satisfy `{}`", have_z, need_z),
                )));
            }
        }
        // Collection literals default their container when nothing else
        // determines it (surface grammar local amendments section 10):
        // `[..]` unconstrained is a `List`, `{..}` a `Map`.
        if class == crate::known::FROM_LIST && wanted_z.args.len() == 2 {
            if matches!(self.uni.zonk(&wanted_z.args[0]), Ty::Meta(_)) {
                let list = Ty::Adt(crate::known::LIST.into(), vec![wanted_z.args[1].clone()]);
                self.uni
                    .unify(&wanted_z.args[0], &list)
                    .map_err(|m| Error::at(span, m))?;
            }
        } else if class == crate::known::FROM_MAP && wanted_z.args.len() == 3 {
            if matches!(self.uni.zonk(&wanted_z.args[0]), Ty::Meta(_)) {
                let map = Ty::Adt(
                    crate::known::MAP.into(),
                    vec![wanted_z.args[1].clone(), wanted_z.args[2].clone()],
                );
                self.uni
                    .unify(&wanted_z.args[0], &map)
                    .map_err(|m| Error::at(span, m))?;
            }
        }
        let wanted_z = self.uni.zonk_class(wanted);
        let wanted_app = Ty::Adt(class.clone().into(), wanted_z.args.clone());
        let mut matches: Vec<MatchCand> = Vec::new();
        let mut open_rule = false;
        let mut blocked_prefix = None;
        let mut rigid_goal = None;
        // Candidate trials run inside `outer`. Every trial is rolled back
        // after its candidate is measured, so between trials the store only
        // gains the candidates' fresh instance parameters. The counters
        // let the winner be replayed on exactly the store its trial saw.
        let outer = self.uni.snapshot();
        let (mut fresh_types, mut fresh_props, mut fresh_idxs, mut fresh_rows) = (0usize, 0usize, 0usize, 0usize);
        let mut fresh_reg_counter = 0usize;
        // The searched bucket is a dependency (design/compilation-speed.md
        // section 3, "negative lookups are dependencies"): record it before
        // the trials so a search that finds nothing is recorded exactly
        // like one that finds a candidate. The head comes from the wanted
        // class application; an undetermined head records `*`, which makes
        // the dependency coarser rather than absent.
        let bucket_head = wanted_z
            .args
            .first()
            .map(|t| self.uni.zonk(t).to_string())
            .and_then(|t| crate::driver::query::head_symbol(&t))
            .unwrap_or_else(|| "*".to_string());
        self.record_search(&class, &bucket_head);
        if let Some(idxs) = self.checker.resolution_class_indices(&class) {
            for &i in idxs {
                if !self.checker.resolution_instances()[i].implicit && Some(i) != self.checker.self_instance
                {
                    continue;
                }
                // A parameterized module's declared instance needs its
                // module's parameters: it resolves only inside that module,
                // where the parameters are the definition's leading
                // dictionary binders (module parameters as module
                // arguments). Each instantiation publishes its own copy.
                if self.checker.resolution_instances()[i].base
                    && self.checker.resolution_instances()[i].module != self.checker.current_module
                    && Some(i) != self.checker.self_instance
                {
                    continue;
                }
                let inst = &self.checker.resolution_instances()[i];
                // Only an explicit lexical supply can enable the named ladder.
                if inst.resolve_ladder.is_some() && inst.name.trim_start_matches("__fallback").starts_with("__selected__resolve_") {
                    let Some(InstCtx::Dict(_, marker)) = inst.ctx.first() else { continue };
                    if !scope.iter().any(|(_, given)| given == marker) { continue; }
                }
                // One-way match: the instance's parameters become fresh
                // metavariables and the target is unified with the wanted
                // class application in a trial scope, so a candidate that
                // fails leaves no bindings. A wanted metavariable is
                // determined by the unique matching instance, which is what
                // fixes literal types (primitive types specification,
                // section 7). Predicate parameters (`refined p T`'s `p`)
                // become proposition metavariables and bind by proposition
                // unification in the lattice match.
                let prop_params = Checker::prop_param_names(&inst.params, &inst.target);
                let mut fresh: HashMap<String, Ty> = HashMap::new();
                let mut fresh_r: HashMap<String, RowTail> = HashMap::new();
                let mut fresh_regs: HashMap<String, String> = HashMap::new();
                let fresh_before = (fresh_types, fresh_props, fresh_idxs, fresh_rows);
                for p in &inst.params {
                    fresh.insert(
                        p.clone(),
                        if prop_params.contains(p) {
                            fresh_props += 1;
                            self.uni.fresh_prop()
                        } else {
                            fresh_types += 1;
                            self.uni.fresh()
                        },
                    );
                }
                for (p, _) in &inst.val_params {
                    fresh_idxs += 1;
                    fresh.insert(p.clone(), self.uni.fresh_idx());
                }
                for p in &inst.prop_params {
                    fresh_props += 1;
                    fresh.insert(p.clone(), self.uni.fresh_prop());
                }
                for r in &inst.row_params {
                    fresh_rows += 1;
                    fresh_r.insert(r.clone(), self.uni.fresh_row().tail);
                }
                for r in &inst.region_params {
                    fresh_reg_counter += 1;
                    let fr = format!("{r}#d{depth}_{fresh_reg_counter}");
                    self.uni.note_flex_region(fr.as_str());
                    fresh_regs.insert(r.clone(), fr);
                }
                let target = Checker::subst_full_class(&inst.target, &fresh, &fresh_r, &fresh_regs);
                let trial = self.uni.snapshot();
                let target_app = Ty::Adt(class.clone().into(), target.args.clone());
                // Structural matching first (the ordinary case), then the
                // refinement lattice: a head at `refined h` serves every
                // want whose predicate implies `h` (the value weakens to
                // the head), and a plain head serves refined wants (the
                // container's methods at the point).
                let matched = self.uni.unify(&target_app, &wanted_app).is_ok()
                    || self.uni.with_mut(|u| {
                        self.checker
                            .lattice_match_for_class(&class, &target.args, &wanted_z.args, u)
                    });
                if !matched {
                    self.uni.rollback_to(trial);
                    // A rigid `a` does not unify with Int, but an eventual
                    // caller can instantiate it to Int. Direct overrides
                    // precede every ladder clause.
                    if *rigid_goal.get_or_insert_with(|| wanted_app.mentions_rigid_parameter())
                        && !self.uni.with_ref(|u| u.class_apart(&inst.target, &inst.params, &wanted_z))
                    {
                        let priority = resolution_priority(inst);
                        blocked_prefix = Some(priority.min(blocked_prefix.unwrap_or(priority)));
                    }
                    continue;
                }
                // A candidate whose target leaves an instance parameter
                // bound only to an UNDETERMINED metavariable is not
                // applicable to THIS want; it is not a malformed
                // instance. `Eq (Down a)` structurally matches a want
                // `Eq ?x` (from an unannotated literal, say) by binding
                // `?x := Down ?a`, which determines nothing, and the
                // wanted type is meant to come from the context (literal
                // defaulting, D7) rather than from an instance chosen
                // here. Skipping the candidate lets a later candidate or
                // the deferral below handle the want; erroring here
                // aborted the whole obligation as soon as any instance
                // with a parameter sat earlier in the family than the
                // nullary instance that used to answer it.
                let mut sub = HashMap::new();
                let mut determined = true;
                for p in inst
                    .params
                    .iter()
                    .chain(inst.val_params.iter().map(|(n, _)| n))
                    .chain(inst.prop_params.iter())
                {
                    let t = self.uni.zonk(&fresh[p]);
                    if t == fresh[p] {
                        determined = false;
                        break;
                    }
                    sub.insert(p.clone(), t);
                }
                if !determined {
                    // A premise may still determine a private parameter.
                    // Keep the open goal suspended instead of committing
                    // a competing nullary head before the join runs.
                    open_rule |= !inst.ctx.is_empty()
                        && inst.ctx.iter().all(|c| matches!(c, InstCtx::Dict(..)));
                    self.uni.rollback_to(trial);
                    continue;
                }
                let plausible = inst.resolve_ladder.is_none()
                    || self.ladder_context_possible(scope, inst, &sub, &fresh_r, &fresh_regs);
                if !plausible {
                    self.uni.rollback_to(trial);
                    continue;
                }
                let mut apart_ok = true;
                let mut apart_defer = false;
                for item in &inst.ctx {
                    if let InstCtx::Dict(_, req_cls) = item {
                        if req_cls.class == "Apart" && req_cls.args.len() == 2 {
                            let rc = Checker::subst_full_class(req_cls, &sub, &fresh_r, &fresh_regs);
                            let sz = self.uni.zonk(&rc.args[0]);
                            let tz = self.uni.zonk(&rc.args[1]);
                            let lex_ok = scope.iter().any(|(_, binder)| {
                                let bz = self.uni.zonk_class(binder);
                                if bz.class == "Apart" && bz.args.len() == 2 {
                                    let a0 = self.uni.zonk(&bz.args[0]);
                                    let a1 = self.uni.zonk(&bz.args[1]);
                                    (a0 == sz && a1 == tz) || (a0 == tz && a1 == sz)
                                } else {
                                    false
                                }
                            });
                            let syn_ok = lex_ok || self.uni.with_ref(|u| u.tys_apart(&sz, &tz));
                            if !syn_ok {
                                apart_ok = false;
                                let sb = self.checker.strip_outer_refine_ty(&sz);
                                let tb = self.checker.strip_outer_refine_ty(&tz);
                                if (!self.uni.free_metas(&sz).is_empty()
                                    || !self.uni.free_metas(&tz).is_empty())
                                    && sb != tb
                                {
                                    apart_defer = true;
                                }
                                break;
                            }
                        }
                    }
                }
                if apart_defer {
                    self.uni.rollback_to(trial);
                    self.uni.rollback_to(outer);
                    return Ok(Ambiguous);
                }
                if !apart_ok {
                    self.uni.rollback_to(trial);
                    continue;
                }
                let mut cond = self.uni.with_ref(|u| self.checker.head_cond(&target.args, u));
                for item in &inst.ctx {
                    if let InstCtx::Oblig(PropOblig::Pred(p)) = item {
                        // A constraint-form instance's applicability
                        // condition is its obligation set (ordered by the
                        // same implication lattice).
                        let p = Checker::subst_prop_full(p, &sub, &fresh_r, &fresh_regs);
                        let p = self.uni.resolve_prop(&p);
                        cond = Some(match cond {
                            None => p,
                            Some(q) => PTerm::And(Box::new(q), Box::new(p)),
                        });
                    }
                }
                self.uni.rollback_to(trial);
                matches.push(MatchCand {
                    idx: i,
                    sub,
                    fresh,
                    fresh_rows: fresh_r,
                    fresh_regs,
                    fresh_before,
                    cond,
                    generic_head: !prop_params.is_empty() || !inst.prop_params.is_empty(),
                });
            }
        }
        if open_rule && scope.is_empty()
            && check_dictionary_answers::eligible(self.checker, &self.uni)
            && WaitingGoals::key(&self.uni, &wanted_z).is_some()
        {
            self.uni.rollback_to(outer);
            return Ok(Ambiguous);
        }
        if matches.is_empty() {
            if class == "Compose" {
                if let [f_arg, g_arg] = wanted_z.args.as_slice() {
                    let f_z = self.uni.zonk(f_arg);
                    let g_z = self.uni.zonk(g_arg);
                    if matches!(f_z, Ty::Meta(_)) || matches!(g_z, Ty::Meta(_)) {
                        self.uni.commit(outer);
                        return Ok(Ambiguous);
                    }
                    match (&f_z, &g_z) {
                        (Ty::Adt(id1, a1), Ty::Adt(id2, a2))
                            if id1.as_str() == "IxOptic" && id2.as_str() == "IxOptic" =>
                        {
                            if let (Some(k1), Some(k2)) = (a1.first(), a2.first()) {
                                let k1z = self.uni.zonk(k1);
                                let k2z = self.uni.zonk(k2);
                                if !self.uni.free_metas(&k1z).is_empty()
                                    || !self.uni.free_metas(&k2z).is_empty()
                                {
                                    self.uni.commit(outer);
                                    return Ok(Ambiguous);
                                }
                                if let (Some(n1), Some(n2)) = (
                                    Checker::optic_kind_name(&k1z),
                                    Checker::optic_kind_name(&k2z),
                                ) {
                                    if Checker::optic_join_kind(n1, n2).is_some() {
                                        if let (Some(a1_in), Some(b1_out), Some(s2_in), Some(t2_out)) =
                                            (a1.get(4), a1.get(5), a2.get(2), a2.get(3))
                                        {
                                            if self.uni.unify(a1_in, s2_in).is_err()
                                                || self.uni.unify(b1_out, t2_out).is_err()
                                            {
                                                self.uni.commit(outer);
                                                return Err(InternalSolveErr::plain(Error::at(
                                                    span,
                                                    format!(
                                                        "cannot compose incompatible optics `{}` and `{}`",
                                                        self.uni.zonk(f_arg),
                                                        self.uni.zonk(g_arg),
                                                    ),
                                                )));
                                            }
                                        }
                                        self.uni.commit(outer);
                                        return Ok(Solved(DictExpr::Marker));
                                    }
                                    self.uni.commit(outer);
                                    return Err(InternalSolveErr::plain(Error::at(
                                        span,
                                        format!(
                                            "cannot compose {} optic with {} optic",
                                            Checker::optic_display_kind(n1),
                                            Checker::optic_display_kind(n2),
                                        ),
                                    )));
                                }
                            }
                        }
                        (Ty::Adt(id1, a1), Ty::Fun(ga, fm, fe, _)) if id1.as_str() == "IxOptic" => {
                            if let (Some(k1), Some(s), Some(t), Some(a), Some(b)) =
                                (a1.first(), a1.get(2), a1.get(3), a1.get(4), a1.get(5))
                            {
                                if let Err(msg) = self.uni.unify_rows(fe, &EffRow::pure()) {
                                    self.uni.rollback_to(outer);
                                    return Err(InternalSolveErr::plain(Error::at(span, msg)));
                                }
                                if let Err(msg) = crate::types::unify_mults(*fm, Mult::Many) {
                                    self.uni.rollback_to(outer);
                                    return Err(InternalSolveErr::plain(Error::at(span, msg)));
                                }
                                if self.uni.unify(s, t).is_err()
                                    || self.uni.unify(a, b).is_err()
                                    || self.uni.unify(a, ga).is_err()
                                {
                                    self.uni.rollback_to(outer);
                                    return Err(InternalSolveErr::plain(Error::at(
                                        span,
                                        crate::diagnostic!(
                                            "cannot compose incompatible optics `{}` and `{}`",
                                            self.uni.zonk(f_arg),
                                            self.uni.zonk(g_arg),
                                        ),
                                    )));
                                }
                                let k1z = self.uni.zonk(k1);
                                if !self.uni.free_metas(&k1z).is_empty() {
                                    self.uni.commit(outer);
                                    return Ok(Ambiguous);
                                }
                                if let Some(n1) = Checker::optic_kind_name(&k1z) {
                                    if Checker::optic_join_kind(n1, "K_Getter").is_none() {
                                        self.uni.commit(outer);
                                        return Err(InternalSolveErr::plain(Error::at(
                                            span,
                                            format!(
                                                "cannot compose {} optic with plain function (Getter)",
                                                Checker::optic_display_kind(n1),
                                            ),
                                        )));
                                    }
                                }
                                self.uni.commit(outer);
                                return Ok(Solved(DictExpr::Marker));
                            }
                        }
                        (Ty::Fun(_, m1, e1, res1), Ty::Fun(arg2, m2, e2, _)) => {
                            if let Err(msg) = self.uni.unify_rows(e1, e2) {
                                self.uni.rollback_to(outer);
                                return Err(InternalSolveErr::plain(Error::at(span, msg)));
                            }
                            if let Err(msg) = crate::types::unify_mults(*m1, Mult::Many) {
                                self.uni.rollback_to(outer);
                                return Err(InternalSolveErr::plain(Error::at(span, msg)));
                            }
                            if let Err(msg) = crate::types::unify_mults(*m2, Mult::Many) {
                                self.uni.rollback_to(outer);
                                return Err(InternalSolveErr::plain(Error::at(span, msg)));
                            }
                            if self.uni.unify(res1, arg2).is_ok() {
                                self.uni.commit(outer);
                                return Ok(Solved(DictExpr::Marker));
                            }
                        }
                        _ => {}
                    }
                }
            }
            self.uni.commit(outer);
            if let Some(labels) = wanted_z.class.rsplit('.').next().and_then(|c| c.strip_prefix("View$")) {
                if let Some((record, types)) = wanted_z.args.split_first() {
                    let fields = labels.split('$').zip(types)
                        .map(|(name, ty)| format!("{name}: {ty}")).collect::<Vec<_>>().join(", ");
                    return Err(InternalSolveErr::plain(Error::at(
                        span,
                        format!("shape mismatch: {record} must expose {{ {fields} }}"),
                    )));
                }
            }
            return Err(InternalSolveErr::plain(Error::at(
                span,
                crate::diagnostic!(
                    "no instance for {}{}",
                    wanted_z,
                    self.uni.with_ref(|u| undetermined_hint(u, &wanted_z))
                ),
            )));
        }
        // `resolve instance` ladders: explicit coherent instances win at
        // priority 0; otherwise the ladder clauses are tried in declaration
        // order. Regular instances keep the lattice coherence selection.
        let any_regular = matches
            .iter()
            .any(|m| self.checker.resolution_instances()[m.idx].resolve_ladder.is_none());
        let ladder_mode = !any_regular;
        if any_regular {
            matches.retain(|m| self.checker.resolution_instances()[m.idx].resolve_ladder.is_none());
        } else {
            matches.sort_by_key(|m| resolution_priority(&self.checker.resolution_instances()[m.idx]));
            let winner = resolution_priority(&self.checker.resolution_instances()[matches[0].idx]);
            if blocked_prefix.is_some_and(|priority| priority < winner) {
                self.uni.rollback_to(outer);
                return Err(InternalSolveErr::plain(Error::at(span, crate::diagnostic!(
                    "resolve instance prefix is not apart for {}; require the dictionary as a constraint", wanted_z
                ))));
            }
        }
        let pick = if ladder_mode {
            Some(0)
        } else {
            // Most-specific lattice resolution (refinement types design,
            // "instance heads at refinements"): among the candidates whose
            // heads the want matches, the strongest head condition wins (the
            // implication lattice); a predicate-parameterized head (the
            // generic transfer) loses a tie to a stated head. Incomparable
            // strongest candidates have no winner: the coherence error.
            let stronger = |a: &Option<PTerm>, b: &Option<PTerm>| {
                Checker::cond_implies(a, b) && !Checker::cond_implies(b, a)
            };
            let maximal: Vec<usize> = (0..matches.len())
                .filter(|&c| {
                    !(0..matches.len()).any(|o| o != c && stronger(&matches[o].cond, &matches[c].cond))
                })
                .collect();
            let mut classes: Vec<Vec<usize>> = Vec::new();
            for &c in &maximal {
                match classes
                    .iter_mut()
                    .find(|cl| Checker::cond_implies(&matches[c].cond, &matches[cl[0]].cond))
                {
                    Some(cl) => cl.push(c),
                    None => classes.push(vec![c]),
                }
            }
            let ground = self.uni.free_metas(&wanted_app).is_empty();
            let ambiguous = if classes.len() > 1 {
                if !ground {
                    self.uni.commit(outer);
                    return Ok(Ambiguous);
                }
                let a = &self.checker.resolution_instances()[matches[classes[0][0]].idx];
                let b = &self.checker.resolution_instances()[matches[classes[1][0]].idx];
                let refinement = wanted_z
                    .args
                    .iter()
                    .find_map(|t| self.checker.refine_view(t))
                    .map(|v| v.pred);
                let point: &dyn crate::spelling::Spell = match &refinement {
                    Some(pred) => pred,
                    None => &wanted_z,
                };
                self.uni.commit(outer);
                return Err(InternalSolveErr::plain(Error::at(
                    span,
                    crate::diagnostic!(
                        "coherence: instances `{}` (head {}) and `{}` (head {}) are incomparable constrained instances, and both match this refinement ({}) (the coherence rule: a use at a common refinement needs one most-specific instance; state one head with a predicate implying the other)",
                        a.name, a.target, b.name, b.target, point
                    ),
                )));
            } else {
                let class = &classes[0];
                let stated: Vec<usize> = class
                    .iter()
                    .copied()
                    .filter(|&c| !matches[c].generic_head)
                    .collect();
                match stated.as_slice() {
                    [only] => Some(*only),
                    [] if class.len() == 1 => Some(class[0]),
                    _ => None,
                }
            };
            match ambiguous {
                Some(p) => Some(p),
                None => {
                    self.uni.commit(outer);
                    return Ok(Ambiguous);
                }
            }
        };
        let pick = match pick {
            Some(p) => p,
            None => {
                self.uni.commit(outer);
                return Ok(Ambiguous);
            }
        };
        let cand = &matches[pick];
        let (idx, sub) = (cand.idx, cand.sub.clone());
        // A unique match that leaves an instance parameter bound
        // only to an undetermined literal defers to literal
        // defaulting (decision D7): `[1]` with no other constraint
        // is a `List Int`, not an unsolved literal type.
        let lits = self.literal_metas();
        let undetermined = sub
            .values()
            .any(|t| matches!(t, Ty::Meta(m) if lits.contains(&EitherMeta::Type(*m))));
        if undetermined {
            self.uni.commit(outer);
            return Ok(Ambiguous);
        }
        let (ctx, base_id, base) = {
            let inst = &self.checker.resolution_instances()[idx];
            (inst.ctx.clone(), inst.base_id.clone(), inst.base)
        };
        // Replay the winner: drop every allocation and binding since
        // `outer`, allocate as many instance parameters as existed when
        // the winner's trial ran (its own last, in the same order, so they
        // get the same ids), and redo its deterministic match.
        self.uni.rollback_to(outer);
        // The winner's context is solved under this snapshot: a context
        // want the binding's other obligations have not determined yet
        // (`Eq a` for `Eq (List a)` while a field access still decides
        // `a`) undoes the selection and leaves the want to the fixpoint.
        let selection = self.uni.snapshot();
        let (types_before, props_before, idxs_before, rows_before) = cand.fresh_before;
        for _ in 0..types_before {
            self.uni.fresh();
        }
        for _ in 0..props_before {
            self.uni.fresh_prop();
        }
        for _ in 0..idxs_before {
            self.uni.fresh_idx();
        }
        for _ in 0..rows_before {
            self.uni.fresh_row();
        }
        {
            let inst = &self.checker.resolution_instances()[idx];
            let prop_params = Checker::prop_param_names(&inst.params, &inst.target);
            for p in &inst.params {
                let meta = if prop_params.contains(p) { self.uni.fresh_prop() } else { self.uni.fresh() };
                debug_assert!(meta == cand.fresh[p], "replayed instance parameter ids match the trial's");
            }
            for (p, _) in &inst.val_params {
                let meta = self.uni.fresh_idx();
                debug_assert!(meta == cand.fresh[p], "replayed instance val parameter ids match the trial's");
            }
            for p in &inst.prop_params {
                let meta = self.uni.fresh_prop();
                debug_assert!(meta == cand.fresh[p], "replayed instance prop parameter ids match the trial's");
            }
            for r in &inst.row_params {
                let meta = self.uni.fresh_row().tail;
                debug_assert!(meta == cand.fresh_rows[r], "replayed instance row parameter ids match the trial's");
            }
            for r in &inst.region_params {
                self.uni.note_flex_region(cand.fresh_regs[r].as_str());
            }
            let target = Checker::subst_full_class(&inst.target, &cand.fresh, &cand.fresh_rows, &cand.fresh_regs);
            let target_app = Ty::Adt(class.clone().into(), target.args.clone());
            let matched = self.uni.unify(&target_app, &wanted_app).is_ok()
                || self.uni.with_mut(|u| {
                    self.checker
                        .lattice_match_for_class(&class, &target.args, &wanted_z.args, u)
                });
            debug_assert!(matched, "replaying the winning candidate's match succeeds");
        }
        let mut sub_row_exprs: HashMap<String, EffRow> = HashMap::new();
        for (r, tail) in &cand.fresh_rows {
            let resolved = self.uni.with_ref(|u| {
                u.resolve_row(&EffRow {
                    labels: Vec::new(),
                    tail: tail.clone(),
                })
            });
            sub_row_exprs.insert(r.clone(), resolved);
        }
        let mut sub_regs: HashMap<String, String> = HashMap::new();
        for (r, fr) in &cand.fresh_regs {
            let resolved = self.uni.with_ref(|u| u.resolve_region(fr.as_str()).to_string());
            sub_regs.insert(r.clone(), resolved);
        }
        let mut subs = Vec::new();
        // The module's own instance dictionary closes over the
        // module's parameters (the definition's leading binders).
        if base {
            for (_, l, _) in &self.checker.cur_mod_params {
                subs.push(DictExpr::Binder(B::from(*l)));
            }
        }
        let mut obligs: Vec<PropOblig> = Vec::new();
        let mut container: Option<GlobalId> = None;
        let mut subdicts: Vec<(String, Vec<Ty>)> = Vec::new();
        let mut premises = Vec::new();
        for item in &ctx {
            let c = match item {
                InstCtx::Dict(_, c) => Checker::subst_class_namespaces_rows(
                    c,
                    &sub,
                    &cand.fresh_rows,
                    &sub_row_exprs,
                    &sub_regs,
                    &HashMap::new(),
                ),
                InstCtx::Oblig(o) => {
                    obligs.push(match o {
                        PropOblig::Pred(p) => {
                            PropOblig::Pred(Checker::subst_prop_full(p, &sub, &cand.fresh_rows, &sub_regs))
                        }
                        PropOblig::Preserves { method, pred } => PropOblig::Preserves {
                            method: method.clone(),
                            pred: Checker::subst_prop_full(pred, &sub, &cand.fresh_rows, &sub_regs),
                        },
                    });
                    continue;
                }
            };
            premises.push(c);
        }
        let mut answers: Vec<Option<DictExpr<B>>> = (0..premises.len()).map(|_| None).collect();
        let mut pending: Vec<_> = (0..premises.len()).collect();
        let mut waiting = WaitingGoals::default();
        let share = scope.is_empty() && lits.is_empty() && !self.checker.provisional_declarations;
        // A later premise can fix an earlier argument. Keep the selected
        // head alive while that work proceeds, preserving evidence order
        // independently of the order in which answers become available.
        while !pending.is_empty() {
            let mut progress = false;
            let mut stalled = Vec::new();
            let mut cycle = None;
            for slot in pending {
                let c = &premises[slot];
                if share && waiting.attach(&self.uni, c, slot) { continue; }
                let trial = self.uni.snapshot();
                match self.solve_core(c, scope, depth + 1, span) {
                    Ok(Solved(answer)) => {
                        self.uni.commit(trial);
                        answers[slot] = Some(answer);
                        progress = true;
                    }
                    Ok(Ambiguous) => {
                        self.uni.rollback_to(trial);
                        if !share || !waiting.suspend(&self.uni, c, slot) {
                            stalled.push(slot);
                        }
                    }
                    Err(error) if error.cycle_root.is_some() && share && WaitingGoals::key(&self.uni, c).is_some() => {
                        self.uni.rollback_to(trial);
                        cycle.get_or_insert(error);
                        stalled.push(slot);
                    }
                    Err(error) => {
                        self.uni.rollback_to(trial);
                        self.uni.rollback_to(selection);
                        return Err(error);
                    }
                }
            }
            waiting.wake(&self.uni, |slot| &premises[slot], &mut stalled);
            if !progress || (stalled.is_empty() && !waiting.generators.is_empty()) {
                waiting.drain(&mut stalled);
                if share && !stalled.is_empty() {
                    let goals: Vec<_> = stalled.iter().map(|&i| premises[i].clone()).collect();
                    if check_dictionary_answers::improve(self.checker, &mut self.uni, &goals, &mut self.searches) {
                        pending = stalled;
                        continue;
                    }
                }
                self.uni.rollback_to(selection);
                return match cycle {
                    Some(error) => Err(error),
                    None => Ok(Ambiguous),
                };
            }
            pending = stalled;
        }
        for (c, answer) in premises.into_iter().zip(answers) {
            let d = answer.expect("all prerequisite consumers resumed");
            // A sub-dictionary is applied inside the
            // outer instance's methods, never at a call
            // the caller sees: an instance whose methods
            // carry obligations over their own arguments
            // cannot serve one.
            if let DictExpr::Instance(id, _, _) = &d {
                if let Some(si) = self
                    .checker
                    .resolution_instances()
                    .iter()
                    .find(|i| i.base_id == *id && !i.method_obligs.is_empty())
                {
                    let cz = self.uni.zonk_class(&c);
                    self.uni.rollback_to(selection);
                    return Err(InternalSolveErr::plain(Error::at(
                        span,
                        Checker::method_oblig_refusal(si, &cz),
                    )));
                }
            }
            // The generic transfer's rep-identity
            // dictionary is the container's: the same-class
            // sub-dictionary names its owner for the law
            // rows.
            if container.is_none() && c.class == class {
                if let DictExpr::Instance(id, _, _) = &d {
                    container = Some(id.clone());
                }
            }
            subdicts.push((c.class.clone(), c.args.clone()));
            subs.push(d);
        }
        self.uni.commit(selection);
        let inst_info = self.checker.resolution_instances()[idx].clone();
        self.transfers.push(DictionaryTransfer {
            instance: idx,
            obligs,
            container,
            wanted: wanted.clone(),
            subdicts,
            span,
        });
        // The dictionary's class vector ranges over the instance's
        // own parameters, as the match bound them.
        let tys: Vec<Ty> = inst_info
            .params
            .iter()
            .map(|p| sub.get(p).cloned().unwrap_or(Ty::Unit))
            .collect();
        Ok(Solved(DictExpr::Instance(base_id, subs, tys)))
    }
}

#[cfg(test)]
mod tabled_dict_tests {
    use super::*;

    fn mk_instance(
        module: &str,
        name: &str,
        params: Vec<&str>,
        ctx_classes: Vec<ClassApp>,
        target: ClassApp,
    ) -> InstanceInfo {
        InstanceInfo {
            module: module.to_string(),
            name: name.to_string(),
            base_id: GlobalId::from_parts(module, name),
            base: false,
            implicit: true,
            resolve_ladder: None,
            resolve_rank: 0,
            params: params.into_iter().map(String::from).collect(),
            val_params: Vec::new(),
            prop_params: Vec::new(),
            row_params: Vec::new(),
            region_params: Vec::new(),
            ctx: ctx_classes
                .into_iter()
                .enumerate()
                .map(|(i, c)| InstCtx::Dict(format!("d{i}"), c))
                .collect(),
            target,
            method_obligs: Vec::new(),
            method_contracts: Vec::new(),
        }
    }

    fn register_inst(checker: &mut Checker, inst: InstanceInfo) {
        let idx = checker.instance_list.len();
        let class = inst.target.class.to_string();
        let name = inst.name.clone();
        checker.instance_list.push(inst);
        checker.instances.entry(class).or_default().push(idx);
        checker.instances_by_name.entry(name).or_default().push(idx);
    }

    fn unary(class: &str, ty: Ty) -> ClassApp {
        ClassApp { class: class.into(), args: vec![ty] }
    }

    #[test]
    fn mutually_recursive_generators_drain_more_than_4096_jobs() {
        let mut checker = Checker::new();
        let value = |n: usize| Ty::Adt(format!("Node{n}").into(), Vec::new());
        let a = Ty::Param("a".into());
        for (lhs, rhs) in [("Path", "Reach"), ("Reach", "Path")] {
            register_inst(&mut checker, mk_instance("M", lhs, vec!["a"],
                vec![unary(rhs, a.clone())], unary(lhs, a.clone())));
        }
        // Every base fact triggers both subscribers, then the duplicate
        // answer must stop propagating around the cycle.
        for n in 0..1200 {
            register_inst(&mut checker, mk_instance("M", &format!("Base{n}"),
                vec![], vec![], unary("Reach", value(n))));
        }
        register_inst(&mut checker, mk_instance("M", "Only", vec![], vec![], unary("End", value(0))));
        let mut uni = ResolverUni::Owned(Unifier::new());
        let x = uni.fresh();
        let goals = [unary("Path", x.clone()), unary("End", x.clone())];
        let before = uni.snapshot();
        let mut searches = Vec::new();
        assert!(check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut searches));
        assert_eq!(uni.zonk(&x), value(0));
        assert_eq!(searches.iter().filter(|(name, _)| name == "Reach").count(), 1);
        uni.rollback_to(before);
        register_inst(&mut checker, mk_instance("M", "Also", vec![], vec![], unary("End", value(1199))));
        assert!(!check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut Vec::new()));
        assert_eq!(uni.zonk(&x), x);
    }

    #[test]
    fn large_fact_join_exhausts_both_domains_before_choosing() {
        let mut checker = Checker::new();
        let value = |n: usize| Ty::Adt(format!("Value{n}").into(), Vec::new());
        // More successful head trials than the recursive worklist budget.
        // The last fact in A is the first in B. Adding a final match must
        // invalidate the unique solution without leaking its substitution.
        for (class, start) in [("A", 0), ("B", 2048)] {
            for n in start..=start + 2048 {
                let name = format!("{class}{n}");
                register_inst(&mut checker, mk_instance("M", &name, vec![], vec![], unary(class, value(n))));
            }
        }
        let mut uni = ResolverUni::Owned(Unifier::new());
        let x = uni.fresh();
        let goals = [unary("A", x.clone()), unary("B", x.clone())];
        let before = uni.snapshot();
        let mut searches = Vec::new();
        assert!(check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut searches));
        assert_eq!(uni.zonk(&x), value(2048));
        assert_eq!(searches.len(), 2);
        uni.rollback_to(before);
        register_inst(&mut checker, mk_instance("M", "Late", vec![], vec![], unary("B", value(0))));
        assert!(!check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut Vec::new()));
        assert_eq!(uni.zonk(&x), x);
    }

    #[test]
    fn independent_sibling_goals_do_not_consume_recursion_depth() {
        let mut checker = Checker::new();
        let mut uni = ResolverUni::Owned(Unifier::new());
        let mut goals = Vec::new();
        for n in 0..96 {
            let name = format!("C{n}");
            register_inst(&mut checker, mk_instance("M", &name, vec![], vec![], unary(&name, Ty::Int)));
            goals.push(unary(&name, uni.fresh()));
        }
        assert!(check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut Vec::new()));
        assert!(goals.iter().all(|goal| uni.zonk(&goal.args[0]) == Ty::Int));
    }

    #[test]
    fn finite_domains_join_in_the_callers_slot_order() {
        let mut checker = Checker::new();
        let pair = |class: &str, x, y| ClassApp { class: class.into(), args: vec![x, y] };
        for (class, x, y) in [("A", Ty::Int, Ty::Bool), ("B", Ty::Bool, Ty::Int),
                              ("A", Ty::Nat, Ty::Int), ("B", Ty::Nat, Ty::Int)] {
            let name = format!("{class}{}", checker.instance_list.len());
            register_inst(&mut checker, mk_instance("M", &name, vec![], vec![], pair(class, x, y)));
        }
        let mut uni = ResolverUni::Owned(Unifier::new());
        let (x, y) = (uni.fresh(), uni.fresh());
        let goals = [pair("A", x.clone(), y.clone()), pair("B", y.clone(), x.clone())];
        let mut searches = Vec::new();
        assert!(check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut searches));
        assert_eq!(uni.zonk(&x), Ty::Int);
        assert_eq!(uni.zonk(&y), Ty::Bool);
        assert_eq!(searches.len(), 2);
    }

    #[test]
    fn one_generator_serves_independent_slots_and_replays_earlier_answers() {
        let mut checker = Checker::new();
        for (name, ty) in [("A", Ty::Int), ("B", Ty::Bool)] {
            register_inst(&mut checker, mk_instance("M", name, vec![], vec![], unary("Choose", ty)));
        }
        let pair = |x, y| ClassApp { class: "Pair".into(), args: vec![x, y] };
        register_inst(&mut checker, mk_instance("M", "Only", vec![], vec![], pair(Ty::Int, Ty::Bool)));
        let mut uni = ResolverUni::Owned(Unifier::new());
        let x = uni.fresh();
        let y = uni.fresh();
        let goals = [unary("Choose", x.clone()), unary("Choose", y.clone()), pair(x.clone(), y.clone())];
        let mut searches = Vec::new();
        assert!(check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut searches));
        assert_eq!(uni.zonk(&x), Ty::Int);
        assert_eq!(uni.zonk(&y), Ty::Bool);
        assert_eq!(searches.iter().filter(|(c, _)| c == "Choose").count(), 1);
    }

    #[test]
    fn generic_answers_freshen_shared_variables_for_every_delivery() {
        let mut checker = Checker::new();
        let same = |x, y| ClassApp { class: "Same".into(), args: vec![x, y] };
        let a = Ty::Param("a".into());
        register_inst(&mut checker, mk_instance("M", "Refl", vec!["a"], vec![], same(a.clone(), a)));
        register_inst(&mut checker, mk_instance("M", "First", vec![], vec![], unary("First", Ty::Int)));
        register_inst(&mut checker, mk_instance("M", "Next", vec![], vec![], unary("Next", Ty::Bool)));
        let mut uni = ResolverUni::Owned(Unifier::new());
        let (x, y, z, w) = (uni.fresh(), uni.fresh(), uni.fresh(), uni.fresh());
        let goals = [same(x.clone(), y.clone()), same(z.clone(), w.clone()),
            unary("First", x), unary("Next", z)];
        let mut searches = Vec::new();
        assert!(check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut searches));
        assert_eq!(uni.zonk(&y), Ty::Int);
        assert_eq!(uni.zonk(&w), Ty::Bool);
        assert_eq!(searches.iter().filter(|(c, _)| c == "Same").count(), 1);
    }

    #[test]
    fn recursive_subscription_reaches_a_fixed_point_or_discards_the_prefix() {
        let step = |t| Ty::Adt("Step".into(), vec![t]);
        for bounded in [false, true] {
            let mut checker = Checker::new();
            let a = Ty::Param("a".into());
            let mut ctx = vec![unary("Reach", a.clone())];
            if bounded {
                register_inst(&mut checker, mk_instance("M", "Stop", vec![], vec![], unary("Stop", Ty::Int)));
                ctx.push(unary("Stop", a.clone()));
            }
            register_inst(&mut checker, mk_instance("M", "Start", vec![], vec![], unary("Reach", Ty::Int)));
            register_inst(&mut checker, mk_instance("M", "Grow", vec!["a"], ctx, unary("Reach", step(a))));
            register_inst(&mut checker, mk_instance("M", "Limit", vec![], vec![], unary("Limit", step(Ty::Int))));
            let mut uni = ResolverUni::Owned(Unifier::new());
            let x = uni.fresh();
            let goals = [unary("Reach", x.clone()), unary("Limit", x.clone())];
            let mut searches = Vec::new();
            assert_eq!(check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut searches), bounded);
            assert_eq!(searches.iter().filter(|(c, _)| c == "Reach").count(), 1);
            assert_eq!(uni.zonk(&x), if bounded { step(Ty::Int) } else { x });
        }
    }

    #[test]
    fn no_guess_on_a_tie_or_a_missing_answer_and_no_named_instances() {
        let mut checker = Checker::new();
        let mut uni = ResolverUni::Owned(Unifier::new());
        let x = uni.fresh();
        let goals = [unary("Choice", x.clone())];
        let mut named = mk_instance("M", "Named", vec![], vec![], unary("Choice", Ty::Nat));
        named.implicit = false;
        register_inst(&mut checker, named);
        assert!(!check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut Vec::new()));
        assert_eq!(uni.zonk(&x), x);
        for (name, ty) in [("A", Ty::Int), ("B", Ty::Bool)] {
            register_inst(&mut checker, mk_instance("M", name, vec![], vec![], unary("Choice", ty)));
        }
        assert!(!check_dictionary_answers::improve(&checker, &mut uni, &goals, &mut Vec::new()));
        assert_eq!(uni.zonk(&x), x);
    }

    #[test]
    fn alpha_canonicalization_normalizes_metas_and_preserves_ground_distinctions() {
        let mut raw_uni = Unifier::new();
        let m1 = raw_uni.fresh();
        let m2 = raw_uni.fresh();
        let uni = ResolverUni::Owned(raw_uni);

        let a = ClassApp {
            class: "Eq".into(),
            args: vec![Ty::Adt("Pair".into(), vec![m1.clone(), m2.clone()])],
        };
        let b = ClassApp {
            class: "Eq".into(),
            args: vec![Ty::Adt("Pair".into(), vec![m2.clone(), m1.clone()])],
        };
        let c = ClassApp {
            class: "Eq".into(),
            args: vec![Ty::Adt("Pair".into(), vec![m1.clone(), m1])],
        };
        let g = ClassApp {
            class: "Eq".into(),
            args: vec![Ty::Adt("Pair".into(), vec![Ty::Int, Ty::Int])],
        };

        let (ka, ga) = canon_class_app(&uni, &a);
        let (kb, gb) = canon_class_app(&uni, &b);
        let (kc, gc) = canon_class_app(&uni, &c);
        let (kg, gg) = canon_class_app(&uni, &g);

        assert!(!ga && !gb && !gc && gg);
        assert_eq!(ka, kb, "distinct metas in same order alpha-normalize identically");
        assert_ne!(ka, kc, "repeated meta differs from distinct metas");
        assert_ne!(ka, kg);
    }

    #[test]
    fn open_answer_replays_bindings_and_transfers_after_rollback() {
        let mut checker = Checker::new();
        let goal = |ty| ClassApp { class: "Determined".into(), args: vec![Ty::Int, ty] };
        register_inst(&mut checker, mk_instance("M", "DeterminedInt", vec![], vec![], goal(Ty::Bool)));
        let mut r = DictionaryResolver::<LocalId>::new(&checker, ResolverUni::Owned(Unifier::new()));
        let snapshot = r.uni.snapshot();
        let first = r.uni.fresh();
        assert!(matches!(r.solve(&goal(first), &[], 0, ast::Span::new(1, 1)), Ok(Solved(_))));
        r.uni.rollback_to(snapshot);
        let unrelated = r.uni.fresh();
        r.uni.unify(&unrelated, &Ty::Int).unwrap();
        let second = r.uni.fresh();
        let at = ast::Span::new(9, 2);
        assert!(matches!(r.solve(&goal(second.clone()), &[], 0, at), Ok(Solved(_))));
        assert_eq!(r.table.hits, 1);
        assert_eq!(r.uni.zonk(&second), Ty::Bool);
        assert_eq!(r.uni.zonk(&unrelated), Ty::Int);
        let replay = r.transfers.last().unwrap();
        assert_eq!(replay.span, at);
        assert_eq!(replay.wanted.args[1], Ty::Bool);
    }

    #[test]
    fn polymorphic_answer_renames_residual_slots_in_evidence() {
        let mut checker = Checker::new();
        let goal = |ty| ClassApp { class: "Generic".into(), args: vec![Ty::Adt("Box".into(), vec![ty])] };
        register_inst(&mut checker, mk_instance("M", "GenericBox", vec!["a"], vec![], goal(Ty::Param("a".into()))));
        let mut r = DictionaryResolver::<LocalId>::new(&checker, ResolverUni::Owned(Unifier::new()));
        let span = ast::Span::new(1, 1);
        let first = r.uni.fresh();
        assert!(matches!(r.solve(&goal(first.clone()), &[], 0, span), Ok(Solved(_))));
        r.uni.unify(&first, &Ty::Bool).unwrap();
        let second = r.uni.fresh();
        let Ok(Solved(DictExpr::Instance(_, _, params))) = r.solve(&goal(second.clone()), &[], 0, span)
            else { panic!("expected generic instance") };
        assert_eq!(r.table.hits, 1);
        assert_eq!(params, vec![second.clone()]);
        r.uni.unify(&second, &Ty::Int).unwrap();
        assert_eq!(r.uni.zonk(&first), Ty::Bool);
    }

    #[test]
    fn suspended_prerequisites_resume_in_evidence_order() {
        let mut checker = Checker::new();
        let goal = |class: &str, ty| ClassApp { class: class.into(), args: vec![ty] };
        let a = Ty::Param("a".into());
        register_inst(&mut checker, mk_instance("M", "ChooseInt", vec![], vec![], goal("Choose", Ty::Int)));
        register_inst(&mut checker, mk_instance("M", "ChooseBool", vec![], vec![], goal("Choose", Ty::Bool)));
        register_inst(&mut checker, mk_instance("M", "DecideInt", vec![], vec![], goal("Decide", Ty::Int)));
        register_inst(&mut checker, mk_instance("M", "Resume", vec!["a"],
            vec![goal("Choose", a.clone()), goal("Choose", a.clone()), goal("Decide", a.clone())],
            goal("Root", Ty::Adt("Box".into(), vec![a]))));
        let mut r = DictionaryResolver::<LocalId>::new(&checker, ResolverUni::Owned(Unifier::new()));
        let slot = r.uni.fresh();
        let root = goal("Root", Ty::Adt("Box".into(), vec![slot.clone()]));
        let result = r.solve(&root, &[], 0, ast::Span::new(1, 1)).unwrap();
        let Solved(DictExpr::Instance(_, args, _)) = result else { panic!("root did not resume") };
        assert_eq!(r.uni.zonk(&slot), Ty::Int);
        let ids: Vec<_> = args.iter().map(|arg| match arg {
            DictExpr::Instance(id, _, _) => id.as_str(),
            _ => panic!("missing evidence"),
        }).collect();
        assert_eq!(ids, ["M.ChooseInt", "M.ChooseInt", "M.DecideInt"]);
        assert!(r.table.hits > 0);
    }

    #[test]
    fn diamond_hierarchy_hits_table_and_resolves_in_linear_steps() {
        let mut checker = Checker::new();
        register_inst(
            &mut checker,
            mk_instance("M", "C0Int", vec![], vec![], ClassApp { class: "C0".into(), args: vec![Ty::Int] }),
        );
        for level in 1..=14 {
            let prev = format!("C{}", level - 1);
            let cur = format!("C{level}");
            register_inst(
                &mut checker,
                mk_instance(
                    "M",
                    &format!("{cur}A"),
                    vec!["a"],
                    vec![
                        ClassApp { class: prev.clone().into(), args: vec![Ty::Param("a".into())] },
                        ClassApp { class: prev.into(), args: vec![Ty::Param("a".into())] },
                    ],
                    ClassApp { class: cur.into(), args: vec![Ty::Param("a".into())] },
                ),
            );
        }

        let uni = ResolverUni::Owned(Unifier::new());
        let mut resolver = DictionaryResolver::<LocalId>::new(&checker, uni);
        let span = ast::Span::new(1, 1);
        let res = resolver
            .solve(&ClassApp { class: "C14".into(), args: vec![Ty::Int] }, &[], 0, span)
            .expect("diamond hierarchy must resolve");
        assert!(matches!(res, SolveOutcome::Solved(_)));
        assert_eq!(resolver.table.len(), 15, "C0..C14 tabled exactly once");
        assert_eq!(resolver.table.hits, 14, "each level C1..C14 reuses C(k-1) from the table");
    }

    #[test]
    fn cycle_detection_catches_mutual_branching_cycles_immediately() {
        let mut checker = Checker::new();
        register_inst(
            &mut checker,
            mk_instance(
                "M",
                "InstA",
                vec!["a"],
                vec![
                    ClassApp { class: "LoopB".into(), args: vec![Ty::Param("a".into())] },
                    ClassApp { class: "LoopB".into(), args: vec![Ty::Param("a".into())] },
                ],
                ClassApp { class: "LoopA".into(), args: vec![Ty::Param("a".into())] },
            ),
        );
        register_inst(
            &mut checker,
            mk_instance(
                "M",
                "InstB",
                vec!["a"],
                vec![
                    ClassApp { class: "LoopA".into(), args: vec![Ty::Param("a".into())] },
                    ClassApp { class: "LoopA".into(), args: vec![Ty::Param("a".into())] },
                ],
                ClassApp { class: "LoopB".into(), args: vec![Ty::Param("a".into())] },
            ),
        );

        let uni = ResolverUni::Owned(Unifier::new());
        let mut resolver = DictionaryResolver::<LocalId>::new(&checker, uni);
        let span = ast::Span::new(1, 1);
        let err = resolver
            .solve(&ClassApp { class: "LoopA".into(), args: vec![Ty::Int] }, &[], 0, span)
            .err()
            .expect("mutual cycle must fail immediately");
        assert!(
            err.message.contains("recursive instance cycle") && err.message.contains("->"),
            "unexpected cycle diagnostic: {}",
            err.message
        );
        assert!(resolver.active.is_empty(), "active goal stack must unwind cleanly");
    }

    #[test]
    fn scope_shadowing_keeps_distinct_table_entries() {
        let mut checker = Checker::new();
        register_inst(
            &mut checker,
            mk_instance("M", "ScoreInt", vec![], vec![], ClassApp { class: "Score".into(), args: vec![Ty::Int] }),
        );
        register_inst(
            &mut checker,
            mk_instance(
                "M",
                "ScoreBox",
                vec!["a"],
                vec![ClassApp { class: "Score".into(), args: vec![Ty::Param("a".into())] }],
                ClassApp {
                    class: "Score".into(),
                    args: vec![Ty::Adt("Box".into(), vec![Ty::Param("a".into())])],
                },
            ),
        );

        let uni = ResolverUni::Owned(Unifier::new());
        let mut resolver = DictionaryResolver::<LocalId>::new(&checker, uni);
        let span = ast::Span::new(1, 1);
        let wanted = ClassApp {
            class: "Score".into(),
            args: vec![Ty::Adt("Box".into(), vec![Ty::Int])],
        };

        let Solved(outer_dict) = resolver.solve(&wanted, &[], 0, span).unwrap() else {
            panic!("outer Score (Box Int) must resolve");
        };
        let local_scope = vec![(
            LocalId(7),
            ClassApp {
                class: "Score".into(),
                args: vec![Ty::Int],
            },
        )];
        let Solved(inner_dict) = resolver.solve(&wanted, &local_scope, 0, span).unwrap() else {
            panic!("inner Score (Box Int) must resolve");
        };
        match (&outer_dict, &inner_dict) {
            (DictExpr::Instance(_, os, _), DictExpr::Instance(_, is, _)) => {
                assert!(matches!(os[0], DictExpr::Instance(..)));
                assert!(matches!(is[0], DictExpr::Binder(LocalId(7))));
            }
            _ => panic!("expected Instance dicts"),
        }
    }
}
