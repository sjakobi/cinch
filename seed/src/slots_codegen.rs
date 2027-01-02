//! Emission of the mutable slot units (`crate::slots`). The hot four
//! (length, read, write, take) are inline IR over the `KIND_ARRAY` payload
//! layout (`seed/runtime/src/arrays.rs`): word 0 the element format,
//! word 1 the length, the elements from word 2, eight bytes each for the
//! word formats a slot array always has. A wide scalar occupies an owned
//! two-word box in an object-format slot; its public value boundary remains i128.
use super::*;
use crate::slots::{counted, SlotOp};

/// The payload pointer, the slot index checked against the length, and the
/// slot's address. An index at or past the length traps (code 1).
fn slot_addr(b: &mut Builder) -> String {
    let base = b.reg();
    b.line(&format!("{base} = inttoptr i64 %p0 to ptr"));
    let lenp = b.reg();
    b.line(&format!("{lenp} = getelementptr inbounds i64, ptr {base}, i64 1"));
    let len = b.reg();
    b.line(&format!("{len} = load i64, ptr {lenp}, align 8"));
    let ok = b.reg();
    b.line(&format!("{ok} = icmp ult i64 %p1, {len}"));
    let (lok, lbad) = (b.label(), b.label());
    b.line(&format!("br i1 {ok}, label %{lok}, label %{lbad}"));
    b.start(&lbad);
    b.line("call i64 @cinch_slots_fault(i64 1)");
    b.line("unreachable");
    b.start(&lok);
    let at = b.reg();
    b.line(&format!("{at} = add i64 %p1, 2"));
    let p = b.reg();
    b.line(&format!("{p} = getelementptr inbounds i64, ptr {base}, i64 {at}"));
    p
}

/// Trap (code 2) when a counted word is a hole.
fn not_hole(b: &mut Builder, w: &str, class: Class) {
    if !counted(class) {
        return;
    }
    let z = b.reg();
    b.line(&format!("{z} = icmp eq i64 {w}, 0"));
    let (lok, lbad) = (b.label(), b.label());
    b.line(&format!("br i1 {z}, label %{lbad}, label %{lok}"));
    b.start(&lbad);
    b.line("call i64 @cinch_slots_fault(i64 2)");
    b.line("unreachable");
    b.start(&lok);
}

