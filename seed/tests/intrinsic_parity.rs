mod common;

use std::collections::BTreeSet;
use std::path::Path;

use cinch::arrays::{ArrayComputeOp, ArrayOp};
use cinch::core::{AllocOp, PrimOp};
use cinch::managed::ManagedOp;
use cinch::mvar::MVarOp;
use cinch_bootstrap::bootstrap::runtime_abi_manifest::BUILTIN_OPERATIONS;
use cinch::slots::SlotOp;
use cinch::stm::StmOp;
use cinch::sync_prim::{AtomicOp, ChannelOp, RwLockOp, SelectOp};
use cinch::types::Scalar;

/// Extract every quoted `"cinch.runtime.<name>"` literal from a source file.
fn extract_runtime_symbols(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let needle = "\"cinch.runtime.";
    let mut rest = text;
    while let Some(pos) = rest.find(needle) {
        let after = &rest[pos + 1..];
        if let Some(end) = after.find('"') {
            let sym = &after[..end];
            if sym.len() > "cinch.runtime.".len()
                && sym
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_')
            {
                found.insert(sym.to_string());
            }
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    found
}

/// Extract the monomorphic `cinch.runtime.*` names matched directly in `PrimOp::from_symbol`
/// (`seed/src/core.rs`) so newly added Seed intrinsics cannot slip past parity verification.
fn extract_seed_core_match_symbols(core_rs: &str) -> BTreeSet<String> {
    let start = core_rs
        .find("\"natMul\" => Nat(NatOp::Mul),")
        .expect("locate PrimOp::from_symbol monomorphic runtime match block");
    let slice = &core_rs[start..];
    let end = slice
        .find("_ => return None,")
        .expect("locate end of PrimOp::from_symbol monomorphic runtime match block");
    let block = &slice[..end];
    let mut out = BTreeSet::new();
    for line in block.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix('"') {
            if let Some(q) = rest.find('"') {
                if rest[q + 1..].trim_start().starts_with("=>") {
                    out.insert(format!("cinch.runtime.{}", &rest[..q]));
                }
            }
        }
    }
    out
}

/// Collect every user-facing `cinch.runtime.*` intrinsic recognized by Seed.
fn all_seed_runtime_intrinsics(repo_root: &Path) -> BTreeSet<String> {
    let mut syms = BTreeSet::new();

    for op in BUILTIN_OPERATIONS {
        syms.insert(op.descriptor().symbol.to_string());
    }
    for op in ArrayOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in ArrayComputeOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for scalar in Scalar::ALL {
        if !matches!(scalar, Scalar::I128 | Scalar::U128) {
            syms.insert(format!("cinch.runtime.arrayFromList{}", scalar.name()));
        }
    }
    for op in MVarOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in AtomicOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in RwLockOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in ChannelOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in SelectOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in StmOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in SlotOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in ManagedOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }
    for op in AllocOp::ALL {
        syms.insert(format!("cinch.runtime.{}", op.name()));
    }

    let core_rs = std::fs::read_to_string(repo_root.join("seed/src/core.rs"))
        .expect("read seed/src/core.rs");
    syms.extend(extract_seed_core_match_symbols(&core_rs));

    syms
}

/// Seed-only intrinsics whose wrappers are provided via the prebuilt stdlib `base.o`
/// (or synthesized internally by Seed's checker) rather than user-facing Stage 3
/// `foreign import ccall "cinch.runtime.*"` declarations.
/// Keep this list tight: any newly added `cinch.runtime.*` intrinsic must land in Stage 3.
const SEED_STDLIB_ONLY_ALLOWLIST: &[&str] = &[
    // Scoped explicit allocator capability intrinsics (compiled in base.o).
    "cinch.runtime.allocWithGlobal",
    "cinch.runtime.allocWithBump",
    "cinch.runtime.allocWithFixedBuffer",
    "cinch.runtime.allocWithPool",
    "cinch.runtime.allocWithBudget",
    "cinch.runtime.allocWithCustom",
    "cinch.runtime.allocCapBytes",
    "cinch.runtime.allocCapRaw",
    "cinch.runtime.allocCapFreeRaw",
    "cinch.runtime.allocCapUsed",
    "cinch.runtime.allocCapPeak",
    "cinch.runtime.allocCapCount",
    "cinch.runtime.allocCapReset",
    "cinch.runtime.allocCapIn",
    "cinch.runtime.allocCapEvacuate",
    // Refined-return stdlib intrinsics (`data/nat`, `data/int`) whose result promises
    // live in Seed's `prim_result_promise` / `base.o` rather than `platform-intrinsic`,
    // plus wide 128-bit and base-library-only externs not declared in `rc-decls.cinch`.
    "cinch.runtime.natRem",
    "cinch.runtime.natFromU128",
    "cinch.runtime.natToU128",
    "cinch.runtime.intFromI64",
    "cinch.runtime.intToI64",
    "cinch.runtime.intFromNat",
    "cinch.runtime.intToNat",
    "cinch.runtime.intFromI128",
    "cinch.runtime.intToI128",
    "cinch.runtime.symIntern",
    "cinch.runtime.symName",
    "cinch.runtime.symEq",
    "cinch.runtime.symCmp",
    "cinch.runtime.processArg",
];

