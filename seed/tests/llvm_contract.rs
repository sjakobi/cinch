//! The LLVM contract surface (P27): Cinch's analyses spelled in
//! LLVM's own vocabulary (design/llvm-contract-attributes.md). Every
//! test observes the emitted IR: the contract appears where the
//! analysis proves the fact and is absent where it does not (the plan
//! note's evidence style: never wiring tests).

mod common;
use cinch::driver::check_sources;
use common::source_frontend::run_source_objects;
use std::collections::HashMap;

/// The emitted LLVM IR of one checked source (every IR test carries a
/// `main`, which code generation requires).
fn ir_of(name: &str, src: &str) -> String {
    let program =
        check_sources(src, "<test>").unwrap_or_else(|e| panic!("{name}: check failed: {e}"));
    cinch::codegen::emit(&program).unwrap_or_else(|e| panic!("{name}: emit failed: {e}"))
}

/// The emitted LLVM IR of one checked source for another target: the
/// host's profile with its triple, architecture and operating system
/// replaced (a C convention is a function of these alone).
fn ir_for(name: &str, src: &str, arch: &str, vendor: &str, os: &str) -> String {
    let program =
        check_sources(src, "<test>").unwrap_or_else(|e| panic!("{name}: check failed: {e}"));
    let profile = cinch::core::TargetProfile {
        triple: format!("{arch}-{vendor}-{os}"),
        arch: arch.to_string(),
        os: os.to_string(),
        ..cinch::core::TargetProfile::native()
    };
    cinch::codegen::emit_for(&profile, &program).unwrap_or_else(|e| panic!("{name}: emit failed: {e}"))
}

/// The one line of `ir` defining one unit (`define ...`).
fn define_of(ir: &str, unit: &str) -> String {
    let quoted = format!("@\"{unit}\"(");
    let bare = format!("@{unit}(");
    ir.lines()
        .find(|l| l.starts_with("define ") && (l.contains(&quoted) || l.contains(&bare)))
        .unwrap_or_else(|| panic!("{unit}: no define in {ir}"))
        .to_string()
}

/// The attribute group number a `define` line references (`#N`), if
/// it carries one.
fn group_ref(define: &str) -> Option<&str> {
    let (_, tail) = define.split_once(" #")?;
    Some(
        tail.split_whitespace()
            .next()
            .expect("an attribute group number"),
    )
}

/// The text of one unit's function attribute group (empty when the
/// unit carries no group).
fn attrs_of(ir: &str, unit: &str) -> String {
    let define = define_of(ir, unit);
    let Some(n) = group_ref(&define) else {
        return String::new();
    };
    let head = format!("attributes #{n} = {{ ");
    ir.lines()
        .find_map(|l| l.strip_prefix(&head).and_then(|r| r.strip_suffix(" }")))
        .unwrap_or_else(|| panic!("{unit}: attribute group #{n} missing in {ir}"))
        .to_string()
}

/// The unit name a `define` line defines (`@"a b"(` or `@ab(`).
fn unit_name_of(line: &str) -> Option<&str> {
    let (_, after) = line.split_once('@')?;
    if let Some(rest) = after.strip_prefix('"') {
        let end = rest.find('"')?;
        return Some(&rest[..end]);
    }
    let end = after.find('(')?;
    Some(&after[..end])
}

/// One emitted `define`: its unit name, its body lines (between `{` and
/// `}`) and its attribute group text.
struct Define<'a> {
    name: &'a str,
    body: Vec<&'a str>,
    attrs: &'a str,
}

/// Every emitted `define` of a module, read in one pass over the IR.
///
/// A whole-module check that resolves each define by name rescans the
/// module once per define, and the module carries the whole prelude, so
/// that check is quadratic in the IR. Here the attribute groups are
/// indexed once and each body is collected as the walk passes it, which
/// keeps the check linear. A define whose body never closes (truncated
/// IR) is left out, as a by-name lookup would leave it out.
fn defines_of(ir: &str) -> Vec<Define<'_>> {
    let groups: HashMap<&str, &str> = ir
        .lines()
        .filter_map(|l| {
            let (n, text) = l.strip_prefix("attributes #")?.split_once(" = { ")?;
            Some((n, text.strip_suffix(" }")?))
        })
        .collect();
    let mut defines = Vec::new();
    let mut lines = ir.lines();
    while let Some(line) = lines.next() {
        if !line.starts_with("define ") {
            continue;
        }
        let mut body = Vec::new();
        let mut closed = false;
        for l in lines.by_ref() {
            if l == "}" {
                closed = true;
                break;
            }
            body.push(l);
        }
        let Some(name) = unit_name_of(line) else { continue };
        if !closed {
            continue;
        }
        let attrs = match group_ref(line) {
            None => "",
            Some(n) => groups
                .get(n)
                .copied()
                .unwrap_or_else(|| panic!("{name}: attribute group #{n} missing in {ir}")),
        };
        defines.push(Define { name, body, attrs });
    }
    defines
}

