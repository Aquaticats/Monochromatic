//! What:
//!  Captured TypeScript apply-source-move command cases replayed against the Rust adapters.
//! Why:
//!  Each test runs one committed case from `fixtures/apply-source-move/cases`
//!  through its real command binary with a native stand-in Git and a disposable fixture tree.

use monochromatic_empty_home as _;

/// The test directory holds the native Git stand-in and its invocation log.
mod git_calls_in_source_moves;

/// Import the shared command replay support.
#[path = "apply_source_move_support/mod.rs"]
mod apply_source_move_support;

/// Import the replay functions.
use apply_source_move_support::{
    replay_case,
    replay_every_source_file_without_flag,
};

/// Captured case:
/// source-folder-dry-run.
#[test]
fn apply_source_move_source_folder_dry_run() {
    replay_case("source-folder-dry-run");
}

/// Captured case:
/// source-folder-real.
#[test]
fn apply_source_move_source_folder_real() {
    replay_case("source-folder-real");
}

/// Captured case:
/// source-folder-check-failure.
#[test]
fn apply_source_move_source_folder_check_failure() {
    replay_case("source-folder-check-failure");
}

/// Captured case:
/// source-folder-dirty-tree.
#[test]
fn apply_source_move_source_folder_dirty_tree() {
    replay_case("source-folder-dirty-tree");
}

/// Captured case:
/// source-folder-uncommitted-written-path.
#[test]
fn apply_source_move_source_folder_uncommitted_written_path() {
    replay_case("source-folder-uncommitted-written-path");
}

/// Captured case:
/// source-folder-message-file.
#[test]
fn apply_source_move_source_folder_message_file() {
    replay_case("source-folder-message-file");
}

/// Captured case:
/// source-folder-refused-index.
#[test]
fn apply_source_move_source_folder_refused_index() {
    replay_case("source-folder-refused-index");
}

/// Captured case:
/// source-folder-nothing-to-move.
#[test]
fn apply_source_move_source_folder_nothing_to_move() {
    replay_case("source-folder-nothing-to-move");
}

/// Captured case:
/// source-folder-refused-file.
#[test]
fn apply_source_move_source_folder_refused_file() {
    replay_case("source-folder-refused-file");
}

/// Captured case:
/// source-folder-missing-source-folder.
#[test]
fn apply_source_move_source_folder_missing_source_folder() {
    replay_case("source-folder-missing-source-folder");
}

/// Captured case:
/// source-folder-missing-message.
#[test]
fn apply_source_move_source_folder_missing_message() {
    replay_case("source-folder-missing-message");
}

/// Captured case:
/// source-file-dry-run-one.
#[test]
fn apply_source_move_source_file_dry_run_one() {
    replay_case("source-file-dry-run-one");
}

/// Captured case:
/// source-file-real-one.
#[test]
fn apply_source_move_source_file_real_one() {
    replay_case("source-file-real-one");
}

/// Captured case:
/// source-file-dirty-tree.
#[test]
fn apply_source_move_source_file_dirty_tree() {
    replay_case("source-file-dirty-tree");
}

/// Captured case:
/// source-file-every-file-nothing-to-move.
#[test]
fn apply_source_move_source_file_every_file_nothing_to_move() {
    replay_case("source-file-every-file-nothing-to-move");
}

/// Captured case:
/// source-file-absent-named-file.
#[test]
fn apply_source_move_source_file_absent_named_file() {
    replay_case("source-file-absent-named-file");
}

/// Captured case:
/// source-file-missing-choice.
#[test]
fn apply_source_move_source_file_missing_choice() {
    replay_case("source-file-missing-choice");
}

/// Captured case:
/// source-file-both-choices.
#[test]
fn apply_source_move_source_file_both_choices() {
    replay_case("source-file-both-choices");
}

/// Captured case:
/// source-file-two-folders.
#[test]
fn apply_source_move_source_file_two_folders() {
    replay_case("source-file-two-folders");
}

/// Captured case:
/// every-source-file-dry-run.
#[test]
fn apply_source_move_every_source_file_dry_run() {
    replay_case("every-source-file-dry-run");
}

/// Captured case:
/// every-source-file-real.
#[test]
fn apply_source_move_every_source_file_real() {
    replay_case("every-source-file-real");
}

/// Captured case:
/// every-source-file-nothing-to-move.
#[test]
fn apply_source_move_every_source_file_nothing_to_move() {
    replay_case("every-source-file-nothing-to-move");
}

/// Captured case:
/// every-source-file-file-and-every-file.
#[test]
fn apply_source_move_every_source_file_file_and_every_file() {
    replay_case("every-source-file-file-and-every-file");
}

/// The every-source-file binary supplies `--every-file` when its caller omitted it.
#[test]
fn apply_source_move_every_source_file_without_flag_matches_capture() {
    replay_every_source_file_without_flag("every-source-file-dry-run");
}

/// Captured case:
/// every-source-folder-dry-run.
#[test]
fn apply_source_move_every_source_folder_dry_run() {
    replay_case("every-source-folder-dry-run");
}

/// Captured case:
/// every-source-folder-real.
#[test]
fn apply_source_move_every_source_folder_real() {
    replay_case("every-source-folder-real");
}

/// Captured case:
/// every-source-folder-dirty-tree.
#[test]
fn apply_source_move_every_source_folder_dirty_tree() {
    replay_case("every-source-folder-dirty-tree");
}

/// Captured case:
/// every-source-folder-refused-taken-target.
#[test]
fn apply_source_move_every_source_folder_refused_taken_target() {
    replay_case("every-source-folder-refused-taken-target");
}

/// Captured case:
/// every-source-folder-stops-at-first-refusal.
#[test]
fn apply_source_move_every_source_folder_stops_at_first_refusal() {
    replay_case("every-source-folder-stops-at-first-refusal");
}

/// Captured case:
/// every-source-folder-unnamed.
#[test]
fn apply_source_move_every_source_folder_unnamed() {
    replay_case("every-source-folder-unnamed");
}

/// Captured case:
/// every-source-folder-refused-index.
#[test]
fn apply_source_move_every_source_folder_refused_index() {
    replay_case("every-source-folder-refused-index");
}

/// Captured case:
/// every-source-folder-dirty-tree-real.
#[test]
fn apply_source_move_every_source_folder_dirty_tree_real() {
    replay_case("every-source-folder-dirty-tree-real");
}

/// Captured case:
/// every-source-folder-unnamed-real.
#[test]
fn apply_source_move_every_source_folder_unnamed_real() {
    replay_case("every-source-folder-unnamed-real");
}

/// Captured case:
/// every-source-folder-moves-first-then-refuses-second.
#[test]
fn apply_source_move_every_source_folder_moves_first_then_refuses_second() {
    replay_case("every-source-folder-moves-first-then-refuses-second");
}

/// Captured case:
/// every-source-folder-dirty-tree-below-root-real.
#[test]
fn apply_source_move_every_source_folder_dirty_tree_below_root_real() {
    replay_case("every-source-folder-dirty-tree-below-root-real");
}

/// Captured case:
/// every-source-folder-nested-already-real.
#[test]
fn apply_source_move_every_source_folder_nested_already_real() {
    replay_case("every-source-folder-nested-already-real");
}
