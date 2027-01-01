//! Captured source-move allow-list cases batch 10.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// refuse-lines-file-segment-skipped.
#[test]
fn source_move_allowlist_refuse_lines_file_segment_skipped() {
    source_move_allowlist_support::run_case("refuse-lines-file-segment-skipped");
}

/// Captured case:
/// refuse-lines-group-file-skipped.
#[test]
fn source_move_allowlist_refuse_lines_group_file_skipped() {
    source_move_allowlist_support::run_case("refuse-lines-group-file-skipped");
}

/// Captured case:
/// refuse-lines-level-take-refused.
#[test]
fn source_move_allowlist_refuse_lines_level_take_refused() {
    source_move_allowlist_support::run_case("refuse-lines-level-take-refused");
}

/// Captured case:
/// refuse-lines-level-take-standing.
#[test]
fn source_move_allowlist_refuse_lines_level_take_standing() {
    source_move_allowlist_support::run_case("refuse-lines-level-take-standing");
}

/// Captured case:
/// refuse-lines-removed-not-standing-refused.
#[test]
fn source_move_allowlist_refuse_lines_removed_not_standing_refused() {
    source_move_allowlist_support::run_case("refuse-lines-removed-not-standing-refused");
}

/// Captured case:
/// refuse-lines-standing-file-kept.
#[test]
fn source_move_allowlist_refuse_lines_standing_file_kept() {
    source_move_allowlist_support::run_case("refuse-lines-standing-file-kept");
}

/// Captured case:
/// refuse-lines-standing-placement-target-kept.
#[test]
fn source_move_allowlist_refuse_lines_standing_placement_target_kept() {
    source_move_allowlist_support::run_case("refuse-lines-standing-placement-target-kept");
}

/// Captured case:
/// refuse-lines-stood-on-replacement.
#[test]
fn source_move_allowlist_refuse_lines_stood_on_replacement() {
    source_move_allowlist_support::run_case("refuse-lines-stood-on-replacement");
}

/// Captured case:
/// refuse-lines-uses-segment-skipped.
#[test]
fn source_move_allowlist_refuse_lines_uses_segment_skipped() {
    source_move_allowlist_support::run_case("refuse-lines-uses-segment-skipped");
}

/// Captured case:
/// refuse-lines-word-folder-refused-no-standing.
#[test]
fn source_move_allowlist_refuse_lines_word_folder_refused_no_standing() {
    source_move_allowlist_support::run_case("refuse-lines-word-folder-refused-no-standing");
}
