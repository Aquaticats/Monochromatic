//! The ban on a printed command whose operand carries no end-of-options mark:
//! every backticked segment of this crate's release sources that opens with a program a person runs
//! and interpolates a value must reach that value through one of the crate's two operand builders,
//! or hold a mark written in the same text,
//! or be on a list that only shrinks,
//! each entry naming the class whose reason keeps it.
//! Why:
//!  Quoting settles which words reach the program and not what the program does with a word that begins with a
//!  dash:
//! `git worktree remove --force -rf` is read by Git as the options `-f` and `-f`,
//! where `git worktree remove --force -- -rf` names the worktree `-rf`,
//! and a worktree folder may be called `-rf`
//!  (issue 6832,
//! measured in `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/quoting_bytes_for_a_shell_command_tests.rs`).
//!  A round that quoted 66 printed commands left that half open,
//! and no guard rechecked the class,
//! so the same
//!  shape came back in four sentences and could have come back in any new one.
//!  The two builders are the whole answer:
//! `operand_after_the_end_of_options` writes the mark a program honours
//!  and then the quoted value,
//! and `operand_under_a_dot_slash` writes a relative path whose first bytes are a
//!  folder,
//! for the program whose own option reader refuses the mark.
//!
//! Scope:
//!  every file the module tree compiles for release,
//!  read through the one walk (`release_sources_in`),
//!  so a file a later split makes is covered without anyone remembering it,
//!  and a test sidecar or a binary-level control is never read.
//!
//! What it reads:
//!  a backtick-delimited segment on one line whose first word is one of `PROGRAMS` and which interpolates a
//!  `{name}` or a `{}`,
//!  and a segment whose first word is a placeholder and which holds a word beginning with a dash after it,
//!  which is a command that prints its program from a name rather than from a literal.
//!  A `{name}` whose own byte before it is `$` is another language's template in a
//!  pseudocode block and is not a format argument.
//!
//! What it accepts,
//!  for each placeholder of such a segment:
//!  the name a file bound to one of the two builders;
//!  the name a segment's own statement bound to one of them,
//!  written among the arguments of one `format!`;
//!  a value with the mark already in front of it,
//!  which is a `--` word the segment writes itself or a builder
//!  earlier in the same segment,
//!  since the mark ends the options for every word after it;
//!  a place the ledger names,
//!  under one of the classes below:
//!  a reason a place needs no mark at all,
//!  or one of the two groups this round leaves alone
//!  (issue 6818's folder and the eight folders the layout rule closes).
//!  The program's own word of the second shape is a word a shell splits as well,
//!  so it is accepted only where a name the file bound to `QUOTERS` spells it as one word,
//!  which is what the crate's quoter does with a path that holds a space,
//!  a quote or a `$`.
//!  The reading of each reason is in `doc/printed-commands-end-their-options-2026-12-01.md`.
//!
//! Gotcha:
//!  The scan reads one line at a time,
//!  so a command whose text a line break splits is not read at all.
//!  It reads a doc comment as well as code,
//!  because a doc comment teaches a sentence as often as the code prints one.
//!  A program word the list lacks (`bin/native-rented-machine.ts`'s own words,
//!  say) is not read:
//!  the list is a sibling of the search the round of 2026-12-01 wrote,
//!  generously long and named here.
//!  A segment that holds a placeholder first and no word beginning with a dash
//!  (`{slot}` alone,
//!  a record's fields) is a value rather than a command and is not read either.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(placeholdersWithNoMarkNorBuilder(releaseSources())).toEqual(ledgerPlaces());  // fewer every round
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use super::release_sources_in;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::CrateRoot;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};

/// The programs a printed line of this crate tells a person to run.
///  It is the search's own list,
///  which the round of 2026-12-01 wrote beside its report,
///  and a program this crate prints that the list lacks is a hole the guard's top doc names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAMS = ['git', 'rm', 'zfs', ...];
/// ```
const PROGRAMS: &[&str] = &[
    "bash",
    "btrfs",
    "cargo",
    "chgrp",
    "chmod",
    "chown",
    "cp",
    "find",
    "git",
    "install",
    "journalctl",
    "ln",
    "ls",
    "mkdir",
    "mise",
    "mount",
    "mv",
    "mvm",
    "node",
    "npm",
    "pnpm",
    "printf",
    "rm",
    "rmdir",
    "sed",
    "sh",
    "ssh",
    "strace",
    "sudo",
    "systemctl",
    "touch",
    "umount",
    "unlink",
    "zfs",
];

/// The two builders an operand part of a printed command comes from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILDERS = ['operand_after_the_end_of_options', 'operand_under_a_dot_slash'];
/// ```
const BUILDERS: &[&str] = &[
    "operand_after_the_end_of_options",
    "operand_under_a_dot_slash",
];

