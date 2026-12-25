//! Native production EOS v2 against the Mock broker. All compilation follows the
//! selected source frontend via common.
mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;

fn stalled_main_src() -> &'static str { common::cinch_corpus::source("kafka_streams_eos", "stalled_main") }

#[test]
fn native_eos_source_checks_real_deadline_views_and_default_owner() {
    let dir = common::kafka_broker::project("kafka_eos_sourcecheck", &[
        ("test-streams-eos.cinch", include_str!("../../packages/kafka-client/tests/test-streams-eos.cinch")),
        ("TestEosStalled.cinch", stalled_main_src()),
    ]).unwrap();
    let result = common::drive_with_profile(Mode::Check, StageMode::Refresh, &dir,
        "TestEosStalled.cinch", None, &TargetProfile::native());
    common::cleanup(&dir);
    result.unwrap_or_else(|e| panic!("real EOS source check failed:\n{e}"));
}

#[test]
fn native_eos_runtime_checks_prepared_service_and_same_state_deadline_views() {
    let dir = common::kafka_broker::project("kafka_eos_runtime_sourcecheck", &[
        ("Main.cinch", common::cinch_corpus::source("kafka_streams_eos", "native_eos_runtime_checks_prepared_service_and_same_state_deadline_views")),
    ]).unwrap();
    let result = common::drive_with_profile(Mode::Check, StageMode::Refresh, &dir,
        "Main.cinch", None, &TargetProfile::native());
    common::cleanup(&dir);
    result.unwrap_or_else(|e| panic!("production EOS runtime source check failed:\n{e}"));
}

#[test]
fn native_eos_cancellation_closes_partial_endtxn_before_client_exit_and_restores_committed_truth() {
    use std::time::Duration;
    let dir = common::kafka_broker::project("kafka_eos_partial_cancel", &[
        ("test-streams-eos.cinch", include_str!("../../packages/kafka-client/tests/test-streams-eos.cinch")),
        ("TestEosStalled.cinch", stalled_main_src()),
    ]).unwrap();
    let result = (|| -> Result<(), String> {
        let server = common::kafka_broker::build(&dir, "mock-broker.cinch", "mock-broker")?;
        let executable = common::kafka_broker::build(&dir, "TestEosStalled.cinch", "stalled-eos")?;
        let mut broker = common::kafka_broker::NativeBroker::spawn(&server).map_err(|e| e.to_string())?;
        let run = (|| -> Result<(), String> {
            // Third real EndTxn has committed in the native Mock. Deliver only
            // one byte of its response header; no Kafka state is edited here.
            let gate = broker.stall_nth(26, 3, 1);
            let mut client = common::kafka_broker::BoundedClient::spawn(broker.command(&executable))
                .map_err(|e| e.to_string())?;
            let receipt = gate.wait(Duration::from_secs(10)).map_err(|e| e.to_string())?;
            receipt.wait_peer_closed(Duration::from_secs(5)).map_err(|e| e.to_string())?;
            client.expect_line("[eos-stalled-close-complete]", Duration::from_secs(10)).map_err(|e| e.to_string())?;
            // The client waits on stdin, proving socket teardown was real while
            // it remained alive, after fresh broker-truth restoration assertions.
            let _ = gate.release();
            client.send(b"x").map_err(|e| e.to_string())?;
            let output = client.wait(Duration::from_secs(5)).map_err(|e| e.to_string())?;
            if !output.status.success() { return Err(format!("partial EndTxn client exited {}: {}", output.status, String::from_utf8_lossy(&output.stdout))); }
            broker.wait_connections_closed(Duration::from_secs(2)).map_err(|e| e.to_string())?;
            Ok(())
        })();
        let stopped = broker.shutdown().map_err(|e| e.to_string());
        run.and(stopped)
    })();
    common::cleanup(&dir);
    result.unwrap_or_else(|e| panic!("real EOS partial-frame cancellation failed:\n{e}"));
}

