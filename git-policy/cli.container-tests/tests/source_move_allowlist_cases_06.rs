//! Captured source-move allow-list cases batch 06.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// first-of-each.
#[test]
fn source_move_allowlist_first_of_each() {
    source_move_allowlist_support::run_case("first-of-each");
}

/// Captured case:
/// first-of-each-empty.
#[test]
fn source_move_allowlist_first_of_each_empty() {
    source_move_allowlist_support::run_case("first-of-each-empty");
}

/// Captured case:
/// group-file-line-direct.
#[test]
fn source_move_allowlist_group_file_line_direct() {
    source_move_allowlist_support::run_case("group-file-line-direct");
}

/// Captured case:
/// group-paths-of-level-take.
#[test]
fn source_move_allowlist_group_paths_of_level_take() {
    source_move_allowlist_support::run_case("group-paths-of-level-take");
}

/// Captured case:
/// group-paths-of-no-root.
#[test]
fn source_move_allowlist_group_paths_of_no_root() {
    source_move_allowlist_support::run_case("group-paths-of-no-root");
}

/// Captured case:
/// group-paths-of-source-root.
#[test]
fn source_move_allowlist_group_paths_of_source_root() {
    source_move_allowlist_support::run_case("group-paths-of-source-root");
}

/// Captured case:
/// line-may-stand-other-text-no-proof.
#[test]
fn source_move_allowlist_line_may_stand_other_text_no_proof() {
    source_move_allowlist_support::run_case("line-may-stand-other-text-no-proof");
}

/// Captured case:
/// line-may-stand-other-text-proof.
#[test]
fn source_move_allowlist_line_may_stand_other_text_proof() {
    source_move_allowlist_support::run_case("line-may-stand-other-text-proof");
}

/// Captured case:
/// line-may-stand-same-text.
#[test]
fn source_move_allowlist_line_may_stand_same_text() {
    source_move_allowlist_support::run_case("line-may-stand-same-text");
}

/// Captured case:
/// link-paths-now.
#[test]
fn source_move_allowlist_link_paths_now() {
    source_move_allowlist_support::run_case("link-paths-now");
}