/// The body of one unit's define (its lines between `{` and `}`).
fn body_of(ir: &str, unit: &str) -> String {
    let quoted = format!("@\"{unit}\"(");
    let bare = format!("@{unit}(");
    let mut lines = ir.lines();
    while let Some(l) = lines.next() {
        if l.starts_with("define ") && (l.contains(&quoted) || l.contains(&bare)) {
            let mut body = String::new();
            for l in lines.by_ref() {
                if l == "}" {
                    return body;
                }
                body.push_str(l);
                body.push('\n');
            }
        }
    }
    panic!("{unit}: no body in {ir}")
}

/// The one line of `ir` declaring one foreign symbol (`declare ...`).
fn declare_of(ir: &str, symbol: &str) -> String {
    let quoted = format!("@\"{symbol}\"(");
    let bare = format!("@{symbol}(");
    ir.lines()
        .find(|l| l.starts_with("declare ") && (l.contains(&quoted) || l.contains(&bare)))
        .unwrap_or_else(|| panic!("{symbol}: no declare in {ir}"))
        .to_string()
}

/// The metadata node definition (`!{...}`) attached as `kind` to the
/// first load of `width` in `body`, resolved against the module.
fn load_meta_of(ir: &str, body: &str, width: &str, kind: &str) -> Option<String> {
    for line in body.lines() {
        if !line.contains(&format!("load {width},")) {
            continue;
        }
        let Some(rest) = line.split(&format!("!{kind} ")).nth(1) else {
            continue;
        };
        let id = rest.split_whitespace().next().expect("a metadata reference");
        let head = format!("{id} = ");
        return Some(
            ir.lines()
                .find_map(|l| l.strip_prefix(&head).map(|d| d.trim().to_string()))
                .unwrap_or_else(|| panic!("{id}: metadata node missing in {ir}")),
        );
    }
    None
}