#[test]
fn native_eos_connected_sources_commit_and_restore_all_source_partitions() {
    let dir = common::kafka_broker::project("kafka_eos_connected", &[
        ("test-streams-eos.cinch", include_str!("../../packages/kafka-client/tests/test-streams-eos.cinch")),
        ("Connected.cinch", common::cinch_corpus::source("kafka_streams_eos", "native_eos_connected_sources_commit_and_restore_all_source_partitions")),
    ]).unwrap();
    let result = (|| -> Result<(), String> {
        let server = common::kafka_broker::build(&dir, "mock-broker.cinch", "mock-broker")?;
        let executable = common::kafka_broker::build(&dir, "Connected.cinch", "connected-eos")?;
        let mut broker = common::kafka_broker::NativeBroker::spawn(&server).map_err(|e| e.to_string())?;
        let run = broker.run(&executable, &[], std::time::Duration::from_secs(10))
            .map_err(|e| format!("connected-source native deadline: {e}"))
            .and_then(|output| if output.status.success() { Ok(()) } else {
                Err(format!("connected-source native result {}: {}", output.status, String::from_utf8_lossy(&output.stdout)))
            });
        let stopped = broker.shutdown().map_err(|e| e.to_string());
        run.and(stopped)
    })();
    common::cleanup(&dir);
    result.unwrap_or_else(|e| panic!("connected-source transactional regression failed:\n{e}"));
}

#[test]
fn native_eos_background_heartbeat_drives_commit_before_actual_rejoin() {
    use std::time::{Duration, Instant};
    let dir = common::kafka_broker::project("kafka_eos_background", &[
        ("test-streams-eos.cinch", include_str!("../../packages/kafka-client/tests/test-streams-eos.cinch")),
        ("Background.cinch", common::cinch_corpus::source("kafka_streams_eos", "native_eos_background_heartbeat_drives_commit_before_actual_rejoin")),
    ]).unwrap();
    let result = (|| -> Result<(), String> {
        let server = common::kafka_broker::build(&dir, "mock-broker.cinch", "mock-broker")?;
        let executable = common::kafka_broker::build(&dir, "Background.cinch", "background-eos")?;
        let mut broker = common::kafka_broker::NativeBroker::spawn(&server).map_err(|e| e.to_string())?;
        let run = (|| -> Result<(), String> {
            let gate = broker.stall_nth(12, 1, 1);
            let mut client = common::kafka_broker::BoundedClient::spawn(broker.command(&executable))
                .map_err(|e| e.to_string())?;
            client.close_input();
            let deadline = Instant::now() + Duration::from_secs(10);
            let _receipt = gate.wait(Duration::from_secs(5)).map_err(|e| format!("first real heartbeat wire receipt: {e}"))?;
            eprintln!("native EOS observed first real heartbeat response");
            let _ = gate.release();
            for stage in ["joined", "heartbeat", "input", "processed", "injected", "rejoin-event",
                "rejoined", "restored", "fresh-heartbeat", "complete"]
            {
                let expected = format!("[eos-background] {stage}");
                client.expect_line(&expected, deadline.saturating_duration_since(Instant::now()))
                    .map_err(|e| format!("background heartbeat stage {stage:?}: {e}"))?;
                eprintln!("native EOS background completed: {stage}");
            }
            let output = client.wait(deadline.saturating_duration_since(Instant::now()))
                .map_err(|e| format!("background heartbeat final cleanup: {e}"))?;
            if output.status.success() { Ok(()) } else {
                Err(format!("background heartbeat result {}: {}", output.status, String::from_utf8_lossy(&output.stdout)))
            }
        })();
        let stopped = broker.shutdown().map_err(|e| e.to_string());
        run.and(stopped)
    })();
    common::cleanup(&dir);
    result.unwrap_or_else(|e| panic!("actual background heartbeat/rejoin regression failed:\n{e}"));
}


