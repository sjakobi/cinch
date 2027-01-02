//! Slice 1: Type-level multiplicities (`data %1`, `data %aff`, `opaque data`,
//! `opaque type`), structural `type_mult` containment, signature honesty,
//! `Copy`/`Share` exclusion, and Perceus uniqueness RC / `Reuse` / `mark_mt`
//! bypass.
//!
//! Routed entirely through `common::source_frontend` for 100% parity testing
//! on both the Rust seed and the Stage 3 self-hosted compiler.

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;
use common::source_frontend::{
    check_sources, emit_project_source_ir_profile, run_source,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn make_project_dir(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("cinch_mult_{tag}_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create project directory");
    dir
}

fn expect_err(name: &str, src: &str, needles_any: &[&str]) {
    match check_sources(src, "<test>") {
        Ok(_) => panic!("{name}: expected compile error matching one of {needles_any:?}, but checked"),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                needles_any.iter().any(|n| msg.contains(n)),
                "{name}: error {msg:?} did not contain any of {needles_any:?}"
            );
        }
    }
}

fn expect_run(name: &str, src: &str, expected: i32) {
    match run_source(src) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation/run failed: {e}"),
    }
}

#[test]
fn data_erased_zero_multiplicity_and_prop_runtime_mult_are_rejected() {
    expect_err(
        "data-mult-zero",
        common::cinch_corpus::source("type_multiplicities", "data_erased_zero_multiplicity_and_prop_runtime_mult_are_rejected"),
        &["%0", "erased", "prop"],
    );

    expect_err(
        "prop-data-runtime-mult",
        common::cinch_corpus::source("type_multiplicities", "data_erased_zero_multiplicity_and_prop_runtime_mult_are_rejected_2"),
        &["Prop", "erased", "multiplicity"],
    );
}

#[test]
fn linear_data_enforces_exact_once_consumption_and_rejects_drop_or_dup() {
    // Positive: consumed once on every path.
    expect_run(
        "linear-consumed-once",
        common::cinch_corpus::source("type_multiplicities", "linear_data_enforces_exact_once_consumption_and_rejects_drop_or_dup"),
        42,
    );

    // Negative: dropped unused local.
    expect_err(
        "linear-dropped",
        common::cinch_corpus::source("type_multiplicities", "linear_data_enforces_exact_once_consumption_and_rejects_drop_or_dup_2"),
        &["multiplicity %1", "exactly once"],
    );

    // Negative: dropped via wildcard in `do`.
    expect_err(
        "linear-wildcard-drop",
        common::cinch_corpus::source("type_multiplicities", "linear_data_enforces_exact_once_consumption_and_rejects_drop_or_dup_3"),
        &["multiplicity %1", "exactly once"],
    );

    // Negative: asymmetric `if` branch consumption.
    expect_err(
        "linear-asymmetric-branch",
        common::cinch_corpus::source("type_multiplicities", "linear_data_enforces_exact_once_consumption_and_rejects_drop_or_dup_4"),
        &["multiplicity %1", "exactly once"],
    );

    // Negative: duplicated linear local.
    expect_err(
        "linear-duplicated",
        common::cinch_corpus::source("type_multiplicities", "linear_data_enforces_exact_once_consumption_and_rejects_drop_or_dup_5"),
        &["multiplicity %1", "exactly once"],
    );
}

#[test]
fn affine_data_allows_drop_but_rejects_duplication() {
    expect_run(
        "affine-drop-and-move",
        common::cinch_corpus::source("type_multiplicities", "affine_data_allows_drop_but_rejects_duplication"),
        42,
    );

    expect_err(
        "affine-duplicated",
        common::cinch_corpus::source("type_multiplicities", "affine_data_allows_drop_but_rejects_duplication_2"),
        &["multiplicity %aff", "at most once"],
    );
}

