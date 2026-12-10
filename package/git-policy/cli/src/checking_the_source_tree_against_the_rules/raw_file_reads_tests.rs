//! The ban on reading a file with a call that can wait:
//! no release file outside `waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/plain_file.rs` reads a file with `std::fs::read` or
//! `std::fs::read_to_string`,
//! and every site that still does is on a list that only shrinks,
//! each entry naming the class whose reason keeps it.
//! Why:
//!  Opening a named pipe for reading waits for a writer that may never come,
//!  and a plain read of a path a person or another program can replace with a pipe holds a wrapped command
//!  for ever with nothing said
//!  (issue 6415 held `git status` at a pipe in a record folder,
//!  and the same shape held a commit at `--pathspec-from-file`).
//!  The reader that cannot wait exists (`waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/plain_file.rs`):
//!  it opens with `O_NONBLOCK | O_NOFOLLOW`,
//!  takes the type from the open handle and reads to the caller's bound,
//!  so a name swapped for a pipe between a look and a read cannot redirect or hold it.
//!  A check that only named the folders moved so far (`records_read_without_blocking_tests.rs`) cannot see
//!  a new raw read of a Git directory,
//!  so this one names the calls themselves and holds today's sites in a list that may only shrink
//!  (item 2 of `doc/debt-ledger-2026-11-25.md`).

/// Path values.
use std::path::Path;

/// The words that decide which files the module tree compiles for release alone,
/// so a new binary or test target is covered through the manifest rather than a second list.
use super::release_sources_in;
/// The shared scan base:
/// the crate root record,
/// the roots `Cargo.toml` lists,
/// the source root and a fixture writer.
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::CrateRoot;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
    write_tree,
};

/// The two calls that open a file and read it whole,
/// as a line spells them,
/// and the whole of what this check refuses.
///  The first names the text reader and the second the byte reader;
/// `fs::read(` is the tail of `std::fs::read(` and of a bare `fs::read(`,
/// and it is not a prefix of the other,
/// so counting both counts each call once.
const CALLS_THAT_CAN_WAIT: &[&str] = &["fs::read_to_string(", "fs::read("];

/// The one file that may make those calls,
/// by its path relative to the source root.
///  It is the reader this check exists to point at,
/// so a change that reads a file inside it is the reader's own business and not a bypass.
const THE_PLAIN_FILE_READER: &str = "waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/plain_file.rs";

/// One class of raw read that stays,
/// and the reason the reader that cannot wait is not used there.
///  A list entry names one of these classes,
/// so no entry is left without a reason,
/// and a class no entry names is reported as stale.
const KEPT_CLASSES: &[(&str, &str)] = &[
    (
        "system",
        "the kernel or the operating system's own installation writes this name (a `/proc` or `/sys` fact, the mount \
         table, this boot's id, this machine's id, a cgroup file), so no person or program chooses to put a pipe there",
    ),
    (
        "own-record",
        "this wrapper wrote the file into a folder of its own, and the worst a pipe at that name does is lose a record \
         it owns; a later round moves these. A record a command's own start reads is never this class: a pipe there \
         holds every command, so such a read goes through `waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/plain_file.rs` and \
         `records_read_without_blocking_tests` refuses a waiting read of those folders",
    ),
    (
        "git-directory",
        "Git wrote the file into a Git directory, or the wrapper wrote it beside one, so a pipe there breaks Git before \
         it breaks the wrapper, and native Git waits on it the same way; a later round moves these",
    ),
    (
        "person-path",
        "a path the person or the person's project holds (a configuration file, a file in a checkout, a program on the \
         machine), which the person's own command line or configuration names",
    ),
];

