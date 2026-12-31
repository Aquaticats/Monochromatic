//! Captured TypeScript source-move-apply cases replayed against the Rust port.
//!
//! Each test runs one committed case from `fixtures/source-move-apply/cases`
//! in its own disposable folder under the package target directory with native stand-ins for Git,
//! the formatter and the check command.

use monochromatic_empty_home as _;

mod source_move_apply_support;

use source_move_apply_support::run_case;

/// Captured case:
/// apply-plan-files-texts-lists-and-folders.
#[test]
fn apply_plan_files_texts_lists_and_folders() {
    run_case("apply-plan-files-texts-lists-and-folders");
}

/// Captured case:
/// apply-plan-links-and-level-take.
#[test]
fn apply_plan_links_and_level_take() {
    run_case("apply-plan-links-and-level-take");
}

/// Captured case:
/// apply-plan-partial-failure-after-writes-rolls-back.
#[test]
fn apply_plan_partial_failure_after_writes_rolls_back() {
    run_case("apply-plan-partial-failure-after-writes-rolls-back");
}

/// Captured case:
/// apply-plan-partial-failure-rolls-back.
#[test]
fn apply_plan_partial_failure_rolls_back() {
    run_case("apply-plan-partial-failure-rolls-back");
}

/// Captured case:
/// apply-plan-refuses-disagreement.
#[test]
fn apply_plan_refuses_disagreement() {
    run_case("apply-plan-refuses-disagreement");
}

/// Captured case:
/// commit-move-failure-skips-rev-parse.
#[test]
fn commit_move_failure_skips_rev_parse() {
    run_case("commit-move-failure-skips-rev-parse");
}

/// Captured case:
/// commit-move-with-message.
#[test]
fn commit_move_with_message() {
    run_case("commit-move-with-message");
}

/// Captured case:
/// commit-move-without-message.
#[test]
fn commit_move_without_message() {
    run_case("commit-move-without-message");
}

/// Captured case:
/// emptied-folders-order.
#[test]
fn emptied_folders_order() {
    run_case("emptied-folders-order");
}

/// Captured case:
/// every-written-path-order.
#[test]
fn every_written_path_order() {
    run_case("every-written-path-order");
}

/// Captured case:
/// folders-to-make-chain.
#[test]
fn folders_to_make_chain() {
    run_case("folders-to-make-chain");
}

/// Captured case:
/// folders-to-make-none.
#[test]
fn folders_to_make_none() {
    run_case("folders-to-make-none");
}

/// Captured case:
/// folders-to-make-partial.
#[test]
fn folders_to_make_partial() {
    run_case("folders-to-make-partial");
}

/// Captured case:
/// format-rewritten-rust-failure.
#[test]
fn format_rewritten_rust_failure() {
    run_case("format-rewritten-rust-failure");
}

/// Captured case:
/// format-rewritten-rust-no-rust-files.
#[test]
fn format_rewritten_rust_no_rust_files() {
    run_case("format-rewritten-rust-no-rust-files");
}

/// Captured case:
/// format-rewritten-rust-selects-and-restores.
#[test]
fn format_rewritten_rust_selects_and_restores() {
    run_case("format-rewritten-rust-selects-and-restores");
}

/// Captured case:
/// format-rewritten-rust-start-failure.
#[test]
fn format_rewritten_rust_start_failure() {
    run_case("format-rewritten-rust-start-failure");
}

/// Captured case:
/// git-command-reports-exit.
#[test]
fn git_command_reports_exit() {
    run_case("git-command-reports-exit");
}

/// Captured case:
/// git-command-reports-start-failure.
#[test]
fn git_command_reports_start_failure() {
    run_case("git-command-reports-start-failure");
}

/// Captured case:
/// git-command-trims-output.
#[test]
fn git_command_trims_output() {
    run_case("git-command-trims-output");
}

/// Captured case:
/// is-there-broken-link.
#[test]
fn is_there_broken_link() {
    run_case("is-there-broken-link");
}

/// Captured case:
/// is-there-existing-file.
#[test]
fn is_there_existing_file() {
    run_case("is-there-existing-file");
}

/// Captured case:
/// is-there-existing-folder.
#[test]
fn is_there_existing_folder() {
    run_case("is-there-existing-folder");
}

/// Captured case:
/// is-there-link-to-folder.
#[test]
fn is_there_link_to_folder() {
    run_case("is-there-link-to-folder");
}

/// Captured case:
/// is-there-missing.
#[test]
fn is_there_missing() {
    run_case("is-there-missing");
}

/// Captured case:
/// is-there-through-file.
#[test]
fn is_there_through_file() {
    run_case("is-there-through-file");
}

/// Captured case:
/// process-error-code-and-tail.
#[test]
fn process_error_code_and_tail() {
    run_case("process-error-code-and-tail");
}