#[test]
fn structural_containment_through_option_result_tuples_and_records() {
    // Positive: `Option Tx` inherits `%1`; matching `Some tx` transfers obligation to `tx`
    // while `None` introduces zero linear obligations.
    expect_run(
        "option-and-tuple-containment",
        common::cinch_corpus::source("type_multiplicities", "structural_containment_through_option_result_tuples_and_records"),
        42,
    );

    // Negative: dropping `Some (MkTx 1)` (`Option Tx` is `%1`) is rejected!
    expect_err(
        "drop-option-linear",
        common::cinch_corpus::source("type_multiplicities", "structural_containment_through_option_result_tuples_and_records_2"),
        &["multiplicity %1", "exactly once"],
    );

    // Negative: wildcard-dropping the `%1` payload inside `Some _ -> 0` is rejected!
    expect_err(
        "wildcard-drop-inside-some",
        common::cinch_corpus::source("type_multiplicities", "structural_containment_through_option_result_tuples_and_records_3"),
        &["multiplicity %1", "exactly once"],
    );

    // Positive: disjoint field projection on a `%1` record consumes it once.
    expect_run(
        "disjoint-linear-record-projection",
        common::cinch_corpus::source("type_multiplicities", "structural_containment_through_option_result_tuples_and_records_4"),
        42,
    );
    // Negative: projecting only the `%many` field of a `%1` record drops its `%1` field!
    expect_err(
        "partial-record-projection-dropping-linear-field",
        common::cinch_corpus::source("type_multiplicities", "structural_containment_through_option_result_tuples_and_records_5"),
        &["multiplicity %1", "exactly once"],
    );
}

#[test]
fn signature_honesty_requires_explicit_linear_arrow_annotation() {
    // Unannotated `Tx -> Int` signature must be rejected.
    expect_err(
        "unannotated-linear-param-sig",
        common::cinch_corpus::source("type_multiplicities", "signature_honesty_requires_explicit_linear_arrow_annotation"),
        &["%1", "annotated", "linear"],
    );

    // Passing `%1` value to unrestricted polymorphic `forall a. a -> Int` must be rejected.
    expect_err(
        "pass-linear-to-poly-many",
        common::cinch_corpus::source("type_multiplicities", "signature_honesty_requires_explicit_linear_arrow_annotation_2"),
        &["%1", "linear"],
    );
}

#[test]
fn opaque_data_hides_constructors_and_exports_mult_in_interface() {
    let dir = make_project_dir("opaque-data-mult");
    std::fs::write(
        dir.join("lib.cinch"),
        common::cinch_corpus::source("type_multiplicities", "opaque_data_hides_constructors_and_exports_mult_in_interface"),
    )
    .unwrap();
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("type_multiplicities", "opaque_data_hides_constructors_and_exports_mult_in_interface_2"),
    )
    .unwrap();

    let ifaces = common::check_interfaces(&dir, "Main.cinch")
        .expect("opaque data interface check");
    let lib = ifaces.iter().find(|i| i.module == "lib").expect("lib interface");
    let conn = lib.exports.types.iter().find(|t| t.name == "Conn").expect("Conn type export");
    assert_eq!(conn.mult.as_deref(), Some("%1"), "Conn must publish mult=%1 in .cinchif");
    assert!(
        conn.ctors.iter().all(|c| c.private),
        "opaque data constructors must be marked private in .cinchif: {:?}",
        conn.ctors
    );
    let plain = lib.exports.types.iter().find(|t| t.name == "Plain").expect("Plain type export");
    assert_eq!(plain.mult, None, "%many types must omit mult in .cinchif");
    assert!(!lib.to_json().contains("\"mult\":\"%many\""));
    let code = common::drive_with_profile(
        Mode::Run,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    )
    .expect("opaque-data-run");
    assert_eq!(code, 42);
    common::cleanup(&dir);

    // Constructing `MkConn` outside `lib` must fail!
    let bad_dir = make_project_dir("opaque-data-private-ctor");
    std::fs::write(
        bad_dir.join("lib.cinch"),
        common::cinch_corpus::source("type_multiplicities", "opaque_data_hides_constructors_and_exports_mult_in_interface_3"),
    )
    .unwrap();
    std::fs::write(
        bad_dir.join("Main.cinch"),
        common::cinch_corpus::source("type_multiplicities", "opaque_data_hides_constructors_and_exports_mult_in_interface_4"),
    )
    .unwrap();
    let res = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &bad_dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    );
    match res {
        Ok(0) => panic!("constructing private opaque data constructor outside defining module must fail"),
        Ok(_) => {}
        Err(msg) => assert!(
            ["unknown", "not exported", "not in scope", "unmodeled", "exited"]
                .iter()
                .any(|n| msg.contains(n)),
            "unexpected error: {msg}"
        ),
    }
    common::cleanup(&bad_dir);
}

