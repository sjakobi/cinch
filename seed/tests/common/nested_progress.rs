//! A join forwards cancellation on failure. Cancelling its parent
//! alone does not wake a child that only returns after a request.
use crate::common::cinch_corpus::{fill, source};
use crate::common::source_frontend::check_sources;

fn dialect() -> (&'static str, &'static str) {
    if crate::common::external_frontend::configured()
        .unwrap()
        .is_some()
    {
        ("[Async r, Cancel r, IO r]", "pollCancel")
    } else {
        ("[IO r]", "poll-cancel")
    }
}

#[test]
fn nested_join_requires_a_completion_witness() {
    let (row, poll) = dialect();
    let fixture = |name| source("effect_refinements", name);
    let finite = fill(fixture("nested_finite"), &[("row", row)]);
    check_sources(&finite, "Main.cinch").unwrap();
    for case in ["nested_failure", "nested_success", "nested_stuck"] {
        let program = fill(
            fixture("nested_parent"),
            &[
                ("row", row),
                ("poll", poll),
                ("child", fixture(case).trim()),
            ],
        );
        let result = check_sources(&program, "Main.cinch");
        if case == "nested_failure" {
            result.unwrap();
        } else {
            let error = result.expect_err(case);
            assert!(error.contains("E-TASK-SHUTDOWN"), "{case}: {error}");
        }
    }
}

#[test]
fn blocking_work_cannot_poll_its_waiting_callers_request() {
    let (row, poll) = dialect();
    let fixture = |name| source("effect_refinements", name);
    for case in ["nested_offload_ok", "nested_offload_loop"] {
        let declaration = fixture(case).replace("{{poll}}", poll);
        let program = fill(
            fixture("nested_offload"),
            &[("declaration", &declaration), ("row", row)],
        );
        let result = check_sources(&program, "Main.cinch");
        if case == "nested_offload_ok" {
            result.unwrap();
        } else {
            let error = result.expect_err(case);
            assert!(error.contains("shutdown"), "{error}");
        }
    }
}