/// Captured case:
/// process-error-long-tail.
#[test]
fn process_error_long_tail() {
    run_case("process-error-long-tail");
}

/// Captured case:
/// process-error-no-fields.
#[test]
fn process_error_no_fields() {
    run_case("process-error-no-fields");
}

/// Captured case:
/// process-error-nonstring.
#[test]
fn process_error_nonstring() {
    run_case("process-error-nonstring");
}

/// Captured case:
/// process-error-string-code.
#[test]
fn process_error_string_code() {
    run_case("process-error-string-code");
}

/// Captured case:
/// refuse-dirty-tree-clean.
#[test]
fn refuse_dirty_tree_clean() {
    run_case("refuse-dirty-tree-clean");
}

/// Captured case:
/// refuse-dirty-tree-git-failure.
#[test]
fn refuse_dirty_tree_git_failure() {
    run_case("refuse-dirty-tree-git-failure");
}

/// Captured case:
/// refuse-dirty-tree-many-paths.
#[test]
fn refuse_dirty_tree_many_paths() {
    run_case("refuse-dirty-tree-many-paths");
}

/// Captured case:
/// refuse-dirty-tree-rename-and-quoted.
#[test]
fn refuse_dirty_tree_rename_and_quoted() {
    run_case("refuse-dirty-tree-rename-and-quoted");
}

/// Captured case:
/// refuse-dirty-tree-start-failure.
#[test]
fn refuse_dirty_tree_start_failure() {
    run_case("refuse-dirty-tree-start-failure");
}

/// Captured case:
/// refuse-dirty-tree-two-paths.
#[test]
fn refuse_dirty_tree_two_paths() {
    run_case("refuse-dirty-tree-two-paths");
}

/// Captured case:
/// refuse-uncommitted-clean.
#[test]
fn refuse_uncommitted_clean() {
    run_case("refuse-uncommitted-clean");
}

/// Captured case:
/// refuse-uncommitted-git-failure.
#[test]
fn refuse_uncommitted_git_failure() {
    run_case("refuse-uncommitted-git-failure");
}

/// Captured case:
/// refuse-uncommitted-two-lines.
#[test]
fn refuse_uncommitted_two_lines() {
    run_case("refuse-uncommitted-two-lines");
}

/// Captured case:
/// repository-path-normalizes-dotdot.
#[test]
fn repository_path_normalizes_dotdot() {
    run_case("repository-path-normalizes-dotdot");
}

/// Captured case:
/// repository-path-same-root.
#[test]
fn repository_path_same_root() {
    run_case("repository-path-same-root");
}

/// Captured case:
/// repository-path-under-crate.
#[test]
fn repository_path_under_crate() {
    run_case("repository-path-under-crate");
}

/// Captured case:
/// run-check-failure-long-tail.
#[test]
fn run_check_failure_long_tail() {
    run_case("run-check-failure-long-tail");
}

/// Captured case:
/// run-check-failure-tail.
#[test]
fn run_check_failure_tail() {
    run_case("run-check-failure-tail");
}

/// Captured case:
/// run-check-success.
#[test]
fn run_check_success() {
    run_case("run-check-success");
}

/// Captured case:
/// stage-every-path-dedupes-in-order.
#[test]
fn stage_every_path_dedupes_in_order() {
    run_case("stage-every-path-dedupes-in-order");
}

/// Captured case:
/// text-or-nothing-directory.
#[test]
fn text_or_nothing_directory() {
    run_case("text-or-nothing-directory");
}

/// Captured case:
/// text-or-nothing-existing.
#[test]
fn text_or_nothing_existing() {
    run_case("text-or-nothing-existing");
}

/// Captured case:
/// text-or-nothing-missing.
#[test]
fn text_or_nothing_missing() {
    run_case("text-or-nothing-missing");
}

/// Captured case:
/// undo-log-reports-git-index-error.
#[test]
fn undo_log_reports_git_index_error() {
    run_case("undo-log-reports-git-index-error");
}

/// Captured case:
/// undo-log-restores-every-step-kind.
#[test]
fn undo_log_restores_every_step_kind() {
    run_case("undo-log-restores-every-step-kind");
}

/// Captured case:
/// unstage-empty-written.
#[test]
fn unstage_empty_written() {
    run_case("unstage-empty-written");
}

/// Captured case:
/// unstage-held-one.
#[test]
fn unstage_held_one() {
    run_case("unstage-held-one");
}

/// Captured case:
/// unstage-ls-tree-failure.
#[test]
fn unstage_ls_tree_failure() {
    run_case("unstage-ls-tree-failure");
}

/// Captured case:
/// unstage-not-held.
#[test]
fn unstage_not_held() {
    run_case("unstage-not-held");
}

/// Captured case:
/// unstage-reset-failure.
#[test]
fn unstage_reset_failure() {
    run_case("unstage-reset-failure");
}
