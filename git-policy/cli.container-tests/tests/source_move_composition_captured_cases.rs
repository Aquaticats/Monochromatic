//! Captured TypeScript source-move-composition cases replayed against the Rust port.
//!
//! The composition cases use a disposable Git repository and a no-op formatter.
//! The folder tests use real formatting and a Git program that records exact argument lists.

use monochromatic_empty_home as _;

mod git_calls_in_source_moves;

mod source_move_composition_support;

use source_move_composition_support::{
    run_case,
    tree_after_case,
};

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

/// Captured case:
/// move-source-files-into-absent-folder.
#[test]
fn source_move_composition_move_source_files_into_absent_folder() {
    run_case("move-source-files-into-absent-folder");
}

/// Captured case:
/// move-source-files-last-file-of-folder.
#[test]
fn source_move_composition_move_source_files_last_file_of_folder() {
    run_case("move-source-files-last-file-of-folder");
}

/// Captured case:
/// move-source-files-alpha-rewrites-and-widens.
#[test]
fn source_move_composition_move_source_files_alpha_rewrites_and_widens() {
    run_case("move-source-files-alpha-rewrites-and-widens");
}

/// Captured case:
/// move-source-files-alpha-widens-dry-run.
#[test]
fn source_move_composition_move_source_files_alpha_widens_dry_run() {
    run_case("move-source-files-alpha-widens-dry-run");
}

/// Captured case:
/// move-source-files-worktree-sweep-then-nothing.
#[test]
fn source_move_composition_move_source_files_worktree_sweep_then_nothing() {
    run_case("move-source-files-worktree-sweep-then-nothing");
}

/// Captured case:
/// move-source-files-shelf-parent-nothing.
#[test]
fn source_move_composition_move_source_files_shelf_parent_nothing() {
    run_case("move-source-files-shelf-parent-nothing");
}

/// Captured case:
/// move-source-files-delta-keeps-braced.
#[test]
fn source_move_composition_move_source_files_delta_keeps_braced() {
    run_case("move-source-files-delta-keeps-braced");
}

/// Captured case:
/// move-source-files-refuses-unheld-target-folder.
#[test]
fn source_move_composition_move_source_files_refuses_unheld_target_folder() {
    run_case("move-source-files-refuses-unheld-target-folder");
}

/// Captured case:
/// move-source-files-refuses-braced-two-folders.
#[test]
fn source_move_composition_move_source_files_refuses_braced_two_folders() {
    run_case("move-source-files-refuses-braced-two-folders");
}

/// Captured case:
/// move-source-files-nested-allow-list-sweep.
#[test]
fn source_move_composition_move_source_files_nested_allow_list_sweep() {
    run_case("move-source-files-nested-allow-list-sweep");
}

/// Captured case:
/// move-source-files-nested-allow-list-by-file.
#[test]
fn source_move_composition_move_source_files_nested_allow_list_by_file() {
    run_case("move-source-files-nested-allow-list-by-file");
}

/// Captured case:
/// move-source-files-parent-then-nested-sweep.
#[test]
fn source_move_composition_move_source_files_parent_then_nested_sweep() {
    run_case("move-source-files-parent-then-nested-sweep");
}

/// Captured case:
/// move-source-files-parent-then-nested-by-file.
#[test]
fn source_move_composition_move_source_files_parent_then_nested_by_file() {
    run_case("move-source-files-parent-then-nested-by-file");
}

/// Captured case:
/// move-source-files-refuses-unproved-child-line.
#[test]
fn source_move_composition_move_source_files_refuses_unproved_child_line() {
    run_case("move-source-files-refuses-unproved-child-line");
}

/// The nested allow-list sweep leaves the same tree as moving one file at a time.
#[test]
fn source_move_composition_nested_allow_list_sweep_matches_by_file() {
    // What: The tree the whole-folder sweep leaves.
    // Why: It must equal the tree of the one-file form.
    let sweep_tree = tree_after_case("move-source-files-nested-allow-list-sweep");
    // What: The tree the two one-file moves leave.
    // Why: The case's two steps run on one fixture and its last step leaves this tree.
    let by_file_tree = tree_after_case("move-source-files-nested-allow-list-by-file");
    assert_eq!(sweep_tree, by_file_tree, "both move forms leave one tree");
    // What: The allow list text after the sweep.
    // Why: The line naming the folder inside the moved one stays.
    let allow_list: &str = sweep_tree["layout-allow-list/folder-rule.txt"]["text"]
        .as_str()
        .expect("allow list text is captured");
    assert!(
        allow_list.contains("missing-link src/native/other -> src/native/first_folder/inner"),
        "the nested line stays: {allow_list}"
    );
}

/// Moving a parent folder then its nested folder leaves the same tree as naming the file.
#[test]
fn source_move_composition_parent_then_nested_matches_by_file() {
    // What: The tree the parent and nested folder sweeps leave.
    // Why: The parent pass moves nothing and the nested pass carries the one file.
    let sweep_tree = tree_after_case("move-source-files-parent-then-nested-sweep");
    // What: The tree of the one named-file move.
    // Why: Both passes must leave the form one file leaves.
    let by_file_tree = tree_after_case("move-source-files-parent-then-nested-by-file");
    assert_eq!(sweep_tree, by_file_tree, "both move forms leave one tree");
    // What: The nested folder's index after the move.
    // Why: The folder's only file left, so the folder and its index go with it.
    assert!(
        sweep_tree
            .get("src/native/first_folder/inner/mod.rs")
            .is_none(),
        "the nested folder and its index are gone"
    );
    // What: The target folder's merged index after the move.
    // Why: The nested folder's index declarations moved into the target folder's index.
    let gained: &str = sweep_tree["src/native/second_folder/mod.rs"]["text"]
        .as_str()
        .expect("target index text is captured");
    assert!(
        gained.contains("pub mod keep_inside;"),
        "the target index declares the moved module: {gained}"
    );
    // What: The published-name list after the move.
    // Why: The published row follows the file into the second folder.
    let published: &str =
        sweep_tree["src/native/source_guard/items_nameable_from_outside_release.txt"]["text"]
            .as_str()
            .expect("published names text is captured");
    assert!(
        published.contains("second_folder::keep_inside fn keep"),
        "the published row follows the file: {published}"
    );
    assert!(
        !published.contains("first_folder::inner::keep_inside"),
        "the old published row is gone: {published}"
    );
}
