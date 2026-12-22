//! Foreign binding tests (P11): real C symbols across the boundary with
//! layout-checked binding contracts, effect honesty, ownership roles and
//! the no-unwind rule (foreign function interface specification
//! sections 2-4; attribute annotations specification section 4).

mod common;

use common::source_frontend::{check_sources, emit_ir, expect_source_object_fault, run_source_objects};

/// Compile a C fixture to an object file and return its path.
fn c_fixture(name: &str, src: &str) -> String {
    let dir = std::env::temp_dir().join(format!("slffi-{}-{}", name, std::process::id()));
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
    assert!(status.success(), "{name}: clang failed to compile the C fixture");
    o_path.to_string_lossy().into_owned()
}

fn expect_ok(name: &str, src: &str, objects: &[&str], expected: i32) {
    match run_source_objects(src, objects) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
    }
}

fn expect_err(name: &str, src: &str, needle: &str) {
    match check_sources(src, "<test>") {
        Ok(_) => panic!("{name}: expected an error containing {needle:?}, but the program checked"),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains(needle),
                "{name}: error {msg:?} does not contain {needle:?}"
            );
        }
    }
}

// ------------------------------------- real symbols cross correctly (section 2)

#[test]
fn foreign_import_calls_a_real_c_symbol() {
    let o = c_fixture(
        "add3",
        r#"
long long fix_add3(long long a, long long b, long long c) { return a + b + c; }
int fix_neg(int x) { return x * 2; }
"#,
    );
    expect_ok(
        "import-call",
        common::cinch_corpus::source("ffi", "foreign_import_calls_a_real_c_symbol"),
        &[&o],
        0,
    );
}

#[test]
fn foreign_export_round_trips_through_c() {
    let o = c_fixture(
        "mul",
        r#"
#include <stdint.h>
extern int64_t cinch_exit_check(int64_t);
extern int64_t fix_mul(int64_t, int64_t);
extern int8_t fix_signed(int8_t);
extern uint16_t fix_unsigned(uint16_t);
extern int64_t fix_curried(int64_t, int64_t);
extern int64_t fix_unit(void);
int main(void) {
    int code = 0;
    if (fix_mul(6, 7) != 42) code = 1;
    else if (fix_signed(-7) != -7) code = 2;
    else if (fix_unsigned(60000) != 60000) code = 3;
    else if (fix_curried(6, 7) != 42) code = 4;
    else if (fix_unit() != 42) code = 5;
    return (int)cinch_exit_check(code);
}
"#,
    );
    expect_ok(
        "export-round-trip",
        common::cinch_corpus::source("ffi", "foreign_export_round_trips_through_c"),
        &[&o],
        0,
    );
}

#[test]
fn foreign_export_requires_the_defined_functions_type() {
    expect_err(
        "export-type",
        common::cinch_corpus::source("ffi", "foreign_export_requires_the_defined_functions_type"),
        "a foreign export's type",
    );
}