/// The sites that still make one of the two calls,
/// as `(path relative to the source root, how many calls, the class that keeps them)`.
///  A count is exact:
///  a file that gains one fails this check until the entry is raised,
///  which no class's reason allows,
///  and a file that loses one fails until the entry is lowered,
///  so the list can only shrink.
///  A file whose kept sites belong to two classes appears twice,
/// and the calls its entries give add up to the calls it makes.
const KEPT_SITES: &[(&str, usize, &str)] = &[
    (
        "making_and_mounting_a_worktree_clone/the_account_companion_of_the_zfs_add/companion_settings.rs",
        1,
        "system",
    ),
    (
        "reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/private_copy_of_the_index.rs",
        1,
        "own-record",
    ),
    (
        "a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/conclusion_cleanup.rs",
        2,
        "own-record",
    ),
    (
        "running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/may_a_fix_change_an_unselected_file.rs",
        1,
        "person-path",
    ),
    (
        "waits_logs_names_and_checksums_used_everywhere/adding_the_lines_of_an_earlier_log_to_the_current_log/the_lines_of_a_log_compared_and_appended.rs",
        1,
        "own-record",
    ),
    (
        "the_doctor_report_of_your_setup/checking_that_your_setup_works/doctor_filesystem_the_host_facts.rs",
        1,
        "system",
    ),
    (
        "waits_logs_names_and_checksums_used_everywhere/the_chain_of_starts_and_the_cached_git_version/started_as_git_the_process_chain.rs",
        2,
        "system",
    ),
    (
        "names_kept_from_the_earlier_release/telling_whether_an_earlier_commit_service_still_runs/earlier_service_command_line_read.rs",
        1,
        "system",
    ),
    (
        "the_background_commit_helper/landing_commits/held_commit_settle_the_intent_of_a_batch.rs",
        2,
        "own-record",
    ),
    (
        "waits_logs_names_and_checksums_used_everywhere/the_proof_that_says_which_process_holds_a_lock/service_index_identity.rs",
        1,
        "system",
    ),
    (
        "waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/is_the_new_index_the_live_one.rs",
        2,
        "git-directory",
    ),
    (
        "the_background_commit_helper/the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives/service_land_finish.rs",
        1,
        "own-record",
    ),
    (
        "the_background_commit_helper/landing_commits/service_land_objects_of_batch.rs",
        2,
        "own-record",
    ),
    (
        "asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/service_message.rs",
        1,
        "person-path",
    ),
    (
        "the_background_commit_helper/landing_commits/service_rules_precompile.rs",
        2,
        "own-record",
    ),
    (
        "the_background_commit_helper/landing_commits/service_scratch_ref_marker_of_a_batch.rs",
        1,
        "own-record",
    ),
    (
        "waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence.rs",
        1,
        "system",
    ),
    (
        "waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/index_lock_holder_words.rs",
        1,
        "system",
    ),
    (
        "converting_the_main_checkout/single_owner_claim.rs",
        1,
        "system",
    ),
    (
        "running_the_real_git_program/clearing_leftover_reference_locks/judging_one_reference_lock.rs",
        1,
        "system",
    ),
    (
        "merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_editor.rs",
        1,
        "own-record",
    ),
    (
        "merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_kept_copies.rs",
        1,
        "own-record",
    ),
    (
        "combining_two_versions_of_the_same_file/rerunning_a_merge_word_by_word/merge_second_pass_finish_stops.rs",
        1,
        "git-directory",
    ),
    (
        "running_every_check_in_order/putting_the_corrected_files_of_a_fix_into_the_worktree/putting_corrections_into_the_private_index.rs",
        1,
        "git-directory",
    ),
    (
        "running_every_check_in_order/the_built_in_policies/direct_fix_install_journal.rs",
        2,
        "own-record",
    ),
    (
        "running_every_check_in_order/the_built_in_policies/direct_fix_install_judging.rs",
        1,
        "person-path",
    ),
    (
        "reading_what_git_saved_on_disk/reading_saved_commits_and_files/the_object_database.rs",
        1,
        "git-directory",
    ),
    (
        "running_the_real_git_program/deciding_without_git_whether_a_marker_name_may_exist/sequencer_marker.rs",
        1,
        "git-directory",
    ),
    (
        "rules_about_what_a_command_may_do/checking_the_repository_link/repository_move_freeze.rs",
        1,
        "own-record",
    ),
    (
        "rules_about_what_a_command_may_do/checking_the_repository_link/repository_link_probe.rs",
        1,
        "person-path",
    ),
    (
        "waits_logs_names_and_checksums_used_everywhere/reading_paths_and_listening_sockets_from_the_machine/earlier_unix_sockets_that_listen.rs",
        2,
        "system",
    ),
    (
        "the_background_commit_helper/landing_commits/service_journal_records_read_from_the_journal.rs",
        4,
        "own-record",
    ),
    (
        "the_background_commit_helper/landing_commits/service_journal_record_age.rs",
        1,
        "own-record",
    ),
    (
        "a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/shadow_pool_member.rs",
        1,
        "person-path",
    ),
    (
        "reviewing_landed_commits_against_standards/standards_review_append.rs",
        2,
        "own-record",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_mount_calls.rs",
        1,
        "system",
    ),
    (
        "linux_file_and_disk_calls/file_operations_that_never_follow_a_link/fs_beneath_mount_facts.rs",
        1,
        "system",
    ),
    (
        "converting_the_main_checkout/subvolume_lock.rs",
        1,
        "own-record",
    ),
    (
        "waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/file_steps_that_report_why_they_failed.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_clone_block_cloning.rs",
        1,
        "system",
    ),
    (
        "extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_write.rs",
        2,
        "git-directory",
    ),
    (
        "extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore.rs",
        1,
        "git-directory",
    ),
    (
        "extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_ladder_target_conversion_agreement.rs",
        1,
        "person-path",
    ),
    (
        "extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_process_inside.rs",
        2,
        "system",
    ),
    (
        "extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_snapshot_source.rs",
        1,
        "git-directory",
    ),
    (
        "extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/worktree_trash_exclude_line.rs",
        1,
        "git-directory",
    ),
    (
        "extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_preflight.rs",
        1,
        "system",
    ),
    (
        "extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_route_steps_snapshot_and_capture.rs",
        1,
        "git-directory",
    ),
    (
        "making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/plan_folder_read.rs",
        1,
        "own-record",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/process_session_record.rs",
        1,
        "system",
    ),
    (
        "making_and_mounting_a_worktree_clone/attaching_a_zfs_clone_folder/attached_mount_identity.rs",
        1,
        "system",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_probe_record.rs",
        1,
        "system",
    ),
    (
        "the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_probe_record.rs",
        1,
        "own-record",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/reading_and_writing_the_record_of_an_owed_snapshot_cleanup/origin_cleanup_reading.rs",
        1,
        "own-record",
    ),
    (
        "the_link_between_a_worktree_and_its_git_registration/the_pointer_a_prune_keeps/pointer_restore.rs",
        1,
        "own-record",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/settling_the_records_of_a_zfs_clone/settling_removals.rs",
        1,
        "own-record",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/settling_the_records_of_a_zfs_clone/settling_slot.rs",
        1,
        "own-record",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/cancelling_a_zfs_clone_removal/the_reversing_request.rs",
        1,
        "system",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/cancelling_a_zfs_clone_removal/the_staged_state.rs",
        1,
        "system",
    ),
    (
        "removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/unmount_request.rs",
        1,
        "system",
    ),
    (
        "making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/staging_calls.rs",
        3,
        "system",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_interrupted_add_settlement.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_interrupted_checkout.rs",
        2,
        "person-path",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_journal.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_records_that_name_a_worktree.rs",
        2,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_owed_copy_records.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_owed_taking.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_source_still_being_filled.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_claim_held_by_a_command.rs",
        2,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_stage_claim_owed_copy_elsewhere.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_claim_record.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_made_object.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_swapped_add_settlement.rs",
        1,
        "own-record",
    ),
    (
        "extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_copy_unfilled_record_reading.rs",
        1,
        "own-record",
    ),
];