#[test]
fn seed_runtime_intrinsics_have_stage3_registration_and_lowering() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let seed_syms = all_seed_runtime_intrinsics(&repo_root);
    assert!(
        seed_syms.len() >= 300,
        "expected >= 300 Seed runtime intrinsics, found {}",
        seed_syms.len()
    );

    // Every enumerated Seed intrinsic must genuinely resolve via `PrimOp::from_symbol`.
    for sym in &seed_syms {
        assert!(
            PrimOp::from_symbol(sym).is_some(),
            "Seed PrimOp::from_symbol failed to recognize {sym}"
        );
    }

    // Collect every `cinch.runtime.*` symbol registered in Stage 3 (`builtin.cinch` + manifest).
    let builtin_src = std::fs::read_to_string(repo_root.join("compiler/cinch/builtin.cinch"))
        .expect("read compiler/cinch/builtin.cinch");
    let manifest_src =
        std::fs::read_to_string(repo_root.join("seed/runtime/abi_source_manifest.rs"))
            .expect("read seed/runtime/abi_source_manifest.rs");
    let mut stage3_syms = extract_runtime_symbols(&builtin_src);
    stage3_syms.extend(extract_runtime_symbols(&manifest_src));

    let allowlist: BTreeSet<String> = SEED_STDLIB_ONLY_ALLOWLIST
        .iter()
        .map(|s| (*s).to_string())
        .collect();

    // 1. Every non-allowlisted Seed intrinsic must be registered in Stage 3.
    let missing_in_stage3: Vec<&String> = seed_syms
        .iter()
        .filter(|sym| !stage3_syms.contains(*sym) && !allowlist.contains(*sym))
        .collect();
    assert!(
        missing_in_stage3.is_empty(),
        "Seed `cinch.runtime.*` intrinsics missing from Stage 3 (`compiler/cinch/builtin.cinch`): {missing_in_stage3:?}"
    );

    // 2. Allowlist must stay tight (no stale entries that are now in Stage 3 or removed from Seed).
    let stale_allowlist: Vec<&String> = allowlist
        .iter()
        .filter(|sym| stage3_syms.contains(*sym) || !seed_syms.contains(*sym))
        .collect();
    assert!(
        stale_allowlist.is_empty(),
        "Stale entries in SEED_STDLIB_ONLY_ALLOWLIST (now in Stage 3 or absent from Seed): {stale_allowlist:?}"
    );

    // 3. Every `IntrinsicLowering` constructor defined in `builtin.cinch` must be handled
    //    in `compiler/cinch/runtime-ir/prim.cinch`, and every `SlotOp` constructor must be
    //    handled in `compiler/cinch/runtime-ir/array.cinch`.
    let prim_src =
        std::fs::read_to_string(repo_root.join("compiler/cinch/runtime-ir/prim.cinch"))
            .expect("read compiler/cinch/runtime-ir/prim.cinch");
    let array_src =
        std::fs::read_to_string(repo_root.join("compiler/cinch/runtime-ir/array.cinch"))
            .expect("read compiler/cinch/runtime-ir/array.cinch");

    for ctor in [
        "LowerDirect",
        "LowerFromList",
        "LowerArrayGet",
        "LowerArrayTakeSlot",
        "LowerColumnarGet",
        "LowerColumnarZip",
        "LowerTensorGet",
        "LowerTensorSet",
        "LowerSlot",
        "LowerRunMut",
        "LowerFinalizedNew",
        "LowerKeepAlive",
        "LowerIdentityArg",
    ] {
        assert!(
            prim_src.contains(ctor),
            "IntrinsicLowering constructor {ctor} is not lowered in compiler/cinch/runtime-ir/prim.cinch"
        );
    }

    for slot_ctor in [
        "SlotNew",
        "SlotLen",
        "SlotRead",
        "SlotWrite",
        "SlotTake",
        "SlotMove",
        "SlotClear",
        "SlotPrefetch",
        "SlotEnsureUnique",
        "SlotCopy",
    ] {
        assert!(
            array_src.contains(slot_ctor),
            "SlotOp constructor {slot_ctor} is not lowered in compiler/cinch/runtime-ir/array.cinch"
        );
    }

    // 4. Verify Stage 3 `ownership.cinch` no longer contains raw `array-argument-classes` tables
    //    and remains well under the 2,000 LOC ceiling.
    let ownership_src =
        std::fs::read_to_string(repo_root.join("compiler/cinch/runtime-ir/ownership.cinch"))
            .expect("read compiler/cinch/runtime-ir/ownership.cinch");
    assert!(
        !ownership_src.contains("array-argument-classes:"),
        "array-argument-classes must live in runtime-ir/intrinsics.cinch, not ownership.cinch"
    );
    let ownership_loc = ownership_src.lines().count();
    assert!(
        ownership_loc < 1900,
        "ownership.cinch should be well under 2,000 LOC ceiling (got {ownership_loc} LOC)"
    );
}

#[test]
fn stage3_descriptor_table_invariants_execute() {
    let dir = common::project(
        "intrinsic_parity_descriptors",
        &[(
            "Main.cinch",
            common::cinch_corpus::source("intrinsic_parity", "stage3_descriptor_table_invariants"),
        )],
    );
    let status = common::run(&dir, "Main.cinch");
    assert_eq!(
        status, 0,
        "stage3_descriptor_table_invariants failed with exit code {status}"
    );
    common::cleanup(&dir);
}

#[test]
fn runtime_intrinsics_roundtrip_runs_under_selected_frontend() {
    let status = common::source_frontend::run_source(
        common::cinch_corpus::source("intrinsic_parity", "runtime_intrinsics_roundtrip"),
    );
    assert_eq!(
        status,
        Ok(0),
        "runtime_intrinsics_roundtrip failed: {status:?}"
    );
}
