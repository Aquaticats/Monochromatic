//! What:
//!  Tests for the disposable fixture tree cases of the split placement tree
//!  corpus.
//! Why:
//!  Every placement data reading,
//!  tolerant row case and rejected input runs against its committed fixture
//!  tree and compares the exact expected envelope.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const one of treeCases) assert.deepEqual(runTreeCase(one), one.expected);
//! ```

use super::split_placement_tree_outcomes::check_tree_case;

/// Captured case `full-facts`.
#[test]
fn full_facts() {
    check_tree_case("full-facts");
}

/// Captured case `minimal-facts`.
#[test]
fn minimal_facts() {
    check_tree_case("minimal-facts");
}

/// Captured case `data-missing`.
#[test]
fn data_missing() {
    check_tree_case("data-missing");
}

/// Captured case `data-is-directory`.
#[test]
fn data_is_directory() {
    check_tree_case("data-is-directory");
}

/// Captured case `data-invalid-json`.
#[test]
fn data_invalid_json() {
    check_tree_case("data-invalid-json");
}

/// Captured case `data-null`.
#[test]
fn data_null() {
    check_tree_case("data-null");
}

/// Captured case `data-array`.
#[test]
fn data_array() {
    check_tree_case("data-array");
}

/// Captured case `data-after-the-reformat-missing`.
#[test]
fn data_after_the_reformat_missing() {
    check_tree_case("data-after-the-reformat-missing");
}

/// Captured case `data-after-the-reformat-scalar`.
#[test]
fn data_after_the_reformat_scalar() {
    check_tree_case("data-after-the-reformat-scalar");
}

/// Captured case `data-placements-missing`.
#[test]
fn data_placements_missing() {
    check_tree_case("data-placements-missing");
}

/// Captured case `data-folder-placement-missing`.
#[test]
fn data_folder_placement_missing() {
    check_tree_case("data-folder-placement-missing");
}

/// Captured case `data-placements-scalar`.
#[test]
fn data_placements_scalar() {
    check_tree_case("data-placements-scalar");
}

/// Captured case `placements-odd-rows`.
#[test]
fn placements_odd_rows() {
    check_tree_case("placements-odd-rows");
}

/// Captured case `folder-targets-odd`.
#[test]
fn folder_targets_odd() {
    check_tree_case("folder-targets-odd");
}

/// Captured case `decided-invalid-json`.
#[test]
fn decided_invalid_json() {
    check_tree_case("decided-invalid-json");
}

/// Captured case `decided-not-object-scalar`.
#[test]
fn decided_not_object_scalar() {
    check_tree_case("decided-not-object-scalar");
}

/// Captured case `decided-array-top`.
#[test]
fn decided_array_top() {
    check_tree_case("decided-array-top");
}

/// Captured case `group-bad-shelf`.
#[test]
fn group_bad_shelf() {
    check_tree_case("group-bad-shelf");
}

/// Captured case `group-invalid-json`.
#[test]
fn group_invalid_json() {
    check_tree_case("group-invalid-json");
}

/// Captured case `lifts-invalid-json`.
#[test]
fn lifts_invalid_json() {
    check_tree_case("lifts-invalid-json");
}

/// Captured case `lifts-empty`.
#[test]
fn lifts_empty() {
    check_tree_case("lifts-empty");
}

/// Captured case `sources-missing`.
#[test]
fn sources_missing() {
    check_tree_case("sources-missing");
}

/// Captured case `sources-src-is-file`.
#[test]
fn sources_src_is_file() {
    check_tree_case("sources-src-is-file");
}

/// Captured case `decided-folder-is-file`.
#[test]
fn decided_folder_is_file() {
    check_tree_case("decided-folder-is-file");
}