/// The call that spells one value so a shell reads it back as one word,
/// and the only answer the guard takes for the program's own word of a command.
/// Why:
///  A program's path is a path,
///  and a path with a space or a `$` in it reaches the program as two words or as a substitution
///  unless the crate's quoter spelled it (finding L4 of the second-pass read of `0.6.1-alpha.60`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTERS = ['shell_quote'];
/// ```
const QUOTERS: &[&str] = &["shell_quote"];

/// One class of printed command that stays without a mark,
/// and the reason the place needs none.
///  An entry names one of these classes,
/// so no entry is left without a reason,
///  and a class no entry names is reported as stale.
///  There are two kinds:
/// the four reasons a place needs no mark at all,
///  and the two groups the round of 2026-12-01 left alone
///  (issue 6818's folder and the eight folders the layout rule closes).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_CLASSES: readonly [string, string][] = [['issue-6818-s-folder', '...'], ['a-folder-the-layout-rule-closes', '...']];
/// ```
const KEPT_CLASSES: &[(&str, &str)] = &[
    (
        "unit-name",
        "a systemd unit or socket name this crate composes from its own constants, a slot or a sequence number; \
         systemd reads its words with `getopt_long`, which honours the mark, but every such name here is the crate's own \
         rather than a word a person typed",
    ),
    (
        "reference-or-commit-id",
        "a full reference name this crate writes (it begins `refs/`) or a hexadecimal object id, which cannot begin with a \
         dash; a reference Git holds may begin with one (`git update-ref refs/heads/-rf <oid>` exits 0), so the sentences \
         that print a reference name a person typed take the mark",
    ),
    (
        "the-words-of-a-command",
        "a subcommand word, an option word, the words of a Git command this crate ran and now quotes back, or a \
         program's own name this crate writes itself, so the value is the sentence's own skeleton rather than one operand \
         a person named",
    ),
    (
        "an-option-or-its-value",
        "the word an option takes as its value, which the program reads as that value whatever it begins with: \
         `git -C -rf-folder status` answered about the folder `-rf-folder`, and `git commit -F -rf-msg` read the message \
         file, where `git -C -- -rf-folder` and `git commit -F -- -rf-msg` both answered `unknown switch`",
    ),
    (
        "a-name-in-another-grammar",
        "a name another program's grammar decides (a Git configuration variable, an OpenZFS property, a user name in \
         `chown`, a host name after `ssh`), a placeholder the sentence asks the person to fill rather than one this \
         crate prints, or Git's own syntax inside a doc sentence (`@{upstream}`, `^{commit}`)",
    ),
    (
        "issue-6818-s-folder",
        "`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/`, which issue 6818 and seven running rounds own, so a round that is \
         not one of them leaves its places as they stand; the place left here names a holder's own unit bare",
    ),
    (
        "a-folder-the-layout-rule-closes",
        "a folder with no `uses` link to this crate's quoter, which `rust/folder-uses-links` keeps from taking one \
         without a tolerated loop gaining a use (`doc/release-pass-findings-2026-11-27.md`, \"The eight folders the \
         layout rule closes, which is what is left\"): the eight that record names, and \
         `worktree_removal_deferred_origin_check`, whose five ZFS reads this round found first and which the same rule \
         holds; a later round that untangles a loop lowers these counts",
    ),
    (
        "the-program-refuses-the-mark",
        "the wrapper's own commands, measured: `convert-worktree-to-subvolume` answers a `--` word with \
         `unknown option --`, and `settle-worktree-clone-record` with \"a `--` separator has nothing after it in this \
         command\"; the path the conversion sentence prints is absolute as well, so it cannot begin with a dash, and a \
         slot that begins with one dash reaches the settling command as its slot",
    ),
];

