//! What:
//!  Shared replay support for the committed source-move-composition fixtures.
//! Why:
//!  Each captured case runs in its own disposable Git repository with sterile
//!  HOME and XDG_RUNTIME_DIR and compares its normalized report and tree.

/// Fixture materialization,
/// Git setup and option building helpers.
mod source_move_composition_fixture;
/// Tree snapshots and normalized values.
mod source_move_composition_tree;
/// Captured case execution and comparison.
mod source_move_composition_cases;

/// The original tests assert both the complete tree and the Git command sequence.
mod folder_move_trees;
mod full_folder_moves;

/// Replay one captured source-move-composition case by name.
pub fn run_case(case_name: &str) {
    return source_move_composition_cases::run_case(case_name);
}

/// Replay one captured case and answer the tree its last step leaves.
pub fn tree_after_case(case_name: &str) -> serde_json::Value {
    return source_move_composition_cases::tree_after_case(case_name);
}
