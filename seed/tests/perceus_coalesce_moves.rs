mod common;

use common::cinch_corpus;
use common::external_frontend;
use common::source_frontend::{emit_ir, run_source};

fn find_fn_block<'a>(ir: &'a str, needle: &str) -> Option<&'a str> {
    let mut offset = 0usize;
    let start = ir.lines().find_map(|line| {
        let line_start = offset;
        offset += line.len() + 1;
        if line.starts_with("define ") && line.contains(needle) {
            Some(line_start)
        } else {
            None
        }
    })?;
    let body = &ir[start..];
    let end = body.find("\n}\n").map(|i| i + 3).unwrap_or(body.len());
    Some(&body[..end])
}

fn fn_block<'a>(ir: &'a str, needle: &str) -> &'a str {
    if let Some(block) = find_fn_block(ir, needle) {
        return block;
    }
    if let Some(stem) = needle.strip_suffix('"') {
        let borrowed = format!("{stem}#b\"");
        if let Some(block) = find_fn_block(ir, &borrowed) {
            return block;
        }
    }
    panic!("missing function {needle} in IR");
}

fn count_rc_ops(fn_ir: &str) -> (usize, usize) {
    let dups = fn_ir
        .lines()
        .filter(|l| l.trim_start().starts_with("call void @cinch.typed.rc.dup"))
        .count();
    let drops = fn_ir
        .lines()
        .filter(|l| l.trim_start().starts_with("call void @cinch.typed.rc.drop"))
        .count();
    (dups, drops)
}

fn count_obj_rc_ops(fn_ir: &str) -> (usize, usize) {
    let dups = fn_ir
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            t.starts_with("call void @cinch.typed.rc.dup") && t.contains(".obj")
        })
        .count();
    let drops = fn_ir
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            t.starts_with("call void @cinch.typed.rc.drop") && t.contains(".obj")
        })
        .count();
    (dups, drops)
}

#[test]
fn perceus_moves_and_coalesce_run_parity() {
    let src = cinch_corpus::source("perceus_coalesce_moves", "moves_and_coalesce");
    let code = run_source(src).expect("run moves_and_coalesce");
    assert_eq!(code, 0, "expected checksum exit 0, got {code}");
}

#[test]
fn constant_return_stays_writable_for_unchecked_reuse() {
    let src = cinch_corpus::source("perceus_coalesce_moves", "constant_return");
    assert_eq!(run_source(src).expect("run constant return"), 42);
}

#[test]
fn shared_return_propagates_through_both_callers() {
    let src = cinch_corpus::source("perceus_coalesce_moves", "shared_return_diamond");
    assert_eq!(run_source(src).expect("run shared return diamond"), 42);
    if external_frontend::configured().unwrap().is_some() {
        let ir = emit_ir(src).expect("emit shared return diamond");
        let update = fn_block(&ir, "Main.update\"");
        assert!(
            update.contains("@cinch.typed.rc.unique("),
            "updating a possibly shared return needs a runtime uniqueness check:\n{update}"
        );
    }
}