/// What:
///  The places a printed command still names a value with no mark and no builder,
///  as `(path relative to the source root, how many placeholders, the class that keeps them)`.
/// Why:
///  The count is exact:
///  a file that gains one fails this guard until the entry is raised,
///  which no class's reason allows,
///  and a file that loses one fails until the entry is lowered,
///  so the list can only shrink.
///  A file whose kept places belong to two classes appears twice,
/// and the placeholders its entries give add up to the placeholders it prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_PLACES: readonly [string, number, string][] = [...];
/// ```
const KEPT_PLACES: &[(&str, usize, &str)] = &[
    (
        "the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_dataset_the_checkout_sits_on/underlay_entry_verdict.rs",
        2,
        "a-name-in-another-grammar",
    ),
    (
        "names_kept_from_the_earlier_release/moving_kept_files_to_the_new_names/what_a_fold_says_to_a_person.rs",
        2,
        "unit-name",
    ),
    (
        "the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/blocked_removal_checks.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/boot_setup_checks.rs",
        2,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/cancel_command_checks.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/mount_checks.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/registration_checks.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/snapshot_directory_checks.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/staging_folder_checks.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does.rs",
        2,
        "an-option-or-its-value",
    ),
    (
        "what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/entry_run_forwarded_actions.rs",
        1,
        "an-option-or-its-value",
    ),
    (
        "what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/entry_zfs_slot_commands.rs",
        4,
        "the-words-of-a-command",
    ),
    (
        "what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/entry_zfs_slot_commands_the_unread_place.rs",
        2,
        "the-words-of-a-command",
    ),
    (
        "what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/management_service_settle_earlier_batches.rs",
        4,
        "unit-name",
    ),
    (
        "relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs/the_sentence_after_the_refusal.rs",
        2,
        "a-name-in-another-grammar",
    ),
    (
        "the_background_commit_helper/landing_commits/service_land_branch_move_transaction.rs",
        1,
        "a-name-in-another-grammar",
    ),
    (
        "the_background_commit_helper/landing_commits/service_land_without_its_scratch_reference.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_messages.rs",
        1,
        "an-option-or-its-value",
    ),
    (
        "asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_messages.rs",
        2,
        "the-words-of-a-command",
    ),
    // The clause that says what stands of a commit Git built, and the two commands that keep it, moved to this file
    // while its `{name}` was counted in `service_messages.rs`: the entry moved with the place, and the two files add
    // up to what they added up to before (issue 6289).
    (
        "waits_logs_names_and_checksums_used_everywhere/the_checked_message_values_and_the_commands_a_failure_gives/service_messages_what_a_failure_gives_a_person.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_replay.rs",
        1,
        "an-option-or-its-value",
    ),
    (
        "the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_replay.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "the_background_commit_helper/landing_commits/the_clause_a_commit_no_reference_proves.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "the_background_commit_helper/landing_commits/the_commit_a_side_reference_did_not_keep.rs",
        6,
        "reference-or-commit-id",
    ),
    (
        "uploading_large_files/deciding_when_a_push_uploads_and_reading_a_host_key_refusal/lfs_pre_push_host_key_refusal.rs",
        1,
        "a-name-in-another-grammar",
    ),
    (
        "uploading_large_files/deciding_when_a_push_uploads_and_reading_a_host_key_refusal/lfs_pre_push.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_apply_findings.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_kept_copies_decisions_outcomes.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_cleanup.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_recovery_notice.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_isolation_recovery_refusals.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/pull_untracked_paths_in_the_way_words.rs",
        1,
        "reference-or-commit-id",
    ),
    (
        "merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/pull_untracked_paths_in_the_way_words.rs",
        3,
        "the-words-of-a-command",
    ),
    (
        "merging_without_touching_your_files/the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes/auto_push_awaiting.rs",
        1,
        "a-name-in-another-grammar",
    ),
    (
        "pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/auto_push_destination_settings.rs",
        2,
        "a-name-in-another-grammar",
    ),
    (
        "reading_what_git_saved_on_disk/asking_the_real_git_which_settings_files_it_reads/git_system_config_asking.rs",
        3,
        "a-name-in-another-grammar",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_configuration_refusal.rs",
        2,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_mode_words.rs",
        2,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_partial.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_stage_git_questions.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_reports.rs",
        4,
        "the-program-refuses-the-mark",
    ),
    (
        "extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_reports.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_removal_goes_around_a_foreign_volume.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_slow_route.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_snapshot_source_changed_paths.rs",
        4,
        "the-words-of-a-command",
    ),
    (
        "extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_plan_stop.rs",
        2,
        "the-words-of-a-command",
    ),
    (
        "extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_source_the_restore_cannot_prove.rs",
        2,
        "the-words-of-a-command",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/add_state_commands.rs",
        2,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/add_state_commands.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/registration_removals.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/registration_resume.rs",
        3,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_refusal_sentences.rs",
        1,
        "issue-6818-s-folder",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/lock_state_words.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/registration_proof_two_facts_refusals.rs",
        2,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/holder_scan_mode.rs",
        2,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/mount_path_descendant_mode_refusals.rs",
        2,
        "the-words-of-a-command",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/mount_path_descendant_mode_refusals.rs",
        1,
        "an-option-or-its-value",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/handler_mode_argument_refusals.rs",
        3,
        "the-words-of-a-command",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins/handler_mode_dispatch.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_clone_refusals.rs",
        4,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_configuration_refusal_words.rs",
        2,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_dataset_reader.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_receipts_and_requests_of_a_clone_mount/local_user_property.rs",
        1,
        "a-name-in-another-grammar",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/settling_the_records_of_a_zfs_clone/settling_command.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/settling_the_records_of_a_zfs_clone/settling_refusal_sentences.rs",
        1,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_force_refusal_sentences.rs",
        4,
        "the-program-refuses-the-mark",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_force_refusal_sentences.rs",
        1,
        "the-words-of-a-command",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_settling_command_sentences.rs",
        4,
        "the-program-refuses-the-mark",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_state_of_one_zfs_clone_slot/slot_state_next_actions.rs",
        21,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "extra_working_folders_for_one_project/removing_a_linked_worktree/origin_refusal_words.rs",
        5,
        "a-folder-the-layout-rule-closes",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/a_bound_slots_removal_sentences.rs",
        2,
        "the-program-refuses-the-mark",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/a_worktrees_cleanliness_sentence.rs",
        18,
        "an-option-or-its-value",
    ),
];

