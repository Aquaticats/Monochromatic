//! Captured source-move allow-list cases batch 05.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// allow-line-unused-link.
#[test]
fn source_move_allowlist_allow_line_unused_link() {
    source_move_allowlist_support::run_case("allow-line-unused-link");
}

/// Captured case:
/// allow-line-uses-moved-on-left.
#[test]
fn source_move_allowlist_allow_line_uses_moved_on_left() {
    source_move_allowlist_support::run_case("allow-line-uses-moved-on-left");
}

/// Captured case:
/// allow-line-uses-moved-on-right.
#[test]
fn source_move_allowlist_allow_line_uses_moved_on_right() {
    source_move_allowlist_support::run_case("allow-line-uses-moved-on-right");
}

/// Captured case:
/// allow-line-uses-other-end-same-target.
#[test]
fn source_move_allowlist_allow_line_uses_other_end_same_target() {
    source_move_allowlist_support::run_case("allow-line-uses-other-end-same-target");
}

/// Captured case:
/// count-by-first-word.
#[test]
fn source_move_allowlist_count_by_first_word() {
    source_move_allowlist_support::run_case("count-by-first-word");
}

/// Captured case:
/// count-by-first-word-empty-line-word.
#[test]
fn source_move_allowlist_count_by_first_word_empty_line_word() {
    source_move_allowlist_support::run_case("count-by-first-word-empty-line-word");
}

/// Captured case:
/// entry-of-equal-group.
#[test]
fn source_move_allowlist_entry_of_equal_group() {
    source_move_allowlist_support::run_case("entry-of-equal-group");
}

/// Captured case:
/// entry-of-nested-groups.
#[test]
fn source_move_allowlist_entry_of_nested_groups() {
    source_move_allowlist_support::run_case("entry-of-nested-groups");
}

/// Captured case:
/// entry-of-outside-groups.
#[test]
fn source_move_allowlist_entry_of_outside_groups() {
    source_move_allowlist_support::run_case("entry-of-outside-groups");
}

/// Captured case:
/// entry-of-two-same-depth.
#[test]
fn source_move_allowlist_entry_of_two_same_depth() {
    source_move_allowlist_support::run_case("entry-of-two-same-depth");
}
