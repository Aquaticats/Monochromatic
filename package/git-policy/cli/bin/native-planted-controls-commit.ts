/**
 Planted guard removals in replay, capture, commit preparation, the shadow repository, maintenance and pushes.

 Each entry removes one guard and names the test that must fail without it; `from` must occur exactly once in the
 current source, so a control cannot silently stop applying. See `native-planted-controls.ts` for how they run.

 The guards of the signal relay left this crate with the program watch library, so no entry here plants one; the note
 beside where they stood names their files, their tests and why the campaign cannot reach them.
 */

import type { PlantedControl } from './native-planted-controls.ts';

/**
 Controls for guards in replay, capture, commit preparation, the shadow repository, maintenance and pushes.
 */
export const plantedCommitControls: readonly PlantedControl[] = [
  {
    name: 'strict reverse check line match guard',
    file: 'src/a_hidden_copy_of_git_data_for_preparing_commits/replaying_changes_onto_new_commits/replay_reverse_apply.rs',
    from: 'if !incomplete_last || match_end {',
    to: 'if true {',
    failing: 'a_hidden_copy_of_git_data_for_preparing_commits::replaying_changes_onto_new_commits::replay_reverse_apply::tests::an_incomplete_preimage_line_matches_past_whitespace_when_not_anchored',
  },
  {
    name: 'patch hunk count for removals',
    file: 'src/a_hidden_copy_of_git_data_for_preparing_commits/replaying_changes_onto_new_commits/replay_patch.rs',
    from: 'if marker != b\'+\' {',
    to: 'if true {',
    failing: 'a_hidden_copy_of_git_data_for_preparing_commits::replaying_changes_onto_new_commits::replay_patch::tests::a_removal_after_an_addition_still_counts_the_old_side',
  },
  {
    name: 'subsumption text verdict per path',
    file: 'src/a_hidden_copy_of_git_data_for_preparing_commits/replaying_changes_onto_new_commits/replay_subsumption.rs',
    from: 'text.contains(&entry.path)',
    to: 'false',
    failing: 'a_hidden_copy_of_git_data_for_preparing_commits::replaying_changes_onto_new_commits::replay_subsumption::tests::the_scenario_settles_each_path_by_its_rule',
  },
  {
    name: "the all flag is removed from the commit region",
    file: "src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_args.rs",
    // The token is compared as bytes since `cb235065f9` read every commit token as bytes, so the guard reads
    // `bytes` and an empty value is never mistaken for the flag.
    from: "if bytes == b\"--all\" {",
    to: "if false {",
    failing: "the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_args::tests::without_all_flag_removes_only_the_all_letter",
  },
  {
    name: "index commits without staging skip the staging step",
    // The staging decision moved to `commit_index_staging.rs` when the index commit was split by role, and the guard
    // keeps its text.
    file: "src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_index_staging.rs",
    from: "if !selection.stage_into_index {",
    to: "if false {",
    // The index commit this guard serves names paths, so the control names the test that builds one; the plain index
    // commit stages nothing either way, so a control naming it catches no removal of this guard.
    failing: "the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::tests::an_index_commit_without_staging_stages_none_of_the_paths_it_names",
  },
  {
    name: "a branch base is written to the shadow branch",
    // The write moved to `shadow_ref_write.rs` when the ref snapshot's reading and writing became two files
    // (`7592e20235`), and the reference name is read as bytes since `9a06be8d0e`.
    file: "src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_ref_write.rs",
    from: "            if let Base::Commit(oid) = base {\n                let target: Vec<u8> = end_of_symbolic_chain(refs, reference.bytes())?;",
    to: "            if let Base::Commit(oid) = &Base::Unborn {\n                let target: Vec<u8> = end_of_symbolic_chain(refs, reference.bytes())?;",
    failing: "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_ref_write::tests::files_shadow_snapshots_refs_and_points_head_at_the_branch",
  },
  {
    name: "a linked worktree keeps its info directory private",
    file: "src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_links.rs",
    from: "if !mixed_info {",
    to: "if false {",
    // `shared_entries_link_and_private_entries_stay_absent` became `only_the_named_shared_entries_link` when the
    // shadow came to link a named list of entries (`664f516ab1`); it still links the real `info` and fails here.
    failing: "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_links::tests::only_the_named_shared_entries_link",
  },
  {
    name: "the sequencer is copied into the shadow",
    file: "src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/conclusion_copy.rs",
    from: "    if sequencer_present {",
    to: "    if false {",
    failing: "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_copy::tests::sequencer_is_copied_recursively",
  },
  {
    name: "the repository extensions are copied into the shadow config",
    file: "src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_config.rs",
    from: "if !format.extensions.is_empty() {",
    to: "if false {",
    failing: "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_config::tests::config_copies_extensions_before_the_include",
  },
  {
    name: "amend wins over the conclusion markers",
    // What the head and the conclusion markers decide moved to `capture_invocation_head_and_conclusion.rs` when the
    // capture invocation was split by role, and the test module stays declared by `capture_invocation.rs`.
    file: "src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/capture_invocation_head_and_conclusion.rs",
    from: "if amend {",
    to: "if false {",
    failing: "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::tests::conclusion_markers_decide_the_kind",
  },
  {
    name: "a failed interactive selection is reported",
    file: "src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_index_selection.rs",
    from: "    if !status.success() {",
    to: "    if false {",
    failing: "the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::tests::interactive_selection_reports_a_failed_git_add",
  },
  {
    name: "a missing shared info directory is tolerated",
    file: "src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_links.rs",
    from: "        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}",
    to: "        Err(error) if false => {}",
    failing: "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_links::tests::linked_worktree_without_a_shared_info_directory_still_links",
  },
  // The two signal relay guards left this crate with the program watch library, which stands as
  // `package/starting-and-watching-programs/core-rust`: `if !is_process_sender(code) {` reads in
  // `src/starting_programs_catching_signals_and_keeping_their_output/signal_report.rs`, and the handler's `PENDING` store
  // in `src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child.rs`. Both tests that
  // notice them are in that package's own suite, `passing_signals_to_the_child::tests`, as
  // `handler_marks_a_signal_only_for_a_process_sender` and `process_signal_is_relayed_and_the_child_outcome_is_reported`.
  // No control plants either here: a control edits a file of the crate the campaign runs nextest over
  // (`native-planted-controls.ts`, `containerSource`), so a guard standing in another package could never be noticed.
  // `doc/what-the-plants-lost-to-the-five-lifted-libraries-2026-12-10.md` records the loss.
  {
    name: 'automatic maintenance detach retry',
    file: 'src/the_background_commit_helper/landing_commits/maintenance_run.rs',
    from: 'if result_code != USAGE_EXIT_CODE {',
    to: 'if true {',
    failing: 'the_background_commit_helper::landing_commits::maintenance_run::tests::rejected_detach_retries_without_the_flag',
  },
  {
    name: 'gc.auto positive threshold',
    file: 'src/the_background_commit_helper/landing_commits/maintenance_decision.rs',
    from: 'Some(value) => javascript_number(value.as_str()) > 0.0,',
    to: 'Some(value) => javascript_number(value.as_str()) != 0.0,',
    failing: 'the_background_commit_helper::landing_commits::maintenance_decision::tests::non_positive_gc_auto_disables',
  },
  {
    name: 'gc.autodetach fallback',
    file: 'src/the_background_commit_helper/landing_commits/maintenance_decision.rs',
    // The fallback became an `if let` arm whose else branch sits on lines of its own since the crate was formatted
    // (`57bf0918fc`).
    from: '        } else {\n            config.get("gc.autodetach")\n        };',
    to: '        } else {\n            None\n        };',
    failing: 'the_background_commit_helper::landing_commits::maintenance_decision::tests::gc_autodetach_false_runs_in_the_foreground',
  },
  {
    name: 'manual-push confirmation refuses a remote ref changed after negotiation',
    // The confirmation moved to `manual_push_probe_confirmation.rs` when the probe was split by role, and the arm keeps
    // its text.
    file: 'src/pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/manual_push_probe_confirmation.rs',
    from: 'RemoteBefore::Known(reported) => authoritative.as_ref() != Some(reported),',
    to: 'RemoteBefore::Known(_reported) => false,',
    failing: 'pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::what_a_dry_run_push_would_send::tests::confirmation_refuses_a_remote_ref_that_changed_after_the_report',
  },
  {
    name: 'post-commit gate blocks the backup on a blocking event',
    file: 'src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs',
    from: 'let blocked = pass_exit_code(events.as_slice(), end) != 0;',
    to: 'let blocked = false;',
    failing: 'the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::a_blocked_landed_commit_ends_with_an_explicit_commit_landed_event',
  },
  {
    name: 'manual-push scope reads the final tree when no base is published',
    file: 'src/pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/commits_a_push_newly_publishes.rs',
    from: '    if published.is_empty() {',
    to: '    if published.is_empty() && false {',
    failing: 'pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::commits_a_push_newly_publishes::tests::an_unknown_base_scans_the_final_tree',
  },
];
