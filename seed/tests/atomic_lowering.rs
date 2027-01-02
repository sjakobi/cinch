mod common;

use common::{cinch_corpus, external_frontend, source_frontend};

#[test]
fn native_access_borrows_the_cell_and_preserves_ordering() {
    let source = cinch_corpus::source("atomic_lowering", "operations");
    let (code, _, ir) = source_frontend::run_project_with_ir(source).unwrap();
    assert_eq!(code, 42);
    if external_frontend::configured().unwrap().is_none() || !cfg!(target_pointer_width = "64") {
        return;
    }
    let body = ir
        .split("\ndefine ")
        .find(|f| f.contains("atomicFetchAdd") && f.lines().next().unwrap().contains(".bump"))
        .expect("bump worker")
        .split("\n}")
        .next()
        .unwrap();
    let back_edge = body.split("self.loop:").nth(1).expect("tail loop");
    assert!(back_edge.contains("#access"), "{body}");
    assert!(!back_edge.contains("cinch.typed.rc."), "{body}");
    assert_native_orders(&ir);
}

// Follow the actual switch destinations. Every helper contains all legal
// instructions even when two order codes have been wired up backwards.
fn block<'a>(body: &'a str, label: &str) -> &'a str {
    let (_, rest) = body
        .split_once(&format!("\n{label}:\n"))
        .unwrap_or_else(|| panic!("missing {label} in {body}"));
    let len = rest
        .split_inclusive('\n')
        .take_while(|line| line.starts_with(' '))
        .map(str::len)
        .sum::<usize>();
    &rest[..len]
}

fn dispatch<'a>(body: &'a str, label: &str, arg: u8, legal: &[usize]) -> Vec<(usize, &'a str)> {
    let switch = block(body, label);
    assert!(
        switch.contains(&format!("switch i64 %arg{arg}, label %fallback [")),
        "{switch}"
    );
    let mut edges = switch
        .lines()
        .filter_map(|line| {
            let (code, dest) = line
                .trim()
                .strip_prefix("i64 ")?
                .split_once(", label %")
                .unwrap();
            Some((code.parse::<usize>().unwrap(), dest))
        })
        .collect::<Vec<_>>();
    edges.sort_by_key(|edge| edge.0);
    assert_eq!(
        edges.iter().map(|edge| edge.0).collect::<Vec<_>>(),
        legal,
        "{switch}"
    );
    edges
}

fn assert_native_orders(ir: &str) {
    let orders = ["monotonic", "acquire", "release", "acq_rel", "seq_cst"];
    let loads: &[usize] = &[0, 1, 4];
    let all: &[usize] = &[0, 1, 2, 3, 4];
    // Rows are success order codes, columns are relaxed/acquire/seq_cst failure.
    let cas_success = [[0, 1, 4], [1, 1, 4], [2, 3, 4], [3, 3, 4], [4, 4, 4]];
    for (name, runtime, arg, legal, instruction) in [
        ("Load", "load", 1, loads, "load atomic i64, ptr %cell"),
        (
            "Store",
            "store",
            2,
            &[0, 2, 4],
            "store atomic i64 %arg1, ptr %cell",
        ),
        (
            "Swap",
            "swap",
            2,
            all,
            "atomicrmw xchg ptr %cell, i64 %arg1",
        ),
        (
            "FetchAdd",
            "fetch_add",
            2,
            all,
            "atomicrmw add ptr %cell, i64 %arg1",
        ),
        (
            "FetchSub",
            "fetch_sub",
            2,
            all,
            "atomicrmw sub ptr %cell, i64 %arg1",
        ),
        (
            "FetchAnd",
            "fetch_and",
            2,
            all,
            "atomicrmw and ptr %cell, i64 %arg1",
        ),
        (
            "FetchOr",
            "fetch_or",
            2,
            all,
            "atomicrmw or ptr %cell, i64 %arg1",
        ),
        (
            "FetchXor",
            "fetch_xor",
            2,
            all,
            "atomicrmw xor ptr %cell, i64 %arg1",
        ),
        (
            "Cas",
            "cas",
            3,
            all,
            "cmpxchg ptr %cell, i64 %arg1, i64 %arg2",
        ),
        ("Fence", "fence", 0, &[1, 2, 3, 4], "fence"),
    ] {
        let body = ir
            .split("\ndefine ")
            .find(|definition| {
                let header = definition.lines().next().unwrap();
                header.contains(&format!("atomic{name}.")) && header.contains("#access")
            })
            .unwrap_or_else(|| panic!("missing atomic{name} helper"))
            .split("\n}")
            .next()
            .unwrap();
        assert!(
            block(body, "fallback").contains(&format!("@cinch_atomic_{runtime}(")),
            "{body}"
        );
        for (code, arm) in dispatch(body, "entry", arg, legal) {
            if name == "Cas" {
                for ((failure, cas), success) in dispatch(body, arm, 4, loads)
                    .into_iter()
                    .zip(cas_success[code])
                {
                    let expected = format!(
                        "{instruction} {} {}, align 8, !tbaa ",
                        orders[success], orders[failure]
                    );
                    assert!(
                        block(body, cas).contains(&expected),
                        "CAS {code}/{failure} expected {expected} in {body}"
                    );
                }
            } else {
                let suffix = if name == "Fence" {
                    "\n"
                } else {
                    ", align 8, !tbaa "
                };
                let expected = format!("{instruction} {}{suffix}", orders[code]);
                assert!(
                    block(body, arm).contains(&expected),
                    "{name} {code} expected {expected} in {body}"
                );
            }
        }
    }
}

