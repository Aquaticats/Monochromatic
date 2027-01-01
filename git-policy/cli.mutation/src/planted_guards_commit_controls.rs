//! Planted guard removals in replay,
//! capture,
//! commit preparation,
//! the shadow repository,
//! maintenance and pushes.
//!
//! What:
//!  Replay,
//!  capture,
//!  commit-preparation,
//!  shadow-repository,
//!  maintenance and push guard removals in captured order.
//! Why:
//!  The combined controls table places these rows after the entry controls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-commit.ts: plantedCommitControls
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
///     `planted_commit_controls() -> Vec<PlantedControl>` builds the captured control records in table order.
///     Its sibling a static slice cannot own the text fields of `PlantedControl`.
/// Why:
///     the campaign runs and digests the controls in this exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_COMMIT_CONTROLS: readonly PlantedControl[] = [ ... ];
/// ```
pub fn planted_commit_controls() -> Vec<PlantedControl> {
    // What: `controls` owns each constructed table row in insertion order.
    // Why:  The caller iterates and indexes the whole table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls: PlantedControl[] = [
    // ```
    let controls: Vec<PlantedControl> = vec![
        PlantedControl {
            name: String::from(r#"strict reverse check line match guard"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/replaying_changes_onto_new_commits/replay_reverse_apply.rs"#,
            ),
            from: String::from(r#"if !incomplete_last || match_end {"#),
            to: String::from(r#"if true {"#),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::replaying_changes_onto_new_commits::replay_reverse_apply::tests::an_incomplete_preimage_line_matches_past_whitespace_when_not_anchored"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"patch hunk count for removals"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/replaying_changes_onto_new_commits/replay_patch.rs"#,
            ),
            from: String::from(r#"if marker != b'+' {"#),
            to: String::from(r#"if true {"#),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::replaying_changes_onto_new_commits::replay_patch::tests::a_removal_after_an_addition_still_counts_the_old_side"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"subsumption text verdict per path"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/replaying_changes_onto_new_commits/replay_subsumption.rs"#,
            ),
            from: String::from(r#"text.contains(&entry.path)"#),
            to: String::from(r#"false"#),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::replaying_changes_onto_new_commits::replay_subsumption::tests::the_scenario_settles_each_path_by_its_rule"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"the all flag is removed from the commit region"#),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_args.rs"#,
            ),
            from: String::from(r#"if bytes == b"--all" {"#),
            to: String::from(r#"if false {"#),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_args::tests::without_all_flag_removes_only_the_all_letter"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"index commits without staging skip the staging step"#),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_index_staging.rs"#,
            ),
            from: String::from(r#"if !selection.stage_into_index {"#),
            to: String::from(r#"if false {"#),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::tests::an_index_commit_without_staging_stages_none_of_the_paths_it_names"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"a branch base is written to the shadow branch"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_ref_write.rs"#,
            ),
            from: String::from(
                r#"            if let Base::Commit(oid) = base {
                let target: Vec<u8> = end_of_symbolic_chain(refs, reference.bytes())?;"#,
            ),
            to: String::from(
                r#"            if let Base::Commit(oid) = &Base::Unborn {
                let target: Vec<u8> = end_of_symbolic_chain(refs, reference.bytes())?;"#,
            ),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_ref_write::tests::files_shadow_snapshots_refs_and_points_head_at_the_branch"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"a linked worktree keeps its info directory private"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_links.rs"#,
            ),
            from: String::from(r#"if !mixed_info {"#),
            to: String::from(r#"if false {"#),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_links::tests::only_the_named_shared_entries_link"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"the sequencer is copied into the shadow"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/conclusion_copy.rs"#,
            ),
            from: String::from(r#"    if sequencer_present {"#),
            to: String::from(r#"    if false {"#),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_copy::tests::sequencer_is_copied_recursively"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"the repository extensions are copied into the shadow config"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_config.rs"#,
            ),
            from: String::from(r#"if !format.extensions.is_empty() {"#),
            to: String::from(r#"if false {"#),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_config::tests::config_copies_extensions_before_the_include"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"amend wins over the conclusion markers"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/capture_invocation_head_and_conclusion.rs"#,
            ),
            from: String::from(r#"if amend {"#),
            to: String::from(r#"if false {"#),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::tests::conclusion_markers_decide_the_kind"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"a failed interactive selection is reported"#),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_index_selection.rs"#,
            ),
            from: String::from(r#"    if !status.success() {"#),
            to: String::from(r#"    if false {"#),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::tests::interactive_selection_reports_a_failed_git_add"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"a missing shared info directory is tolerated"#),
            file: String::from(
                r#"src/a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_links.rs"#,
            ),
            from: String::from(
                r#"        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}"#,
            ),
            to: String::from(r#"        Err(error) if false => {}"#),
            failing: String::from(
                r#"a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_links::tests::linked_worktree_without_a_shared_info_directory_still_links"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"automatic maintenance detach retry"#),
            file: String::from(
                r#"src/the_background_commit_helper/landing_commits/maintenance_run.rs"#,
            ),
            from: String::from(r#"if result_code != USAGE_EXIT_CODE {"#),
            to: String::from(r#"if true {"#),
            failing: String::from(
                r#"the_background_commit_helper::landing_commits::maintenance_run::tests::rejected_detach_retries_without_the_flag"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"gc.auto positive threshold"#),
            file: String::from(
                r#"src/the_background_commit_helper/landing_commits/maintenance_decision.rs"#,
            ),
            from: String::from(r#"Some(value) => javascript_number(value.as_str()) > 0.0,"#),
            to: String::from(r#"Some(value) => javascript_number(value.as_str()) != 0.0,"#),
            failing: String::from(
                r#"the_background_commit_helper::landing_commits::maintenance_decision::tests::non_positive_gc_auto_disables"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"gc.autodetach fallback"#),
            file: String::from(
                r#"src/the_background_commit_helper/landing_commits/maintenance_decision.rs"#,
            ),
            from: String::from(
                r#"        } else {
            config.get("gc.autodetach")
        };"#,
            ),
            to: String::from(
                r#"        } else {
            None
        };"#,
            ),
            failing: String::from(
                r#"the_background_commit_helper::landing_commits::maintenance_decision::tests::gc_autodetach_false_runs_in_the_foreground"#,
            ),
        },
        PlantedControl {
            name: String::from(
                r#"manual-push confirmation refuses a remote ref changed after negotiation"#,
            ),
            file: String::from(
                r#"src/pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/manual_push_probe_confirmation.rs"#,
            ),
            from: String::from(
                r#"RemoteBefore::Known(reported) => authoritative.as_ref() != Some(reported),"#,
            ),
            to: String::from(r#"RemoteBefore::Known(_reported) => false,"#),
            failing: String::from(
                r#"pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::what_a_dry_run_push_would_send::tests::confirmation_refuses_a_remote_ref_that_changed_after_the_report"#,
            ),
        },
        PlantedControl {
            name: String::from(r#"post-commit gate blocks the backup on a blocking event"#),
            file: String::from(
                r#"src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/post_commit.rs"#,
            ),
            from: String::from(r#"let blocked = pass_exit_code(events.as_slice(), end) != 0;"#),
            to: String::from(r#"let blocked = false;"#),
            failing: String::from(
                r#"the_commit_command::preparing_a_commit_and_running_the_git_it_needs::post_commit::tests::a_blocked_landed_commit_ends_with_an_explicit_commit_landed_event"#,
            ),
        },
        PlantedControl {
            name: String::from(
                r#"manual-push scope reads the final tree when no base is published"#,
            ),
            file: String::from(
                r#"src/pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/commits_a_push_newly_publishes.rs"#,
            ),
            from: String::from(r#"    if published.is_empty() {"#),
            to: String::from(r#"    if published.is_empty() && false {"#),
            failing: String::from(
                r#"pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::commits_a_push_newly_publishes::tests::an_unknown_base_scans_the_final_tree"#,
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
