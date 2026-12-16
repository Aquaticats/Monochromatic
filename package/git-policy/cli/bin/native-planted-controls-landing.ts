/**
 Planted guard removals in worktree copy and the post-commit gate.

 Each entry removes one guard and names the test that must fail without it; `from` must occur exactly once in the
 current source, so a control cannot silently stop applying. See `native-planted-controls.ts` for how they run.
 */

import type { PlantedControl } from './native-planted-controls.ts';

/**
 Controls for guards in worktree copy and the post-commit gate.
 */
export const plantedLandingControls: readonly PlantedControl[] = [
  {
    name: 'worktree copy recovery leaves a live owner\'s journal',
    file: 'src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_recovery.rs',
    from: 'if journal_owner_is_dead(&journal)? {',
    to: 'if journal_owner_is_dead(&journal)? || true {',
    failing: 'extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery::tests::pending_check_leaves_a_live_journal_and_recovers_a_dead_one',
  },
  {
    name: 'worktree copy preflight refuses differing destination entries',
    file: 'src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_install.rs',
    from: 'if !entry_matches(stage_root, destination_root, entry)? {',
    to: 'if false {',
    failing: 'extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install::tests::preflight_refuses_differing_entries_without_overwriting',
  },
  {
    name: 'worktree copy rollback content proof',
    file: 'src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_rollback.rs',
    from: '            !entry_matches(stage_root, destination_root, entry)?',
    to: '            false',
    failing: 'extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_rollback::tests::edited_file_is_retained_by_path',
  },
  {
    name: 'worktree copy journal private-mode refusal',
    // The mode check moved to `worktree_copy_private_path.rs` when the journal was split by role, and the condition
    // keeps its text.
    file: 'src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_private_path.rs',
    from: '|| (metadata.mode() & NON_PRIVATE_MODE_BITS) != 0',
    to: '|| false',
    failing: 'extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::tests::unsafe_journal_mode_fails_closed_and_is_kept',
  },
  {
    name: 'worktree copy install log unfinished-append truncation',
    file: 'src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_install_log.rs',
    from: 'if complete_length < total_length {',
    to: 'if false {',
    failing: 'extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_log::tests::unfinished_trailing_append_is_truncated',
  },
  {
    name: 'worktree copy settlement exit status',
    file: 'src/running_the_real_git_program/what_one_ignored_file_copy_is_handed_and_answers/worktree_copy.rs',
    from: '(true, true) => return 2,',
    to: '(true, true) => return 0,',
    failing: 'running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::tests::exit_status_follows_the_settlement_table',
  },
  {
    name: 'worktree copy installation batches',
    file: 'src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_install.rs',
    from: 'entries.chunks(INSTALL_BATCH_ENTRIES)',
    to: 'entries.chunks(entries.len().max(1))',
    failing: 'extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install::tests::records_grow_by_batch_not_by_entry',
  },
  {
    name: 'post-commit stage ignores the forbidden-strings rules variable',
    file: 'src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs',
    from: '    checks.scanner_settings.rules_variable = environment_value(request.environment, RULES_VARIABLE);',
    to: '    checks.scanner_settings.rules_variable = None;',
    failing: 'the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::the_rules_variable_reaches_the_post_commit_scanner',
  },
  {
    name: 'post-commit stage ignores the configured forbidden-strings options',
    file: 'src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs',
    from: '    checks.scanner_settings.options = request.config.forbidden_strings.clone();',
    to: '    checks.scanner_settings.options = PolicyConfig::defaults().forbidden_strings;',
    failing: 'the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::the_configured_rules_file_reaches_the_post_commit_scanner',
  },
  {
    name: 'post-commit stage runs the Markdown policy with no rule selected',
    file: 'src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs',
    from: '    checks.markdown.options = request.config.markdown_autofix.clone();',
    to: '    checks.markdown.options = request.config.markdown_autofix.clone();\n    checks.markdown.options.rules.clear();',
    failing: 'the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::a_landed_markdown_file_is_checked_in_process',
  },
  {
    name: 'post-commit stage ignores the configured Markdown options',
    file: 'src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs',
    from: '    checks.markdown.options = request.config.markdown_autofix.clone();',
    to: '    checks.markdown.options = PolicyConfig::defaults().markdown_autofix;',
    failing: 'the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::the_markdown_options_reach_the_post_commit_policy',
  },
  {
    name: 'manual-push probe Git children drop the invocation environment',
    // The Git child's environment moved to `wrapped_command_notices_snapshots_and_manual_push_the_snapshot_and_the_manual_push.rs`
    // when the wrapped command's notices were split by role, and the test that notices it is the executable target's,
    // which `--all-targets` runs.
    file: 'src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/wrapped_command_notices_snapshots_and_manual_push_the_snapshot_and_the_manual_push.rs',
    from: 'environment: environment_with_overlay(environment, context.overlay.as_slice()),',
    to: 'environment: environment_with_overlay(&environment[..0], context.overlay.as_slice()),',
    failing: 'push_environment::a_manual_push_probes_and_pushes_with_the_invocation_environment',
  },
  {
    name: 'an event path keeps the exact bytes of a name that is not UTF-8',
    file: 'src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/repository_path_in_an_event.rs',
    from: 'exact: Some(bytes.to_vec()),',
    to: 'exact: None,',
    failing: 'running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::tests::a_name_that_is_not_utf8_keeps_its_bytes',
  },
  {
    name: 'the candidate request keeps the bytes of a name that is not UTF-8',
    // The guard's text moved when a commit came to list its candidates with one listing of the index it staged
    // (`25d09397fd`): the changed paths ride on the request as the bytes they are, where each one was spelled into a
    // `:(top,literal)` pathspec on a command line before, so the control plants the lossy spelling of those bytes.
    file: 'src/asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/commit_transaction.rs',
    from: 'paths: paths.to_vec(),',
    to: 'paths: paths.iter().map(|path| String::from_utf8_lossy(path.as_slice()).into_owned().into_bytes()).collect(),',
    failing: 'asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8',
  },
  {
    name: 'a correction of a name that is not UTF-8 is staged under its exact bytes',
    // The guard's text moved when one pass came to write every entry through one `update-index --index-info`
    // record (`868cc5434f`): the path is appended to that record as bytes, where it was pushed as a
    // `--cacheinfo` argument before, so the control plants the lossy spelling of those bytes instead.
    file: 'src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/private_index_stage.rs',
    from: '        input.extend_from_slice(correction.path.as_slice());',
    to: '        input.extend_from_slice(String::from_utf8_lossy(correction.path.as_slice()).as_bytes());',
    failing: 'event_path_commit::a_commit_correction_of_a_name_that_is_not_utf8_reports_the_exact_bytes',
  },
];
