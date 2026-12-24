//! Planted guard removals in worktree copy and the post-commit gate.
//!
//! What:
//!  Worktree-copy and post-commit-gate guard removals in captured order.
//! Why:
//!  The combined controls table places these rows last.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-landing.ts: plantedLandingControls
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
///     `planted_landing_controls() -> Vec<PlantedControl>` builds the captured control records in table order.
///     Its sibling a static slice cannot own the text fields of `PlantedControl`.
/// Why:
///     the campaign runs and digests the controls in this exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_LANDING_CONTROLS: readonly PlantedControl[] = [ ... ];
/// ```
pub fn planted_landing_controls() -> Vec<PlantedControl> {
    // What: `controls` owns each constructed table row in insertion order.
    // Why:  The caller iterates and indexes the whole table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls: PlantedControl[] = [
    // ```
    let controls: Vec<PlantedControl> = vec![
        PlantedControl {
            name: String::from(r#"worktree copy recovery leaves a live owner's journal"#),
            file: String::from(
                r#"src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_recovery.rs"#,
            ),
            from: String::from(r#"if journal_owner_is_dead(&journal)? {"#),
            to: String::from(r#"if journal_owner_is_dead(&journal)? || true {"#),
            failing: String::from(
                r#"extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery::tests::pending_check_leaves_a_live_journal_and_recovers_a_dead_one"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"worktree copy preflight refuses differing destination entries"#),
            file: String::from(
                r#"src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_install.rs"#,
            ),
            from: String::from(r#"if !entry_matches(stage_root, destination_root, entry)? {"#),
            to: String::from(r#"if false {"#),
            failing: String::from(
                r#"extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install::tests::preflight_refuses_differing_entries_without_overwriting"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"worktree copy rollback content proof"#),
            file: String::from(
                r#"src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_rollback.rs"#,
            ),
            from: String::from(
                r#"            !entry_matches(stage_root, destination_root, entry)?"#,
            ),
            to: String::from(r#"            false"#),
            failing: String::from(
                r#"extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_rollback::tests::edited_file_is_retained_by_path"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"worktree copy journal private-mode refusal"#),
            file: String::from(
                r#"src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_private_path.rs"#,
            ),
            from: String::from(r#"|| (metadata.mode() & NON_PRIVATE_MODE_BITS) != 0"#),
            to: String::from(r#"|| false"#),
            failing: String::from(
                r#"extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::tests::unsafe_journal_mode_fails_closed_and_is_kept"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"worktree copy install log unfinished-append truncation"#),
            file: String::from(
                r#"src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_install_log.rs"#,
            ),
            from: String::from(r#"if complete_length < total_length {"#),
            to: String::from(r#"if false {"#),
            failing: String::from(
                r#"extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_log::tests::unfinished_trailing_append_is_truncated"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"worktree copy settlement exit status"#),
            file: String::from(
                r#"src/running_the_real_git_program/what_one_ignored_file_copy_is_handed_and_answers/worktree_copy.rs"#,
            ),
            from: String::from(r#"(true, true) => return 2,"#),
            to: String::from(r#"(true, true) => return 0,"#),
            failing: String::from(
                r#"running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::tests::exit_status_follows_the_settlement_table"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"worktree copy installation batches"#),
            file: String::from(
                r#"src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_install.rs"#,
            ),
            from: String::from(r#"entries.chunks(INSTALL_BATCH_ENTRIES)"#),
            to: String::from(r#"entries.chunks(entries.len().max(1))"#),
            failing: String::from(
                r#"extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install::tests::records_grow_by_batch_not_by_entry"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"post-commit stage ignores the forbidden-strings rules variable"#),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs"#,
            ),
            from: String::from(
                r#"    checks.scanner_settings.rules_variable = environment_value(request.environment, RULES_VARIABLE);"#,
            ),
            to: String::from(r#"    checks.scanner_settings.rules_variable = None;"#),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::the_rules_variable_reaches_the_post_commit_scanner"#,
            ),
        },
        PlantedControl {
            name: String::from(
                r#"post-commit stage ignores the configured forbidden-strings options"#,
            ),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs"#,
            ),
            from: String::from(
                r#"    checks.scanner_settings.options = request.config.forbidden_strings.clone();"#,
            ),
            to: String::from(
                r#"    checks.scanner_settings.options = PolicyConfig::defaults().forbidden_strings;"#,
            ),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::the_configured_rules_file_reaches_the_post_commit_scanner"#,
            ),
        },
        PlantedControl {
            name: String::from(
                r#"post-commit stage runs the Markdown policy with no rule selected"#,
            ),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs"#,
            ),
            from: String::from(
                r#"    checks.markdown.options = request.config.markdown_autofix.clone();"#,
            ),
            to: String::from(
                r#"    checks.markdown.options = request.config.markdown_autofix.clone();
    checks.markdown.options.rules.clear();"#,
            ),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::a_landed_markdown_file_is_checked_in_process"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"post-commit stage ignores the configured Markdown options"#),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs"#,
            ),
            from: String::from(
                r#"    checks.markdown.options = request.config.markdown_autofix.clone();"#,
            ),
            to: String::from(
                r#"    checks.markdown.options = PolicyConfig::defaults().markdown_autofix;"#,
            ),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::the_markdown_options_reach_the_post_commit_policy"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"manual-push probe Git children drop the invocation environment"#),
            file: String::from(
                r#"src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/wrapped_command_notices_snapshots_and_manual_push_the_snapshot_and_the_manual_push.rs"#,
            ),
            from: String::from(
                r#"environment: environment_with_overlay(environment, context.overlay.as_slice()),"#,
            ),
            to: String::from(
                r#"environment: environment_with_overlay(&environment[..0], context.overlay.as_slice()),"#,
            ),
            failing: String::from(
                r#"push_environment::a_manual_push_probes_and_pushes_with_the_invocation_environment"#,
            ),
        },
        PlantedControl {
            name: String::from(
                r#"an event path keeps the exact bytes of a name that is not UTF-8"#,
            ),
            file: String::from(
                r#"src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/repository_path_in_an_event.rs"#,
            ),
            from: String::from(r#"exact: Some(bytes.to_vec()),"#),
            to: String::from(r#"exact: None,"#),
            failing: String::from(
                r#"running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::tests::a_name_that_is_not_utf8_keeps_its_bytes"#,
            ),
        },
        PlantedControl {
            name: String::from(
                r#"the candidate request keeps the bytes of a name that is not UTF-8"#,
            ),
            file: String::from(
                r#"src/asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/commit_transaction.rs"#,
            ),
            from: String::from(r#"paths: paths.to_vec(),"#),
            to: String::from(
                r#"paths: paths.iter().map(|path| String::from_utf8_lossy(path.as_slice()).into_owned().into_bytes()).collect(),"#,
            ),
            failing: String::from(
                r#"asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8"#,
            ),
        },
        PlantedControl {
            name: String::from(
                r#"a correction of a name that is not UTF-8 is staged under its exact bytes"#,
            ),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/private_index_stage.rs"#,
            ),
            from: String::from(r#"        input.extend_from_slice(correction.path.as_slice());"#),
            to: String::from(
                r#"        input.extend_from_slice(String::from_utf8_lossy(correction.path.as_slice()).as_bytes());"#,
            ),
            failing: String::from(
                r#"event_path_commit::a_commit_correction_of_a_name_that_is_not_utf8_reports_the_exact_bytes"#,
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
