//! Data.List consumer semantics: the concrete list combinators GHC
//! `base` has and the prelude now carries (the four partial projections
//! `head`/`tail`/`last`/`init`, `zip`/`zip-with`/`unzip`, `split-at`,
//! `span`/`break`, `partition`, `find`/`find-index`/`elem-index`,
//! `lookup`, the bounded generators `iterate`/`unfold`/`cycle`,
//! `scanl`/`scanr`, `fold-left1`/`fold-right1`, `transpose`,
//! `sort`/`sort-by`, `group-by`, `intersperse`/`intercalate`, `nub` and
//! `subsequences`).
//!
//! Every program is a real `Main` module compiled and run through the
//! same driver the CLI uses (`run_source`), against the embedded
//! prelude: the facade re-exports `Data.List`, so its names need no
//! `import`. Each check is a top-level `check-*` function returning 0 or
//! its bit and `main` sums them, so a nonzero exit code is a bitmask
//! naming the failed checks (check k contributes bit 2^(k-1)), which
//! keeps the total inside the 8-bit exit status. The checks are
//! top-level because a `case` in a `let` binder's right-hand side must
//! indent past the binder's column under the layout rules.
//!
//! Structural equality is written out per carrier (`Data.Option` carries
//! no `Eq` instance, so an `Option (List Nat)` has none either), and the
//! two comparators the sort checks need are defined here.

mod common;
use common::source_frontend::run_source;

/// Helpers every program shares: structural equality per carrier and the
/// comparators and tuple projections the checks use.
fn helpers_src() -> &'static str {
    common::cinch_corpus::source("lib_list", "helpers")
}

fn expect_ok(name: &str, body: &str) {
    let src = format!("{HELPERS}{body}", HELPERS = helpers_src());
    match run_source(&src) {
        Ok(0) => {}
        Ok(code) => panic!("{name}: check bitmask {code} (bit 2^(k-1) per failed check k)"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
    }
}

#[test]
fn list_partial_projections() {
    expect_ok(
        "list-projections",
        common::cinch_corpus::source("lib_list", "list_partial_projections"),
    );
}

#[test]
fn list_zip_unzip_and_split_at() {
    expect_ok(
        "list-zip-split",
        common::cinch_corpus::source("lib_list", "list_zip_unzip_and_split_at"),
    );
}

#[test]
fn list_span_break_partition() {
    expect_ok(
        "list-span-break",
        common::cinch_corpus::source("lib_list", "list_span_break_partition"),
    );
}

#[test]
fn list_find_index_and_lookup() {
    expect_ok(
        "list-find-index",
        common::cinch_corpus::source("lib_list", "list_find_index_and_lookup"),
    );
}

#[test]
fn list_scans_and_folds_with_an_element_seed() {
    expect_ok(
        "list-scans",
        common::cinch_corpus::source("lib_list", "list_scans_and_folds_with_an_element_seed"),
    );
}

#[test]
fn list_sort_group_and_transpose() {
    expect_ok(
        "list-sort-group",
        common::cinch_corpus::source("lib_list", "list_sort_group_and_transpose"),
    );
}

#[test]
fn list_intersperse_intercalate_and_nub() {
    expect_ok(
        "list-join-nub",
        common::cinch_corpus::source("lib_list", "list_intersperse_intercalate_and_nub"),
    );
}

#[test]
fn list_bounded_generators_and_subsequences() {
    expect_ok(
        "list-generators",
        common::cinch_corpus::source("lib_list", "list_bounded_generators_and_subsequences"),
    );
}

#[test]
fn hash_nub() {
    let src = common::cinch_corpus::source("lib_list", "hash_nub");
    assert_eq!(run_source(src), Ok(0));
}
