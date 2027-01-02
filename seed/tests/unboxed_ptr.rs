//! Tests for native target-width `Ptr`, `#[repr(value)]` POD structs,
//! `FixedArray n a`, multi-word value ABI, `withLocal` stack allocation,
//! in-place place reads/writes/sub-borrows, `refAsPtr`/`mutAsPtr`, and
//! deferred polymorphic uniform-word boundary rejections.

mod common;

use cinch::core::TargetProfile;
use common::source_frontend::{
    check_source_interfaces, check_source_interfaces_profile, check_sources, emit_ir,
    emit_ir_profile, run_source, run_source_objects,
};

fn c_fixture(name: &str, src: &str) -> String {
    let dir = std::env::temp_dir().join(format!("cinch-unboxed-{}-{}", name, std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let c_path = dir.join(format!("{name}.c"));
    let o_path = dir.join(format!("{name}.o"));
    std::fs::write(&c_path, src).expect("write fixture");
    let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_string());
    let status = std::process::Command::new(&clang)
        .arg("-c")
        .arg(&c_path)
        .arg("-o")
        .arg(&o_path)
        .status()
        .expect("run clang");
    assert!(status.success(), "{name}: clang failed to compile C fixture");
    o_path.to_string_lossy().into_owned()
}

fn llvm_hex_symbol(name: &str) -> String {
    let mut out = String::from("@\"");
    for b in name.as_bytes() {
        out.push_str(&format!("\\{:02X}", b));
    }
    out.push_str("\"(");
    out
}

fn matches_unit_define(line: &str, unit: &str) -> bool {
    if !line.starts_with("define ") {
        return false;
    }
    // The in-memory seed uses the implicit module "main". The staged
    // frontend compiles the fixture from a file called Main.cinch.
    let seed_unit = unit.strip_prefix("Main.").map(|name| format!("main.{name}"));
    if let Some(name) = seed_unit {
        if line.contains(&format!("@\"{name}\"(")) || line.contains(&format!("@\"{name}.llvm\"(")) {
            return true;
        }
    }
    let candidates = [
        format!("@\"{unit}\"("),
        format!("@\"cinch.typed.m.{unit}\"("),
        format!("@\"cinch.typed.m.{unit}#b\"("),
        format!("@\"m.{unit}.llvm\"("),
        llvm_hex_symbol(&format!("{unit}.llvm")),
    ];
    if unit == "Main.main" && line.contains("@\"cinch.typed.main\"(") {
        return true;
    }
    candidates.iter().any(|c| line.contains(c))
}

fn try_body_of(ir: &str, unit: &str) -> Option<String> {
    let mut lines = ir.lines();
    while let Some(l) = lines.next() {
        if matches_unit_define(l, unit) {
            let mut body = String::new();
            for l in lines.by_ref() {
                if l == "}" {
                    return Some(body);
                }
                body.push_str(l);
                body.push('\n');
            }
        }
    }
    None
}

fn body_of(ir: &str, unit: &str) -> String {
    try_body_of(ir, unit).unwrap_or_else(|| panic!("{unit}: no define found in IR"))
}

fn define_of(ir: &str, unit: &str) -> String {
    ir.lines()
        .find(|l| matches_unit_define(l, unit))
        .unwrap_or_else(|| panic!("{unit}: no define found in IR"))
        .to_string()
}

fn emit_driver_ir(name: &str, src: &str) -> Result<String, String> {
    let dir = std::env::temp_dir().join(format!("cinch-unboxed-ir-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir");
    std::fs::write(dir.join("Main.cinch"), src).expect("write source");
    let out = dir.join("Main.ll");
    common::drive_with_profile(
        cinch::driver::Mode::EmitIr,
        cinch::check::StageMode::Refresh,
        &dir,
        "Main.cinch",
        Some(out.clone()),
        &TargetProfile::native(),
    )?;
    let ir = std::fs::read_to_string(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(ir)
}

fn expect_err(name: &str, src: &str, needles: &[&str]) {
    match check_sources(src, "<test>") {
        Ok(()) => panic!("{name}: expected compile error matching one of {needles:?}, but checked"),
        Err(e) => {
            assert!(
                needles.iter().any(|n| e.contains(n)),
                "{name}: error {e:?} did not contain any of {needles:?}"
            );
        }
    }
}

// =========================================================================
// Part 0: Native target-width provenance-preserving Ptr
// =========================================================================

#[test]
fn prim_native_ptr_and_void_return_no_inttoptr() {
    let src = common::cinch_corpus::source("unboxed_ptr", "prim_native_ptr_and_void_return_no_inttoptr");

    let ir = emit_ir(src).expect("emit IR");
    let offset_def = define_of(&ir, "Main.ptrOffset");
    assert!(offset_def.contains("ptr") && !offset_def.contains("define i64"), "expected native ptr signature: {offset_def}");
    let offset_body = body_of(&ir, "Main.ptrOffset");
    assert!(!offset_body.contains("inttoptr") && !offset_body.contains("ptrtoint"), "unexpected ptr cast in ptrOffset: {offset_body}");

    let store_def = define_of(&ir, "Main.storeU64");
    assert!(store_def.contains("ptr %p0") || store_def.contains("ptr "), "expected ptr param on storeU64: {store_def}");

    let rt_body = body_of(&ir, "Main.roundTrip");
    assert!(!rt_body.contains("inttoptr") && !rt_body.contains("ptrtoint"), "unexpected ptr cast in roundTrip: {rt_body}");
    assert!(!rt_body.contains("@cinch_alloc"), "unexpected heap alloc in roundTrip: {rt_body}");

    let code = run_source(src).expect("run prim_native_ptr_and_void_return_no_inttoptr");
    assert_eq!(code, 0);
}

#[test]
fn wasm32_target_pointer_and_usize_width() {
    let src = common::cinch_corpus::source("unboxed_ptr", "wasm32_target_pointer_and_usize_width");

    let wasm = TargetProfile::wasm32(cinch::core::ArtifactProfile::CoreWasm);

    let ifaces_wasm = check_source_interfaces_profile(src, "Main.cinch", &wasm)
        .expect("check wasm32 interfaces");
    let main_wasm = ifaces_wasm.iter().find(|i| i.module == "Main").expect("Main iface on wasm32");
    let layout_wasm = main_wasm
        .layouts
        .iter()
        .find(|l| l.name == "PtrPair")
        .expect("PtrPair layout on wasm32");
    assert_eq!(layout_wasm.size, 16, "4*4 bytes on wasm32");
    assert_eq!(layout_wasm.align, 4, "4-byte alignment on wasm32");
    assert_eq!(layout_wasm.fields[1].offset, 4);
    assert_eq!(layout_wasm.fields[2].offset, 8);
    assert_eq!(layout_wasm.fields[3].offset, 12);

    let ifaces_64 = check_source_interfaces(src, "Main.cinch").expect("check 64-bit interfaces");
    let main_64 = ifaces_64.iter().find(|i| i.module == "Main").expect("Main iface on 64-bit");
    let layout_64 = main_64
        .layouts
        .iter()
        .find(|l| l.name == "PtrPair")
        .expect("PtrPair layout on 64-bit");
    assert_eq!(layout_64.size, 32, "3*8 + 4 + 4 pad on 64-bit");
    assert_eq!(layout_64.align, 8, "8-byte alignment on 64-bit");
    assert_eq!(layout_64.fields[1].offset, 8);
    assert_eq!(layout_64.fields[2].offset, 16);
    assert_eq!(layout_64.fields[3].offset, 24);

    let _ir_wasm = emit_ir_profile(src, &wasm).expect("emit wasm32 IR");
}

// =========================================================================
// Part 1 & 2: #[repr(value)] POD structs, layout, ABI, and FFI
// =========================================================================

#[test]
fn repr_value_small_in_regs_and_no_alloc() {
    let src = common::cinch_corpus::source("unboxed_ptr", "repr_value_small_in_regs_and_no_alloc");

    let ir = emit_driver_ir("repr_value_small", src).expect("emit IR");
    let def8 = define_of(&ir, "Main.addSmall");
    assert!(def8.contains("i64 @\"") && def8.contains("(i64 "), "8-byte value should pass/return in i64: {def8}");
    let def16 = define_of(&ir, "Main.addVec2");
    assert!(def16.contains("{ i64, i64 } @\"") && def16.contains("({ i64, i64 } "), "16-byte value should pass/return in {{ i64, i64 }}: {def16}");
    let body8 = body_of(&ir, "Main.addSmall");
    assert!(!body8.contains("@cinch_alloc"), "no heap alloc in addSmall: {body8}");
    let body16 = body_of(&ir, "Main.addVec2");
    assert!(!body16.contains("@cinch_alloc"), "no heap alloc in addVec2: {body16}");

    let code = run_source(src).expect("run repr_value_small_in_regs_and_no_alloc");
    assert_eq!(code, 0);
}

#[test]
fn repr_value_large_and_overaligned_sret_and_nrvo() {
    let src = common::cinch_corpus::source("unboxed_ptr", "repr_value_large_and_overaligned_sret_and_nrvo");

    let ir = emit_ir(src).expect("emit IR");
    let def_big = define_of(&ir, "Main.addBig");
    assert!(def_big.contains("sret([32 x i8])"), "32-byte value should return via sret: {def_big}");
    assert!(def_big.contains("ptr readonly align 8 dereferenceable(32)"), "32-byte param should pass by readonly ptr: {def_big}");

    let def_cl = define_of(&ir, "Main.bumpCache");
    assert!(def_cl.contains("sret([64 x i8])") && def_cl.contains("align 64"), "over-aligned value should pass/return indirectly with align 64: {def_cl}");

    let code = run_source(src).expect("run repr_value_large_and_overaligned_sret_and_nrvo");
    assert_eq!(code, 0);
}

#[test]
fn repr_value_packed_and_nested_layout() {
    let src = common::cinch_corpus::source("unboxed_ptr", "repr_value_packed_and_nested_layout");

    let ifaces = check_source_interfaces(src, "Main.cinch").expect("check interfaces");
    let main_if = ifaces.iter().find(|i| i.module == "Main").expect("Main iface");
    let ph = main_if.layouts.iter().find(|l| l.name == "PackedHdr").expect("PackedHdr");
    assert_eq!(ph.size, 8);
    assert_eq!(ph.align, 2);
    assert_eq!(ph.fields[0].offset, 0);
    assert_eq!(ph.fields[1].offset, 2);
    assert_eq!(ph.fields[2].offset, 6);

    let outer = main_if.layouts.iter().find(|l| l.name == "Outer").expect("Outer");
    assert_eq!(outer.size, 16);
    assert_eq!(outer.align, 8);
    assert_eq!(outer.fields[0].offset, 0);
    assert_eq!(outer.fields[1].offset, 8);

    let code = run_source(src).expect("run repr_value_packed_and_nested_layout");
    assert_eq!(code, 0);
}

#[test]
fn repr_value_rejects_counted_fields() {
    expect_err(
        "repr-value-string",
        common::cinch_corpus::source("unboxed_ptr", "repr_value_rejects_counted_fields"),
        &["POD", "non-refcounted", "repr(value)"],
    );

    expect_err(
        "repr-value-int",
        common::cinch_corpus::source("unboxed_ptr", "repr_value_rejects_counted_fields_2"),
        &["POD", "non-refcounted", "repr(value)"],
    );
}

#[test]
fn repr_value_ffi_zero_box_roundtrip() {
    let o = c_fixture(
        "val_ffi",
        r#"
#include <stdint.h>

typedef struct {
    uint64_t x;
    uint64_t y;
} Vec2;

typedef struct {
    uint64_t a;
    uint64_t b;
    uint64_t c;
    uint64_t d;
} Big4;

Vec2 c_add_vec2(Vec2 p, Vec2 q) {
    Vec2 r = { p.x + q.x, p.y + q.y };
    return r;
}

Big4 c_sum_big4(Big4 x, Big4 y) {
    Big4 r = { x.a + y.a, x.b + y.b, x.c + y.c, x.d + y.d };
    return r;
}

void c_bump_vec2_ptr(Vec2 *p, uint64_t dx, uint64_t dy) {
    p->x += dx;
    p->y += dy;
}
"#,
    );

    let src = common::cinch_corpus::source("unboxed_ptr", "repr_value_ffi_zero_box_roundtrip");

    let ir = emit_ir(src).expect("emit FFI IR");
    let w_v = try_body_of(&ir, "Main.cAddVec2").unwrap_or_else(|| body_of(&ir, "Main.main"));
    assert!(!w_v.contains("@cinch_alloc"), "value FFI call must not heap-box: {w_v}");
    let w_b = try_body_of(&ir, "Main.cSumBig4").unwrap_or_else(|| body_of(&ir, "Main.main"));
    assert!(!w_b.contains("@cinch_alloc"), "large value FFI call must not heap-box: {w_b}");

    let code = run_source_objects(src, &[&o]).expect("run repr_value_ffi_zero_box_roundtrip");
    assert_eq!(code, 0);
}

// =========================================================================
// Part 1 & 4: FixedArray n a
// =========================================================================

#[test]
fn fixed_array_scalar_and_nested_no_alloc() {
    let src = common::cinch_corpus::source("unboxed_ptr", "fixed_array_scalar_and_nested_no_alloc");

    let ir = emit_ir(src).expect("emit IR");
    let body = body_of(&ir, "Main.testArrays");
    assert!(!body.contains("@cinch_alloc"), "FixedArray must not heap allocate: {body}");

    let code = run_source(src).expect("run fixed_array_scalar_and_nested_no_alloc");
    assert_eq!(code, 0);
}

#[test]
fn fixed_array_rejects_out_of_bounds_and_counted_elements() {
    expect_err(
        "fixed-array-oob",
        common::cinch_corpus::source("unboxed_ptr", "fixed_array_rejects_out_of_bounds_and_counted_elements"),
        &["bounds", "FixedArray", "<"],
    );

    expect_err(
        "fixed-array-counted",
        common::cinch_corpus::source("unboxed_ptr", "fixed_array_rejects_out_of_bounds_and_counted_elements_2"),
        &["POD", "non-refcounted", "FixedArray"],
    );
}

// =========================================================================
// Part 4: withLocal, in-place field & array mutation, sub-borrows, ptrs
// =========================================================================

#[test]
fn with_local_scalar_value_and_fixed_array_no_alloc() {
    let src = common::cinch_corpus::source("unboxed_ptr", "with_local_scalar_value_and_fixed_array_no_alloc");

    let ir = emit_ir(src).expect("emit IR");
    let body = body_of(&ir, "Main.runLocal");
    assert!(!body.contains("@cinch_alloc"), "withLocal must not heap allocate: {body}");

    let code = run_source(src).expect("run with_local_scalar_value_and_fixed_array_no_alloc");
    assert_eq!(code, 0);
}

#[test]
fn with_local_rejects_region_escape() {
    expect_err(
        "with-local-escape-direct",
        common::cinch_corpus::source("unboxed_ptr", "with_local_rejects_region_escape"),
        &["escape", "withLocal", "region"],
    );

    expect_err(
        "with-local-escape-subborrow",
        common::cinch_corpus::source("unboxed_ptr", "with_local_rejects_region_escape_2"),
        &["escape", "withLocal", "region"],
    );
}

#[test]
fn packed_misaligned_sub_borrow_rejected() {
    expect_err(
        "packed-misaligned-borrow",
        common::cinch_corpus::source("unboxed_ptr", "packed_misaligned_sub_borrow_rejected"),
        &["misaligned", "packed", "alignment"],
    );
}

#[test]
fn no_raw_ptr_rejects_mut_as_ptr() {
    expect_err(
        "no-raw-ptr-mut-as-ptr",
        common::cinch_corpus::source("unboxed_ptr", "no_raw_ptr_rejects_mut_as_ptr"),
        &["no-raw-ptr", "raw pointer", "mutAsPtr"],
    );
}

// =========================================================================
// Part 3: Unboxed-by-default polymorphism, Box/Boxed, inline ADTs & closures
// =========================================================================

#[test]
fn poly_layout_keyed_specialization_and_sharing() {
    let src = common::cinch_corpus::source("unboxed_ptr", "poly_layout_keyed_specialization_and_sharing");

    let ir = emit_driver_ir("poly_layout_spec", src).expect("emit IR for poly_layout_keyed_specialization_and_sharing");
    // Vec2 and Point2 share the single @V16a8 specialization of myId.
    let my_id_defs: Vec<&str> = ir.lines().filter(|l| l.starts_with("define ") && l.contains("myId")).collect();
    assert!(
        ir.contains("Main.myId@V16a8") || ir.contains("Main.myId.rV16a8"),
        "expected layout-keyed V16a8 specialization in IR; got: {my_id_defs:?}"
    );
    assert!(
        ir.contains("Main.myId@V24a8") || ir.contains("Main.myId.rV24a8"),
        "expected layout-keyed V24a8 specialization in IR; got: {my_id_defs:?}"
    );
    assert!(
        ir.contains("Main.myId@V64a64") || ir.contains("Main.myId.rV64a64"),
        "expected layout-keyed V64a64 specialization in IR; got: {my_id_defs:?}"
    );
    let id24 = try_body_of(&ir, "Main.myId@V24a8")
        .or_else(|| try_body_of(&ir, "Main.myId.rV24a8"))
        .unwrap_or_else(|| panic!("Main.myId V24a8: no define found in IR; got: {my_id_defs:?}"));
    assert!(!id24.contains("@cinch_alloc"), "myId V24a8 must not heap-allocate: {id24}");

    let code = run_source(src).expect("run poly_layout_keyed_specialization_and_sharing");
    assert_eq!(code, 0);
}

#[test]
fn inline_val_in_adts_tuples_records_and_box() {
    let src = common::cinch_corpus::source("unboxed_ptr", "inline_val_in_adts_tuples_records_and_box");

    let code = run_source(src).expect("run inline_val_in_adts_tuples_records_and_box");
    assert_eq!(code, 0);
}

#[test]
fn closures_indirect_calls_paps_and_typeclasses_over_val() {
    let src = common::cinch_corpus::source("unboxed_ptr", "closures_indirect_calls_paps_and_typeclasses_over_val");

    let code = run_source(src).expect("run closures_indirect_calls_paps_and_typeclasses_over_val");
    assert_eq!(code, 0);
}

#[test]
fn boxed_constraint_uniform_containers_and_shadowable_box() {
    // 1. Boxed constraint rejects #[repr(value)] and FixedArray, accepts boxed types & Box a
    expect_err(
        "boxed-constraint-rejects-value",
        common::cinch_corpus::source("unboxed_ptr", "boxed_constraint_uniform_containers_and_shadowable_box"),
        &["Boxed", "unboxed", "Box"],
    );

    expect_err(
        "boxed-constraint-rejects-fixed-array",
        common::cinch_corpus::source("unboxed_ptr", "boxed_constraint_uniform_containers_and_shadowable_box_2"),
        &["Boxed", "FixedArray", "Box"],
    );

    // 2. Uniform-word runtime containers refuse bare unboxed values and suggest Box
    let tvar_err = emit_driver_ir(
        "tvar_rejects_val",
        common::cinch_corpus::source("unboxed_ptr", "boxed_constraint_uniform_containers_and_shadowable_box_3"),
    )
    .expect_err("TVar of bare unboxed Pair must be refused");
    assert!(
        tvar_err.contains("Box") && (tvar_err.contains("TVar") || tvar_err.contains("unboxed")),
        "unexpected TVar refusal error: {tvar_err}"
    );

    // 3. Explicit Box satisfies Boxed constraint and works inside TVar / user containers
    let ok_src = common::cinch_corpus::source("unboxed_ptr", "boxed_constraint_uniform_containers_and_shadowable_box_4");
    let code = run_source(ok_src).expect("run explicit Box with Boxed and TVar");
    assert_eq!(code, 0);

    // 4. Local user `data Box` and `unbox` shadow the builtin cleanly
    let shadow_src = common::cinch_corpus::source("unboxed_ptr", "boxed_constraint_uniform_containers_and_shadowable_box_5");
    let code2 = run_source(shadow_src).expect("run shadowable Box");
    assert_eq!(code2, 0);
}

#[test]
fn cross_module_cpk_polymorphic_val_specialization() {
    let dir = std::env::temp_dir().join(format!("cinch-unboxed-cpk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir");

    let lib_src = common::cinch_corpus::source("unboxed_ptr", "cross_module_cpk_polymorphic_val_specialization");

    let main_src = common::cinch_corpus::source("unboxed_ptr", "cross_module_cpk_polymorphic_val_specialization_2");

    std::fs::write(dir.join("Lib.cinch"), lib_src).expect("write Lib.cinch");
    std::fs::write(dir.join("Main.cinch"), main_src).expect("write Main.cinch");

    // 1. Multi-module compilation (runs on both seed and Stage 3): `Main`
    //    specializes `Lib`'s polymorphic functions and constructors at `Vec3`.
    let direct_code = common::drive_opts(
        cinch::driver::Mode::Run,
        &dir,
        "Main.cinch",
        None,
        &cinch::driver::DriverOptions::default(),
    )
    .expect("run multi-module Lib + Main");
    assert_eq!(direct_code, 0);

    // 2. Prebuilt package object `Lib.o` + `build/package.cpk` (carrying
    //    polymorphic templates for `Lib.polyId`, `Lib.polyFirst`, `Lib.MkWrap`,
    //    `Lib.unwrap` without knowing anything about downstream `Main.Vec3`).
    //    (Gated to seed mode because `common::external_frontend` does not
    //    forward `emit_modules` / `package_objects` flags yet.)
    if common::external_frontend::configured().expect("frontend").is_none() {
        let lib_obj = dir.join("Lib.o");
        let lib_opts = cinch::driver::DriverOptions {
            emit_modules: vec!["Lib".to_string()],
            ..cinch::driver::DriverOptions::default()
        };
        common::drive_opts(
            cinch::driver::Mode::EmitObject,
            &dir,
            "Lib.cinch",
            Some(lib_obj.clone()),
            &lib_opts,
        )
        .expect("emit Lib.o + package.cpk");

        let pkg_cpk = dir.join("build").join("package.cpk");
        assert!(pkg_cpk.exists(), "expected package.cpk at {}", pkg_cpk.display());
        let table = cinch::ifaceopt::load_package(&pkg_cpk).expect("load Lib package.cpk");
        let tpl_names: Vec<&str> = table.templates.iter().map(|t| t.id.as_str()).collect();
        assert!(
            tpl_names.contains(&"Lib.polyId") && tpl_names.contains(&"Lib.MkWrap") && tpl_names.contains(&"Lib.unwrap"),
            "expected polymorphic templates in Lib package.cpk, got: {tpl_names:?}"
        );

        let main_opts = cinch::driver::DriverOptions {
            package_objects: vec![lib_obj],
            ..cinch::driver::DriverOptions::default()
        };
        let code = common::drive_opts(
            cinch::driver::Mode::Run,
            &dir,
            "Main.cinch",
            None,
            &main_opts,
        )
        .expect("run Main linked against prebuilt Lib.o");
        assert_eq!(code, 0);
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn niche_pod_storage() {
    let src = common::cinch_corpus::source("unboxed_ptr", "niche_pod_storage");
    let ifaces = check_source_interfaces(src, "Main.cinch").expect("check niche storage");
    let sample = ifaces.iter().flat_map(|i| &i.layouts).find(|l| l.name == "Sample").unwrap();
    assert_eq!((sample.size, sample.align), (8, 4));
    let fields: Vec<_> = sample.fields.iter().map(|f| (f.offset, f.size)).collect();
    assert_eq!(fields, [(0, 4), (4, 2), (6, 2)]);
    assert_eq!(run_source(src).expect("round-trip both payloads and sentinels"), 0);
}

#[test]
fn same_fields_have_distinct_boxed_and_value_abis() {
    let src = common::cinch_corpus::source(
        "unboxed_ptr", "same_fields_have_distinct_boxed_and_value_abis",
    );
    let ir = emit_ir(src).expect("emit mixed record layouts");
    let boxed = define_of(&ir, "Main.flipBox");
    let pair = define_of(&ir, "Main.flipPair");
    assert!(boxed.contains("i64 @\"") && boxed.contains("(i64 "), "{boxed}");
    assert!(pair.contains("{ i64, i64 } @\"") && pair.contains("({ i64, i64 } "), "{pair}");
    assert_eq!(run_source(src).expect("run mixed record layouts"), 0);
}

#[test]
fn fixed_array_layout_without_named_value_records() {
    let src = common::cinch_corpus::source(
        "unboxed_ptr", "fixed_array_layout_without_named_value_records",
    );
    let ir = emit_ir(src).expect("emit standalone fixed array");
    let fill = define_of(&ir, "Main.fill");
    assert!(fill.contains("sret([32 x i8])") && fill.contains("align 8"), "{fill}");
    assert_eq!(run_source(src).expect("run standalone fixed array"), 0);
}

#[test]
fn large_fixed_array_field_alignment_and_tail_padding() {
    // Checking a layout must scale with the field count, even when the
    // value is much too large to materialize on the stack.
    let src = common::cinch_corpus::source(
        "unboxed_ptr", "large_fixed_array_field_alignment_and_tail_padding",
    );
    let interfaces = check_source_interfaces(src, "Main.cinch").expect("large array layout");
    let block = interfaces
        .iter()
        .find(|iface| iface.module == "Main")
        .and_then(|iface| iface.layouts.iter().find(|row| row.name == "Block"))
        .expect("Block layout");
    assert_eq!(block.fields[1].offset, 67_108_872);
    assert_eq!(block.fields[2].offset, 67_108_880);
    assert_eq!(block.align, 8);
    assert_eq!(block.size, 67_108_888);
}
