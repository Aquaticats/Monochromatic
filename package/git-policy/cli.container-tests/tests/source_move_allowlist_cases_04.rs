//! Captured source-move allow-list cases batch 04.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// allow-line-summary-missing-names-moved-group-on-shelf.
#[test]
fn source_move_allowlist_allow_line_summary_missing_names_moved_group_on_shelf() {
    source_move_allowlist_support::run_case(
        "allow-line-summary-missing-names-moved-group-on-shelf",
    );
}

/// Captured case:
/// allow-line-summary-missing-that-names-moved.
#[test]
fn source_move_allowlist_allow_line_summary_missing_that_names_moved() {
    source_move_allowlist_support::run_case("allow-line-summary-missing-that-names-moved");
}

/// Captured case:
/// allow-line-summary-missing-that-names-moved-on-shelf.
#[test]
fn source_move_allowlist_allow_line_summary_missing_that_names_moved_on_shelf() {
    source_move_allowlist_support::run_case("allow-line-summary-missing-that-names-moved-on-shelf");
}

/// Captured case:
/// allow-line-summary-missing-that-names-moved-refused.
#[test]
fn source_move_allowlist_allow_line_summary_missing_that_names_moved_refused() {
    source_move_allowlist_support::run_case("allow-line-summary-missing-that-names-moved-refused");
}

/// Captured case:
/// allow-line-two-ended-missing-word-refused.
#[test]
fn source_move_allowlist_allow_line_two_ended_missing_word_refused() {
    source_move_allowlist_support::run_case("allow-line-two-ended-missing-word-refused");
}

/// Captured case:
/// allow-line-two-ended-nested-left.
#[test]
fn source_move_allowlist_allow_line_two_ended_nested_left() {
    source_move_allowlist_support::run_case("allow-line-two-ended-nested-left");
}

/// Captured case:
/// allow-line-two-ended-nested-missing-link.
#[test]
fn source_move_allowlist_allow_line_two_ended_nested_missing_link() {
    source_move_allowlist_support::run_case("allow-line-two-ended-nested-missing-link");
}

/// Captured case:
/// allow-line-two-ended-nested-no-proof-refused.
#[test]
fn source_move_allowlist_allow_line_two_ended_nested_no_proof_refused() {
    source_move_allowlist_support::run_case("allow-line-two-ended-nested-no-proof-refused");
}

/// Captured case:
/// allow-line-two-ended-nested-right.
#[test]
fn source_move_allowlist_allow_line_two_ended_nested_right() {
    source_move_allowlist_support::run_case("allow-line-two-ended-nested-right");
}

/// Captured case:
/// allow-line-unknown-word-refused.
#[test]
fn source_move_allowlist_allow_line_unknown_word_refused() {
    source_move_allowlist_support::run_case("allow-line-unknown-word-refused");
}
