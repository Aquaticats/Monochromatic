//! Planted guard removals in the entry point,
//! configuration,
//! index locks,
//! hooks-off starts and configured-hook reports.
//!
//! What:
//!  Entry-point,
//!  configuration,
//!  index-lock,
//!  hooks-off and configured-hook guard removals in captured order.
//! Why:
//!  The combined controls table places these rows first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-entry.ts: plantedEntryControls
//! ```

/// Import the shared planted-control record type.
///
/// What:
///     `PlantedControl` owns one control name,
///     file,
///     replaced text,
///     replacement text and test name.
///     Its siblings are a tuple (would hide each field name) and borrowed strings (would not outlive the table).
/// Why:
///     The campaign table and record digest use this exact record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlantedControl } from './native-planted-controls.ts';
/// ```
use crate::planted_evidence_record::PlantedControl;

/// What:
///     `planted_entry_controls() -> Vec<PlantedControl>` builds the captured control records in table order.
///     Its sibling a static slice cannot own the text fields of `PlantedControl`.
/// Why:
///     the campaign runs and digests the controls in this exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_ENTRY_CONTROLS: readonly PlantedControl[] = [ ... ];
/// ```
pub fn planted_entry_controls() -> Vec<PlantedControl> {
    // What: `controls` owns each constructed table row in insertion order.
    // Why:  The caller iterates and indexes the whole table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls: PlantedControl[] = [
    // ```
    let controls: Vec<PlantedControl> = vec![
        PlantedControl {
            name: String::from(r#"self-exclusion by identity and content"#),
            file: String::from(
                r#"src/running_the_real_git_program/deciding_whether_one_path_entry_is_the_real_git/deciding_if_a_path_is_real_git.rs"#,
            ),
            from: String::from(
                r#"    if same_file(candidate, own_executable)
        || is_wrapper_launcher(candidate, Some(own_executable))
        || identical_content(candidate, own_executable)
    {"#,
            ),
            to: String::from(r#"    if is_wrapper_launcher(candidate, Some(own_executable)) {"#),
            failing: String::from(
                r#"resolution::wrapper_never_selects_itself_or_a_copy_of_itself"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"forward-target marker check"#),
            file: String::from(
                r#"src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does.rs"#,
            ),
            from: String::from(
                r#"&& same_file(Path::new(&target), inputs.own_executable.as_path())"#,
            ),
            to: String::from(r#"&& false"#),
            failing: String::from(
                r#"what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::stop_tests::forward_target_naming_this_executable_stops"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"dry-run commit classification"#),
            file: String::from(
                r#"src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_a_wrapped_command_does_the_preparation.rs"#,
            ),
            from: String::from(r#"if region.dry_run {"#),
            to: String::from(r#"if false {"#),
            failing: String::from(r#"commit::a_dry_run_commits_nothing"#),
        },
        PlantedControl {
            name: String::from(r#"unknown top-level key rejection"#),
            file: String::from(
                r#"src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/turning_settings_text_into_typed_settings.rs"#,
            ),
            from: String::from(r#"return Err(unknown_top_level_key(key.as_str()));"#),
            to: String::from(r#"continue;"#),
            failing: String::from(
                r#"your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::turning_settings_text_into_typed_settings::tests::unknown_and_retired_top_level_keys_are_named"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"legacy configuration migration diagnostic"#),
            file: String::from(
                r#"src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/finding_and_reading_the_settings_file.rs"#,
            ),
            from: String::from(
                r#"return Err(migration_required(first.as_path(), current.as_path()));"#,
            ),
            to: String::from(r#"let _ = first;"#),
            failing: String::from(
                r#"your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::tests::legacy_configuration_alone_requires_migration"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"git version minimum"#),
            file: String::from(
                r#"src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/git_version.rs"#,
            ),
            from: String::from(r#"if release >= MINIMUM_GIT_VERSION {"#),
            to: String::from(r#"if true {"#),
            failing: String::from(
                r#"running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_version::tests::an_older_release_draws_a_warning_that_names_both_releases"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"PID file proof skips the holder scan"#),
            file: String::from(
                r#"src/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs"#,
            ),
            from: String::from(
                r#"    if let PidFile::Owner(pid, process) = &pid_file
        && process.names_git()
    {"#,
            ),
            to: String::from(
                r#"    if let PidFile::Owner(pid, _process) = &pid_file
    {"#,
            ),
            failing: String::from(
                r#"waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::tests::gathering_skips_the_scan_only_for_a_proven_live_owner"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"open descriptor precedence over the PID file"#),
            file: String::from(
                r#"src/waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs"#,
            ),
            from: String::from(r#"if let Some(scan) = &evidence.holders"#),
            to: String::from(r#"if let Some(scan) = &None::<HolderEvidence>"#),
            failing: String::from(
                r#"waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::tests::classification_prefers_a_descriptor_then_the_pid_file"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"the hooks-off start switches the event hooks on"#),
            file: String::from(
                r#"src/waits_logs_names_and_checksums_used_everywhere/the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/hooks_off.rs"#,
            ),
            from: String::from(
                r#"        result.push(OsString::from(format!("hook.{event}.enabled=false")));"#,
            ),
            to: String::from(
                r#"        result.push(OsString::from(format!("hook.{event}.enabled=true")));"#,
            ),
            failing: String::from(
                r#"waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::tests::the_options_follow_the_global_options_of_the_caller"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"the shadow config leaves a hook event on"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_config.rs"#,
            ),
            from: String::from(
                r#"        config.extend_from_slice(format!("[hook \"{event}\"]\n\tenabled = false\n").as_bytes());"#,
            ),
            to: String::from(
                r#"        config.extend_from_slice(format!("[hook \"{event}\"]\n\tenabled = true\n").as_bytes());"#,
            ),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_config::tests::the_shadow_config_switches_every_hook_event_off_after_the_include"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"the native commit names a hooks directory that can exist"#),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_preparation.rs"#,
            ),
            from: String::from(
                r#"    arguments.push(OsString::from(format!(
        "core.hooksPath={NO_HOOKS_DIRECTORY}"
    )));"#,
            ),
            to: String::from(r#"    arguments.push(OsString::from("core.hooksPath=.git/hooks"));"#),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_preparation::tests::native_commit_arguments_name_the_shadow_and_turn_traditional_hooks_off"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"a hook switched off by name is reported"#),
            file: String::from(
                r#"src/your_settings_for_this_wrapper/hooks_a_repository_configures/hooks_set_in_git_settings.rs"#,
            ),
            from: String::from(
                r#"        if matches!(
            snapshot.bool_value(format!("hook.{}.enabled", hook.name).as_str()),
            Lookup::Found(false)
        ) {"#,
            ),
            to: String::from(
                r#"        if matches!(
            snapshot.bool_value(format!("hook.{}.enabled", hook.name).as_str()),
            Lookup::Found(true)
        ) {"#,
            ),
            failing: String::from(
                r#"your_settings_for_this_wrapper::hooks_a_repository_configures::hooks_set_in_git_settings::tests::a_hook_switched_off_by_name_is_not_reported"#,
            ),
        },
    ];
    // What: `controls` is returned as the function tail expression.
    // Why:  The caller receives the freshly built table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return controls;
    // ```
    return controls;
}