/// What:
///  `fn calls_on_a_line(line: &str) -> usize` counts the calls one line makes,
///  of both words in `CALLS_THAT_CAN_WAIT` together.
/// Why:
///  Two calls on one line are two reads,
///  and a count per line would let a second one in beside the first for free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callsOnALine(line: string): number { let n = 0; for (const call of CALLS) { for (const at of line.matchAll(call)) n++ } return n }
/// ```
fn calls_on_a_line(line: &str) -> usize {
    let mut counted: usize = 0;
    for call in CALLS_THAT_CAN_WAIT {
        // The part of the line the search has not read, so one call is counted once and the text before it is not read again.
        let mut remaining: &str = line;
        loop {
            // Where the next call of this word starts, or nothing when the rest of the line holds none.
            let Some(place) = remaining.find(call) else {
                break;
            };
            counted += 1;
            remaining = &remaining[place + call.len()..];
        }
    }
    return counted;
}

/// What:
///  `fn calls_in(text: &str) -> usize` counts the calls a file's text makes,
///  leaving out any line that begins as a comment.
/// Why:
///  A comment or a doc comment names a call without making one,
///  and a line-at-a-time cut at a leading `//` is exact for a file whose comments stand on their own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = text.split('\n').filter((line) => !line.trimStart().startsWith('//')).reduce((n, line) => n + callsOnALine(line), 0)
/// ```
fn calls_in(text: &str) -> usize {
    let mut counted: usize = 0;
    for line in text.lines() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        counted += calls_on_a_line(line);
    }
    return counted;
}

