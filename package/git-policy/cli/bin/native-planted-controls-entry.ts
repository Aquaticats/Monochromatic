/**
 Planted guard removals in the entry point, configuration, index locks, hooks-off starts and configured-hook reports.

 Each entry removes one guard and names the test that must fail without it; `from` must occur exactly once in the
 current source, so a control cannot silently stop applying. See `native-planted-controls.ts` for how they run.
 */

import type { PlantedControl } from './native-planted-controls.ts';

/**
 Controls for guards in the entry point, configuration, index locks, hooks-off starts and configured-hook reports.
 */
export const plantedEntryControls: readonly PlantedControl[] = [
  {
    name: 'self-exclusion by identity and content',
    file: 'src/running_the_real_git_program/deciding_whether_one_path_entry_is_the_real_git/deciding_if_a_path_is_real_git.rs',
    // The guard also tests for a launcher record; keeping that test leaves only the identity and content checks removed.
    from: '    if same_file(candidate, own_executable)\n        || is_wrapper_launcher(candidate, Some(own_executable))\n        || identical_content(candidate, own_executable)\n    {',
    to: '    if is_wrapper_launcher(candidate, Some(own_executable)) {',
    failing: 'resolution::wrapper_never_selects_itself_or_a_copy_of_itself',
  },
  {
    name: 'forward-target marker check',
    file: 'src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does.rs',
    from: '&& same_file(Path::new(&target), inputs.own_executable.as_path())',
    to: '&& false',
    failing: 'what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::stop_tests::forward_target_naming_this_executable_stops',
  },
  {
    name: 'dry-run commit classification',
    // The guard moved to `deciding_what_a_wrapped_command_does_the_preparation.rs` when the wrapped command's preparation
    // was split by role, and the test that notices it is the executable target's, which `--all-targets` runs.
    file: 'src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_a_wrapped_command_does_the_preparation.rs',
    from: 'if region.dry_run {',
    to: 'if false {',
    failing: 'commit::a_dry_run_commits_nothing',
  },
  {
    name: 'unknown top-level key rejection',
    file: 'src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/turning_settings_text_into_typed_settings.rs',
    from: 'return Err(unknown_top_level_key(key.as_str()));',
    to: 'continue;',
    failing: 'your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::turning_settings_text_into_typed_settings::tests::unknown_and_retired_top_level_keys_are_named',
  },
  {
    name: 'legacy configuration migration diagnostic',
    file: 'src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/finding_and_reading_the_settings_file.rs',
    from: 'return Err(migration_required(first.as_path(), current.as_path()));',
    to: 'let _ = first;',
    failing: 'your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::tests::legacy_configuration_alone_requires_migration',
  },
  {
    name: 'git version minimum',
    file: 'src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/git_version.rs',
    from: 'if release >= MINIMUM_GIT_VERSION {',
    to: 'if true {',
    failing: 'running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_version::tests::an_older_release_draws_a_warning_that_names_both_releases',
  },
  {
    name: 'PID file proof skips the holder scan',
    file: 'src/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs',
    from: '    if let PidFile::Owner(pid, process) = &pid_file\n        && process.names_git()\n    {',
    to: '    if let PidFile::Owner(pid, _process) = &pid_file\n    {',
    failing: 'waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::tests::gathering_skips_the_scan_only_for_a_proven_live_owner',
  },
  {
    name: 'open descriptor precedence over the PID file',
    file: 'src/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs',
    from: 'if let Some(scan) = &evidence.holders',
    to: 'if let Some(scan) = &None::<HolderEvidence>',
    failing: 'waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::tests::classification_prefers_a_descriptor_then_the_pid_file',
  },
  // The guard that refused a start tick past the safe integers left this crate with the program watch library, which
  // stands as `package/starting-and-watching-programs/core-rust` (commit subject "refactor(git-policy-cli): the program
  // watch library stands as package/starting-and-watching-programs/core-rust and the program names it"). It reads
  // `if ticks > SAFE_INTEGER_LIMIT {` in
  // `src/which_programs_are_running_and_since_when/when_a_process_started.rs` there, and the test that notices its removal
  // is `when_a_process_started::tests::a_start_tick_beyond_the_safe_integers_is_refused` in that package's own suite.
  // No control plants it here: a control edits a file of the crate the campaign runs nextest over
  // (`native-planted-controls.ts`, `containerSource`), so a guard standing in another package could never be noticed.
  // `doc/what-the-plants-lost-to-the-five-lifted-libraries-2026-12-10.md` records the loss.
  {
    name: 'the hooks-off start switches the event hooks on',
    file: 'src/waits_logs_names_and_checksums_used_everywhere/the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/hooks_off.rs',
    from: '        result.push(OsString::from(format!("hook.{event}.enabled=false")));',
    to: '        result.push(OsString::from(format!("hook.{event}.enabled=true")));',
    failing: 'waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::tests::the_options_follow_the_global_options_of_the_caller',
  },
  {
    name: 'the shadow config leaves a hook event on',
    file: 'src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_config.rs',
    from: String.raw`        config.extend_from_slice(format!("[hook \"{event}\"]\n\tenabled = false\n").as_bytes());`,
    to: String.raw`        config.extend_from_slice(format!("[hook \"{event}\"]\n\tenabled = true\n").as_bytes());`,
    failing: 'a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_config::tests::the_shadow_config_switches_every_hook_event_off_after_the_include',
  },
  {
    name: 'the native commit names a hooks directory that can exist',
    file: 'src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_preparation.rs',
    // The push spans three lines since the crate was formatted with the root `rustfmt.toml` (`57bf0918fc`).
    from: '    arguments.push(OsString::from(format!(\n        "core.hooksPath={NO_HOOKS_DIRECTORY}"\n    )));',
    to: '    arguments.push(OsString::from("core.hooksPath=.git/hooks"));',
    failing: 'the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_preparation::tests::native_commit_arguments_name_the_shadow_and_turn_traditional_hooks_off',
  },
  {
    name: 'a hook switched off by name is reported',
    file: 'src/your_settings_for_this_wrapper/hooks_a_repository_configures/hooks_set_in_git_settings.rs',
    // The `matches!` arms sit on lines of their own since the crate was formatted (`57bf0918fc`).
    from: '        if matches!(\n            snapshot.bool_value(format!("hook.{}.enabled", hook.name).as_str()),\n            Lookup::Found(false)\n        ) {',
    to: '        if matches!(\n            snapshot.bool_value(format!("hook.{}.enabled", hook.name).as_str()),\n            Lookup::Found(true)\n        ) {',
    failing: 'your_settings_for_this_wrapper::hooks_a_repository_configures::hooks_set_in_git_settings::tests::a_hook_switched_off_by_name_is_not_reported',
  },

];
