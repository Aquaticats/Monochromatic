//! Captured source-move allow-list cases batch 09.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// reaches-back-through-c.
#[test]
fn source_move_allowlist_reaches_back_through_c() {
    source_move_allowlist_support::run_case("reaches-back-through-c");
}

/// Captured case:
/// reaches-back-two-way.
#[test]
fn source_move_allowlist_reaches_back_two_way() {
    source_move_allowlist_support::run_case("reaches-back-two-way");
}

/// Captured case:
/// reconcile-use-lines-adds-pairs.
#[test]
fn source_move_allowlist_reconcile_use_lines_adds_pairs() {
    source_move_allowlist_support::run_case("reconcile-use-lines-adds-pairs");
}

/// Captured case:
/// reconcile-use-lines-existing-added.
#[test]
fn source_move_allowlist_reconcile_use_lines_existing_added() {
    source_move_allowlist_support::run_case("reconcile-use-lines-existing-added");
}

/// Captured case:
/// reconcile-use-lines-mixed.
#[test]
fn source_move_allowlist_reconcile_use_lines_mixed() {
    source_move_allowlist_support::run_case("reconcile-use-lines-mixed");
}

/// Captured case:
/// reconcile-use-lines-no-user.
#[test]
fn source_move_allowlist_reconcile_use_lines_no_user() {
    source_move_allowlist_support::run_case("reconcile-use-lines-no-user");
}

/// Captured case:
/// reconcile-use-lines-self-edge.
#[test]
fn source_move_allowlist_reconcile_use_lines_self_edge() {
    source_move_allowlist_support::run_case("reconcile-use-lines-self-edge");
}

/// Captured case:
/// reconcile-use-lines-with-link.
#[test]
fn source_move_allowlist_reconcile_use_lines_with_link() {
    source_move_allowlist_support::run_case("reconcile-use-lines-with-link");
}

/// Captured case:
/// refusal-sentence-allow-list.
#[test]
fn source_move_allowlist_refusal_sentence_allow_list() {
    source_move_allowlist_support::run_case("refusal-sentence-allow-list");
}

/// Captured case:
/// refuse-lines-carried-source-not-standing-refused.
#[test]
fn source_move_allowlist_refuse_lines_carried_source_not_standing_refused() {
    source_move_allowlist_support::run_case("refuse-lines-carried-source-not-standing-refused");
}