/// What:
///  `fn counts_in(root, roots) -> Result<Vec<(String, usize)>, String>` is every release file that makes a
///  call that can wait,
///  with how many it makes.
/// Why:
///  Both halves of the check read one measurement,
///  so a file it cannot read stops it rather than passing as a file with no calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counts = releaseSources(root).map((p) => [p, callsIn(readFileSync(p))]).filter(([, n]) => n > 0)
/// ```
fn counts_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<(String, usize)>, String> {
    let mut found: Vec<(String, usize)> = Vec::new();
    for path in release_sources_in(root, roots)? {
        if path == THE_PLAIN_FILE_READER {
            continue;
        }
        let text: String = std::fs::read_to_string(root.join(path.as_str()))
            .map_err(|error| return format!("cannot read {path}: {error}"))?;
        let counted: usize = calls_in(text.as_str());
        if counted > 0 {
            found.push((path, counted));
        }
    }
    return Ok(found);
}

/// What:
///  `fn listed() -> Vec<(String, usize)>` is `KEPT_SITES` keyed by file,
///  the calls of a file's entries added up.
/// Why:
///  A file whose sites belong to two classes appears twice in the list,
///  and the question the check asks of a file is about all of its calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = new Map<string, number>(); for (const [p, n] of KEPT_SITES) listed.set(p, (listed.get(p) ?? 0) + n)
/// ```
fn listed() -> Vec<(String, usize)> {
    let mut added: Vec<(String, usize)> = Vec::new();
    for &(path, count, _class) in KEPT_SITES {
        // Whether an earlier entry of the same file took this one's calls.
        let mut took_it: bool = false;
        for (named, total) in added.iter_mut() {
            if named == path {
                *total += count;
                took_it = true;
                break;
            }
        }
        if !took_it {
            added.push((String::from(path), count));
        }
    }
    added.sort();
    return added;
}

/// What:
///  `fn findings_in(root, roots, allowed) -> Result<Vec<String>, String>` is every release file whose calls
///  differ from what `allowed` gives it,
///  and every entry of `allowed` that no file answers.
/// Why:
///  One body answers both directions a drift can take,
///  and the check's own fixtures call it with a list they write,
///  so the counting and the comparison are shown to work on a tree that is not this crate's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = countsIn(root); const allowed = new Map(entries); return [...drift, ...entries.filter(([p]) => !found.has(p))]
/// ```
fn findings_in(
    root: &Path,
    roots: &[CrateRoot],
    allowed: &[(String, usize)],
) -> Result<Vec<String>, String> {
    let counted: Vec<(String, usize)> = counts_in(root, roots)?;
    let mut findings: Vec<String> = Vec::new();
    for (path, calls) in counted.iter() {
        let allowed_here: usize = allowed
            .iter()
            .find(|(named, _total)| return named == path)
            .map(|(_named, total)| return *total)
            .unwrap_or(0);
        if *calls == allowed_here {
            continue;
        }
        if allowed_here == 0 {
            findings.push(format!(
                "{path}: makes {calls} call(s) that can wait and is not on the list"
            ));
        } else {
            findings.push(format!(
                "{path}: the list gives {allowed_here} call(s) and the file makes {calls}"
            ));
        }
    }
    for (path, allowed_here) in allowed {
        if counted.iter().any(|(named, _calls)| return named == path) {
            continue;
        }
        findings.push(format!(
            "{path}: the list gives {allowed_here} call(s) and the file makes none"
        ));
    }
    return Ok(findings);
}

/// The findings in this crate's own sources.
fn findings() -> Vec<String> {
    return findings_in(&source_root(), &real_roots(), &listed()).expect("the crate's sources");
}

/// Nothing outside the plain-file reader reads a file with a call that can wait.
#[test]
fn no_release_file_outside_the_plain_file_reader_makes_a_call_that_can_wait() {
    let found: Vec<String> = findings();
    assert!(
        found.is_empty(),
        "opening a named pipe for reading waits for a writer that may never come, so a file is read through \
         `crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file` (`read_plain_file`, `read_plain_text`, `read_plain_text_at`), which opens without blocking, \
         takes the type from the open handle and reads to a bound; a site that must stay goes on `KEPT_SITES` under the \
         class whose reason keeps it, and the list only shrinks (item 2 of `doc/debt-ledger-2026-11-25.md`):\n{}",
        found.join("\n")
    );
}

