//! What:
//!  Captured counted-path and count-readout cases.
//! Why:
//!  These cases pin the five use categories,
//!  lifted-crate resolution and count printing against the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const name of cases) assert.deepStrictEqual(run(name), expected(name));
//! ```

use monochromatic_empty_home as _;

mod split_library_code_uses_corpus_support;

use split_library_code_uses_corpus_support::run_cases;

#[test]
fn split_library_code_uses_labels_and_empty_counts_cases() {
    run_cases(&[
        "beginning-label-crate",
        "beginning-label-crateName",
        "beginning-label-manifestEntry",
        "beginning-label-self",
        "beginning-label-super",
        "library-path-beginnings",
        "no-paths-counted",
        "no-uses-found",
    ]);
}

#[test]
fn split_library_code_uses_counted_by_cases() {
    run_cases(&[
        "counted-by-all-zero",
        "counted-by-every-beginning",
        "counted-by-manifest-entry-present",
        "counted-by-manifest-entry-zero-omitted",
        "counted-by-only-crate-name",
    ]);
}

#[test]
fn split_library_code_uses_total_of_cases() {
    run_cases(&["total-of-manifest-only", "total-of-mixed", "total-of-zero"]);
}

#[test]
fn split_library_code_uses_crate_file_use_categories() {
    run_cases(&[
        "crate-file-all-five-uses",
        "crate-file-brace-entries",
        "crate-file-crate-absent-from-order-is-below",
        "crate-file-crate-in-other-top-is-below",
        "crate-file-empty-segments",
        "crate-file-empty-text",
        "crate-file-folded-crate-is-program",
        "crate-file-own-crate-wins-before-program-order",
        "crate-file-own-crate-wins-folded",
        "crate-file-paths-in-comment-and-literal",
        "crate-file-program-file-own-module-is-own",
    ]);
}

#[test]
fn split_library_code_uses_crate_file_relative_paths() {
    run_cases(&[
        "crate-file-self-and-super-from-own-chain",
        "crate-file-super-beyond-own-chain",
        "crate-file-super-beyond-own-chain-root-placed",
        "crate-file-super-one-step-placed-deeper",
        "crate-file-tree-chain-not-enough-for-crate-root",
        "crate-file-tree-held-first-name-is-unplaced",
        "crate-file-unplaced-nodeep-own-chain",
    ]);
}

#[test]
fn split_library_code_uses_lifted_file_own_crate_paths() {
    run_cases(&[
        "lifted-file-brace-entries-own",
        "lifted-file-crate-empty-segments",
        "lifted-file-empty-crate-record",
        "lifted-file-empty-text",
        "lifted-file-first-name-item-wins-over-program-root",
        "lifted-file-first-name-program-root-only",
        "lifted-file-own-chain-lacks-module-first-item",
        "lifted-file-own-chain-lacks-module-first-unplaced",
        "lifted-file-own-crate-paths",
        "lifted-file-self-and-super-paths",
        "lifted-file-self-empty-segments",
        "lifted-file-super-longest-chain-in-own-crate",
        "lifted-file-super-more-steps-than-chain",
    ]);
}

#[test]
fn split_library_code_uses_lifted_file_named_crates() {
    run_cases(&[
        "lifted-file-named-crate-brace-list",
        "lifted-file-named-crate-in-folded-list",
        "lifted-file-named-crates-all-uses",
        "lifted-file-overlapping-crate-name-inside-brace-list",
        "lifted-file-overlapping-crate-name-inside-crate-path",
        "lifted-file-own-paths-then-named-crates",
    ]);
}