#[test]
fn invalid_load_order_keeps_runtime_failure() {
    let source = cinch_corpus::source("atomic_lowering", "invalid_order");
    let (code, _, _) = source_frontend::run_project_with_ir(source).unwrap();
    assert_eq!(code, 71);
}

#[test]
fn closed_instance_method_borrows_projected_cell() {
    let source = cinch_corpus::source("atomic_lowering", "closed_method");
    let (code, _, ir) = source_frontend::run_project_with_ir(source).unwrap();
    assert_eq!(code, 42);
    if external_frontend::configured().unwrap().is_none() {
        return;
    }
    let method = ir
        .split("\ndefine ")
        .find(|f| {
            let name = f.lines().next().unwrap();
            name.contains("Step_I64") && name.contains("#b")
        })
        .expect("borrowed method worker")
        .split("\n}")
        .next()
        .unwrap();
    assert!(!method.contains("cinch.typed.rc."), "{method}");
}

#[test]
fn imported_generic_and_direct_calls_borrow_in_the_loop() {
    let source = cinch_corpus::source("atomic_lowering", "imported");
    let (code, _, ir) = source_frontend::run_release_with_ir(source).unwrap();
    assert_eq!(code, 42);
    if external_frontend::configured().unwrap().is_none() || !cfg!(target_pointer_width = "64") {
        return;
    }
    assert_imported_loops(&ir);
}

fn assert_imported_loops(ir: &str) {
    // At this point LLVM has not yet inlined the private wrapper. Only
    // consider helpers defined in this client and called from this loop.
    let functions: Vec<_> = ir
        .split("\ndefine ")
        .skip(1)
        .filter_map(|f| f.split_once("\n}").map(|(body, _)| body))
        .collect();
    let native_add = |body: &str| {
        body.lines().any(|line| {
            line.contains("call ") && line.contains("atomicFetchAdd.") && line.contains("#access")
        })
    };
    let borrowed = |body: &str| !body.contains("cinch.typed.rc.") && !body.contains("@__apply");
    for name in [".bump", ".direct"] {
        let body = functions
            .iter()
            .filter(|f| f.lines().next().unwrap().contains(name))
            .find_map(|f| f.split_once("self.loop:").map(|(_, body)| body))
            .unwrap_or_else(|| panic!("missing tail loop for {name}"));
        assert!(borrowed(body), "{name}: {body}");
        let through_wrapper = functions.iter().any(|helper| {
            let Some((header, inner)) = helper.split_once('\n') else {
                return false;
            };
            if !header.starts_with("private ") || !native_add(inner) || !borrowed(inner) {
                return false;
            }
            let Some((_, signature)) = header.split_once('@') else {
                return false;
            };
            let Some((symbol, _)) = signature.split_once('(') else {
                return false;
            };
            body.lines()
                .any(|line| line.contains("call ") && line.contains(&format!("@{symbol}(")))
        });
        assert!(native_add(body) || through_wrapper, "{name}: {body}");
    }
}