/// Every class an entry names carries a reason,
/// and a class no entry names is stale.
#[test]
fn every_listed_class_carries_a_reason_and_keeps_a_site() {
    let unused: Vec<String> = KEPT_CLASSES
        .iter()
        .filter(|(class, _why)| {
            return !KEPT_SITES
                .iter()
                .any(|(_path, _count, named)| return named == class);
        })
        .map(|(class, _why)| return String::from(*class))
        .collect();
    assert!(
        unused.is_empty(),
        "these classes keep no site, so remove them from `KEPT_CLASSES`:\n{}",
        unused.join("\n")
    );
    let unreasoned: Vec<String> = KEPT_SITES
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
    let sources: Vec<String> =
        release_sources_in(&source_root(), &real_roots()).expect("the crate's sources");
    let stale: Vec<String> = listed()
        .into_iter()
        .filter(|(path, _total)| return !sources.iter().any(|file| return file == path))
        .map(|(path, total)| return format!("{path}: {total}"))
        .collect();
    assert!(
        stale.is_empty(),
        "these entries name no release source of this crate, so remove them:\n{}",
        stale.join("\n")
    );
}

/// The scan fires on a planted read and stays quiet for the same module reading through `plain_file`,
/// so a check that stopped reading or a list that stopped being compared fails here rather than passing every tree.
#[test]
fn the_scan_finds_a_planted_read_and_passes_a_plain_one() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-raw-file-reads");
    write_tree(
        root.as_path(),
        &[
            (
                "raw.rs",
                "pub fn read(path: &std::path::Path) -> Vec<u8> {\n    return std::fs::read(path).unwrap_or_default();\n}\n",
            ),
            (
                "plain.rs",
                "pub fn read(path: &std::path::Path) -> Vec<u8> {\n    return crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path, \
                 crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT).unwrap_or_default();\n}\n",
            ),
            (
                "commented.rs",
                "// A comment that names std::fs::read(path) is not a call.\npub fn read() -> usize {\n    return 0;\n}\n",
            ),
            (
                "lib.rs",
                "pub mod commented;\npub mod plain;\npub mod raw;\n",
            ),
        ],
    );
    let found: Vec<String> = findings_in(
        root.as_path(),
        &[
            crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                "lib.rs",
            ),
        ],
        &[],
    )
    .expect("the fixture");
    assert_eq!(
        found,
        vec![String::from(
            "raw.rs: makes 1 call(s) that can wait and is not on the list"
        )],
        "one read is planted and one reads a plain file"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A file that makes one more call than the list gives it is a finding,
/// so a second read cannot ride along beside a listed one.
#[test]
fn a_file_that_makes_more_calls_than_the_list_gives_is_a_finding() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-raw-file-reads-count");
    write_tree(
        root.as_path(),
        &[(
            "twice.rs",
            "pub fn read(path: &std::path::Path) -> usize {\n    let first: usize = std::fs::read(path).unwrap_or_default().len();\n    \
             let second: usize = std::fs::read(path).unwrap_or_default().len();\n    return first + second;\n}\n",
        )],
    );
    let allowed: Vec<(String, usize)> = vec![(String::from("twice.rs"), 1)];
    let found: Vec<String> = findings_in(
        root.as_path(),
        &[
            crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                "twice.rs",
            ),
        ],
        &allowed,
    )
    .expect("the fixture");
    assert_eq!(
        found,
        vec![String::from(
            "twice.rs: the list gives 1 call(s) and the file makes 2"
        )],
        "both calls of one file are counted"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A listed file that makes no call any more is a finding,
/// so the list shrinks when a site is moved rather than keeping a count that excuses nothing.
#[test]
fn a_listed_site_that_is_gone_is_a_finding() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-raw-file-reads-gone");
    write_tree(
        root.as_path(),
        &[(
            "moved.rs",
            "pub fn read(path: &std::path::Path) -> Vec<u8> {\n    return crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path, \
             crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT).unwrap_or_default();\n}\n",
        )],
    );
    let allowed: Vec<(String, usize)> = vec![(String::from("moved.rs"), 1)];
    let found: Vec<String> = findings_in(
        root.as_path(),
        &[
            crate::checking_the_source_tree_against_the_rules::source_scan_tests::release_root(
                "moved.rs",
            ),
        ],
        &allowed,
    )
    .expect("the fixture");
    assert_eq!(
        found,
        vec![String::from(
            "moved.rs: the list gives 1 call(s) and the file makes none"
        )],
        "a moved site lowers the list"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