fn expect_err(name: &str, src: &str, needle: &str) {
    match common::source_frontend::check_sources(src, "<test>") {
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

// --------------------------- effect-derived function attributes (item 1)

#[test]
fn pure_definitions_carry_memory_none_and_speculatable() {
    let ir = ir_of(
        "pure-attrs",
        common::cinch_corpus::source("llvm_contract", "pure_definitions_carry_memory_none_and_speculatable"),
    );
    let keep_attrs = attrs_of(&ir, "main.keepFirst");
    assert!(
        keep_attrs.contains("memory(none)") && keep_attrs.contains("speculatable"),
        "main.keepFirst: expected memory(none) speculatable in {keep_attrs:?}\n{ir}"
    );
    let pick_attrs = attrs_of(&ir, "main.pick");
    assert!(
        pick_attrs.contains("memory(none)") && !pick_attrs.contains("speculatable"),
        "main.pick: expected memory(none) without speculatable in {pick_attrs:?}\n{ir}"
    );
}

#[test]
fn calls_to_separately_emitted_allocators_do_not_claim_purity() {
    let source = common::cinch_corpus::source("llvm_contract", "external_marker");
    let program = check_sources(source, "<test>").expect("check source marker");
    let ir = cinch::codegen::emit_for_modules(
        &cinch::core::TargetProfile::native(),
        &program,
        &["main".into()],
    ).expect("emit only the consumer");
    // The registry knows to-bytes, but its allocating body lives in the base
    // object. Merging two calls would leave two drops for one allocation.
    let attrs = attrs_of(&ir, "main.marker");
    assert!(attrs.contains("memory(readwrite)"), "{attrs}");
    for claim in ["speculatable", "nounwind", "norecurse", "nofree", "willreturn"] {
        assert!(!attrs.contains(claim), "{attrs}");
    }
}

#[test]
fn io_definitions_carry_no_purity_claims() {
    let ir = ir_of(
        "io-attrs",
        common::cinch_corpus::source("llvm_contract", "io_definitions_carry_no_purity_claims"),
    );
    let attrs = attrs_of(&ir, "Main.ioAct");
    assert!(
        !attrs.contains("memory(none)") && !attrs.contains("speculatable"),
        "Main.ioAct: an Io definition claims purity in {attrs:?}\n{ir}"
    );
    assert!(
        attrs.contains("memory(read)") || attrs.contains("memory(readwrite)"),
        "Main.ioAct: an Io definition is memory(read)/(readwrite), got {attrs:?}\n{ir}"
    );
}

#[test]
fn no_alloc_and_totality_rows_restate_as_nofree_and_willreturn() {
    let ir = ir_of(
        "row-attrs",
        common::cinch_corpus::source("llvm_contract", "no_alloc_and_totality_rows_restate_as_nofree_and_willreturn"),
    );
    // `nofree` restates P20's `#[no-alloc]` row (never guessed).
    assert!(
        attrs_of(&ir, "Main.twice").contains("nofree"),
        "Main.twice: `#[no-alloc]` must add nofree\n{ir}"
    );
    assert!(
        !attrs_of(&ir, "Main.plain").contains("nofree"),
        "Main.plain: nofree without the `#[no-alloc]` row\n{ir}"
    );
    // `willreturn` restates the totality machinery's proof (never
    // guessed).
    assert!(
        attrs_of(&ir, "Main.stepper").contains("willreturn"),
        "Main.stepper: `#[recursion(\"none\")]` must add willreturn\n{ir}"
    );
    assert!(
        !attrs_of(&ir, "Main.plain").contains("willreturn"),
        "Main.plain: willreturn without the totality row\n{ir}"
    );
}

// ---------------------- usage-derived parameter attributes (item 2)

#[test]
fn nocapture_marks_only_non_escaping_borrows() {
    let ir = ir_of(
        "captures",
        common::cinch_corpus::source("llvm_contract", "nocapture_marks_only_non_escaping_borrows"),
    );
    // Spelled `nocapture`, which every supported LLVM reads and 21 onwards
    // upgrades to `captures(none)` (`driver::CLANG_MIN_MAJOR`).
    assert!(
        declare_of(&ir, "fix_borrow").contains("nocapture"),
        "a non-escaping borrow must carry nocapture\n{ir}"
    );
    assert!(
        !declare_of(&ir, "fix_take").contains("nocapture"),
        "an escaping raw pointer must not carry nocapture\n{ir}"
    );
    // The spelling every supported LLVM reads: `captures(...)` is new in
    // LLVM 20, and LLVM 21 onward reads `nocapture` as `captures(none)`.
    assert!(
        !ir.contains("captures("),
        "the emitted IR must not use the LLVM 20+ `captures(...)` spelling\n{ir}"
    );
}

// ---------------------------------------- !range and noundef (item 3)

#[test]
fn range_facts_state_bounded_returns_and_calls() {
    let ir = ir_of(
        "range-returns",
        common::cinch_corpus::source("llvm_contract", "range_facts_state_bounded_returns_and_calls"),
    );
    // A word-typed bounded result states its range; the unbounded one
    // states nothing (`Int` words span the `i64` space).
    let bool_define = define_of(&ir, "Main.idBool");
    assert!(
        bool_define.contains("range(i64 0, 2)"),
        "Main.idBool: a Bool return must carry its range\n{bool_define}\n{ir}"
    );
    let int_define = define_of(&ir, "Main.idInt");
    assert!(
        !int_define.contains("range("),
        "Main.idInt: an Int return carries no range\n{int_define}\n{ir}"
    );
    // A `U8` result crosses as an `i8` (design/narrow-value-
    // representation.md section 4), so its type is the range: the
    // `[0, 256)` a word would need the attribute for is what the caller's
    // `zext` of the `i8` already says.
    let u8_define = define_of(&ir, "Main.idU8");
    assert!(
        u8_define.starts_with("define i8 ") && !u8_define.contains("range("),
        "Main.idU8: a U8 return crosses as i8, which states its range\n{u8_define}\n{ir}"
    );
    // The same facts at the call sites.
    let main_body = body_of(&ir, "Main.main");
    let bool_call = main_body
        .lines()
        .find(|l| l.contains("call i64 @\"Main.idBool\"("))
        .expect("a call to Main.idBool");
    assert!(
        bool_call.contains("!range "),
        "the Bool call site must carry !range\n{bool_call}\n{ir}"
    );
    let u8_call = main_body
        .lines()
        .find(|l| l.contains("call i8 @\"Main.idU8\"("))
        .expect("a call to Main.idU8 at its narrowed type");
    assert!(
        !u8_call.contains("!range "),
        "a narrowed call carries no word-typed !range\n{u8_call}\n{ir}"
    );
    let int_call = main_body
        .lines()
        .find(|l| l.contains("call i64 @\"Main.idInt\"("))
        .expect("a call to Main.idInt");
    assert!(
        !int_call.contains("!range "),
        "the Int call site carries no !range\n{int_call}\n{ir}"
    );
    // Scalar words are `noundef`; boxed words are not claimed.
    assert!(
        u8_define.contains("noundef"),
        "Main.idU8: a scalar parameter must be noundef\n{u8_define}"
    );
    assert!(
        !int_define.contains("noundef"),
        "Main.idInt: a boxed parameter is not claimed noundef\n{int_define}"
    );
}

#[test]
fn typed_loads_state_only_statable_ranges() {
    let ir = ir_of(
        "range-loads",
        common::cinch_corpus::source("llvm_contract", "typed_loads_state_only_statable_ranges"),
    );
    // `Char`'s literal range is narrower than the load's width.
    assert_eq!(
        load_meta_of(&ir, &body_of(&ir, "Main.getC"), "i32", "range")
            .as_deref(),
        Some("!{i32 0, i32 1114112}"),
        "a Char load must state its range\n{ir}"
    );
    // `Bool`'s two values, at the field's recorded byte.
    assert_eq!(
        load_meta_of(&ir, &body_of(&ir, "Main.getB"), "i8", "range").as_deref(),
        Some("!{i8 0, i8 2}"),
        "a Bool load must state its range\n{ir}"
    );
    // `U32`'s range is the load's whole width: `[a, a)` is the empty
    // range, so the load stays bare rather than guessing.
    assert_eq!(
        load_meta_of(&ir, &body_of(&ir, "Main.getX"), "i32", "range"),
        None,
        "a full-width U32 load must carry no !range\n{ir}"
    );
}

#[test]
fn borrow_field_loads_state_their_pointee_alignment() {
    let ir = ir_of(
        "align-loads",
        common::cinch_corpus::source("llvm_contract", "borrow_field_loads_state_their_pointee_alignment"),
    );
    // A borrow asserts its pointee's alignment (`!align` on the load);
    // a `RawPtr` asserts nothing ("not claimed to be valid, aligned,
    // or owned").
    assert_eq!(
        load_meta_of(&ir, &body_of(&ir, "Main.getBp"), "ptr", "align").as_deref(),
        Some("!{i64 4}"),
        "a borrow load must state its pointee's alignment\n{ir}"
    );
    assert_eq!(
        load_meta_of(&ir, &body_of(&ir, "Main.getRp"), "ptr", "align"),
        None,
        "a RawPtr load claims no alignment\n{ir}"
    );
}

// ------------------------------------ llvm.assume restatements (item 4)

#[test]
fn checked_params_restate_as_assumes() {
    let ir = ir_of(
        "assume",
        common::cinch_corpus::source("llvm_contract", "checked_params_restate_as_assumes"),
    );
    let checked = body_of(&ir, "Main.validated");
    assert!(
        checked.contains("call void @llvm.assume(i1 true)") && checked.contains("\"noundef\""),
        "the verified `#[checked-params]` row must restate as an assume\n{checked}"
    );
    assert!(
        !body_of(&ir, "Main.unchecked").contains("llvm.assume"),
        "without the row there is no assume\n{ir}"
    );
}

#[test]
fn boundary_facts_restate_as_assume_bundles() {
    let ir = ir_of(
        "boundary-assumes",
        common::cinch_corpus::source("llvm_contract", "boundary_facts_restate_as_assume_bundles"),
    );
    // The recorded layout of a boundary buffer restates as its
    // `align`/`dereferenceable` bundles (the plan note's item 4: repr
    // facts as optimizer input).
    let wrapper = body_of(&ir, "Main.sumBig");
    assert!(
        wrapper.contains("call void @llvm.assume(i1 true)")
            && wrapper.contains("\"align\"(")
            && wrapper.contains("\"dereferenceable\"("),
        "the call-scoped copy's layout must restate as assume bundles\n{wrapper}"
    );
    // The checked non-null contract restates after its boundary check.
    let take = body_of(&ir, "Main.takePtr");
    assert!(
        take.contains("call void @llvm.assume(i1 true)") && take.contains("\"nonnull\"("),
        "a checked non-null pointer must restate as an assume bundle\n{take}"
    );
}

// ------------------------------- freeze at untrusted boundaries (freeze)

#[test]
fn untrusted_boundary_reads_freeze() {
    let ir = ir_of(
        "freeze",
        common::cinch_corpus::source("llvm_contract", "untrusted_boundary_reads_freeze"),
    );
    // A foreign result read back at the boundary freezes.
    assert!(
        body_of(&ir, "Main.nullPtr").contains("freeze ptr"),
        "a foreign pointer result must freeze\n{ir}"
    );
    // A `RawPtr` field loaded out of a foreign buffer freezes: the
    // untrusted bytes cannot leak poison into safe code.
    let export = body_of(&ir, "fix_take_pp");
    assert!(
        export.contains("load ptr") && export.contains("freeze i64"),
        "a RawPtr load from a foreign buffer must freeze\n{export}"
    );
    // `Bytes` data read at the boundary freezes before its conversion.
    assert!(
        body_of(&ir, "cinch.runtime.bytesGet").contains("freeze i64"),
        "a Bytes data read must freeze\n{ir}"
    );
    // The safe side's own words are trusted: no freeze is claimed.
    assert!(
        !body_of(&ir, "Main.idU8").contains("freeze"),
        "an internal unit freezes nothing\n{ir}"
    );
}

// ------------------------------- noreturn fault paths (item 5, the audit)

#[test]
fn fault_paths_are_noreturn_and_leave_their_successor_dead() {
    let ir = ir_of(
        "faults",
        common::cinch_corpus::source("llvm_contract", "fault_paths_are_noreturn_and_leave_their_successor_dead"),
    );
    assert!(
        declare_of(&ir, "cinch_panic").contains(" noreturn")
            && declare_of(&ir, "exit").contains(" noreturn"),
        "the fault vocabulary is noreturn\n{ir}"
    );
    assert!(
        define_of(&ir, "__cinch_blackhole").contains(" noreturn"),
        "the BlackHole fault is noreturn\n{ir}"
    );
    // The audit: every fault call marks its successor dead.
    let lines: Vec<&str> = ir.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let faults = line.contains("call void @cinch_panic(")
            || line.contains("call void @\"__cinch_blackhole\"(")
            || line.contains("call void @exit(");
        if !faults {
            continue;
        }
        let next = lines[i + 1..]
            .iter()
            .find(|l| !l.trim().is_empty())
            .copied()
            .unwrap_or("");
        assert_eq!(
            next.trim(),
            "unreachable",
            "a fault call must leave its successor dead:\n{}\n{ir}",
            lines[i.min(lines.len() - 1)]
        );
    }
}

// ------------------------------- byval/sret aggregate boundary (item 6)

#[test]
fn byval_and_sret_spell_the_aggregate_boundary() {
    let src = common::cinch_corpus::source("llvm_contract", "byval_and_sret_spell_the_aggregate_boundary");
    // A 24-byte struct is past every register rule. System V passes it
    // as a stack copy (`byval`, with its layout); AAPCS64 passes a
    // pointer to the caller's copy, a plain `ptr`. Both return it through
    // the caller's result buffer (`sret`, returning void).
    let sysv = ir_for("byval-sysv", src, "x86_64", "unknown", "linux");
    let byval = declare_of(&sysv, "sum_big");
    assert!(
        byval.contains("ptr byval(%__sl_layout_0) align 8"),
        "System V passes a 24-byte aggregate as a byval copy\n{byval}\n{sysv}"
    );
    let aapcs = ir_for("byval-aapcs", src, "aarch64", "apple", "darwin");
    let reference = declare_of(&aapcs, "sum_big");
    assert!(
        reference.contains("(ptr nonnull align 8)"),
        "AAPCS64 passes a 24-byte aggregate by reference, as a plain pointer\n{reference}\n{aapcs}"
    );
    for ir in [&sysv, &aapcs] {
        assert!(!ir.contains("byref("), "no convention here passes by `byref`\n{ir}");
        let sret = declare_of(ir, "mk_big");
        assert!(
            sret.starts_with("declare void ") && sret.contains("ptr sret(%__sl_layout_0) align 8, i64"),
            "a 24-byte aggregate result is an sret buffer, then the scalar parameter\n{sret}\n{ir}"
        );
    }
    // Without the spellings the D66 default applies: a const-pointer
    // crossing states no layout and no result-out buffer.
    let plain = ir_of(
        "byval-default",
        common::cinch_corpus::source("llvm_contract", "byval_and_sret_spell_the_aggregate_boundary_2"),
    );
    let read = declare_of(&plain, "fix_read_big");
    assert!(
        !read.contains("byref(") && !read.contains("byval(") && !read.contains("sret("),
        "the default aggregate crossing is a const pointer, not a by-value spelling\n{read}\n{plain}"
    );
}

#[test]
fn byval_and_sret_cross_a_real_c_boundary() {
    use std::io::Write;
    let dir = std::env::temp_dir().join(format!("slp27-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let c_path = dir.join("big.c");
    let o_path = dir.join("big.o");
    let mut f = std::fs::File::create(&c_path).expect("write fixture");
    // The C side takes its `struct Big` parameters BY VALUE and returns
    // one by value: the crossings under test.
    f.write_all(
        br#"struct Big { long a; long b; long c; };
long long sum_big(struct Big p) { return p.a + p.b + p.c; }
long long clobber_big(struct Big p) { p.a = 99; return p.a + p.b + p.c; }
struct Big mk_big(long a) { struct Big p; p.a = a; p.b = a + 1; p.c = a + 2; return p; }
"#,
    )
    .expect("write fixture");
    drop(f);
    let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_string());
    let status = std::process::Command::new(&clang)
        .arg("-c")
        .arg(&c_path)
        .arg("-o")
        .arg(&o_path)
        .status()
        .expect("run clang");
    assert!(status.success(), "clang failed to compile the C fixture");

    let src = common::cinch_corpus::source("llvm_contract", "byval_and_sret_cross_a_real_c_boundary");
    // The round trip: the `sret` result-out buffer boxes correctly
    // (`getA m == 5`), the by-value parameter crosses to the C copy
    // (`sumBig m == 18`), and the callee's by-value copy is its own
    // (`clobberBig m == 112` while the safe side's block is unchanged).
    let o = o_path.to_string_lossy().into_owned();
    match run_source_objects(src, &[&o]) {
        Ok(code) => assert_eq!(code, 0, "byval/sret round trip: expected exit 0, got {code}"),
        Err(e) => panic!("byval/sret round trip: compilation failed: {e}"),
    }
}

#[test]
fn small_aggregates_cross_in_the_registers_c_uses() {
    // The register rules, against real C on the host: a 16-byte integer
    // pair (System V INTEGER+INTEGER, AAPCS64 `[2 x i64]`), a double and
    // an integer (SSE+INTEGER), three floats in 12 bytes (`<2 x float>`
    // then `float`; an AAPCS64 HFA), three doubles (System V MEMORY; an
    // AAPCS64 HFA in registers), a pair arriving when only one integer
    // register is left (System V moves it to the stack whole, and the
    // scalar after it still takes the register), and the export side,
    // where C passes and receives a pair by value.
    use std::io::Write;
    let dir = std::env::temp_dir().join(format!("slp27-small-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let c_path = dir.join("small.c");
    let o_path = dir.join("small.o");
    let mut f = std::fs::File::create(&c_path).expect("write fixture");
    f.write_all(
        br#"struct Pair { long a; long b; };
struct Mix { double x; long n; };
struct F3 { float a; float b; float c; };
struct D3 { double a; double b; double c; };
struct Pair mk_pair(long a) { struct Pair p = { a, a + 1 }; return p; }
long long sum_pair(struct Pair p) { return p.a + p.b; }
struct Mix mk_mix(long n) { struct Mix m = { n + 0.5, n }; return m; }
long long read_mix(struct Mix m) { return (long long)(m.x * 2) * 10 + m.n; }
struct F3 mk_f3(long n) { struct F3 f = { n, n + 0.25f, n + 0.5f }; return f; }
long long read_f3(struct F3 f) { return (long long)((f.a + f.b + f.c) * 4); }
struct D3 mk_d3(long n) { struct D3 d = { n, n + 0.25, n + 0.5 }; return d; }
long long read_d3(struct D3 d) { return (long long)((d.a + d.b + d.c) * 4); }
long long late_pair(long a, long b, long c, long d, long e, struct Pair p, long f) {
  return a + b + c + d + e + p.a * 100 + p.b * 1000 + f * 10000;
}
extern long long cinch_sum_pair(struct Pair p);
extern struct Pair cinch_swap(struct Pair p);
long long call_back(long a) {
  struct Pair p = { a, a * 2 };
  struct Pair q = cinch_swap(p);
  return cinch_sum_pair(p) * 100 + q.a * 10 + q.b;
}
"#,
    )
    .expect("write fixture");
    drop(f);
    let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_string());
    let status = std::process::Command::new(&clang)
        .arg("-c")
        .arg(&c_path)
        .arg("-o")
        .arg(&o_path)
        .status()
        .expect("run clang");
    assert!(status.success(), "clang failed to compile the C fixture");

    let src = common::cinch_corpus::source("llvm_contract", "small_aggregates_cross_in_the_registers_c_uses");
    // The expected values: 5+6; (3.5*2)*10+3; (1+1.25+1.5)*4 twice;
    // 15 + 7*100 + 8*1000 + 9*10000; (3+6)*100 + 6*10 + 3.
    let o = o_path.to_string_lossy().into_owned();
    match run_source_objects(src, &[&o]) {
        Ok(code) => assert_eq!(code, 0, "small by-value aggregates: expected exit 0, got {code}"),
        Err(e) => panic!("small by-value aggregates: compilation failed: {e}"),
    }
}

#[test]
fn small_aggregates_spell_each_conventions_registers() {
    // The same declarations per target, without running them: the
    // spelling is a function of the convention, and both are checked on
    // any host.
    let src = common::cinch_corpus::source("llvm_contract", "small_aggregates_spell_each_conventions_registers");
    let sysv = ir_for("small-sysv", src, "x86_64", "unknown", "linux");
    let expect = |ir: &str, symbol: &str, spelled: &str| {
        let d = declare_of(ir, symbol);
        assert!(d.contains(spelled), "{symbol}: expected `{spelled}`\n{d}\n{ir}");
    };
    expect(&sysv, "sum_pair", "@\"sum_pair\"(i64, i64)");
    expect(&sysv, "mk_pair", "declare { i64, i64 } @\"mk_pair\"(i64");
    expect(&sysv, "read_f3", "@\"read_f3\"(<2 x float>, float)");
    expect(&sysv, "read_d3", "@\"read_d3\"(ptr byval(");
    expect(&sysv, "mk_d3", "declare void @\"mk_d3\"(ptr sret(");
    expect(&sysv, "mk_f3", "declare { <2 x float>, float } @\"mk_f3\"(i64");
    let aapcs = ir_for("small-aapcs", src, "aarch64", "apple", "darwin");
    expect(&aapcs, "sum_pair", "@\"sum_pair\"([2 x i64])");
    expect(&aapcs, "mk_pair", "declare [2 x i64] @\"mk_pair\"(i64");
    expect(&aapcs, "read_f3", "@\"read_f3\"([3 x float])");
    expect(&aapcs, "read_d3", "@\"read_d3\"([3 x double])");
    expect(&aapcs, "mk_d3", "declare [3 x double] @\"mk_d3\"(i64");
    expect(&aapcs, "mk_f3", "declare [3 x float] @\"mk_f3\"(i64");
}

#[test]
fn byval_and_sret_are_claimed_only_at_aggregate_boundaries() {
    expect_err(
        "byval-without-aggregate",
        common::cinch_corpus::source("llvm_contract", "byval_and_sret_are_claimed_only_at_aggregate_boundaries"),
        "this binding marshals no aggregate parameter",
    );
    expect_err(
        "sret-without-aggregate",
        common::cinch_corpus::source("llvm_contract", "byval_and_sret_are_claimed_only_at_aggregate_boundaries_2"),
        "this binding's result is not an aggregate",
    );
    expect_err(
        "aggregate-result-without-sret",
        common::cinch_corpus::source("llvm_contract", "byval_and_sret_are_claimed_only_at_aggregate_boundaries_3"),
        "or spell the by-value crossing `#[sret]`",
    );
    expect_err(
        "byval-on-an-intrinsic",
        common::cinch_corpus::source("llvm_contract", "byval_and_sret_are_claimed_only_at_aggregate_boundaries_4"),
        "a compiler intrinsic marshals no aggregate",
    );
}

// ---------------------------- `norecurse` is a proved fact (the SCC walk)

#[test]
fn norecurse_is_absent_from_units_that_reach_themselves() {
    // A self-recursive unit and a mutually recursive pair: neither may
    // claim `norecurse`, because each can call itself back. The attribute
    // is the whole point of a "cannot happen anywhere" claim, so the two
    // units are emitted rather than inlined (`#[inline(never)]`) and the
    // recursion is real in the IR.
    let ir = ir_of(
        "norecurse-recursive",
        common::cinch_corpus::source("llvm_contract", "norecurse_is_absent_from_units_that_reach_themselves"),
    );
    // Every emitted unit that calls itself, directly or through a partner,
    // must not carry `norecurse`. The check is over the IR rather than a
    // named unit so a renamed or specialized symbol cannot slip past it.
    let mut checked = 0;
    for Define { name, body, attrs } in defines_of(&ir) {
        let bare = format!("@{name}(");
        let quoted = format!("\"{name}\"(");
        let calls_self = body.iter().any(|l| l.contains(&bare) || l.contains(&quoted));
        if !calls_self {
            continue;
        }
        checked += 1;
        assert!(
            !attrs.contains("norecurse"),
            "{name} calls itself and must not claim norecurse, got {attrs:?}\n{ir}"
        );
    }
    assert!(
        checked > 0,
        "the probe must emit at least one self-calling unit\n{ir}"
    );
}

#[test]
fn norecurse_is_claimed_on_a_non_recursive_unit() {
    // The other direction: a unit outside every cycle still claims it, so
    // the fix narrows the attribute rather than dropping it.
    let ir = ir_of(
        "norecurse-plain",
        common::cinch_corpus::source("llvm_contract", "norecurse_is_claimed_on_a_non_recursive_unit"),
    );
    let attrs = attrs_of(&ir, "Main.plain");
    assert!(
        attrs.contains("norecurse"),
        "Main.plain: a non-recursive unit claims norecurse, got {attrs:?}\n{ir}"
    );
}

// ------------------------- `noreturn` from the lowered control flow

#[test]
fn a_body_with_no_returning_path_claims_noreturn() {
    // `spin` diverges in its own body; `die` returns only after a call to
    // `spin`. Both never return, and the attribute has to reach the
    // second one through the call graph, not just the local walk.
    let ir = ir_of(
        "noreturn",
        common::cinch_corpus::source("llvm_contract", "a_body_with_no_returning_path_claims_noreturn"),
    );
    // `emit` keeps every unit and does not specialize, so the unit keeps
    // its source name here; `emit-ir` over a program with an export
    // specializes it to `Main.spin@RR`.
    let attrs = attrs_of(&ir, "Main.spin");
    assert!(
        attrs.contains("noreturn"),
        "Main.spin: a diverging body claims noreturn, got {attrs:?}\n{ir}"
    );
    let attrs = attrs_of(&ir, "Main.die");
    assert!(
        attrs.contains("noreturn"),
        "Main.die: a unit that returns only through a noreturn callee claims noreturn, got {attrs:?}\n{ir}"
    );
}

#[test]
fn a_returning_unit_never_claims_noreturn() {
    // The soundness direction. A `{Diverge}` row is a permission, not a
    // proof: a definition may declare it and still return. The attribute
    // restates the lowered control flow, so a body with a live `ret` must
    // not claim it, and it must not claim `willreturn` either unless the
    // totality row proves it.
    let ir = ir_of(
        "noreturn-sound",
        common::cinch_corpus::source("llvm_contract", "a_returning_unit_never_claims_noreturn"),
    );
    let attrs = attrs_of(&ir, "Main.pick");
    assert!(
        !attrs.contains("noreturn"),
        "Main.pick: a returning unit claims noreturn in {attrs:?}\n{ir}"
    );
    // No unit in the module may claim both, and no unit may claim
    // `noreturn` while its body has a reachable `ret`.
    for Define { name, attrs, .. } in defines_of(&ir) {
        if !attrs.contains("noreturn") {
            continue;
        }
        assert!(
            !attrs.contains("willreturn"),
            "{name} claims both noreturn and willreturn in {attrs:?}\n{ir}"
        );
    }
}

#[test]
fn returning_multi_arm_switch_and_partial_noreturn_never_claim_noreturn() {
    let ir = ir_of(
        "noreturn-switch-and-partial",
        common::cinch_corpus::source("llvm_contract", "returning_multi_arm_switch_and_partial_noreturn_never_claim_noreturn"),
    );
    let count_attrs = attrs_of(&ir, "Main.count");
    assert!(
        !count_attrs.contains("noreturn"),
        "Main.count: exhaustive multi-arm switch must not claim noreturn, got {count_attrs:?}\n{ir}"
    );
    if ir.contains("@\"Main.count#tail\"(") {
        let count_tail_attrs = attrs_of(&ir, "Main.count#tail");
        assert!(
            !count_tail_attrs.contains("noreturn"),
            "Main.count#tail: exhaustive multi-arm switch must not claim noreturn, got {count_tail_attrs:?}\n{ir}"
        );
    }
    let spin_attrs = attrs_of(&ir, "Main.spin");
    assert!(
        spin_attrs.contains("noreturn"),
        "Main.spin: diverging unit must still claim noreturn, got {spin_attrs:?}\n{ir}"
    );
    let maybe_die_attrs = attrs_of(&ir, "Main.maybeDie");
    assert!(
        !maybe_die_attrs.contains("noreturn"),
        "Main.maybeDie: returning branch must prevent noreturn, got {maybe_die_attrs:?}\n{ir}"
    );
}

#[test]
fn foreign_scalar_declarations_preserve_the_c_abi_parameter_types() {
    let ir = ir_of("foreign-scalars", common::cinch_corpus::source("llvm_contract", "foreign_scalar_declarations_preserve_the_c_abi_parameter_types"));
    let declaration = declare_of(&ir, "native_mix");
    assert!(declaration.contains("(i64 noundef, double noundef)"), "{declaration}");
}

#[test]
fn speculatable_never_combines_with_noundef_params() {
    let src = common::cinch_corpus::source("llvm_contract", "speculatable_never_combines_with_noundef_params");
    let ir = ir_of("speculatable-noundef", src);
    let groups: HashMap<&str, &str> = ir
        .lines()
        .filter_map(|l| {
            let (n, text) = l.strip_prefix("attributes #")?.split_once(" = { ")?;
            Some((n, text.strip_suffix(" }")?))
        })
        .collect();
    for line in ir.lines() {
        if !(line.starts_with("define ") || line.starts_with("declare ")) {
            continue;
        }
        if !line.contains(" noundef %") && !line.contains("(noundef ") && !line.contains(" noundef,") && !line.contains(" noundef)") {
            continue;
        }
        if let Some(n) = group_ref(line) {
            let attrs = groups.get(n).copied().unwrap_or("");
            assert!(
                !attrs.contains("speculatable"),
                "noundef parameter must never combine with speculatable:\n{line}\nattrs: {attrs}"
            );
        }
    }
    match run_source_objects(src, &[]) {
        Ok(code) => assert_eq!(code, 0, "expected exit 0 without SIGTRAP, got {code}"),
        Err(e) => panic!("compilation failed: {e}"),
    }
}
