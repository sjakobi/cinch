//! The `by bv_decide` proofs in the shipped `web/resource/kernel` and
//! `web/channel/kernel`: they verify, and weakening an authorization guard in
//! either kernel makes its check fail. The channel kernel also runs through every
//! event in every phase.

#[path = "common/mod.rs"]
mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;

const WEB_RESOURCE_KERNEL_SRC: &str =
    include_str!("../../packages/web/src/web/resource/kernel.cinch");
const WEB_CHANNEL_KERNEL_SRC: &str =
    include_str!("../../packages/web/src/web/channel/kernel.cinch");

/// Check a project of the kernel source `kernel` at `web/<name>/kernel.cinch`
/// and an entry that imports it.
fn check_kernel(tag: &str, name: &str, kernel: &str) -> Result<i32, String> {
    let path = format!("web/{name}/kernel.cinch");
    let dir = common::project(
        tag,
        &[
            (path.as_str(), kernel),
            (
                "Main.cinch",
                common::cinch_corpus::source("web_formal_proofs", name),
            ),
        ],
    );
    let result = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    );
    common::cleanup(&dir);
    result
}

/// Replace the one occurrence of `guard` and require the check to refute a proof.
fn assert_guard_is_proved(tag: &str, name: &str, kernel: &str, guard: &str, weakened: &str) {
    assert_eq!(kernel.matches(guard).count(), 1, "{tag}: exact mutation site");
    let error = check_kernel(tag, name, &kernel.replace(guard, weakened))
        .expect_err("weakening an authorization guard must fail verification");
    assert!(
        error.contains("bv_decide") && (error.contains("falsified") || error.contains("disproved")),
        "{tag}: expected a refuted proof, got:\n{error}"
    );
}

#[test]
fn web_kernels_verify() {
    check_kernel("web_resource_kernel", "resource", WEB_RESOURCE_KERNEL_SRC)
        .unwrap_or_else(|e| panic!("web/resource/kernel must verify:\n{e}"));
    check_kernel("web_channel_kernel", "channel", WEB_CHANNEL_KERNEL_SRC)
        .unwrap_or_else(|e| panic!("web/channel/kernel must verify:\n{e}"));
}

#[test]
fn web_kernel_negative_mutations_fail_compilation() {
    // Unauthorized requests bypass the 401 rejection.
    assert_guard_is_proved(
        "web_resource_tamper",
        "resource",
        WEB_RESOURCE_KERNEL_SRC,
        "  else if eq-u8 (res-flag-authorized inp) 0 then\n    res-outcome-pack 401 res-phase-prechecks 0 0",
        "  else if eq-u8 1 0 then\n    res-outcome-pack 401 res-phase-prechecks 0 0",
    );

    // Unauthenticated connections transition to `chan-state-joined`.
    assert_guard_is_proved(
        "web_channel_tamper",
        "channel",
        WEB_CHANNEL_KERNEL_SRC,
        "if eq-u8 evt chan-evt-join && eq-u8 authed 1 then chan-pack chan-state-joined 1",
        "if eq-u8 evt chan-evt-join then chan-pack chan-state-joined 1",
    );
}

#[test]
fn every_channel_event_in_every_phase() {
    let test = include_str!("../../packages/web/tests/channel_lifecycle_test.cinch");
    let run = |kernel: &str| {
        let dir = common::project("web_channel_explore", &[("web/channel/kernel.cinch", kernel), ("Main.cinch", test)]);
        let result = common::drive_with_profile(
            Mode::Run,
            StageMode::Refresh,
            &dir,
            "Main.cinch",
            None,
            &TargetProfile::native(),
        );
        common::cleanup(&dir);
        result
    };
    assert_eq!(run(WEB_CHANNEL_KERNEL_SRC), Ok(0));

    // Only a timeout or a bad frame would end a connection.
    let guard = "if eq-u8 evt chan-evt-close || eq-u8 evt chan-evt-timeout || eq-u8 evt chan-evt-bad-frame then";
    assert_eq!(WEB_CHANNEL_KERNEL_SRC.matches(guard).count(), 1);
    let weakened = "if eq-u8 evt chan-evt-timeout || eq-u8 evt chan-evt-bad-frame then";
    assert_eq!(run(&WEB_CHANNEL_KERNEL_SRC.replace(guard, weakened)), Ok(1));
}