#[test]
fn stage3_ir_eliminates_last_use_let_and_ctor_dups() {
    if external_frontend::configured()
        .expect("external frontend check")
        .is_none()
    {
        // Rust seed is unchanged in this feature lane; Stage 3 verifies IR parity.
        return;
    }

    let src = cinch_corpus::source("perceus_coalesce_moves", "moves_and_coalesce");
    let ir = emit_ir(src).expect("emit IR");

    let build_trmc = find_fn_block(&ir, "Main.build$2dtree#trmc\"")
        .or_else(|| find_fn_block(&ir, "Main.build$2dtree#b\""))
        .unwrap_or_else(|| panic!("missing function Main.build$2dtree#trmc/#b in IR"));
    let (bt_dups, _) = count_obj_rc_ops(build_trmc);
    assert_eq!(
        bt_dups,
        0,
        "build-tree#trmc body should move subtrees directly with 0 dup.obj:\n{build_trmc}"
    );

    let pass_through = fn_block(&ir, "Main.pass$2dthrough\"");
    assert_eq!(
        count_rc_ops(pass_through),
        (0, 0),
        "pass-through should move both owned parameters directly:\n{pass_through}"
    );

    let wrap_pair = fn_block(&ir, "Main.wrap$2dpair\"");
    assert_eq!(
        count_rc_ops(wrap_pair),
        (0, 0),
        "wrap-pair should move ys into tuple and zs directly:\n{wrap_pair}"
    );

    let triple_let = fn_block(&ir, "Main.triple$2dlet\"");
    assert_eq!(
        count_obj_rc_ops(triple_let),
        (0, 0),
        "triple-let should move all 3 subtree bindings directly with 0 .obj RC ops:\n{triple_let}"
    );

    // Nested constructor let-move: `s` moves into `Leaf s` inside `Node (Leaf s) owned-t`
    // with 0 total RC operations (neither `.obj` nor `.leaf`).
    let borrow_move = fn_block(&ir, "Main.borrow$2dthen$2dmove#b\"");
    assert_eq!(
        count_rc_ops(borrow_move),
        (0, 0),
        "borrow-then-move#b should move both `s` (nested into Leaf) and `owned-t` with 0 total RC ops:\n{borrow_move}"
    );

    // Multi-increment batching (`CoalesceRC`): `Triple t t t` batches 2 retains into 1 `dup.obj.n(..., i64 2)`.
    let share_three = fn_block(&ir, "Main.share$2dthree$2dways");
    assert!(
        share_three.contains("@cinch.typed.rc.dup.obj.n(i64 %arg0, i64 2)"),
        "share-three-ways should batch two retains into one dup.obj.n(..., 2):\n{share_three}"
    );
    assert_eq!(
        count_rc_ops(share_three),
        (1, 0),
        "share-three-ways should emit exactly 1 batched dup.obj.n and 0 drops:\n{share_three}"
    );

    // Perceus `if`-branch pushdown: `let t = build-tree n in if flag then flip-tree t else Leaf 0`
    // moves `t` into `flip-tree` with 0 dups (preserving rc == 1 reuse) and drops `t` only on `False`.
    let branch_push = fn_block(&ir, "Main.branch$2dpushdown$2dreuse\"");
    let (bp_dups, bp_drops) = count_obj_rc_ops(branch_push);
    assert_eq!(
        (bp_dups, bp_drops),
        (0, 1),
        "branch-pushdown-reuse should emit 0 dups and 1 early else-branch drop:\n{branch_push}"
    );

    // Perceus field ownership moves on `#csr` unboxed sum returns.
    let consume_built = fn_block(&ir, "Main.consume$2dbuilt\"");
    assert_eq!(
        count_obj_rc_ops(consume_built),
        (0, 0),
        "consume-built should move #csr-extracted subtrees directly into flip-tree with 0 .obj RC ops:\n{consume_built}"
    );

    // Recursive `compute-returns-unique`: `build-rtree` returns a statically unique 3-variant ADT,
    // so `reuse-unique-rtree` elides `@cinch.typed.rc.unique` completely.
    let reuse_rtree = fn_block(&ir, "Main.reuse$2dunique$2drtree\"");
    assert!(
        !reuse_rtree.contains("@cinch.typed.rc.unique("),
        "reuse-unique-rtree should statically elide @cinch.typed.rc.unique via recursive returns-unique:\n{reuse_rtree}"
    );

    // Linear `%1` ADT non-escaping frame guard: `make-and-flip-lin` must not stack-allocate `%fslot`.
    let make_lin = fn_block(&ir, "Main.make$2dand$2dflip$2dlin");
    assert!(
        !make_lin.contains("%fslot"),
        "make-and-flip-lin must not stack-allocate %1 LinPair passed to an owned unchecked-reuse callee:\n{make_lin}"
    );

    // Wave 3: Zero-copy borrowed record field projections, chained projections,
    // and borrowed `case rec.tag-tree of` scrutinee matching emit 0 .obj RC ops.
    let sum_rec = fn_block(&ir, "Main.sum$2drecord$2dfields#b\"");
    assert_eq!(
        count_obj_rc_ops(sum_rec),
        (0, 0),
        "sum-record-fields#b should borrow projected & case-matched record fields with 0 .obj RC ops:\n{sum_rec}"
    );

    // Wave 3: LSS-devirtualized `let` closure alias (`let cb = captured in ...`) borrows `%arg0` with 0 .obj RC ops.
    let run_clo = fn_block(&ir, "Main.run$2dlet$2dclosure");
    assert_eq!(
        count_obj_rc_ops(run_clo),
        (0, 0),
        "run-let-closure should borrow devirtualized closure alias directly with 0 .obj RC ops:\n{run_clo}"
    );

    // Wave 3b: Genuine heap-allocated `let` closure moves BOTH its owned capture (`%arg0`)
    // into the closure and the closure + `%arg1` into `list/map` with 0 total RC ops!
    let map_clo = fn_block(&ir, "Main.map$2dlet$2dclosure");
    assert_eq!(
        count_rc_ops(map_clo),
        (0, 0),
        "map-let-closure should move captured param, heap closure, and list arg with 0 RC ops:\n{map_clo}"
    );

    // Wave 3: Local `KnownWorker` helper only protects its own captured words, allowing `t` and `flipped` to move.
    let move_helper = fn_block(&ir, "Main.move$2dpast$2dhelper");
    assert_eq!(
        count_obj_rc_ops(move_helper),
        (0, 0),
        "move-past-helper should move `t` and `flipped` with 0 .obj RC ops despite local helper in scope:\n{move_helper}"
    );

    let main_fn = fn_block(&ir, "@\"cinch.typed.main\"");
    let (main_dups, _) = count_rc_ops(main_fn);
    assert_eq!(
        main_dups, 0,
        "main should move linear bindings without bumping RC:\n{main_fn}"
    );
}