#[test]
fn native_streams_eos_transactions_restore_rebalances_and_unknown_outcomes() {
    let dir = common::kafka_broker::project("kafka_streams_native_eos", &[
        ("test-streams-eos.cinch", include_str!("../../packages/kafka-client/tests/test-streams-eos.cinch")),
    ]).unwrap_or_else(|e| panic!("native EOS fixture setup failed:\n{e}"));
    let result = (|| -> Result<(), String> {
        let server = common::kafka_broker::build(&dir, "mock-broker.cinch", "mock-broker")?;
        let executable = common::kafka_broker::build(&dir, "test-streams-eos.cinch", "streams-eos")?;
        let mut broker = common::kafka_broker::NativeBroker::spawn(&server)
            .map_err(|e| format!("native Mock broker spawn: {e}"))?;
        let run = (|| -> Result<(), String> {
            let mut client = common::kafka_broker::BoundedClient::spawn(broker.command(&executable))
                .map_err(|e| format!("native EOS spawn: {e}"))?;
            client.close_input();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            // Observe each real scenario barrier without resetting the process
            // deadline. The final fixed count still requires every case.
            for name in include_str!("../../packages/kafka-client/tests/test-streams-eos.cinch")
                .lines().filter_map(|line| line.split_once("run-named \"")
                    .and_then(|(_, tail)| tail.split('"').next()))
            {
                if let Err(error) = client.expect_line(&format!("[ok] {name}"),
                    deadline.saturating_duration_since(std::time::Instant::now()))
                {
                    let diagnostic = match client.wait(deadline.saturating_duration_since(std::time::Instant::now())) {
                        Ok(output) => format!("{}:\n{}", output.status, String::from_utf8_lossy(&output.stdout)),
                        Err(error) => error.to_string(),
                    };
                    return Err(format!("native EOS did not finish {name:?}: {error}\n{diagnostic}"));
                }
                eprintln!("native EOS completed: {name}");
            }
            let output = client.wait(deadline.saturating_duration_since(std::time::Instant::now()))
                .map_err(|e| format!("bounded native EOS run: {e}"))?;
            let stdout = String::from_utf8_lossy(&output.stdout);
            if !output.status.success() {
                return Err(format!("native EOS test exited {}:\n{stdout}", output.status));
            }
            let passed = stdout.lines().filter(|line| line.starts_with("[ok] ")).count();
            if passed != 27 { return Err(format!("expected all 27 native EOS scenarios, observed {passed}:\n{stdout}")); }
            Ok(())
        })();
        let stopped = broker.shutdown().map_err(|e| format!("native Mock shutdown: {e}"));
        run.and(stopped)
    })();
    common::cleanup(&dir);
    result.unwrap_or_else(|e| panic!("native Streams EOS behavior failed:\n{e}"));
}

#[test]
fn native_eos_protocol_timeout_fencing_and_unknown_member_responses_are_not_eof() {
    use std::time::{Duration, Instant};
    let source = common::cinch_corpus::source("kafka_streams_eos", "native_eos_protocol_timeout_fencing_and_unknown_member_responses_are_not_eof");
    let dir = common::kafka_broker::project("kafka_eos_protocol_faults", &[
        ("test-streams-eos.cinch", include_str!("../../packages/kafka-client/tests/test-streams-eos.cinch")),
        ("ProtocolFaults.cinch", source),
    ]).unwrap();
    let result = (|| -> Result<(), String> {
        let server = common::kafka_broker::build(&dir, "mock-broker.cinch", "mock-broker")?;
        let executable = common::kafka_broker::build(&dir, "ProtocolFaults.cinch", "protocol-eos")?;
        let mut broker = common::kafka_broker::NativeBroker::spawn(&server).map_err(|e| e.to_string())?;
        let run = (|| -> Result<(), String> {
            let mut client = common::kafka_broker::BoundedClient::spawn(broker.command(&executable))
                .map_err(|e| e.to_string())?;
            client.close_input();
            let deadline = Instant::now() + Duration::from_secs(10);
            for stage in ["unknown-member", "timeout7", "fenced90"] {
                if let Err(error) = client.expect_line(&format!("[eos-protocol] {stage}"),
                    deadline.saturating_duration_since(Instant::now())) {
                    let diagnostic = match client.wait(deadline.saturating_duration_since(Instant::now())) {
                        Ok(output) => String::from_utf8_lossy(&output.stdout).into_owned(),
                        Err(error) => error.to_string(),
                    };
                    return Err(format!("protocol stage {stage:?}: {error}\n{diagnostic}"));
                }
                eprintln!("native EOS protocol completed: {stage}");
            }
            let output = client.wait(deadline.saturating_duration_since(Instant::now()))
                .map_err(|e| e.to_string())?;
            if output.status.success() { Ok(()) } else {
                Err(format!("protocol client exited {}: {}", output.status, String::from_utf8_lossy(&output.stdout)))
            }
        })();
        let stopped = broker.shutdown().map_err(|e| e.to_string());
        run.and(stopped)
    })();
    common::cleanup(&dir);
    result.unwrap_or_else(|e| panic!("real protocol response integration failed:\n{e}"));
}