/// A narrow integer crosses the C boundary widened as the platform ABI
/// says: the SysV x86-64 and AArch64 conventions have the caller sign- or
/// zero-extend an 8- or 16-bit argument to 32 bits and the callee extend
/// such a result, and optimised C relies on it. The fixture is built at
/// `-O2` because an unoptimised callee re-extends from its stack slot and
/// would hide a missing `signext`; without it, `i16 -1234` reached C as
/// 64302.
#[test]
fn narrow_integers_cross_the_c_boundary_extended() {
    let dir = std::env::temp_dir().join(format!("slffi-narrow-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let c_path = dir.join("narrow.c");
    let o_path = dir.join("narrow.o");
    std::fs::write(
        &c_path,
        r#"
#include <stdint.h>
int64_t n_i8(int8_t x) { return x == -7 ? 42 : -1; }
int64_t n_u8(uint8_t x) { return x == 249 ? 42 : -1; }
int64_t n_i16(int16_t x) { return x == -1234 ? 42 : -1; }
int64_t n_u16(uint16_t x) { return x == 60000 ? 42 : -1; }
int16_t n_make_i16(void) { return -1234; }
uint16_t n_make_u16(void) { return 60000; }
"#,
    )
    .expect("write fixture");
    let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_string());
    let status = std::process::Command::new(&clang)
        .args(["-O2", "-c"])
        .arg(&c_path)
        .arg("-o")
        .arg(&o_path)
        .status()
        .expect("run clang");
    assert!(status.success(), "clang failed to compile the narrow fixture");
    let src = common::cinch_corpus::source("ffi", "narrow_integers_cross_the_c_boundary_extended");
    let ir = emit_ir(src).expect("IR emission");
    for needed in ["i16 signext", "i16 zeroext", "i8 signext", "i8 zeroext", "call signext i16", "call zeroext i16"] {
        assert!(ir.contains(needed), "the boundary carries `{needed}`:\n{ir}");
    }
    let o = o_path.to_string_lossy().into_owned();
    expect_ok("narrow-boundary", src, &[&o], 0);
}

/// A borrowed pointer is declared `nocapture`, the one spelling of the
/// fact every supported LLVM reads (`driver::CLANG_MIN_MAJOR`): LLVM 19
/// rejects `captures(none)`, 20 reads both, and 21 onwards upgrades
/// `nocapture` to `captures(none)` as it parses.
#[test]
fn a_borrowed_pointer_is_spelled_for_every_supported_llvm() {
    let src = common::cinch_corpus::source("ffi", "a_borrowed_pointer_is_spelled_for_every_supported_llvm");
    let ir = emit_ir(src).expect("IR emission");
    assert!(ir.contains("ptr nocapture"), "a borrowed pointer is `nocapture`:\n{ir}");
    assert!(!ir.contains("captures("), "no LLVM-20-only spelling:\n{ir}");
}

// ------------------------------------------------- effect honesty (section 4)

#[test]
fn effect_undeclared_foreign_is_rejected() {
    expect_err(
        "pure-foreign",
        common::cinch_corpus::source("ffi", "effect_undeclared_foreign_is_rejected"),
        "a foreign import must declare its effects",
    );
    // A label outside the accounted vocabulary is not an accounting.
    expect_err(
        "unaccounted-foreign",
        common::cinch_corpus::source("ffi", "effect_undeclared_foreign_is_rejected_2"),
        "an external function is not pure",
    );
    // The envelope is closed and explicit, never an open row.
    expect_err(
        "open-row-foreign",
        common::cinch_corpus::source("ffi", "effect_undeclared_foreign_is_rejected_3"),
        "closed and explicit",
    );
}

// -------------------------------------- boundary layouts (attribute chapter 4)

#[test]
fn foreign_signature_contradicting_repr_facts_is_rejected() {
    // A boxed (uniform-word) aggregate has no C representation.
    expect_err(
        "uniform-word-aggregate",
        common::cinch_corpus::source("ffi", "foreign_signature_contradicting_repr_facts_is_rejected"),
        "uniform-word",
    );
    // A fixed-discriminant representation crosses as a tag only through a
    // generated shim: rejected instead of guessed (section 2).
    expect_err(
        "discriminant-data",
        common::cinch_corpus::source("ffi", "foreign_signature_contradicting_repr_facts_is_rejected_2"),
        "no C representation at the boundary",
    );
    // A bare aggregate result follows the platform's by-value struct ABI,
    // which this slice does not guess.
    expect_err(
        "aggregate-result",
        common::cinch_corpus::source("ffi", "foreign_signature_contradicting_repr_facts_is_rejected_3"),
        "a foreign result cannot be an aggregate",
    );
}

#[test]
fn packed_boundary_fields_marshal_without_padding_reads() {
    // The C fixture reads a packed struct at C offsets (a @0, b @2, c @6).
    let o = c_fixture(
        "packp",
        common::cinch_corpus::source("ffi", "packed_boundary_fields_marshal_without_padding_reads"),
    );
    expect_ok(
        "packed-marshal",
        common::cinch_corpus::source("ffi", "packed_boundary_fields_marshal_without_padding_reads_2"),
        &[&o],
        0,
    );
    // The marshalling wrapper reads each field at its recorded offset with
    // its recorded size: no word-width load crosses the padding bytes.
    let program = cinch::driver::check_sources(
        common::cinch_corpus::source("ffi", "packed_boundary_fields_marshal_without_padding_reads_3"),
        "<test>",
    )
    .expect("check");
    let ir = cinch::codegen::emit(&program).expect("emit");
    let start = ir.find("define i64 @\"Main.takeP\"(").expect("wrapper unit");
    let end = ir[start..].find("\n}\n").expect("wrapper end") + start;
    let wrapper = &ir[start..end];
    assert!(wrapper.contains("load i8,"), "wrapper loads the U8 field:\n{wrapper}");
    assert!(wrapper.contains("load i32,"), "wrapper loads the U32 field:\n{wrapper}");
    assert!(wrapper.contains("load i16,"), "wrapper loads the U16 field:\n{wrapper}");
    // The wrapper releases its parameter on return, which reads the
    // block's header (the word 8 bytes before the block); every other
    // load is a field read at the field's own width.
    let headers: Vec<&str> = wrapper
        .lines()
        .filter_map(|l| {
            let (lhs, rhs) = l.trim().split_once(" = ")?;
            (rhs.starts_with("getelementptr") && rhs.ends_with(", i64 -8")).then_some(lhs)
        })
        .collect();
    for l in wrapper.lines() {
        if let Some((_, rest)) = l.split_once("load i64, ptr ") {
            let ptr = rest.split([',', ' ']).next().unwrap_or(rest);
            assert!(
                headers.contains(&ptr),
                "the packed copy never reads a word across padding ({l}):\n{wrapper}"
            );
        }
    }
}

#[test]
fn repr_c_field_access_uses_the_recorded_offsets() {
    // Values constructed in Cinch land at their C offsets: the fixture
    // reads `a` at offsetof 0 and `b` at offsetof 4 of a repr(C) struct.
    let o = c_fixture(
        "cp",
        common::cinch_corpus::source("ffi", "repr_c_field_access_uses_the_recorded_offsets"),
    );
    expect_ok(
        "repr-c-offsets",
        common::cinch_corpus::source("ffi", "repr_c_field_access_uses_the_recorded_offsets_2"),
        &[&o],
        0,
    );
}

// --------------------------------------------- opaque resources (section 2-3)

#[test]
fn opaque_values_are_unprojectable_and_foreign_only() {
    let o = c_fixture(
        "handle",
        common::cinch_corpus::source("ffi", "opaque_values_are_unprojectable_and_foreign_only"),
    );
    expect_ok(
        "opaque-round-trip",
        common::cinch_corpus::source("ffi", "opaque_values_are_unprojectable_and_foreign_only_2"),
        &[&o],
        0,
    );
    // No layout projection: an opaque type is not a record.
    expect_err(
        "opaque-unprojectable",
        common::cinch_corpus::source("ffi", "opaque_values_are_unprojectable_and_foreign_only_3"),
        "is not a record",
    );
    // No construction outside a foreign result.
    expect_err(
        "opaque-unconstructible",
        common::cinch_corpus::source("ffi", "opaque_values_are_unprojectable_and_foreign_only_4"),
        "unknown name",
    );
}

// --------------------------------------- pointer roles and casts (section 3)

#[test]
fn integer_to_pointer_cast_is_rejected() {
    expect_err(
        "int-to-ptr",
        common::cinch_corpus::source("ffi", "integer_to_pointer_cast_is_rejected"),
        "never constructed from an integer",
    );
}

#[test]
fn owned_borrowed_roles_and_the_deallocator_rule() {
    let o = c_fixture(
        "alloc",
        r#"
#include <stdlib.h>
void* fix_alloc(unsigned long n) { return malloc(n); }
void fix_free(void* p) { free(p); }
void fix_free2(void* p) { free(p); }
static int held = 1;
void* fix_borrow(void) { return &held; }
"#,
    );
    // The matching deallocator releases the allocation.
    expect_ok(
        "owned-deallocator",
        common::cinch_corpus::source("ffi", "owned_borrowed_roles_and_the_deallocator_rule"),
        &[&o],
        0,
    );
    // Wrong deallocation: the allocator identities never convert.
    expect_err(
        "wrong-deallocation",
        common::cinch_corpus::source("ffi", "owned_borrowed_roles_and_the_deallocator_rule_2"),
        "pointer role mismatch",
    );
    // A borrowed return cannot be freed: no ownership to release.
    expect_err(
        "freeing-a-borrow",
        common::cinch_corpus::source("ffi", "owned_borrowed_roles_and_the_deallocator_rule_3"),
        "pointer role mismatch",
    );
    // An owned result needs its matching deallocator somewhere in the
    // program (section 4's allocator-identity rule).
    expect_err(
        "missing-deallocator",
        common::cinch_corpus::source("ffi", "owned_borrowed_roles_and_the_deallocator_rule_4"),
        "needs its matching deallocator",
    );
}

#[test]
fn out_cells_are_one_word() {
    expect_err(
        "out-over-aggregate",
        common::cinch_corpus::source("ffi", "out_cells_are_one_word"),
        "an `Out` cell is one word",
    );
}

// ------------------------------------------------- no unwind across (section 4)

#[test]
fn faulting_foreign_path_exits_without_unwinding() {
    // This exported function used to fault inside the runtime with an
    // out-of-bounds byte read. Bytes reads are now total by construction,
    // so the same program is refused at compile time: the read's index
    // obligation is not provable, and no faulting export is ever built.
    // The fault-path exit across the boundary itself (71, no unwind into
    // the C caller) stays covered by the non-null contract test below.
    expect_err(
        "export-fault",
        common::cinch_corpus::source("ffi", "faulting_foreign_path_exits_without_unwinding"),
        "the obligation `5 < (data/bytes.bytes-len (data/bytes.bytes-new 1))`",
    );
}

#[test]
fn non_null_contract_violation_faults_without_unwinding() {
    // A non-null boundary pointer crossing as null is a contract
    // violation: the wrapper's fault path exits (71).
    let o = c_fixture(
        "null",
        r#"
void* fix_null(void) { return 0; }
"#,
    );
    expect_source_object_fault(
        common::cinch_corpus::source("ffi", "non_null_contract_violation_faults_without_unwinding"),
        &[&o],
        "cinchruntime: a foreign boundary contract was violated: null pointer where the binding requires non-null",
    ).expect("null-result-fault");
}
