//! Captured source-move allow-list cases batch 07.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// module-path-of-folder-no-root.
#[test]
fn source_move_allowlist_module_path_of_folder_no_root() {
    source_move_allowlist_support::run_case("module-path-of-folder-no-root");
}

/// Captured case:
/// module-path-of-folder-outside.
#[test]
fn source_move_allowlist_module_path_of_folder_outside() {
    source_move_allowlist_support::run_case("module-path-of-folder-outside");
}

/// Captured case:
/// module-path-of-folder-root.
#[test]
fn source_move_allowlist_module_path_of_folder_root() {
    source_move_allowlist_support::run_case("module-path-of-folder-root");
}

/// Captured case:
/// names-group-line-that-names-moved-direct.
#[test]
fn source_move_allowlist_names_group_line_that_names_moved_direct() {
    source_move_allowlist_support::run_case("names-group-line-that-names-moved-direct");
}

/// Captured case:
/// names-group-proof-direct.
#[test]
fn source_move_allowlist_names_group_proof_direct() {
    source_move_allowlist_support::run_case("names-group-proof-direct");
}

/// Captured case:
/// plan-allow-list-all-branches.
#[test]
fn source_move_allowlist_plan_allow_list_all_branches() {
    source_move_allowlist_support::run_case("plan-allow-list-all-branches");
}

/// Captured case:
/// plan-allow-list-duplicate-lines.
#[test]
fn source_move_allowlist_plan_allow_list_duplicate_lines() {
    source_move_allowlist_support::run_case("plan-allow-list-duplicate-lines");
}

/// Captured case:
/// plan-allow-list-level-take.
#[test]
fn source_move_allowlist_plan_allow_list_level_take() {
    source_move_allowlist_support::run_case("plan-allow-list-level-take");
}

/// Captured case:
/// plan-allow-list-no-data-lines.
#[test]
fn source_move_allowlist_plan_allow_list_no_data_lines() {
    source_move_allowlist_support::run_case("plan-allow-list-no-data-lines");
}

/// Captured case:
/// plan-allow-list-no-trailing-newline.
#[test]
fn source_move_allowlist_plan_allow_list_no_trailing_newline() {
    source_move_allowlist_support::run_case("plan-allow-list-no-trailing-newline");
}