#[test]
fn copy_and_share_exclude_linear_and_affine_types_while_allowing_move_transfer() {
    // Shared capture across two `spawn` tasks is rejected (`!Share`),
    // while single-owner move transfer into one `spawn` task succeeds!
    expect_err(
        "affine-not-share-across-two-tasks",
        common::cinch_corpus::source("type_multiplicities", "copy_and_share_exclude_linear_and_affine_types_while_allowing_move_transfer"),
        &["at most once", "shareable", "Share", "used 2 time(s)"],
    );

    // Single-owner move transfer of `DeepUnique` `%1` resource into `spawn` and over `Channel` succeeds!
    let transfer_src = common::cinch_corpus::source("type_multiplicities", "copy_and_share_exclude_linear_and_affine_types_while_allowing_move_transfer_2");
    expect_run("deep-unique-channel-and-spawn-transfer", transfer_src, 42);
    let ir = emit_project_source_ir_profile(transfer_src, &TargetProfile::native())
        .expect("emit_ir for DeepUnique transfer");
    assert!(
        ir.contains("call i64 @cinch_task_spawn_unique("),
        "DeepUnique spawn closure (`direct`) must emit a call to @cinch_task_spawn_unique:\n{ir}"
    );
    assert!(
        ir.contains("call i64 @cinch_channel_new(i64") && ir.contains(", i64 3)"),
        "Channel of DeepUnique Packet must initialize with SCAN_UNIQUE (3):\n{ir}"
    );
}

#[test]
fn a_shared_value_survives_a_call_that_also_takes_a_linear_token() {
    expect_run(
        "shared-value-beside-linear-token",
        common::cinch_corpus::source("type_multiplicities", "a_shared_value_survives_a_call_that_also_takes_a_linear_token"),
        0,
    );
}

#[test]
fn perceus_uniqueness_elides_rc_branches_and_unboxes_single_word_handles() {
    let dir = make_project_dir("perceus-bypass");
    std::fs::write(
        dir.join("handles.cinch"),
        common::cinch_corpus::source("type_multiplicities", "perceus_uniqueness_elides_rc_branches_and_unboxes_single_word_handles"),
    )
    .unwrap();
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("type_multiplicities", "perceus_uniqueness_elides_rc_branches_and_unboxes_single_word_handles_2"),
    )
    .unwrap();

    let ifaces = common::check_interfaces(&dir, "Main.cinch").expect("interfaces");
    let handles = ifaces.iter().find(|i| i.module == "handles").expect("handles interface");
    let fd_layout = handles.layouts.iter().find(|l| l.name == "Fd").expect("Fd layout");
    assert_eq!(fd_layout.repr, "unboxed", "single-word %1 Fd must auto-unbox");

    let run_code = common::drive_with_profile(
        Mode::Run,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    )
    .expect("perceus-bypass-run");
    assert_eq!(run_code, 42);

    let ir_path = dir.join("program.ll");
    let ir_code = common::drive_with_profile(
        Mode::EmitIr,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        Some(ir_path.clone()),
        &TargetProfile::native(),
    )
    .expect("emit_ir for Perceus bypass");
    assert_eq!(ir_code, 0);
    let ir = std::fs::read_to_string(&ir_path).expect("read program.ll");
    common::cleanup(&dir);

    // Extract the direct LLVM IR function bodies belonging to `handles.*` and `Main.*`
    // (excluding pre-emitted base library modules and generic `.app` partial-application stubs).
    let mut user_ir = String::new();
    let mut in_user_fn = false;
    for line in ir.lines() {
        if line.starts_with("define ") {
            in_user_fn = (line.contains("handles.") || line.contains("Main.") || line.contains(".main\"("))
                && !line.contains(".app\"(");
        }
        if in_user_fn {
            user_ir.push_str(line);
            user_ir.push('\n');
            if line == "}" {
                in_user_fn = false;
            }
        }
    }
    assert!(
        !user_ir.is_empty(),
        "expected user IR definitions for handles.* and Main.*:\n{ir}"
    );
    assert!(
        !user_ir.contains("@cinch.rc.unique(") && !user_ir.contains("@cinch.typed.rc.unique("),
        "linear %1 Frame reuse/release must emit zero rc.unique branches:\n{user_ir}"
    );
    assert!(
        !user_ir.contains("@cinch_dup(")
            && !user_ir.contains("@cinch.rc.dup")
            && !user_ir.contains("@cinch.typed.rc.dup"),
        "linear %1 types must emit zero dup operations:\n{user_ir}"
    );
}

#[test]
fn closed_domains_distinguish_the_constructor_and_its_argument() {
    // Box carries its argument, Label is phantom. Only Box Ticket is linear.
    let source = common::cinch_corpus::source("type_multiplicities", "closed_domains");
    check_sources(source, "Main.cinch").expect("independent multiplicities for closed domains");
    expect_err(
        "linear-box-must-be-annotated",
        common::cinch_corpus::source("type_multiplicities", "closed_domains_refused"),
        &["%1"],
    );
}
