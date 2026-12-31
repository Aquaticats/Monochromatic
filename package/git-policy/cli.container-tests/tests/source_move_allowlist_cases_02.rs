//! Captured source-move allow-list cases batch 02.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// allow-line-link-out-of-moved-unused.
#[test]
fn source_move_allowlist_allow_line_link_out_of_moved_unused() {
    source_move_allowlist_support::run_case("allow-line-link-out-of-moved-unused");
}

/// Captured case:
/// allow-line-malformed-group-missing-word-refused.
#[test]
fn source_move_allowlist_allow_line_malformed_group_missing_word_refused() {
    source_move_allowlist_support::run_case("allow-line-malformed-group-missing-word-refused");
}

/// Captured case:
/// allow-line-missing-link-beside-moved.
#[test]
fn source_move_allowlist_allow_line_missing_link_beside_moved() {
    source_move_allowlist_support::run_case("allow-line-missing-link-beside-moved");
}

/// Captured case:
/// allow-line-missing-link-beside-moved-with-link.
#[test]
fn source_move_allowlist_allow_line_missing_link_beside_moved_with_link() {
    source_move_allowlist_support::run_case("allow-line-missing-link-beside-moved-with-link");
}

/// Captured case:
/// allow-line-missing-link-that-uses-moved.
#[test]
fn source_move_allowlist_allow_line_missing_link_that_uses_moved() {
    source_move_allowlist_support::run_case("allow-line-missing-link-that-uses-moved");
}

/// Captured case:
/// allow-line-missing-link-that-uses-moved-with-link.
#[test]
fn source_move_allowlist_allow_line_missing_link_that_uses_moved_with_link() {
    source_move_allowlist_support::run_case("allow-line-missing-link-that-uses-moved-with-link");
}

/// Captured case:
/// allow-line-missing-link-used-by-other.
#[test]
fn source_move_allowlist_allow_line_missing_link_used_by_other() {
    source_move_allowlist_support::run_case("allow-line-missing-link-used-by-other");
}

/// Captured case:
/// allow-line-missing-link-used-by-other-with-link.
#[test]
fn source_move_allowlist_allow_line_missing_link_used_by_other_with_link() {
    source_move_allowlist_support::run_case("allow-line-missing-link-used-by-other-with-link");
}

/// Captured case:
/// allow-line-names-group-inside-moved.
#[test]
fn source_move_allowlist_allow_line_names_group_inside_moved() {
    source_move_allowlist_support::run_case("allow-line-names-group-inside-moved");
}

/// Captured case:
/// allow-line-names-group-inside-moved-both.
#[test]
fn source_move_allowlist_allow_line_names_group_inside_moved_both() {
    source_move_allowlist_support::run_case("allow-line-names-group-inside-moved-both");
}