/// What:
///  `names_the_file_bound(text)` is every name this file bound to one of the two builders or to the quoter,
///  read from a `let` binding or from a named argument of one `format!`,
///  with the call the binding makes.
///  The call may stand on the line after the `=`,
///  so the two lines below a binding are read too.
/// Why:
///  A printed sentence takes the operand part from a name rather than from a call inside the text,
///  so the guard has to know which names hold one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bound = new Map<string, string>(); // name -> the builder or the quoter it comes from
/// ```
fn names_the_file_bound(text: &str) -> BTreeMap<String, String> {
    let mut bound: BTreeMap<String, String> = BTreeMap::new();
    let lines: Vec<&str> = text.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        let Some(name) = the_name_a_line_binds(line) else {
            continue;
        };
        let window: String = format!(
            "{line} {} {}",
            lines.get(at + 1).copied().unwrap_or(""),
            lines.get(at + 2).copied().unwrap_or("")
        );
        if let Some(call) = the_call_the_window_makes(window.as_str()) {
            bound.insert(String::from(name), call);
        }
    }
    return bound;
}

/// What:
///  `the_name_a_line_binds(line)` is the name a line binds with `let name = ` or `name = `,
///  and nothing when the line binds none.
/// Why:
///  One reading of the two shapes a sentence writes its operand part in.
fn the_name_a_line_binds(line: &str) -> Option<&str> {
    let after_let: &str = match line.find("let ") {
        Some(at) => &line[at + "let ".len()..],
        None => line,
    };
    let equals: usize = after_let.find('=')?;
    let before: &str = after_let[..equals].trim();
    let name: &str = before.split(':').next().unwrap_or("").trim();
    if name.is_empty()
        || !name
            .chars()
            .all(|character| return character.is_alphanumeric() || character == '_')
    {
        return None;
    }
    return Some(name);
}

/// What:
///  `the_call_the_window_makes(window)` is the builder or the quoter a binding window calls,
///  as the word the guard compares with,
///  and nothing when the window calls neither.
/// Why:
///  Only the two builders make an operand part and only the quoter spells a program's own word,
///  so a binding of any other call is no answer the guard accepts,
///  and a place that needs no mark says so beside itself.
fn the_call_the_window_makes(window: &str) -> Option<String> {
    for call in BUILDERS.iter().chain(QUOTERS.iter()) {
        if window.contains(format!("{call}(").as_str()) {
            return Some(String::from(*call));
        }
    }
    return None;
}

/// What:
///  `the_arguments_call_a_builder(lines, at, call)` says whether the arguments of the invocation that holds the
///  segment's line call `call`,
///  read from that line down to the first line that closes the invocation on its own.
/// Why:
///  A `{}` is one argument of one `format!`,
///  so the call that builds it is among the arguments below the text,
///  and a name bound among those arguments is how a sentence keeps the builder out of its own text.
fn the_arguments_call_a_builder(
    lines: &[&str],
    at: usize,
    call: &str,
) -> bool {
    // What: the bytes a call of `call` begins with.
    // Why:  the arguments below the text are searched for the call itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const needle = `${call}(`;
    // ```
    let needle: String = format!("{call}(");
    let last: usize = std::cmp::min(lines.len(), at + 8);
    for (cursor, line) in lines.iter().enumerate().take(last).skip(at) {
        if line.contains(needle.as_str()) {
            return true;
        }
        if cursor > at && line.trim_start().starts_with(')') {
            return false;
        }
    }
    return false;
}

