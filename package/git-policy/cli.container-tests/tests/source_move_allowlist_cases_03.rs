//! Captured source-move allow-list cases batch 03.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// allow-line-names-group-inside-moved-group-goes.
#[test]
fn source_move_allowlist_allow_line_names_group_inside_moved_group_goes() {
    source_move_allowlist_support::run_case("allow-line-names-group-inside-moved-group-goes");
}

/// Captured case:
/// allow-line-names-group-inside-moved-no-placement.
#[test]
fn source_move_allowlist_allow_line_names_group_inside_moved_no_placement() {
    source_move_allowlist_support::run_case("allow-line-names-group-inside-moved-no-placement");
}

/// Captured case:
/// allow-line-names-group-of-moved-no-proof.
#[test]
fn source_move_allowlist_allow_line_names_group_of_moved_no_proof() {
    source_move_allowlist_support::run_case("allow-line-names-group-of-moved-no-proof");
}

/// Captured case:
/// allow-line-names-group-of-moved-single-target.
#[test]
fn source_move_allowlist_allow_line_names_group_of_moved_single_target() {
    source_move_allowlist_support::run_case("allow-line-names-group-of-moved-single-target");
}

/// Captured case:
/// allow-line-names-group-of-moved-two-targets.
#[test]
fn source_move_allowlist_allow_line_names_group_of_moved_two_targets() {
    source_move_allowlist_support::run_case("allow-line-names-group-of-moved-two-targets");
}

/// Captured case:
/// allow-line-names-group-that-names-moved.
#[test]
fn source_move_allowlist_allow_line_names_group_that_names_moved() {
    source_move_allowlist_support::run_case("allow-line-names-group-that-names-moved");
}

/// Captured case:
/// allow-line-names-group-that-names-moved-on-shelf.
#[test]
fn source_move_allowlist_allow_line_names_group_that_names_moved_on_shelf() {
    source_move_allowlist_support::run_case("allow-line-names-group-that-names-moved-on-shelf");
}

/// Captured case:
/// allow-line-names-group-that-names-moved-refused.
#[test]
fn source_move_allowlist_allow_line_names_group_that_names_moved_refused() {
    source_move_allowlist_support::run_case("allow-line-names-group-that-names-moved-refused");
}

/// Captured case:
/// allow-line-no-match.
#[test]
fn source_move_allowlist_allow_line_no_match() {
    source_move_allowlist_support::run_case("allow-line-no-match");
}

/// Captured case:
/// allow-line-summary-missing-names-moved-group.
#[test]
fn source_move_allowlist_allow_line_summary_missing_names_moved_group() {
    source_move_allowlist_support::run_case("allow-line-summary-missing-names-moved-group");
}
