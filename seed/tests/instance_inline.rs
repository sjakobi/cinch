mod common;

use common::{cinch_corpus, external_frontend, source_frontend};

fn release_ir(case: &str) -> Option<String> {
    let source = cinch_corpus::source("instance_inline", case);
    let (exit, _, ir) = source_frontend::run_release_with_ir(source).unwrap();
    assert_eq!(exit, 42, "{case}");
    external_frontend::configured().unwrap().map(|_| ir)
}

fn method_headers(ir: &str) -> Vec<&str> {
    ir.lines()
        .filter(|line| line.starts_with("define ") && line.contains("#instance-method:"))
        .filter(|line| !line.contains(".app\"("))
        .collect()
}

fn body<'a>(ir: &'a str, symbol: &str) -> &'a str {
    ir.split("\ndefine ")
        .find(|f| f.lines().next().is_some_and(|h| h.contains(symbol)))
        .unwrap_or_else(|| panic!("missing definition of {symbol}"))
        .split("\n}")
        .next()
        .unwrap()
}

#[test]
fn method_overrides_follow_class_slots_and_stay_local_to_the_instance() {
    let Some(ir) = release_ir("policies") else {
        return;
    };
    let headers = method_headers(&ir);
    let total = body(&ir, ".total");
    for slot in ["Score_Count:0", "Score_Entry:1"] {
        assert!(
            headers
                .iter()
                .any(|h| h.contains(slot) && h.contains(" noinline")),
            "{headers:?}"
        );
        assert!(total.contains(slot), "{total}");
    }
    for slot in ["Score_Count:1", "Score_Entry:0"] {
        assert!(!total.contains(slot), "{total}");
    }
}

#[test]
fn nested_conditional_instances_reach_the_transparent_leaf() {
    let Some(ir) = release_ir("nested") else {
        return;
    };
    // Constructor closures in main may use __apply to build the input.
    // The operation under test starts with the already constructed value.
    let reader = body(&ir, ".unwrap");
    for line in reader.lines().filter(|line| line.contains("call ")) {
        assert!(
            !line.contains("#instance-method:") && !line.contains("@__apply"),
            "{line}"
        );
    }
}

#[test]
fn recursive_method_preserves_a_finite_back_edge() {
    let Some(ir) = release_ir("recursive") else {
        return;
    };
    let headers = method_headers(&ir);
    assert!(
        headers
            .iter()
            .any(|h| h.contains("Sum_Tree:0") && h.contains(" alwaysinline")),
        "{headers:?}"
    );
    // Both branches recurse. Repeatedly copying the same method would
    // double the number of calls on each pass through the tree.
    let count = |s: &str| {
        s.lines()
            .filter(|l| l.contains("call ") && l.contains("Sum_Tree:0"))
            .count()
    };
    let worker = body(&ir, "Sum_Tree:0");
    assert_eq!(count(worker), 2, "{worker}");
    let caller = body(&ir, ".evaluate");
    assert!((1..=4).contains(&count(caller)), "{caller}");
}

#[test]
fn residual_workers_receive_the_requested_llvm_attributes() {
    let Some(ir) = release_ir("residual") else {
        return;
    };
    let headers = method_headers(&ir);
    for (slot, hint) in [(0, " alwaysinline"), (1, " inlinehint")] {
        let marker = format!("Value_Flag:{slot}");
        assert!(
            headers
                .iter()
                .any(|h| h.contains(&marker) && h.contains(hint)),
            "{headers:?}"
        );
    }
}

#[test]
fn malformed_and_duplicate_instance_hints_are_diagnosed() {
    for (case, expected) in [
        ("duplicate", "inline hint"),
        ("invalid", "always"),
        ("invalid_header", "inline hint"),
        ("misplaced", "only inline hints"),
    ] {
        let source = cinch_corpus::source("instance_inline", case);
        let err = source_frontend::check_sources(source, "Main.cinch").unwrap_err();
        assert!(err.contains(expected), "{case}: {err}");
    }
}

#[test]
fn an_inherited_method_uses_the_instance_default() {
    let Some(ir) = release_ir("default") else {
        return;
    };
    let headers = method_headers(&ir);
    assert!(
        headers
            .iter()
            .any(|h| h.contains("Choose_Int:1") && h.contains(" noinline")),
        "{headers:?}"
    );
}

#[test]
fn guarded_signature_overrides_the_instance_on_a_private_function() {
    let Some(ir) = release_ir("guarded") else {
        return;
    };
    let points = body(&ir, "Score_Entry$2epoints");
    assert!(
        points.lines().next().unwrap().contains(" noinline"),
        "{points}"
    );
    let total = body(&ir, ".total");
    assert!(total.contains("Score_Entry$2epoints"), "{total}");
    assert!(!total.contains("Score_Entry$2ebonus"), "{total}");
}

#[test]
fn effectful_increment_survives_dictionary_specialization_with_its_hint() {
    let Some(ir) = release_ir("atomic") else {
        return;
    };
    // Pure unfolding cannot move the update. The specialized loop must
    // either contain the update or call a statically known inline worker.
    let loop_body = ir
        .split("\ndefine ")
        .find(|f| {
            f.lines().next().is_some_and(|h| h.contains(".bump$dict")) && f.contains("self.loop:")
        })
        .expect("specialized increment loop");
    assert!(!loop_body.contains("@__apply"), "{loop_body}");
    let update = if loop_body.contains("Increment_Delta:0") {
        let worker = body(&ir, "Increment_Delta:0");
        assert!(
            worker.lines().next().unwrap().contains(" alwaysinline"),
            "{worker}"
        );
        worker
    } else {
        loop_body
    };
    assert!(
        update.contains("atomicFetchAdd") || update.contains("atomicrmw add"),
        "{update}"
    );
}