/// What:
///  `the_arguments_bind(lines, at, name, call)` says whether the arguments of the invocation holding this line
///  bind `name` to `call`.
/// Why:
///  `git {word} {cancel} {operand_slot}` writes its builder among the arguments of one `format!`,
///  so the name is not in the file's bindings and only the statement names it.
fn the_arguments_bind(
    lines: &[&str],
    at: usize,
    name: &str,
    call: &str,
) -> bool {
    let last: usize = std::cmp::min(lines.len(), at + 8);
    for (cursor, line) in lines.iter().enumerate().take(last).skip(at) {
        let Some(equals) = line.find(format!("{name} = ").as_str()) else {
            if cursor > at && line.trim_start().starts_with(')') {
                return false;
            }
            continue;
        };
        // What: the rest of this line from the name's `=` to its own comma, so a builder another argument of the same
        //       `format!` calls answers for that argument and not for this one.
        // Why:  `git {word} {cancel} {operand_slot}` writes three arguments on one line, and only the last holds a
        //       builder.
        let after: &str = &line[equals..];
        let value: &str = &after[..after.find(',').unwrap_or(after.len())];
        if value.contains(format!("{call}(").as_str()) {
            return true;
        }
        if cursor > at && line.trim_start().starts_with(')') {
            return false;
        }
    }
    return false;
}

/// What:
///  `Placeholder` is one `{name}` or `{}` of a printed command's text:
///  its name (none for a positional one)
///  and the bytes of the segment before it,
///  which say whether a mark already stands there.
/// Why:
///  The guard asks two questions of each placeholder and one of the text before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Placeholder = { name: string | undefined; before: string };
/// ```
struct Placeholder {
    /// The name the format string gives the value,
    /// or none for a `{}`.
    name: Option<String>,
    /// The bytes of the segment that stand before this placeholder.
    before: String,
}

/// What:
///  `placeholders_in(segment)` is every `{name}` and `{}` the segment interpolates,
///  leaving out the ones another language's template writes.
/// Why:
///  A `{name}` whose own byte before it is `$` is `/^...${name}.../` of a pseudocode block,
///  which no `format!` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeholders = [...segment.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)?\}/g)];
/// ```
fn placeholders_in(segment: &str) -> Vec<Placeholder> {
    let bytes: &[u8] = segment.as_bytes();
    let mut found: Vec<Placeholder> = Vec::new();
    let mut at: usize = 0;
    while at < bytes.len() {
        if bytes[at] != b'{' {
            at += 1;
            continue;
        }
        // Where this placeholder closes, and whether a byte that is no name touches the brace.
        let Some(end) = segment[at..].find('}').map(|offset| return at + offset) else {
            break;
        };
        if at > 0 && bytes[at - 1] == b'$' {
            at = end + 1;
            continue;
        }
        let inner: &str = &segment[at + 1..end];
        let name: Option<String> = match inner.is_empty() {
            true => None,
            false => {
                if inner
                    .chars()
                    .all(|character| return character.is_alphanumeric() || character == '_')
                    && !inner.chars().next().unwrap_or('0').is_ascii_digit()
                {
                    Some(String::from(inner))
                } else {
                    at = end + 1;
                    continue;
                }
            }
        };
        found.push(Placeholder {
            name,
            before: String::from(&segment[..at]),
        });
        at = end + 1;
    }
    return found;
}

/// What:
///  `the_command_a_placeholder_opens(segment)` says whether a backticked segment whose first word is a placeholder
///  is a command a person runs:
///  it holds a word after that one which begins with a dash,
///  which is a program's option.
/// Why:
///  A command whose program stands in from a name (`{program} --version`) is a command like one that writes its
///  program in words,
///  and the guard read none of them before this shape was added (finding L4 of the second-pass read of
///  `0.6.1-alpha.60`);
///  the option word is what tells a command from a value (`{key} = {value}`) and from a record's fields.
fn the_command_a_placeholder_opens(segment: &str) -> bool {
    let opened: &str = segment.trim_start();
    if !opened.starts_with('{') || opened.starts_with("${") {
        return false;
    }
    // What: every word after the first, of which one beginning with a dash is an option.
    // Why:  a placeholder followed by an option is a command, and one followed by `=` or `,` is a value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return opened.split(/\s+/).slice(1).some((word) => word.startsWith('-'));
    // ```
    return opened
        .split_whitespace()
        .skip(1)
        .any(|word| return word.starts_with('-'));
}

/// What:
///  `the_program_word_is_quoted(bound, lines, at, placeholder)` says whether the word a command's program stands in
///  is one a shell reads back whole:
///  a name a file bound to the crate's quoter,
///  a name one `format!`'s arguments bind that way,
///  or a name bound to one of the two operand builders,
///  which spell the value as one word as well.
/// Why:
///  A program's path is the one word of a command a session chose,
///  so a space or a `$` in it would reach the program
///  as another word or as a substitution.
fn the_program_word_is_quoted(
    bound: &BTreeMap<String, String>,
    lines: &[&str],
    at: usize,
    placeholder: &Placeholder,
) -> bool {
    let Some(name) = placeholder.name.as_deref() else {
        return false;
    };
    if let Some(call) = bound.get(name)
        && (QUOTERS.contains(&call.as_str()) || BUILDERS.contains(&call.as_str()))
    {
        return true;
    }
    return QUOTERS
        .iter()
        .chain(BUILDERS.iter())
        .any(|call| return the_arguments_bind(lines, at, name, *call));
}

