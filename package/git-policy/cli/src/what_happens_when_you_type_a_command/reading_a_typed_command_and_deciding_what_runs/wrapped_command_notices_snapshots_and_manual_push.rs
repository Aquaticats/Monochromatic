//! What:
//!  The notices a wrapped command shows before it runs,
//!  and the record of an escape-hatch use:
//!  each backup push failure the service recorded since one was last shown,
//!  the held commits the worktree's records still carry,
//!  and the line that says a discarding form was deliberately let through.
//! Why:
//!  `deciding_what_a_wrapped_command_does.rs` runs the guarded stages in order;
//! these steps stand beside them and decide none of its endings,
//! so they sit in files it uses,
//! and this one holds what a person reads rather than what the command changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recordEscapeUse(stripped, checks); showPushFailures(stripped, checks);
//! ```

use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::LinkedWorktreeDecision;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_record::AuditOutcome;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit::record_audit_with_facts;
/// The form word an audit line carries.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_record::DecidedForm;
/// Standard error as a stream whose whole lines a thread of its own writes,
///  so the command that says one never waits for the reader of it.
/// Why:
///  The notices below are shown before the command runs,
///  on the command's own thread,
///  and a reader of standard error that stopped draining waits in the kernel with no end;
///  a notice is a line a person can live without,
///  and the exit status carries the result
///  (`waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/standard_error_off_the_calling_thread.rs`;
///  issue 6421).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = new StandardErrorOffTheCallingThread();
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::{
    StandardErrorHand,
    StandardErrorOffTheCallingThread,
};
/// The expansion an alias names,
///  which the guard decided on.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::guarded_forwarded_command::GuardedForwarded;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::GitRemoteRecord;
use super::wrapped_command_notices_snapshots_and_manual_push_git_short_name::GitShortName;
/// The two forms that are recorded and never refused.
use crate::running_every_check_in_order::the_built_in_policies::policy_audited::record_audited;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
/// The guarded decision about the command Git will run,
///  resolved once with the guard and the transforms.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::guarded_forwarded;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
/// The questions about a branch's history that decide whether a verdict holds it back,
/// and the lines a command prints from the answers.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::blocked_commit_questions::{
    ContextHistory,
    held_back_lines,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_worktrees::CommitNamer;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::{ORPHAN_NOTICE_DIRECTORY, notice_directory};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_machine_output::is_machine_read;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::{orphaned_push_failures, push_failures_for};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::finish_interrupted_destroys;`
//           imports the finish of a removal a command killed once its destroy happened.
// Why:      The finish stands in the file that owns it; the record of the destroy names it
//           no longer, so every caller names it there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { finishInterruptedDestroys } from '../worktree/worktree_removal_finishes_an_interrupted_destroy';
// ```
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::is_escaped;
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    command_region,
    command_word,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::finish_interrupted_destroys;
/// The rescue of the records a removal would delete,
///  which this file settles before it shows the notices.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::settle_removals;
/// The held commits of the worktree,
///  which this file settles before it shows the notices.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::wrapped_command_notices_snapshots_and_manual_push_the_held_commits::held_push_lines;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_unaccounted::name_unaccounted_trash;
/// What:
///  `OsString` is owned operating-system text of raw bytes.
///  Sibling the reader might expect:
///  `String`,
///  which must be valid UTF-8.
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;
use std::io::Write;
/// Paths of the probe's working directory.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Record a guarded command form that runs because the invocation carries the escape for the linked-worktree-only
///  policy.
/// Why:
///   The policy never runs under its escape,
/// so nothing else would say that a discarding form was deliberately let through;
/// a later loss must be attributable to the escape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordEscapeUse(stripped, checks);
/// ```
pub(crate) fn record_escape_use<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    checks: &mut ShippedChecks<F>,
) {
    if !is_escaped(&stripped.controls, PolicyId::LinkedWorktreeOnly) {
        return;
    }
    // An alias reaches the command Git really runs, so this record names the expansion like the guard does.
    let forwarded: GuardedForwarded = guarded_forwarded(checks);
    let seen: &[OsString] = forwarded.arguments.as_slice();
    let form: DecidedForm = match &forwarded.decision {
        LinkedWorktreeDecision::Pass => return,
        LinkedWorktreeDecision::NeedsEffectiveTarget(command)
        | LinkedWorktreeDecision::WhenDirty(command) => DecidedForm::Guarded(*command),
        // A write to the settings every worktree shares runs under the hatch, and this line is what a later reader
        //  uses to attribute the change to the command that made it.
        LinkedWorktreeDecision::SharedRemote(_) => DecidedForm::SharedRemote,
        // The owner asked for one line for these two recorded forms, and the policy that writes it is skipped under
        //  the hatch: the line is written here instead, with the same facts a run without the hatch would carry.
        LinkedWorktreeDecision::Audited(audited) => {
            if let Ok(location) = checks.facts.location() {
                record_audited(
                    &mut checks.facts,
                    seen,
                    *audited,
                    &location,
                    checks.start_directory.path(),
                );
            }
            return;
        }
    };
    if let Ok(location) = checks.facts.location() {
        record_audit_with_facts(
            &location.identity,
            form,
            AuditOutcome::Hatch,
            seen,
            None,
            &[],
        );
    }
}

