//! Captured source-move allow-list cases batch 08.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// plan-allow-list-reconciles-loop.
#[test]
fn source_move_allowlist_plan_allow_list_reconciles_loop() {
    source_move_allowlist_support::run_case("plan-allow-list-reconciles-loop");
}

/// Captured case:
/// plan-allow-list-refusal-line.
#[test]
fn source_move_allowlist_plan_allow_list_refusal_line() {
    source_move_allowlist_support::run_case("plan-allow-list-refusal-line");
}

/// Captured case:
/// post-move-folder-graph.
#[test]
fn source_move_allowlist_post_move_folder_graph() {
    source_move_allowlist_support::run_case("post-move-folder-graph");
}

/// Captured case:
/// post-move-folder-graph-level-take.
#[test]
fn source_move_allowlist_post_move_folder_graph_level_take() {
    source_move_allowlist_support::run_case("post-move-folder-graph-level-take");
}

/// Captured case:
/// proved-allow-lines-empty.
#[test]
fn source_move_allowlist_proved_allow_lines_empty() {
    source_move_allowlist_support::run_case("proved-allow-lines-empty");
}

/// Captured case:
/// proved-allow-lines-first-and-proofs.
#[test]
fn source_move_allowlist_proved_allow_lines_first_and_proofs() {
    source_move_allowlist_support::run_case("proved-allow-lines-first-and-proofs");
}

/// Captured case:
/// proved-allow-lines-only-first.
#[test]
fn source_move_allowlist_proved_allow_lines_only_first() {
    source_move_allowlist_support::run_case("proved-allow-lines-only-first");
}

/// Captured case:
/// reaches-back-empty.
#[test]
fn source_move_allowlist_reaches_back_empty() {
    source_move_allowlist_support::run_case("reaches-back-empty");
}

/// Captured case:
/// reaches-back-no-return.
#[test]
fn source_move_allowlist_reaches_back_no_return() {
    source_move_allowlist_support::run_case("reaches-back-no-return");
}

/// Captured case:
/// reaches-back-self.
#[test]
fn source_move_allowlist_reaches_back_self() {
    source_move_allowlist_support::run_case("reaches-back-self");
}