/// What:
///  `the_segments_a_line_prints(line)` is every piece of that line between two backticks.
/// Why:
///  Every sentence of this crate that tells a person to run something puts the command in backticks,
///  and the guard reads the bytes a person copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const segments = [...line.matchAll(/`([^`]*)`/g)].map((found) => found[1]);
/// ```
fn the_segments_a_line_prints(line: &str) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    let mut at: usize = 0;
    while let Some(open) = line[at..].find('`') {
        let start: usize = at + open + 1;
        let Some(close) = line[start..].find('`') else {
            break;
        };
        found.push(&line[start..start + close]);
        at = start + close + 1;
    }
    return found;
}

/// What:
///  `the_program_a_segment_starts(segment)` is the first word of the segment,
///  or nothing when that word is no
///  program of `PROGRAMS`.
/// Why:
///  A segment that begins with a word a person does not run is prose in backticks.
fn the_program_a_segment_starts(segment: &str) -> Option<&str> {
    let first: &str = segment.split_whitespace().next()?;
    let stripped: &str = first.trim_start_matches(['(', '[']);
    if PROGRAMS.contains(&stripped) {
        return Some(stripped);
    }
    return None;
}

/// What:
///  `placeholders_no_mark_protects(root)` is every placeholder of every printed command of the release sources
///  under `root` that no builder builds and no mark stands before,
///  each as `path:line (the placeholder)`.
/// Why:
///  One body answers the finding and its control,
///  so the reading is shown to work on a tree that is not this crate's.
fn placeholders_no_mark_protects(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<String>, String> {
    let mut findings: Vec<String> = Vec::new();
    for path in release_sources_in(root, roots)? {
        let text: String = std::fs::read_to_string(root.join(path.as_str()))
            .map_err(|error| return format!("cannot read {path}: {error}"))?;
        let bound: BTreeMap<String, String> = names_the_file_bound(text.as_str());
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            for segment in the_segments_a_line_prints(line) {
                // What: whether this segment is a command whose program's own word is a placeholder.
                // Why:  a program a session named is printed from a name rather than from a word,
                //       and that word has to survive a shell as one word too.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const opensWithAPlaceholder = theCommandAPlaceholderOpens(segment);
                // ```
                let opens_with_a_placeholder: bool = the_command_a_placeholder_opens(segment);
                if !opens_with_a_placeholder && the_program_a_segment_starts(segment).is_none() {
                    continue;
                }
                // What: whether a mark already stands before the placeholder being read.
                // Why:  the mark ends the program's options for every word after it, so one word of it covers the rest.
                let mut a_mark_stands: bool = false;
                for placeholder in placeholders_in(segment) {
                    if a_mark_stands {
                        continue;
                    }
                    if opens_with_a_placeholder && placeholder.before.trim().is_empty() {
                        if the_program_word_is_quoted(&bound, lines.as_slice(), at, &placeholder) {
                            continue;
                        }
                        findings.push(format!(
                            "{path}:{} ({{{}}}) is the program's own word and no quoter spells it",
                            at + 1,
                            placeholder.name.as_deref().unwrap_or("")
                        ));
                        continue;
                    }
                    if the_mark_stands_before(placeholder.before.as_str()) {
                        a_mark_stands = true;
                        continue;
                    }
                    let Some(name) = placeholder.name.as_deref() else {
                        if BUILDERS.iter().any(|call| {
                            return the_arguments_call_a_builder(lines.as_slice(), at, call);
                        }) {
                            a_mark_stands = true;
                            continue;
                        }
                        findings.push(format!("{path}:{} ({{}})", at + 1));
                        continue;
                    };
                    if let Some(call) = bound.get(name)
                        && BUILDERS.contains(&call.as_str())
                    {
                        a_mark_stands = true;
                        continue;
                    }
                    if BUILDERS
                        .iter()
                        .any(|call| return the_arguments_bind(lines.as_slice(), at, name, call))
                    {
                        a_mark_stands = true;
                        continue;
                    }
                    findings.push(format!("{path}:{} ({{{name}}})", at + 1));
                }
            }
        }
    }
    return Ok(findings);
}

/// What:
///  `the_mark_stands_before(before)` says whether the bytes before a placeholder end with the mark as a word of its
///  own,
///  which is a `--` after a space or at the start of the command.
/// Why:
///  A `--` is the mark only where the shell hands it over as a whole word.
fn the_mark_stands_before(before: &str) -> bool {
    let trimmed: &str = before.trim_end_matches(' ');
    return trimmed == "--" || trimmed.ends_with(" --");
}