/// What:
///  Shows,
/// on standard error,
/// each backup push failure the service recorded since one was last shown and that belongs to this worktree,
/// before the command runs.
/// Why:
///   The service pushes after a commit returned,
/// so the command that made the commit cannot print the failure;
/// the next command in the worktree whose commit it was does,
/// because the records live under that worktree's own Git directory.
///  A command whose output a program reads shows nothing and takes nothing,
/// and neither does a command whose standard error goes nowhere,
/// and neither does a command run where the repository is not found without starting Git.
///  Its worktree's held records are still settled:
/// a record whose command died after it recorded a pass is the only statement that the push may run,
/// and a workflow of scripts types no other kind of command,
/// so leaving the settlement to one leaves an approved push waiting for ever.
/// When nothing failed the check is one directory read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settleHeldPushes(gitDir); if (!isMachineRead(command)) for (const text of takePushFailures(gitDir)) stderr.write(text + '\n');
/// ```
pub(crate) fn show_push_failures<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    checks: &mut ShippedChecks<F>,
) {
    // What: The record a wrapper of an unreleased branch wrote here holds command lines that can carry a password, and this is the
    //  first command that meets it.
    // Why:  Nothing writes or reads it any more (`earlier_push_programs_record`), so removing it is the only way it leaves the disk;
    //  a command whose output a program reads removes it all the same, because a value another program can read is no notice.
    if let Some(git_dir) = checks.facts.known_git_dir() {
        crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::earlier_push_programs_record::remove_what_an_earlier_branch_wrote(
            git_dir.as_path(),
        );
    }
    // A notice is the person's, so a command whose output a program reads shows none and takes none, and neither does a
    //  command whose standard error goes nowhere: a prompt's `status --short --branch 2>/dev/null` takes a record whose
    //  words the kernel threw away, and the record is the person's only statement that the commit is not on the remote.
    //  The held records are not a notice, and the state they settle is not the command's to keep from the repository.
    let silent: bool = is_machine_read(command_word(stripped), command_region(stripped))
        || !crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_a_reader_can_read::standard_error_carries_its_words();
    // The records are the worktree's own, so a notice shows in the worktree whose push failed.
    let Some(git_dir) = checks.facts.known_git_dir() else {
        return;
    };
    // Without a known common directory, the worktree's own Git directory stands in.
    let common_dir: PathBuf = match checks.facts.known_common_dir() {
        Some(known) => known,
        None => git_dir.clone(),
    };
    // The directory every question of this step is asked in: the command's own, or the Git directory when it cannot be read.
    let cwd: PathBuf = match checks.start_directory.path() {
        Some(directory) => directory.to_path_buf(),
        None => git_dir.clone(),
    };
    let context: GitContext = checks.facts.transaction_context();
    // A held worktree whose recorded holders are gone is handed to the commit service again by this command,
    // and a record whose worktree is gone is cleared, even when this command shows nothing.
    let _held_retried: usize =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::retry_held_worktrees_when_holders_gone(
            &context,
            common_dir.as_path(),
        );
    if silent {
        // The lines are the person's, and this command shows none; the settlement is made all the same.
        let _settled: Vec<String> = held_push_lines(git_dir.as_path(), &context, cwd.as_path());
        return;
    }
    // What: One stream for every notice this step says, and each line is handed to the thread that writes it.
    // Why:  A notice shown here is shown on the command's own thread, so a reader that stopped draining would hold the
    //       command; the stream costs it one bound and nothing more.
    let mut notes: StandardErrorOffTheCallingThread<StandardErrorHand> =
        StandardErrorOffTheCallingThread::new();
    // A worktree Git removed took its Git directory along; what it held is shown to whoever asks next. What could not be kept
    //  for the person is said here, each time, until it can be.
    for problem in settle_removals(common_dir.as_path()) {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{problem}");
    }
    // A removal this program began and its process did not finish (its registration outlived its files) is finished here,
    // so the path it used is free again without the person being sent to `git worktree prune`.
    for problem in finish_interrupted_destroys(common_dir.as_path()) {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{problem}");
    }
    // A ZFS clone's removal killed after its head destroy leaves a plan whose head is `gone`, a registration and a
    //  binding, and no next removal can run once the registration is gone, so the tail is finished here without a
    //  person (`finishing_a_zfs_clone_removal`, plan step 16). A repository with no plan costs one `stat`.
    for problem in crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::finish_the_removal_plans_live(
        common_dir.as_path(),
    ) {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{problem}");
    }
    // A subvolume a removal renamed aside is named by a record of its own, which outlives the delete's queue record: a round
    //  that settled that record before the rename, a destroy the kernel refused, and a command killed between the rename and
    //  its repair all leave the directory standing with nothing else naming its delete. This is the command that queues it
    //  again, says why it could not, and stops queueing once the attempts a record may cost have run out.
    let leavings: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leavings_a_command_queues_again::Leavings =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leavings_a_command_queues_again::queue_the_leavings_a_record_no_longer_names(common_dir.as_path());
    if leavings.queued {
        // The wake is the hand-over's own: a record this command queued must not wait for a command nobody runs.
        let _woken: Result<(), String> =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service(
                &context,
                common_dir.as_path(),
            );
    }
    for line in leavings.said {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{line}");
    }
    // A removal a merge handed over that a commit service of an earlier release refused for good is queued once more,
    // because that service could not read the record and nothing else would ever look at it again. The wake is the one
    // a hand-over makes: a record this command queued must not wait for a command nobody runs.
    let requeued: Vec<String> =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::requeue_removals_an_earlier_release_refused(
            common_dir.as_path(),
        );
    if !requeued.is_empty() {
        let _woken: Result<(), String> =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service(
                &context,
                common_dir.as_path(),
            );
    }
    for line in requeued {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{line}");
    }
    // A leftover folder the service compared once and kept is looked at again by this command, and the wake is the
    // hand-over's own: a lookup this command queued must not wait for a command nobody runs.
    let requeued_leftovers: bool =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_requeue::requeue_leftovers_for_a_command(
            &context,
            common_dir.as_path(),
        );
    if requeued_leftovers {
        let _woken: Result<(), String> =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service(
                &context,
                common_dir.as_path(),
            );
    }
    // A removal a merge handed over may have ended with the worktree kept after the worktree's own `.git` file went, and
    //  a registration that is gone is one the requeue above passes over: the record settles `failed`, which nothing else
    //  scans, and a landed worktree's copies of this repository's ignored state then stand at that path for good with no
    //  command ever naming them. This is the step that reads those records and says so once, and it reads the record and
    //  the folder, never the worktree this command runs in.
    // A record goes only after its line reached the stream this command says its words on, so a stream that took no line
    //  leaves the sentence for the next command, and the step keeps the line in the journal besides.
    // A command or service killed between Git's removal and the look after it left a record; the folder is finished now.
    for (target, left) in crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::finish_what_a_kill_left(common_dir.as_path()) {
        // What:     `match` picks the line for what was found; `None` prints nothing.
        // Why:      A folder that was already gone says nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = left === 'finished' ? finishedLine(target) : left.stays;
        // ```
        let line: Option<String> = match left {
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::WhatGitLeft::Nothing => None,
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::WhatGitLeft::Finished => Some(
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::finished_line(target.as_path()),
            ),
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::WhatGitLeft::Stays(report) => Some(report),
        };
        if let Some(said) = line {
            let _written = writeln!(notes, "{said}");
        }
    }
    let answer: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::TheStepsAnswer =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::the_folders_a_failed_removal_left(
            common_dir.as_path(),
            &mut LinesIntoNotes {
                notes: &mut notes,
            },
        );
    // The first command after a failed removal writes the provenance and queues the lookup; its wake lets the
    // service compare the folder without this command waiting for that comparison.
    if answer.queued {
        let _woken: Result<(), String> =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service(
                &context,
                common_dir.as_path(),
            );
    }
    // The trash of the worktree this command runs in is named here when no record accounts for it: an add hands it to the
    // commit service of the repository, whose records live under the common directory, so a trash nothing there accounts for
    // is one no service will empty, and nothing else mentions it.
    // A record that scan writes is work only a woken service looks at, so the scan tells the service exactly as a
    //  hand-over does, once for the command.
    if let Ok(location) = checks.facts.location()
        && let Some(worktree) =
            crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root(&location.identity)
    {
        name_unaccounted_trash(
            common_dir.as_path(),
            worktree,
            &mut notes,
            &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::AskTheService {
                context: &context,
            },
        );
    }
    // The held records are asked first, and whether or not any notice directory exists: a push held by a command that never said
    //  anything is said here, because the record is the only place its state exists, and the line stands while the record does.
    //  A held record whose commit Git already holds in the branch's remote is settled here instead of being named
    //  (`held_push_commit_on_the_remote.rs`).
    for line in held_push_lines(git_dir.as_path(), &context, cwd.as_path()) {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{line}");
    }
    // A branch whose commit a post-commit policy kept local is named here, and the line stands while the commit is on the branch's
    //  way out: the automatic push sends nothing past it, so the person must know which commit holds the branch back and why. Once
    //  the commit is off the way out, or Git already holds it in the branch's remote, the line goes and the push runs whole again.
    let history: ContextHistory<'_> = ContextHistory {
        context: &context,
        cwd: cwd.as_path(),
    };
    for line in held_back_lines(git_dir.as_path(), &history) {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{line}");
    }
    // A push record no service has taken is a queued push that no command has said anything about: the one that left it was
    //  killed before it could, or the service went away before it looked. The record is where that statement lives, and a record
    //  whose commit Git already holds in the branch's remote is settled here instead of named, because the person's own push
    //  may have made it after the record was left.
    let record: GitRemoteRecord<'_> = GitRemoteRecord {
        context: &context,
        cwd: cwd.as_path(),
    };
    for line in crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::queued_push_notices(
        git_dir.as_path(),
        std::time::SystemTime::now(),
        &record,
        &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::AskTheService {
            context: &context,
        },
    ) {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{line}");
    }
    // A relink the commit service gave up on is read here next: its record reached `failed`, which nothing scans, and the
    //  worktree's links still name the checkout the copy came from. The line names the commands that finish it by hand.
    for line in crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(git_dir.as_path()) {
        // A closed terminal is not a reason to stop the command the person asked for.
        let _written = writeln!(notes, "{line}");
    }
    let objects: PathBuf = common_dir.join("objects");
    // The name Git gives the commit in this repository as it is now, asked of Git once per shown notice.
    let abbreviate: GitShortName<'_> = GitShortName {
        context: &context,
        cwd: cwd.as_path(),
        objects: objects.as_path(),
    };
    for notice in &push_notices_for(git_dir.as_path(), common_dir.as_path(), &abbreviate) {
        // A closed terminal is not a reason to stop the command the person asked for, and a record whose words could not be
        //  written stays for the next command.
        let _written = notice.show(&mut notes);
    }
    // A worktree a removal found held is said in one line with its count and the command that lists each holder,
    // and `doctor` has the holders' details.
    let held_left: usize =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::held_worktrees_left(
            common_dir.as_path(),
        );
    if held_left > 0 {
        let line: String =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::held_worktrees_line(
                held_left,
            );
        let _written = writeln!(notes, "{line}");
    }
    // A worktree the commit service kept stands in the repository until the person decides about it, and the decision to
    //  remove it was taken by a merge that has ended: the record is the only thing left that says so, and this is the
    //  command that shows it. It lives in the common Git directory because the worktree it names is still registered, and
    //  a person may never run anything in that worktree again.
    for notice in
        &crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(common_dir.as_path())
    {
        // A closed terminal is not a reason to stop the command the person asked for, and a record whose words could not be
        //  written stays for the next command.
        let _written = notice.show(&mut notes);
    }
    // A proof-refused clone whose worktree is gone is said once, with what is missing and what a person
    //  can do, because the service runs with nobody watching and this is the command that shows it.
    for notice in
        &crate::the_background_commit_helper::settling_a_proof_refused_clone_whose_worktree_is_gone::settling_clone_notices::settling_clone_notices(common_dir.as_path())
    {
        // A closed terminal is not a reason to stop the command the person asked for, and a record whose words could not be
        //  written stays for the next command.
        let _written = notice.show(&mut notes);
    }
    // A worktree the commit service removed after a merge has ended is named on the next command,
    //  as a worktree it kept is, because the merge returned before the examination finished.
    for notice in
        &crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_removed_notices::removed_worktree_notices(common_dir.as_path())
    {
        // A closed terminal is not a reason to stop the command the person asked for, and a record whose words could not be
        //  written stays for the next command.
        let _written = notice.show(&mut notes);
    }
    // A worktree a removal went around is gone from Git's records while what someone else put inside it still stands at the
    //  path, so no later command in that worktree would ever show anything: the record is the only thing that says the path is
    //  still taken and what frees it, and this is the command that shows it.
    for notice in
        &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_records::left_in_place_notices(
            common_dir.as_path(),
        )
    {
        // A closed terminal is not a reason to stop the command the person asked for, and a record whose words could not be
        //  written stays for the next command.
        let _written = notice.show(&mut notes);
    }
    // A leftover folder the service removed was removed with no person watching, so this is the command that says it went.
    // Removals a commit service left because it cannot see every program.
    for notice in
        &crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_waiting_removal_notices::waiting_removal_notices(common_dir.as_path())
    {
        let _written = notice.show(&mut notes);
    }
    for notice in
        &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_notices::leftover_removed_notices(
            common_dir.as_path(),
        )
    {
        // A closed terminal is not a reason to stop the command the person asked for, and a record whose words could not be
        //  written stays for the next command.
        let _written = notice.show(&mut notes);
    }
    // What: The lines the stream still holds and no newline ended are handed over before this step returns.
    // Why:  A notice built without an end would wait in the stream's buffer until the process ended.
    let _flushed = notes.flush();
}

