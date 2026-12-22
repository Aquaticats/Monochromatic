//! Command fixture case tests for the source-move sweep group.

use crate::source_move_sweep_support_command::assert_command_case;

#[test]
fn sweep_dry_run_base() {
    assert_command_case("sweep-dry-run-base");
}

#[test]
fn sweep_dry_run_unnamed() {
    assert_command_case("sweep-dry-run-unnamed");
}

#[test]
fn sweep_dry_run_decided() {
    assert_command_case("sweep-dry-run-decided");
}

#[test]
fn sweep_dirty_tree() {
    assert_command_case("sweep-dirty-tree");
}

#[test]
fn sweep_dirty_tree_below_root() {
    assert_command_case("sweep-dirty-tree-below-root");
}

#[test]
fn sweep_refuses_first_folder() {
    assert_command_case("sweep-refuses-first-folder");
}

#[test]
fn sweep_moves_first_then_refuses_second() {
    assert_command_case("sweep-moves-first-then-refuses-second");
}

#[test]
fn sweep_outside_repository_declines() {
    assert_command_case("sweep-outside-repository-declines");
}

#[test]
fn sweep_dry_run_nested_already() {
    assert_command_case("sweep-dry-run-nested-already");
}

#[test]
fn sweep_second_sweep() {
    assert_command_case("sweep-second-sweep");
}

#[test]
fn source_folder_missing_folder() {
    assert_command_case("source-folder-missing-folder");
}

#[test]
fn source_folder_dry_run_base() {
    assert_command_case("source-folder-dry-run-base");
}

#[test]
fn source_folder_real_base() {
    assert_command_case("source-folder-real-base");
}

#[test]
fn source_folder_nothing_to_move() {
    assert_command_case("source-folder-nothing-to-move");
}

#[test]
fn source_folder_refusal() {
    assert_command_case("source-folder-refusal");
}

#[test]
fn source_folder_dirty_tree() {
    assert_command_case("source-folder-dirty-tree");
}

#[test]
fn source_file_missing_choice() {
    assert_command_case("source-file-missing-choice");
}

#[test]
fn source_file_both_choices() {
    assert_command_case("source-file-both-choices");
}

#[test]
fn source_file_two_folders() {
    assert_command_case("source-file-two-folders");
}

#[test]
fn source_file_dry_run_every() {
    assert_command_case("source-file-dry-run-every");
}

#[test]
fn source_file_real_one_file() {
    assert_command_case("source-file-real-one-file");
}

#[test]
fn source_file_refusal() {
    assert_command_case("source-file-refusal");
}

#[test]
fn source_file_dirty_tree() {
    assert_command_case("source-file-dirty-tree");
}