/// What:
///  `the_count_in(findings)` is how many placeholders each file holds.
/// Why:
///  The ledger names a file with a count,
///  and the two halves of the check read one measurement.
fn the_count_in(findings: &[String]) -> BTreeMap<String, usize> {
    let mut counted: BTreeMap<String, usize> = BTreeMap::new();
    for finding in findings {
        let file: &str = finding.split(':').next().unwrap_or("");
        let total: &mut usize = counted.entry(String::from(file)).or_insert(0);
        *total += 1;
    }
    return counted;
}

/// What:
///  `the_ledger()` is `KEPT_PLACES` keyed by file,
///  the placeholders of a file's entries added up.
/// Why:
///  A file whose places belong to two classes appears twice,
///  and the question the check asks of a file is about all of them.
fn the_ledger() -> BTreeMap<String, usize> {
    let mut added: BTreeMap<String, usize> = BTreeMap::new();
    for (path, count, _class) in KEPT_PLACES {
        let total: &mut usize = added.entry(String::from(*path)).or_insert(0);
        *total += count;
    }
    return added;
}

/// What:
///  `findings_in(findings, allowed)` is every file whose placeholders differ from what `allowed` gives it,
///  and every entry of `allowed` that no file answers.
/// Why:
///  One body answers both directions a drift can take,
///  and this guard's own controls call it with a list they write,
///  so the counting and the comparison are shown to work on a tree that is not this crate's.
fn findings_in(
    findings: &[String],
    allowed: &BTreeMap<String, usize>,
) -> Vec<String> {
    let counted: BTreeMap<String, usize> = the_count_in(findings);
    let mut reported: Vec<String> = Vec::new();
    for (path, total) in counted.iter() {
        let allowed_here: usize = allowed.get(path).copied().unwrap_or(0);
        if *total == allowed_here {
            continue;
        }
        if allowed_here == 0 {
            reported.push(format!(
                "{path}: prints {total} placeholder(s) with no mark and no builder and is not on the list"
            ));
        } else {
            reported.push(format!(
                "{path}: the list gives {allowed_here} placeholder(s) and the file prints {total}"
            ));
        }
    }
    for (path, allowed_here) in allowed.iter() {
        if counted.contains_key(path) {
            continue;
        }
        reported.push(format!(
            "{path}: the list gives {allowed_here} placeholder(s) and the file prints none"
        ));
    }
    return reported;
}

/// The findings in this crate's own sources.
fn findings() -> Vec<String> {
    return findings_in(
        placeholders_no_mark_protects(source_root().as_path(), real_roots().as_slice())
            .expect("the crate's sources")
            .as_slice(),
        &the_ledger(),
    );
}

/// Every printed command that names a value reaches it through a builder,
/// holds a mark,
/// or is on the list.
#[test]
fn every_printed_command_ends_its_options_before_the_operand_a_person_named() {
    let found: Vec<String> = findings();
    assert!(
        found.is_empty(),
        "a value a printed command names is read by the program as an option when it begins with a dash, so every \
         printed command builds its operand part through `monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options`, or \
         through `monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash` where the program refuses the mark, or holds a `--` \
         word before the value; a place that must stay goes on `KEPT_PLACES` under the class whose reason keeps it, \
         and the list only shrinks (issue 6832):\n{}",
        found.join("\n")
    );
}

/// Every class an entry names carries a reason,
/// and a class no entry names is stale.
#[test]
fn every_listed_class_carries_a_reason_and_keeps_a_place() {
    let unused: Vec<String> = KEPT_CLASSES
        .iter()
        .filter(|(class, _why)| {
            return !KEPT_PLACES
                .iter()
                .any(|(_path, _count, named)| return named == class);
        })
        .map(|(class, _why)| return String::from(*class))
        .collect();
    assert!(
        unused.is_empty(),
        "these classes keep no place, so remove them from `KEPT_CLASSES`:\n{}",
        unused.join("\n")
    );
    let unreasoned: Vec<String> = KEPT_PLACES
        .iter()
        .filter(|(_path, _count, class)| {
            return !KEPT_CLASSES
                .iter()
                .any(|(named, _why)| return named == class);
        })
        .map(|(path, _count, class)| return format!("{path}: `{class}`"))
        .collect();
    assert!(
        unreasoned.is_empty(),
        "these entries name a class `KEPT_CLASSES` gives no reason for:\n{}",
        unreasoned.join("\n")
    );
}

/// Every listed file is still a release source,
/// so a file that moved or became test-only does not go on excusing a count.
#[test]
fn every_listed_file_is_a_release_source() {
    let sources: Vec<String> = release_sources_in(source_root().as_path(), real_roots().as_slice())
        .expect("the crate's sources");
    let stale: Vec<String> = KEPT_PLACES
        .iter()
        .map(|(path, _count, _class)| return String::from(*path))
        .filter(|path| return !sources.iter().any(|file| return file == path))
        .collect();
    assert!(
        stale.is_empty(),
        "these entries name no release source of this crate, so remove them:\n{}",
        stale.join("\n")
    );
}

