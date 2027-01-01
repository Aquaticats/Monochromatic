//! Captured source-move allow-list cases batch 12.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// summary-missing-line-branch-no-shelves.
#[test]
fn source_move_allowlist_summary_missing_line_branch_no_shelves() {
    source_move_allowlist_support::run_case("summary-missing-line-branch-no-shelves");
}

/// Captured case:
/// summary-missing-lines-direct.
#[test]
fn source_move_allowlist_summary_missing_lines_direct() {
    source_move_allowlist_support::run_case("summary-missing-lines-direct");
}

/// Captured case:
/// summary-missing-lines-direct-group-shelf-entry.
#[test]
fn source_move_allowlist_summary_missing_lines_direct_group_shelf_entry() {
    source_move_allowlist_support::run_case("summary-missing-lines-direct-group-shelf-entry");
}

/// Captured case:
/// summary-missing-lines-direct-on-shelf.
#[test]
fn source_move_allowlist_summary_missing_lines_direct_on_shelf() {
    source_move_allowlist_support::run_case("summary-missing-lines-direct-on-shelf");
}

/// Captured case:
/// target-uses-folder-cfg-test.
#[test]
fn source_move_allowlist_target_uses_folder_cfg_test() {
    source_move_allowlist_support::run_case("target-uses-folder-cfg-test");
}

/// Captured case:
/// target-uses-folder-production.
#[test]
fn source_move_allowlist_target_uses_folder_production() {
    source_move_allowlist_support::run_case("target-uses-folder-production");
}

/// Captured case:
/// target-uses-folder-test-file.
#[test]
fn source_move_allowlist_target_uses_folder_test_file() {
    source_move_allowlist_support::run_case("target-uses-folder-test-file");
}

/// Captured case:
/// text-names-folder-child-folder.
#[test]
fn source_move_allowlist_text_names_folder_child_folder() {
    source_move_allowlist_support::run_case("text-names-folder-child-folder");
}

/// Captured case:
/// text-names-folder-child-target.
#[test]
fn source_move_allowlist_text_names_folder_child_target() {
    source_move_allowlist_support::run_case("text-names-folder-child-target");
}

/// Captured case:
/// text-names-folder-empty-folder.
#[test]
fn source_move_allowlist_text_names_folder_empty_folder() {
    source_move_allowlist_support::run_case("text-names-folder-empty-folder");
}