/// What:
///  The failures the service recorded since one was last shown.
/// Why:
///   Each comes with what removes it once its words are out,
/// and when nothing failed the check is two directory reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushNoticesFor(gitDir, commonDir) // take the notices
/// ```
pub(crate) fn push_notices_for(
    git_dir: &Path,
    common_dir: &Path,
    abbreviate: &dyn CommitNamer,
) -> Vec<Notice> {
    let own: bool = notice_directory(git_dir).is_dir();
    let orphaned: bool = common_dir.join(ORPHAN_NOTICE_DIRECTORY).is_dir();
    if !own && !orphaned {
        return Vec::new();
    }
    let mut notices: Vec<Notice> = push_failures_for(git_dir, None, abbreviate);
    notices.extend(orphaned_push_failures(common_dir, abbreviate));
    return notices;
}

/// What:
///  Write each notice line into the command's notice stream.
/// Why:
///  `the_folders_a_failed_removal_left` asks a named type rather than a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LinesIntoNotes { write(line) { return writeln(this.notes, line); } }
/// ```
struct LinesIntoNotes<'notes> {
    notes: &'notes mut StandardErrorOffTheCallingThread<StandardErrorHand>,
}

impl crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::TheLineWriter for LinesIntoNotes<'_> {
    fn write(&mut self, line: &str) -> bool {
        return writeln!(self.notes, "{line}").is_ok();
    }
}

/// Controls for what a command says about a worktree's pushes stay out of the release executable.
#[cfg(test)]
#[path = "wrapped_command_notices_snapshots_and_manual_push_tests.rs"]
mod tests;