#[test]
fn cfg_coalesce_and_tuple_cpr_run_and_stage3_ir() {
    let src = cinch_corpus::source("perceus_coalesce_moves", "cfg_and_tuple_cpr");
    let code = run_source(src).expect("run cfg_and_tuple_cpr");
    assert_eq!(code, 0, "expected checksum exit 0, got {code}");

    if external_frontend::configured()
        .expect("external frontend check")
        .is_none()
    {
        return;
    }

    let ir = emit_ir(src).expect("emit IR for cfg_and_tuple_cpr");

    // 1. CFG pre-join diamond `drop` hoisting: both `if` arms jump to `join`
    // after borrowing `tmp`, so the 2 branch-tail drops hoist into 1 `drop.obj`.
    let diamond = fn_block(&ir, "Main.cfg$2ddiamond$2dhoist\"");
    assert_eq!(
        count_obj_rc_ops(diamond),
        (0, 1),
        "cfg-diamond-hoist should hoist 2 diamond branch drops into 1 join drop with 0 dups:\n{diamond}"
    );

    // 2. General 2-tuple `#tuple` CPR (`{ i64, i64 }`) with borrowed `%arg0`:
    // `split-stats#cpr` borrows `%arg0` (`0` dup/drop on `%arg0`) and moves `%arg1` into `flip-tree`.
    let split_cpr = fn_block(&ir, "Main.split$2dstats#cpr\"");
    assert!(
        split_cpr.starts_with("define private { i64, i64 } "),
        "split-stats#cpr should return unboxed {{ i64, i64 }}:\n{split_cpr}"
    );
    assert_eq!(
        count_obj_rc_ops(split_cpr),
        (0, 0),
        "split-stats#cpr should borrow %arg0 and move %arg1 with 0 .obj RC ops:\n{split_cpr}"
    );

    let use_split = fn_block(&ir, "Main.use$2dsplit$2dstats");
    assert!(
        use_split.contains("Main.split$2dstats#cpr\""),
        "use-split-stats should call split-stats#cpr directly:\n{use_split}"
    );
    assert!(
        !use_split.contains("@cinch.typed.alloc.ctor"),
        "use-split-stats must allocate zero heap tuple cells:\n{use_split}"
    );

    let tail_split = fn_block(&ir, "Main.tail$2duse$2dsplit$2dstats");
    assert!(
        tail_split.contains("Main.split$2dstats#cpr\""),
        "tail-use-split-stats should fold through split-stats#cpr in tail position:\n{tail_split}"
    );
    assert!(
        !tail_split.contains("@cinch.typed.alloc.ctor"),
        "tail-use-split-stats must allocate zero heap tuple cells:\n{tail_split}"
    );

    // 3. General 3-tuple `#tuple` CPR (`{ i64, i64, i64 }`) with borrowed `%arg0`.
    let triple_cpr = fn_block(&ir, "Main.triple$2dstats#cpr\"");
    assert!(
        triple_cpr.starts_with("define private { i64, i64, i64 } "),
        "triple-stats#cpr should return unboxed {{ i64, i64, i64 }}:\n{triple_cpr}"
    );
    assert_eq!(
        count_obj_rc_ops(triple_cpr),
        (0, 0),
        "triple-stats#cpr should borrow %arg0 with 0 .obj RC ops:\n{triple_cpr}"
    );

    let use_triple = fn_block(&ir, "Main.use$2dtriple$2dstats");
    assert!(
        use_triple.contains("Main.triple$2dstats#cpr\"")
            && !use_triple.contains("@cinch.typed.alloc.ctor"),
        "use-triple-stats should unpack {{ i64, i64, i64 }} in registers with 0 heap allocations:\n{use_triple}"
    );
}

