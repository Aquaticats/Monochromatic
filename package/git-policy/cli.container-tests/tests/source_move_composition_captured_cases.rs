//! Captured TypeScript source-move-composition cases replayed against the Rust port.
//!
//! Each test runs one committed case from `fixtures/source-move-composition/cases`
//! in its own disposable Git repository under the package target directory with a
//! sterile HOME and XDG_RUNTIME_DIR and a native no-op formatter stand-in.

mod source_move_composition_support;

use source_move_composition_support::run_case;

/// Captured case:
/// plan-move-folder.
#[test]
fn source_move_composition_plan_move_folder() {
    run_case("plan-move-folder");
}

/// Captured case:
/// make-the-move-folder.
#[test]
fn source_move_composition_make_the_move_folder() {
    run_case("make-the-move-folder");
}

/// Captured case:
/// move-source-folder-dry-run.
#[test]
fn source_move_composition_move_source_folder_dry_run() {
    run_case("move-source-folder-dry-run");
}

/// Captured case:
/// move-source-folder-real.
#[test]
fn source_move_composition_move_source_folder_real() {
    run_case("move-source-folder-real");
}

/// Captured case:
/// move-source-folder-rollback-check-failure.
#[test]
fn source_move_composition_move_source_folder_rollback_check_failure() {
    run_case("move-source-folder-rollback-check-failure");
}

/// Captured case:
/// move-source-folder-refuses-missing-message.
#[test]
fn source_move_composition_move_source_folder_refuses_missing_message() {
    run_case("move-source-folder-refuses-missing-message");
}

/// Captured case:
/// move-source-folder-refuses-uncommitted-written-path.
#[test]
fn source_move_composition_move_source_folder_refuses_uncommitted_written_path() {
    run_case("move-source-folder-refuses-uncommitted-written-path");
}

/// Captured case:
/// move-source-folder-refuses-taken-target.
#[test]
fn source_move_composition_move_source_folder_refuses_taken_target() {
    run_case("move-source-folder-refuses-taken-target");
}

/// Captured case:
/// make-the-move-rollback-check-failure.
#[test]
fn source_move_composition_make_the_move_rollback_check_failure() {
    run_case("make-the-move-rollback-check-failure");
}

/// Captured case:
/// move-source-files-refuses-absent-named-file.
#[test]
fn source_move_composition_move_source_files_refuses_absent_named_file() {
    run_case("move-source-files-refuses-absent-named-file");
}

/// Captured case:
/// move-source-files-refuses-missing-message.
#[test]
fn source_move_composition_move_source_files_refuses_missing_message() {
    run_case("move-source-files-refuses-missing-message");
}

/// Captured case:
/// move-source-files-dry-run.
#[test]
fn source_move_composition_move_source_files_dry_run() {
    run_case("move-source-files-dry-run");
}

/// Captured case:
/// move-source-files-real.
#[test]
fn source_move_composition_move_source_files_real() {
    run_case("move-source-files-real");
}

/// Captured case:
/// move-source-files-nothing-to-move.
#[test]
fn source_move_composition_move_source_files_nothing_to_move() {
    run_case("move-source-files-nothing-to-move");
}

/// Captured case:
/// refuse-dirty-tree-dirty.
#[test]
fn source_move_composition_refuse_dirty_tree_dirty() {
    run_case("refuse-dirty-tree-dirty");
}

/// Captured case:
/// refuse-dirty-tree-clean.
#[test]
fn source_move_composition_refuse_dirty_tree_clean() {
    run_case("refuse-dirty-tree-clean");
}
