//! Captured source-move allow-list cases batch 01.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// allow-line-both-ends-missing-link.
#[test]
fn source_move_allowlist_allow_line_both_ends_missing_link() {
    source_move_allowlist_support::run_case("allow-line-both-ends-missing-link");
}

/// Captured case:
/// allow-line-both-ends-uses.
#[test]
fn source_move_allowlist_allow_line_both_ends_uses() {
    source_move_allowlist_support::run_case("allow-line-both-ends-uses");
}

/// Captured case:
/// allow-line-glob-missing.
#[test]
fn source_move_allowlist_allow_line_glob_missing() {
    source_move_allowlist_support::run_case("allow-line-glob-missing");
}

/// Captured case:
/// allow-line-glob-moved.
#[test]
fn source_move_allowlist_allow_line_glob_moved() {
    source_move_allowlist_support::run_case("allow-line-glob-moved");
}

/// Captured case:
/// allow-line-group-file-kept.
#[test]
fn source_move_allowlist_allow_line_group_file_kept() {
    source_move_allowlist_support::run_case("allow-line-group-file-kept");
}

/// Captured case:
/// allow-line-group-file-moved.
#[test]
fn source_move_allowlist_allow_line_group_file_moved() {
    source_move_allowlist_support::run_case("allow-line-group-file-moved");
}

/// Captured case:
/// allow-line-group-file-unplaced.
#[test]
fn source_move_allowlist_allow_line_group_file_unplaced() {
    source_move_allowlist_support::run_case("allow-line-group-file-unplaced");
}

/// Captured case:
/// allow-line-link-into-moved.
#[test]
fn source_move_allowlist_allow_line_link_into_moved() {
    source_move_allowlist_support::run_case("allow-line-link-into-moved");
}

/// Captured case:
/// allow-line-link-into-moved-two-targets.
#[test]
fn source_move_allowlist_allow_line_link_into_moved_two_targets() {
    source_move_allowlist_support::run_case("allow-line-link-into-moved-two-targets");
}

/// Captured case:
/// allow-line-link-out-of-moved.
#[test]
fn source_move_allowlist_allow_line_link_out_of_moved() {
    source_move_allowlist_support::run_case("allow-line-link-out-of-moved");
}