/// The scan fires on a planted command and stays quiet for the same sentence built through the builder,
/// so a check that stopped reading or a list that stopped being compared fails here rather than passing every tree.
#[test]
fn the_scan_finds_a_planted_operand_and_passes_a_built_one() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-command-operands");
    crate::checking_the_source_tree_against_the_rules::source_scan_tests::write_tree(
        root.as_path(),
        &[
            (
                "bare.rs",
                "pub fn said(operand: &std::path::Path) -> String {\n    return format!(\"run `rm --recursive {}`\", operand.display());\n}\n",
            ),
            (
                "built.rs",
                "pub fn said(operand: &std::path::Path) -> String {\n    let operand_part: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(operand.as_os_str().as_encoded_bytes());\n    return format!(\"run `rm --recursive {operand_part}`\");\n}\n",
            ),
            (
                "marked.rs",
                "pub fn said(operand: &std::path::Path) -> String {\n    return format!(\"run `rm --recursive -- {}`\", operand.display());\n}\n",
            ),
            ("lib.rs", "pub mod bare;\npub mod built;\npub mod marked;\n"),
        ],
    );
    let found: Vec<String> = findings_in(
        placeholders_no_mark_protects(
            root.as_path(),
            &[
                crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                    "lib.rs",
                ),
            ],
        )
        .expect("the fixture")
        .as_slice(),
        &BTreeMap::new(),
    );
    assert_eq!(
        found,
        vec![String::from(
            "bare.rs: prints 1 placeholder(s) with no mark and no builder and is not on the list"
        )],
        "one command is planted bare, one builds its operand and one writes the mark itself"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A command that prints its program from a name is read too,
/// and the same command through the crate's quoter is not a finding,
/// so the shape that was unread before cannot come back bare.
#[test]
fn the_scan_finds_a_program_word_printed_bare_and_passes_a_quoted_one() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-command-program-word");
    crate::checking_the_source_tree_against_the_rules::source_scan_tests::write_tree(
        root.as_path(),
        &[
            (
                "bare_program.rs",
                "pub fn said(program: &str) -> String {\n    return format!(\"Run `{program} --version`\");\n}\n",
            ),
            (
                "quoted_program.rs",
                "pub fn said(program: &str) -> String {\n    let quoted_program: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(program.as_bytes());\n    return format!(\"Run `{quoted_program} --version`\");\n}\n",
            ),
            ("lib.rs", "pub mod bare_program;\npub mod quoted_program;\n"),
        ],
    );
    let found: Vec<String> = findings_in(
        placeholders_no_mark_protects(
            root.as_path(),
            &[
                crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                    "lib.rs",
                ),
            ],
        )
        .expect("the fixture")
        .as_slice(),
        &BTreeMap::new(),
    );
    assert_eq!(
        found,
        vec![String::from(
            "bare_program.rs: prints 1 placeholder(s) with no mark and no builder and is not on the list"
        )],
        "the program printed from a name is read, and the one the quoter spelled is not a finding"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A file that prints one more placeholder than the list gives it is a finding,
/// so a second bare command cannot ride along beside a listed one.
#[test]
fn a_file_that_prints_more_than_the_list_gives_is_a_finding() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-command-operands-count");
    crate::checking_the_source_tree_against_the_rules::source_scan_tests::write_tree(
        root.as_path(),
        &[(
            "twice.rs",
            "pub fn said(one: &std::path::Path, two: &std::path::Path) -> String {\n    return format!(\"run `rm --recursive {}` and `git worktree remove {}`\", one.display(), two.display());\n}\n",
        )],
    );
    let found: Vec<String> = findings_in(
        placeholders_no_mark_protects(
            root.as_path(),
            &[
                crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                    "twice.rs",
                ),
            ],
        )
        .expect("the fixture")
        .as_slice(),
        &BTreeMap::new(),
    );
    assert_eq!(
        found,
        vec![String::from(
            "twice.rs: prints 2 placeholder(s) with no mark and no builder and is not on the list"
        )],
        "both commands of one file are counted"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A listed file that prints no such placeholder any more is a finding,
/// so the list shrinks when a place is mended rather than keeping a count that excuses nothing.
#[test]
fn a_listed_place_that_is_gone_is_a_finding() {
    let mut allowed: BTreeMap<String, usize> = BTreeMap::new();
    allowed.insert(String::from("moved.rs"), 1);
    let found: Vec<String> = findings_in(&[], &allowed);
    assert_eq!(
        found,
        vec![String::from(
            "moved.rs: the list gives 1 placeholder(s) and the file prints none"
        )],
        "a mended place lowers the list"
    );
}