pub(super) fn emit(b: &mut Builder, reg: &Registry, name: &str, op: SlotOp, classes: [Class; 2]) {
    let wide = classes[0] == Class::Wide;
    // The existing word-array runtime owns wide boxes exactly as it owns
    // other object payloads, including bulk moves, clears and hole checks.
    let class = frame_class(classes[0]);
    match op {
        SlotOp::New => {
            let out = rt_call(b, "cinch_slots_new", &["i64 %p0".to_string(), format!("i64 {}", scan_code(class))]);
            ret(b, &out);
        }
        SlotOp::Len => {
            let base = b.reg();
            b.line(&format!("{base} = inttoptr i64 %p0 to ptr"));
            let lenp = b.reg();
            b.line(&format!("{lenp} = getelementptr inbounds i64, ptr {base}, i64 1"));
            let len = b.reg();
            b.line(&format!("{len} = load i64, ptr {lenp}, align 8"));
            ret(b, &len);
        }
        SlotOp::Read => {
            let p = slot_addr(b);
            let w = b.reg();
            b.line(&format!("{w} = load i64, ptr {p}, align 8"));
            not_hole(b, &w, class);
            rc_op(b, reg.rc_debug, false, &w, class);
            if wide {
                let value = wide_unbox(b, reg, &w);
                b.line(&format!("ret i128 {value}"));
            } else {
                ret(b, &w);
            }
        }
        SlotOp::Take => {
            let p = slot_addr(b);
            let w = b.reg();
            b.line(&format!("{w} = load i64, ptr {p}, align 8"));
            not_hole(b, &w, class);
            if counted(class) {
                b.line(&format!("store i64 0, ptr {p}, align 8"));
            }
            if wide {
                let value = wide_unbox(b, reg, &w);
                b.line(&format!("ret i128 {value}"));
            } else {
                ret(b, &w);
            }
        }
        SlotOp::Write => {
            // Store first, then release what the slot held: a write of the
            // value a slot already holds owns its own reference (the unit
            // consumes `%p2`), so the release cannot free it.
            let p = slot_addr(b);
            let old = b.reg();
            b.line(&format!("{old} = load i64, ptr {p}, align 8"));
            let value = if wide { wide_box(b, reg, "%p2") } else { "%p2".to_string() };
            let stored = if counted(class) {
                // For counted slots (`Obj`/`TObj`), gate `@cinch_slots_write_barrier`
                // behind one predicted-zero load of `@CINCH_SCOPED_HEAPS_ACTIVE`
                // (zero overhead for scalar `Raw` slots).
                let active_ty = b.size_ty();
                let active_align = b.pointer_bytes;
                let act = b.reg();
                b.line(&format!(
                    "{act} = load atomic {active_ty}, ptr @CINCH_SCOPED_HEAPS_ACTIVE monotonic, align {active_align}"
                ));
                let has_scoped = b.reg();
                b.line(&format!("{has_scoped} = icmp ne {active_ty} {act}, 0"));
                let (lbar, lfast, lmerge) = (b.label(), b.label(), b.label());
                let prof_unlikely = reg.prof_unlikely();
                b.line(&format!(
                    "br i1 {has_scoped}, label %{lbar}, label %{lfast}, !prof {prof_unlikely}"
                ));
                b.start(&lbar);
                let promoted = rt_call(
                    b,
                    "cinch_slots_write_barrier",
                    &["i64 %p0".to_string(), format!("i64 {value}")],
                );
                b.line(&format!("br label %{lmerge}"));
                b.start(&lfast);
                b.line(&format!("br label %{lmerge}"));
                b.start(&lmerge);
                let res = b.reg();
                b.line(&format!(
                    "{res} = phi i64 [ {promoted}, %{lbar} ], [ {value}, %{lfast} ]"
                ));
                res
            } else {
                value
            };
            b.line(&format!("store i64 {stored}, ptr {p}, align 8"));
            rc_op(b, reg.rc_debug, true, &old, class);
            ret(b, "0");
        }
        SlotOp::Prefetch => {
            // In range only: the hint is free to issue, but an address past
            // the block is not one to name.
            let base = b.reg();
            b.line(&format!("{base} = inttoptr i64 %p0 to ptr"));
            let lenp = b.reg();
            b.line(&format!("{lenp} = getelementptr inbounds i64, ptr {base}, i64 1"));
            let len = b.reg();
            b.line(&format!("{len} = load i64, ptr {lenp}, align 8"));
            let ok = b.reg();
            b.line(&format!("{ok} = icmp ult i64 %p1, {len}"));
            let (lgo, ldone) = (b.label(), b.label());
            b.line(&format!("br i1 {ok}, label %{lgo}, label %{ldone}"));
            b.start(&lgo);
            let at = b.reg();
            b.line(&format!("{at} = add i64 %p1, 2"));
            let p = b.reg();
            b.line(&format!("{p} = getelementptr inbounds i64, ptr {base}, i64 {at}"));
            b.line(&format!("call void @llvm.prefetch.p0(ptr {p}, i32 0, i32 3, i32 1)"));
            b.line(&format!("br label %{ldone}"));
            b.start(&ldone);
            ret(b, "0");
        }
        SlotOp::Move => {
            let _ = rt_call(
                b,
                "cinch_slots_move",
                &(0..5).map(|i| format!("i64 %p{i}")).collect::<Vec<_>>(),
            );
            ret(b, "0");
        }
        SlotOp::Copy => {
            let _ = rt_call(
                b,
                "cinch_slots_copy",
                &(0..5).map(|i| format!("i64 %p{i}")).collect::<Vec<_>>(),
            );
            ret(b, "0");
        }
        SlotOp::RunMut => {
            let out = rt_call(b, "cinch_run_mut", &["i64 %p0".to_string()]);
            ret(b, &out);
        }
        SlotOp::EnsureUnique => {
            // Inline fast path: when rc == RC_FRESH (1), offset == 0, and
            // cap >= min_cap, return the consumed block directly with zero
            // function call, zero allocation, and zero RC traffic.
            let base = b.reg();
            b.line(&format!("{base} = inttoptr i64 %p0 to ptr"));
            let hdrp = b.reg();
            b.line(&format!("{hdrp} = getelementptr inbounds i64, ptr {base}, i64 -1"));
            let hdr = b.reg();
            b.line(&format!("{hdr} = load atomic i64, ptr {hdrp} monotonic, align 8"));
            let rc = b.reg();
            b.line(&format!("{rc} = and i64 {hdr}, 34359738367"));
            let uniq = b.reg();
            b.line(&format!("{uniq} = icmp eq i64 {rc}, 1"));
            let zoff = b.reg();
            b.line(&format!("{zoff} = icmp eq i64 %p1, 0"));
            let ok1 = b.reg();
            b.line(&format!("{ok1} = and i1 {uniq}, {zoff}"));
            let (lcap, lfast, lslow) = (b.label(), b.label(), b.label());
            b.line(&format!("br i1 {ok1}, label %{lcap}, label %{lslow}"));
            b.start(&lcap);
            let lenp = b.reg();
            b.line(&format!("{lenp} = getelementptr inbounds i64, ptr {base}, i64 1"));
            let cap = b.reg();
            b.line(&format!("{cap} = load i64, ptr {lenp}, align 8"));
            let fit = b.reg();
            b.line(&format!("{fit} = icmp uge i64 {cap}, %p3"));
            b.line(&format!("br i1 {fit}, label %{lfast}, label %{lslow}"));
            b.start(&lfast);
            ret(b, "%p0");
            b.start(&lslow);
            let out = rt_call(
                b,
                "cinch_slots_ensure_unique",
                &(0..4).map(|i| format!("i64 %p{i}")).collect::<Vec<_>>(),
            );
            ret(b, &out);
        }
        SlotOp::Grow => {
            let cap = usize_arg(b, "%p1");
            let out = rt_call(b, "cinch_slots_grow", &["i64 %p0".to_string(), cap]);
            ret(b, &out);
        }
        SlotOp::TryGrow => {
            // `cinch_slots_try_grow` consumes `old_slots` on success and leaves it
            // unconsumed on OOM (`0`). Because `SlotOp::TryGrow` borrows `%p0`,
            // retain a ref before calling and release it on `0` (`None`).
            rc_op(b, reg.rc_debug, false, "%p0", Class::Obj);
            let cap = usize_arg(b, "%p1");
            let out = rt_call(b, "cinch_slots_try_grow", &["i64 %p0".to_string(), cap]);
            let is_oom = b.reg();
            b.line(&format!("{is_oom} = icmp eq i64 {out}, 0"));
            let (loom, lok) = (b.label(), b.label());
            b.line(&format!("br i1 {is_oom}, label %{loom}, label %{lok}"));
            b.start(&loom);
            rc_op(b, reg.rc_debug, true, "%p0", Class::Obj);
            ensure_static_ctor(b, reg, name, reg.shape_desc(&[], TAG_NONE));
            let none_w = b.reg();
            b.line(&format!(
                "{none_w} = ptrtoint ptr {blk} to i64",
                blk = static_payload(&format!("{name}.blk"), reg.shape_desc(&[], TAG_NONE))
            ));
            ret(b, &none_w);
            b.start(&lok);
            let some_w = ctor_block_word(b, reg, reg.shape_desc(&[Class::Obj], TAG_SOME), &[out]);
            ret(b, &some_w);
        }
        SlotOp::NewLike => {
            let cap = usize_arg(b, "%p1");
            let out = rt_call(b, "cinch_slots_new_like", &["i64 %p0".to_string(), cap]);
            ret(b, &out);
        }
        SlotOp::Clear => {
            let _ = rt_call(b, "cinch_slots_clear", &(0..3).map(|i| format!("i64 %p{i}")).collect::<Vec<_>>());
            ret(b, "0");
        }
        SlotOp::FoldNat => {
            // An immediate `Nat` is `(v << 1) | 1`; a boxed one asks the
            // runtime for its low limbs.
            let tag = b.reg();
            b.line(&format!("{tag} = and i64 %p0, 1"));
            let imm = b.reg();
            b.line(&format!("{imm} = icmp ne i64 {tag}, 0"));
            let (lfast, lslow) = (b.label(), b.label());
            b.line(&format!("br i1 {imm}, label %{lfast}, label %{lslow}"));
            b.start(&lfast);
            let v = b.reg();
            b.line(&format!("{v} = lshr i64 %p0, 1"));
            ret(b, &v);
            b.start(&lslow);
            let w = rt_call(b, "cinch_nat_low_word", &["i64 %p0".to_string()]);
            ret(b, &w);
        }
    }
}
