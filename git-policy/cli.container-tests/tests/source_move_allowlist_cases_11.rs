//! Captured source-move allow-list cases batch 11.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// refuse-lines-word-folder-with-standing-child-kept.
#[test]
fn source_move_allowlist_refuse_lines_word_folder_with_standing_child_kept() {
    source_move_allowlist_support::run_case("refuse-lines-word-folder-with-standing-child-kept");
}

/// Captured case:
/// report-added-lines.
#[test]
fn source_move_allowlist_report_added_lines() {
    source_move_allowlist_support::run_case("report-added-lines");
}

/// Captured case:
/// shelves-of-the-move.
#[test]
fn source_move_allowlist_shelves_of_the_move() {
    source_move_allowlist_support::run_case("shelves-of-the-move");
}

/// Captured case:
/// source-folders-inside.
#[test]
fn source_move_allowlist_source_folders_inside() {
    source_move_allowlist_support::run_case("source-folders-inside");
}

/// Captured case:
/// source-folders-inside-missing.
#[test]
fn source_move_allowlist_source_folders_inside_missing() {
    source_move_allowlist_support::run_case("source-folders-inside-missing");
}

/// Captured case:
/// split-use-line-moved-left.
#[test]
fn source_move_allowlist_split_use_line_moved_left() {
    source_move_allowlist_support::run_case("split-use-line-moved-left");
}

/// Captured case:
/// split-use-line-moved-right.
#[test]
fn source_move_allowlist_split_use_line_moved_right() {
    source_move_allowlist_support::run_case("split-use-line-moved-right");
}

/// Captured case:
/// split-use-line-no-proof-empty.
#[test]
fn source_move_allowlist_split_use_line_no_proof_empty() {
    source_move_allowlist_support::run_case("split-use-line-no-proof-empty");
}

/// Captured case:
/// split-use-line-other-end-same-target.
#[test]
fn source_move_allowlist_split_use_line_other_end_same_target() {
    source_move_allowlist_support::run_case("split-use-line-other-end-same-target");
}

/// Captured case:
/// split-use-line-reexported-name.
#[test]
fn source_move_allowlist_split_use_line_reexported_name() {
    source_move_allowlist_support::run_case("split-use-line-reexported-name");
}