#[test]
fn cross_module_cpk_contracts_and_lowering_scope_invariance() {
    let Some(_frontend) = external_frontend::configured().expect("external frontend check") else {
        return;
    };
    let Some(standalone_dir) = std::env::var_os("CINCH_TEST_STANDALONE").map(std::path::PathBuf::from)
    else {
        return;
    };
    let compiler = standalone_dir
        .join("cinch")
        .canonicalize()
        .expect("standalone cinch");
    let base_cpk = standalone_dir
        .join("base.cpk")
        .canonicalize()
        .expect("standalone base.cpk");
    let base_objects = std::path::PathBuf::from(
        std::env::var_os("CINCH_TEST_OBJECTS").expect("CINCH_TEST_OBJECTS"),
    );
    let base_lib_obj = std::path::PathBuf::from(
        std::env::var_os("CINCH_TEST_LIBRARY_OBJECT").expect("CINCH_TEST_LIBRARY_OBJECT"),
    );
    let runtime_a = standalone_dir.join("libcinchruntime.a");

    let provider_src = cinch_corpus::source("perceus_coalesce_moves", "xmod_provider");
    let client_src = cinch_corpus::source("perceus_coalesce_moves", "xmod_client");

    let sha256_file = |path: &std::path::Path| -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        std::io::copy(&mut std::fs::File::open(path).unwrap(), &mut h).unwrap();
        format!("{:x}", h.finalize())
    };

    let _ = base_lib_obj;

    // Helper that builds XmodProvider (--emit-object) + XmodClient (--emit-ir) at `opt_flags`,
    // returns `(provider_cpk_strings, provider_ir, client_ir)` and verifies linked binary exit 0 + 0 leaks.
    let build_and_run = |label: &str, opt_flags: &[&str]| -> (String, String, String) {
        let dir = tempfile::tempdir().expect("tempdir");
        let p_src = dir.path().join("XmodProvider.cinch");
        let p_ll = dir.path().join("provider.ll");
        let p_cpk = dir.path().join("provider.cpk");
        let p_obj = dir.path().join("provider.o");
        std::fs::write(&p_src, provider_src).unwrap();

        let mut cmd = std::process::Command::new(&compiler);
        cmd.current_dir(dir.path()).arg("--emit-object");
        cmd.args(opt_flags);
        cmd.args(["--interfaces"])
            .arg(&base_cpk)
            .args(["--objects"])
            .arg(&base_objects)
            .arg("XmodProvider.cinch")
            .arg(&p_ll)
            .arg(&p_obj)
            .arg(&p_cpk)
            .env("CINCH_LEAK_CHECK", "1");
        let out = cmd.output().expect("emit-object XmodProvider");
        assert!(
            out.status.success(),
            "{label} emit-object failed: {}\n{}",
            String::from_utf8_lossy(&out.stderr),
            std::fs::read_to_string(p_ll.with_extension("ll.diagnostics")).unwrap_or_default()
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("leaked=0"),
            "{label} compiler leak check: {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let client_objects = dir.path().join("client.objects.json");
        let obj_cfg = cinch::json_util::Json::obj(vec![
            ("schema", cinch::json_util::Json::Num(1.0)),
            (
                "target",
                cinch::json_util::Json::Str(cinch::core::TargetProfile::native().triple),
            ),
            (
                "object",
                cinch::json_util::Json::Str(p_obj.display().to_string()),
            ),
            (
                "metadata",
                cinch::json_util::Json::Str(p_cpk.display().to_string()),
            ),
            (
                "object_sha256",
                cinch::json_util::Json::Str(sha256_file(&p_obj)),
            ),
            (
                "metadata_sha256",
                cinch::json_util::Json::Str(sha256_file(&p_cpk)),
            ),
        ]);
        std::fs::write(&client_objects, obj_cfg.to_text()).unwrap();

        let c_src = dir.path().join("Main.cinch");
        let c_ll = dir.path().join("client.ll");
        let c_exe = dir.path().join("client_exe");
        std::fs::write(&c_src, client_src).unwrap();

        let mut c_cmd = std::process::Command::new(&compiler);
        c_cmd.current_dir(dir.path()).arg("--emit-ir");
        c_cmd.args(opt_flags);
        c_cmd
            .args(["--interfaces"])
            .arg(&p_cpk)
            .args(["--objects"])
            .arg(&client_objects)
            .arg(&c_src)
            .arg(&c_ll)
            .env("CINCH_LEAK_CHECK", "1");
        let c_out = c_cmd.output().expect("emit-ir Main");
        assert!(
            c_out.status.success(),
            "{label} client emit-ir failed: {}\n{}",
            String::from_utf8_lossy(&c_out.stderr),
            std::fs::read_to_string(c_ll.with_extension("ll.diagnostics")).unwrap_or_default()
        );
        assert!(
            String::from_utf8_lossy(&c_out.stderr).contains("leaked=0"),
            "{label} client compiler leak check: {}",
            String::from_utf8_lossy(&c_out.stderr)
        );

        let link = std::process::Command::new("clang")
            .arg(&c_ll)
            .arg(&p_obj)
            .arg(&runtime_a)
            .arg("-o")
            .arg(&c_exe)
            .output()
            .expect("link client_exe");
        assert!(
            link.status.success(),
            "{label} clang link failed: {}",
            String::from_utf8_lossy(&link.stderr)
        );

        let ran = std::process::Command::new(&c_exe)
            .env("CINCH_HEAP_LIMIT", "32M")
            .env("CINCH_RC_DEBUG", "1")
            .env("CINCH_LEAK_CHECK", "1")
            .output()
            .expect("run client_exe");
        assert_eq!(
            ran.status.code(),
            Some(0),
            "{label} client_exe failed: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        assert!(
            String::from_utf8_lossy(&ran.stderr).contains("live=0 immortal=0 leaked=0"),
            "{label} client_exe leak check: {}",
            String::from_utf8_lossy(&ran.stderr)
        );

        let cpk_bytes = std::fs::read(&p_cpk).unwrap();
        (
            String::from_utf8_lossy(&cpk_bytes).into_owned(),
            std::fs::read_to_string(&p_ll).unwrap(),
            std::fs::read_to_string(&c_ll).unwrap(),
        )
    };

    // A. `-O2` (`--release` -> `LoweringWhole`): publishes and consumes cross-module
    // `returns_unique`, `result_cpr` (`#cpr`), and `result_csr` (`#csr`).
    let (cpk_o2, p_ir_o2, ir_o2) = build_and_run("O2-whole", &["--release"]);
    assert!(
        cpk_o2.contains("returns_unique"),
        "LoweringWhole (-O2) .cpk must publish returns_unique"
    );
    assert!(
        cpk_o2.contains("result_cpr") && cpk_o2.contains("#tuple"),
        "LoweringWhole (-O2) .cpk must publish #tuple result_cpr"
    );
    assert!(
        cpk_o2.contains("result_csr"),
        "LoweringWhole (-O2) .cpk must publish result_csr"
    );
    assert!(
        p_ir_o2.contains("define { i64, i64 } @\"\\58\\6D\\6F\\64\\50\\72\\6F\\76\\69\\64\\65\\72\\2E\\70\\61\\69\\72\\2D\\73\\74\\65\\70\\23\\63\\70\\72\""),
        "LoweringWhole (-O2) provider IR must export public pair-step#cpr bridge:\n{p_ir_o2}"
    );
    assert!(
        p_ir_o2.contains("define { i8, i64 } @\"\\58\\6D\\6F\\64\\50\\72\\6F\\76\\69\\64\\65\\72\\2E\\6C\\6F\\6F\\6B\\75\\70\\2D\\73\\74\\65\\70\\23\\63\\73\\72\""),
        "LoweringWhole (-O2) provider IR must export public lookup-step#csr bridge:\n{p_ir_o2}"
    );

    let reuse_fn = fn_block(&ir_o2, "Main.client$2dreuse$2dimported");
    assert!(
        !reuse_fn.contains("@cinch.typed.rc.unique("),
        "client-reuse-imported under -O2 should elide @cinch.typed.rc.unique via imported .cpk returns_unique:\n{reuse_fn}"
    );

    // `XmodProvider.pair-step#cpr` hex-encodes `#cpr` as `\23\63\70\72`.
    let fold_cpr_fn = fn_block(&ir_o2, "Main.client$2dfold$2dcpr");
    assert!(
        fold_cpr_fn.contains("\\23\\63\\70\\72\""),
        "client-fold-cpr under -O2 should call imported XmodProvider.pair-step#cpr directly:\n{fold_cpr_fn}"
    );
    assert_eq!(
        count_obj_rc_ops(fold_cpr_fn).0,
        0,
        "client-fold-cpr under -O2 should borrow %arg0 across imported #cpr with 0 .obj dups:\n{fold_cpr_fn}"
    );

    let tail_cpr_fn = fn_block(&ir_o2, "Main.client$2dtail$2dfold$2dcpr");
    assert!(
        tail_cpr_fn.contains("\\23\\63\\70\\72\""),
        "client-tail-fold-cpr under -O2 should fold imported #cpr in tail position:\n{tail_cpr_fn}"
    );

    // `XmodProvider.lookup-step#csr` hex-encodes `#csr` as `\23\63\73\72`.
    let fold_csr_fn = fn_block(&ir_o2, "Main.client$2dfold$2dcsr");
    assert!(
        fold_csr_fn.contains("\\23\\63\\73\\72\""),
        "client-fold-csr under -O2 should call imported XmodProvider.lookup-step#csr directly:\n{fold_csr_fn}"
    );

    // B. `-O1` (default `Throughput` -> `LoweringModule`): must NOT publish or consume
    // cross-module `returns_unique`, `result_cpr`, or `result_csr` so local body edits
    // preserve uniform module boundary ABIs.
    let (cpk_o1, p_ir_o1, ir_o1) = build_and_run("O1-module", &[]);
    assert!(
        !cpk_o1.contains("returns_unique")
            && !cpk_o1.contains("result_cpr")
            && !cpk_o1.contains("result_csr"),
        "LoweringModule (-O1) .cpk must omit cross-module returns_unique/result_cpr/result_csr"
    );
    assert!(
        !p_ir_o1.contains("define { i64, i64 } @\"\\58")
            && !p_ir_o1.contains("define { i8, i64 } @\"\\58"),
        "LoweringModule (-O1) provider IR must omit public cross-module #cpr/#csr bridges"
    );
    assert!(
        !ir_o1.contains("\\23\\63\\70\\72\"") && !ir_o1.contains("\\23\\63\\73\\72\""),
        "LoweringModule (-O1) client IR must not call cross-module #cpr/#csr entries"
    );
}
