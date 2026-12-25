//! Formal verification integration tests for the Kafka client & stdlib compression:
//! 1. Machine-checked `by bv_decide` LRAT `KernelCert` proofs attached directly to
//!    `Kafka.Client.RetryClassifier` (`compute-backoff-ms-bounded`, `compute-backoff-ms-monotone`)
//!    and `Kafka.Client.Murmur2` (`to-positive-nonneg-and-idempotent`).
//! 2. Negative tamper-sensitivity tests verifying that:
//!      - Removing the shift-overflow guard from `compute-backoff-ms` is disproved by `bv_decide`.
//!      - Tampering with `snappy-mask-crc32c` is disproved by `bv_decide`.
//!      - Removing a guard from the shipped `Kafka.Client.Kernel` is disproved by `bv_decide`.
//!
//! Routed through `common::drive_with_profile` / `common::source_frontend` for full Stage 3 parity.
mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;
use common::source_frontend::check_sources;

#[test]
fn kafka_client_bv_decide_backoff_and_murmur2_proofs_verify() {
    let dir = common::project(
        "kafka_client_bv_proofs",
        &[
            (
                "text/murmur.cinch",
                include_str!("../../packages/stdlib/text/murmur.cinch"),
            ),
            (
                "kafka/errors.cinch",
                include_str!("../../packages/kafka-client/kafka/errors.cinch"),
            ),
            (
                "kafka/client/murmur2.cinch",
                include_str!("../../packages/kafka-client/kafka/client/murmur2.cinch"),
            ),
            (
                "kafka/client/retry-classifier.cinch",
                include_str!("../../packages/kafka-client/kafka/client/retry-classifier.cinch"),
            ),
            (
                "Main.cinch",
                common::cinch_corpus::source("kafka_formal_proofs", "kafka_client_bv_decide_backoff_and_murmur2_proofs_verify"),
            ),
        ],
    );
    assert_eq!(common::run(&dir, "Main.cinch"), 0);
    common::cleanup(&dir);
}

#[test]
fn formal_proofs_are_mutation_sensitive_and_catch_real_bugs() {
    // 1. Buggy exponential backoff without shift-overflow guard wraps `0x0001_0000_0000_0000 << 16` to 0!
    let buggy_backoff = common::cinch_corpus::source("kafka_formal_proofs", "formal_proofs_are_mutation_sensitive_and_catch_real_bugs");
    assert!(
        check_sources(buggy_backoff, "buggy-backoff.cinch").is_err(),
        "bv_decide must disprove shift-wrapping exponential backoff"
    );

    // 2. Buggy Snappy CRC-32C unmask (wrong rotation count 14 instead of 15) must be disproved by bv_decide!
    let buggy_snappy = common::cinch_corpus::source("kafka_formal_proofs", "formal_proofs_are_mutation_sensitive_and_catch_real_bugs_2");
    assert!(
        check_sources(buggy_snappy, "buggy-snappy.cinch").is_err(),
        "bv_decide must disprove corrupted Snappy CRC-32C unmask"
    );

    // 3. Tampering with the real `Kafka.Client.Kernel.txn-kernel-step` (dropping the `part-added == 1`
    // guard before `txn-evt-produce`) MUST be disproved by `bv_decide`!
    let tampered_kernel = include_str!("../../packages/kafka-client/kafka/client/kernel.cinch")
        .replace(
            "if eq-u8 part-added 1 then pack txn-phase-in-txn 1\n      else pack txn-phase-in-txn 0",
            "pack txn-phase-in-txn 1",
        );
    assert_ne!(
        tampered_kernel,
        include_str!("../../packages/kafka-client/kafka/client/kernel.cinch"),
        "tamper replacement must match Kafka.Client.Kernel"
    );
    let tamper_dir = common::project(
        "kafka_kernel_tamper",
        &[
            ("kafka/client/kernel.cinch", &tampered_kernel),
            (
                "Main.cinch",
                common::cinch_corpus::source("kafka_formal_proofs", "formal_proofs_are_mutation_sensitive_and_catch_real_bugs_3"),
            ),
        ],
    );
    let tamper_res = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &tamper_dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    );
    common::cleanup(&tamper_dir);
    assert!(
        tamper_res.is_err(),
        "tampered Kafka.Client.Kernel must be rejected at compile time"
    );
}

/// Run a test program of the package, with `from` replaced by `to` in one of its modules.
fn explore(test: &str, module: &str, from: &str, to: &str) -> Result<i32, String> {
    let dir = common::kafka_broker::project("kafka_explore", &[("Main.cinch", test)])?;
    let path = dir.join(module);
    let source = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    assert!(source.contains(from), "{module} doesn't contain {from}");
    std::fs::write(&path, source.replace(from, to)).map_err(|e| e.to_string())?;
    let result =
        common::drive_with_profile(Mode::Run, StageMode::Refresh, &dir, "Main.cinch", None, &TargetProfile::native());
    common::cleanup(&dir);
    result
}

#[test]
fn every_streams_event_in_every_state() {
    let test = include_str!("../../packages/kafka-client/tests/test-kernels.cinch");
    let kernel = "kafka/streams/kernel.cinch";
    assert_eq!(explore(test, kernel, "", ""), Ok(0));
    // New input after an acknowledgement would be committed without being written.
    let process = "phase = eos-open, ack-mask = 0, dirty = True";
    assert_eq!(explore(test, kernel, process, "phase = eos-open, ack-mask = s.ack-mask, dirty = True"), Ok(1));
}

#[test]
fn members_join_and_leave_in_any_order() {
    let test = include_str!("../../packages/kafka-client/tests/test-task-assignor.cinch");
    let assignor = "kafka/streams/assignor.cinch";
    assert_eq!(explore(test, assignor, "", ""), Ok(0));
    // The assignor would forget what the members own already.
    let owned = "(eq-i32 tp.partition partition && member tp.topic shape.sources)";
    assert_eq!(explore(test, assignor, owned, "False"), Ok(1));
}

#[test]
fn consumers_rebalance_in_any_order() {
    let test = include_str!("../../packages/kafka-client/tests/test-rebalance.cinch");
    let assignor = "kafka/client/assignor.cinch";
    assert_eq!(explore(test, assignor, "", ""), Ok(0));
    // A partition would be assigned while its old owner still has it.
    let allowed = "eq-u8 owner owner-c0 || eq-u8 (ok (rebal-transfer owner owner-c0)) 1";
    assert_eq!(explore(test, assignor, allowed, "True"), Ok(1));
}
