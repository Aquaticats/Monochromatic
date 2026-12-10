//! What:
//!  Steps of a wrapped command that do not decide its ending:
//! the escape-hatch use record,
//! the push failure notices
//!  shown before the next command,
//! the snapshot taken before a linked worktree is removed,
//! and the preparation of a
//!  manual push.
//! Why:
//!  `wrapped_command.rs` runs the guarded stages in order;
//! these steps stand beside them and depend on none of its
//!  outcome types,
//! so they sit in a file it uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recordEscapeUse(checks); showPushFailures(stripped, checks); snapshotBeforeWorktreeRemoval(stripped, checks); prepareManualPush(...)
//! ```

/// `git add` asks for what it would stage.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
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
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
/// The expansion an alias names,
///  which the guard decided on.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::guarded_forwarded_command::GuardedForwarded;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::GitRemoteRecord;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name;
/// The two forms that are recorded and never refused.
use crate::running_every_check_in_order::the_built_in_policies::policy_audited::record_audited;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
/// The guarded decision about the command Git will run,
///  resolved once with the guard and the transforms.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::guarded_forwarded;
/// What the command offers its content policies.
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use crate::understanding_the_git_command_you_typed::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// The questions about a branch's history that decide whether a verdict holds it back,
/// and the lines a command prints from the answers.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::blocked_commit_questions::{
    ContextHistory,
    held_back_lines,
};
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::why_a_push_scope_is_unknown::ManualPushCause;
use crate::relaying_what_git_writes_while_a_typed_command_runs::the_scope_of_each_update_of_one_typed_push::manual_push_lifecycle::manual_push_scope_with_destination;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_worktrees::CommitNamer;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::{ORPHAN_NOTICE_DIRECTORY, notice_directory};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_machine_output::is_machine_read;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::{orphaned_push_failures, push_failures_for};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    WorktreeIdentity,
    common_directory,
    worktree_root,
};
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
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::{
    settle_removals,
    snapshot_linked_worktrees,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_unaccounted::name_unaccounted_trash;
/// What:
///  `OsString` is owned operating-system text of raw bytes.
///  Sibling the reader might
///       expect:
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
/// so nothing else would say that a discarding form was deliberately let
///  through;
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
/// each backup push failure the service recorded since one was last shown and that belongs to this
///  worktree,
/// before the command runs.
/// Why:
///   The service pushes after a commit returned,
/// so the command that made the commit cannot print the failure;
/// the next
///  command in the worktree whose commit it was does,
/// because the records live under that worktree's own Git directory.
///  A command whose output a program reads shows nothing and takes
///  nothing,
/// and neither does a command whose standard error goes nowhere,
/// and neither does a command run where the repository is not found without starting Git.
///  Its worktree's held records are still settled:
/// a record whose command died after it recorded a pass is
///  the only statement that the push may run,
/// and a workflow of scripts types no other kind of command,
/// so leaving
///  the settlement to one leaves an approved push waiting for ever.
/// When nothing
///  failed the check is one directory read.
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
    // A removal a merge handed over may have ended with the worktree kept after the worktree's own `.git` file went, and
    //  a registration that is gone is one the requeue above passes over: the record settles `failed`, which nothing else
    //  scans, and a landed worktree's copies of this repository's ignored state then stand at that path for good with no
    //  command ever naming them. This is the step that reads those records and says so once, and it reads the record and
    //  the folder, never the worktree this command runs in.
    // A record goes only after its line reached the stream this command says its words on, so a stream that took no line
    //  leaves the sentence for the next command, and the step keeps the line in the journal besides.
    let _answered: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::TheStepsAnswer =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::the_folders_a_failed_removal_left(
            common_dir.as_path(),
            &mut |line: &str| {
                return writeln!(notes, "{line}").is_ok();
            },
        );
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
    // What: The lines the stream still holds and no newline ended are handed over before this step returns.
    // Why:  A notice built without an end would wait in the stream's buffer until the process ended.
    let _flushed = notes.flush();
}

/// What:
///  Settles the worktree's held push records and answers the lines to show.
/// Why:
///   Both kinds of command settle from one call,
/// so a silent one cannot settle less than a speaking one,
/// and the remote
///  question and the wake are made the same way for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldPushLines(gitDir, context, cwd) // heldPushNotices with the repository's record and the service's wake
/// ```
fn held_push_lines(
    git_dir: &Path,
    context: &GitContext,
    cwd: &Path,
) -> Vec<String> {
    let record: GitRemoteRecord<'_> = GitRemoteRecord {
        context,
        cwd,
    };
    return crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices(
        git_dir,
        &record,
        &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::AskTheService {
            context,
        },
    );
}

/// What:
///  Settles the commits a reference lock keeps off their branch,
///  and says what became of them,
///  on standard error.
/// Why:
///   The owner chose "Make it,
/// hold until lock goes" (2026-11-09):
///  the commit is written and kept,
///  the command exits `0`,
///  and the next command that finds the lock gone moves the branch.
///  This is that next command,
///  in every command of the worktree,
///  because the record is the only place the state exists and nothing waits for anything:
///  a lock that still stands costs one look and names the lock,
///  and the count says when held commits are collecting.
///  A command whose output a program reads settles them too,
///  because a script's command is still the next command,
///  and only the words are kept from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [held, settled] of settleHeldCommits(gitDir)) if (!machineRead) console.error(lineOf(held, settled));
/// ```
pub(crate) fn show_held_commits<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    checks: &mut ShippedChecks<F>,
) {
    let Some(git_dir) = checks.facts.known_git_dir() else {
        return;
    };
    let context: GitContext = checks.facts.transaction_context();
    let (settled, damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &context,
        git_dir.as_path(),
        crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::Clearing::Never,
    );
    if settled.is_empty() && damaged.is_empty() {
        return;
    }
    let silent: bool = is_machine_read(command_word(stripped), command_region(stripped));
    let mut lines: Vec<String> = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    for (held, outcome) in &settled {
        match outcome {
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Landed {
                commit,
            } => lines.push(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::landed(
                held, commit, false,
            )),
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::LandedTheIndexWaits {
                commit,
            } => lines.push(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::landed(
                held, commit, true,
            )),
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::AlreadyThere {
                commit,
            } => lines.push(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::already_there(
                held, commit,
            )),
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::WaitsForLocks(standing) => {
                // The settlement names the locks that stand now and can refuse this batch's branch write: a line worded from the
                //  record would name the lock that held the commit, which is often gone by the time this command prints it.
                waiting.push(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::waiting(
                    held,
                    commit_name_of(&context, held).as_str(),
                    standing.as_slice(),
                ));
            }
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Conflicts {
                commit,
                paths,
            } => waiting.push(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::conflicts(
                held,
                commit,
                paths.as_slice(),
            )),
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::Cannot {
                commit,
                because,
            } => waiting.push(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::cannot(
                held,
                commit,
                because.as_str(),
            )),
        }
    }
    if !waiting.is_empty() {
        lines.push(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::heading(waiting.len()));
        lines.extend(waiting);
    }
    if !damaged.is_empty() {
        lines.push(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::unreadable(
            damaged.as_slice(),
        ));
    }
    if silent {
        return;
    }
    // What: One stream for every line this step says, and each line is handed to the thread that writes it.
    // Why:  These lines are said on the command's own thread too, and a reader that stopped draining must cost the command
    //       one bound rather than the command itself.
    let mut notes: StandardErrorOffTheCallingThread<StandardErrorHand> =
        StandardErrorOffTheCallingThread::new();
    for line in lines {
        let _written = writeln!(
            notes,
            "{}: {line}",
            crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::PROGRAM.current
        );
    }
    let _flushed = notes.flush();
}

/// The name Git gives the held commit in this repository as it is now.
fn commit_name_of(
    context: &GitContext,
    held: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held,
) -> String {
    let objects: std::path::PathBuf = held.common_dir.join("objects");
    return crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name(
        context,
        held.repository.as_path(),
        objects.as_path(),
        None,
        held.new.as_str(),
    );
}

/// What:
///  The failures the service recorded since one was last shown.
/// Why:
///   Each comes with what removes it once its words are out,
/// and when nothing failed the check is two
///  directory reads.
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
///  The name Git gives a commit in this repository as it is now,
/// for the failure notices.
/// Why:
///   The notices abbreviate each commit the way Git does at the moment they are shown;
/// the Git context,
/// the directory and the
///  object directory are the state each question needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GitShortName implements CommitNamer { nameOf(commit) { return shortName(context, cwd, objects, undefined, commit); } }
/// ```
struct GitShortName<'a> {
    /// The Git program and the directories the question uses.
    context: &'a GitContext,
    /// The directory the question is asked in.
    cwd: &'a Path,
    /// The repository's object directory.
    objects: &'a Path,
}

impl CommitNamer for GitShortName<'_> {
    fn name_of(
        &self,
        commit: &str,
    ) -> String {
        return short_name(self.context, self.cwd, self.objects, None, commit);
    }
}

/// What:
///  Before `git worktree remove` or `git worktree prune`,
/// copies the records of the linked worktrees into snapshots that
///  survive the removal,
/// keeps the commit of every held batch where a removal cannot reach it,
/// and answers the words that stop the command when one such commit cannot be kept at all.
/// Why:
///   Git deletes a removed worktree's Git directory,
/// and with it the failed pushes nobody was told about and the pushes the
///  service had not run yet;
/// the process is handed to Git,
/// so only a copy made first can keep them.
/// Which worktrees go is
///  decided later,
/// from whether each still exists (`worktree_removal_rescue.rs`).
///  A held commit that no reference of the repository can be made to hold must not reach Git,
/// which would delete the only references that name it
///  (`worktree_removal_held_commits.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (command === 'worktree' && ['remove', 'prune'].includes(region[0])) return await snapshotThenKeep(commonDir);
/// ```
pub(crate) fn snapshot_before_worktree_removal<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    checks: &mut ShippedChecks<F>,
) -> Option<String> {
    if command_word(stripped) != b"worktree" {
        return None;
    }
    let removes: bool = match command_region(stripped).first() {
        Some(word) => matches!(word.as_encoded_bytes(), b"remove" | b"prune"),
        None => false,
    };
    if !removes {
        return None;
    }
    if let Some(common_dir) = checks.facts.known_common_dir() {
        // What: One stream for the words this step says before Git runs, and each line is handed to the thread that writes it.
        // Why:  A record that could not be saved is the person's to know before Git deletes the worktree, and a reader that
        //       stopped draining must not keep the removal from running.
        let mut notes: StandardErrorOffTheCallingThread<StandardErrorHand> =
            StandardErrorOffTheCallingThread::new();
        // A record that could not be saved is lost with the worktree, so the person is told before Git runs.
        for problem in snapshot_linked_worktrees(common_dir.as_path()) {
            // A closed terminal is not a reason to stop the command the person asked for.
            let _written = writeln!(notes, "{problem}");
        }
        // A commit a reference lock holds in a linked worktree is held by that worktree's own Git directory and by a
        //  per-worktree reference, both of which the removal deletes; it is kept where a removal cannot reach it, and the person
        //  is told, before Git runs (`worktree_removal_held_commits.rs`).
        let context: GitContext = checks.facts.transaction_context();
        let kept: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::KeptCommits =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::keep_held_commits(
                common_dir.as_path(),
                &context,
            );
        for said in kept.said {
            let _written = writeln!(
                notes,
                "{}: {said}",
                crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::PROGRAM.current
            );
        }
        let _flushed = notes.flush();
        if !kept.refused.is_empty() {
            // A command that must stop names what it kept and where, whatever the terminal does with the words.
            let mut stderr: String = String::new();
            for refused in kept.refused {
                stderr.push_str(
                    format!(
                        "{}: {refused}\n",
                        crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::PROGRAM.current
                    )
                    .as_str(),
                );
            }
            return Some(stderr);
        }
    }
    return None;
}

/// What:
///  Removes the shadow pool of every worktree Git no longer lists,
///  before the command runs.
/// Why:
///  A worktree removed by a route this program cannot see
/// (`git worktree prune`,
/// a registration deleted by hand)
///  leaves the pool its commits filled,
///  and that pool is named after the worktree's own Git directory:
///  no commit can claim a member once the directory is gone
/// (`shadow_pool.rs`,
/// `sweep_gone_worktrees`).
///  The command is the named event that collects it,
/// so the next command in the repository removes what the prune left,
///  and no timer and no age is needed for a folder that is provably dead.
///  It reads the common directory,
///  the pool folder and the folder of drawn shadows and starts no Git,
///  so a command that has no pool pays two `read_dir`s that find nothing.
///  A folder that cannot be removed is left for the next command:
///  nothing here can fail the command the person asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepShadowPoolsOfGoneWorktrees(checks); // unknown folders and live worktrees stay
/// ```
pub(crate) fn sweep_shadow_pools_of_gone_worktrees<F: RepositoryFacts>(
    checks: &mut ShippedChecks<F>
) {
    let Some(common_dir) = checks.facts.known_common_dir() else {
        return;
    };
    let _removed: Vec<PathBuf> =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_sweeps::sweep_gone_worktrees(common_dir.as_path());
    // What: The finished shadows the service drew ahead of commits and nothing renewed are collected by their age.
    // Why:  A command killed after it was handed one leaves a tree no other rule reaches: a drawn tree is used where it
    //       stands, and the pool's own removal takes the pool's folder and never this one. The command is the named event
    //       that collects it, and a command whose repository has none pays one `read_dir` that finds nothing.
    let _swept: Vec<PathBuf> = crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::sweep_drawn(
        common_dir.as_path(),
        std::time::SystemTime::now(),
    );
}

/// What:
///  The directory a manual push's discovery runs Git in,
///  for the repository shape the invocation selects.
/// Why:
///   Every query of the discovery (`for-each-ref`,
/// `cat-file --batch-check`,
/// `rev-list`) names no repository of its own,
///  so Git resolves the one its working directory is in.
///  A worktree has its top level for that answer;
///  a bare repository has no worktree and is itself the directory whose refs and objects the push publishes,
///  so a push from a bare repository that ran these queries in the process's directory
///  outside every repository
///  failed with `content-unavailable` before it reached Git.
///  Nothing is answered for a command outside every repository:
///  there the process's own directory stands,
/// and Git refuses the push itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = identity.worktreeRoot ?? identity.commonDir ?? undefined;
/// ```
fn manual_push_directory(identity: &WorktreeIdentity) -> Option<&Path> {
    if let Some(root) = worktree_root(identity) {
        return Some(root);
    }
    return common_directory(identity);
}

/// Lifecycle order,
///  fact use and every ending stay out of the release executable.
/// What:
///  Discover the scope of a manual push and hand it to the manual-push stage as its candidates.
/// Why:
///   The stage reads only what the push publishes,
/// and the discovery runs against the repository the
///  command targets,
/// with the invocation's global options and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scope = await manualPushScope({ gitPath, cwd, args }); // then the manual-push stage reads it
/// ```
pub(crate) fn prepare_manual_push<F: RepositoryFacts>(
    checks: &mut ShippedChecks<F>,
    environment: &[(OsString, OsString)],
    post_subcommand: &[OsString],
) -> Result<(), crate::relaying_what_git_writes_while_a_typed_command_runs::the_scope_of_each_update_of_one_typed_push::manual_push_lifecycle::ManualPushFailure>{
    let repository: Option<PathBuf> = match checks.facts.location() {
        Ok(location) => manual_push_directory(&location.identity).map(Path::to_path_buf),
        Err(message) => {
            return Err(crate::relaying_what_git_writes_while_a_typed_command_runs::the_scope_of_each_update_of_one_typed_push::manual_push_lifecycle::ManualPushFailure::step(
                ManualPushCause::SelfExplained,
                message,
            ));
        }
    };
    let context = checks.facts.transaction_context();
    let cwd = match repository {
        Some(directory) => directory,
        None => match checks.start_directory.path() {
            Some(directory) => directory.to_path_buf(),
            None => {
                return Err(crate::relaying_what_git_writes_while_a_typed_command_runs::the_scope_of_each_update_of_one_typed_push::manual_push_lifecycle::ManualPushFailure::step(
                    ManualPushCause::SelfExplained,
                    format!(
                        "the working directory could not be read: {}",
                        checks
                            .start_directory
                            .reason()
                            .unwrap_or("the caller named none")
                    ),
                ));
            }
        },
    };
    let git = PushGit {
        real_git: context.real_git,
        cwd,
        environment: environment_with_overlay(environment, context.overlay.as_slice()),
        // The scope probe is a dry-run push; an upload during it would run before any policy has decided.
        lfs: false,
    };
    let scope = manual_push_scope_with_destination(
        &git,
        context.global_prefix.as_slice(),
        post_subcommand,
    )?;
    let (pushed, destination) = scope;
    checks.candidates = LifecycleContent::Requested(CandidateRequest::Pushed(pushed));
    checks.push_destination = destination;
    return Ok(());
}

/// Controls for what a command says about a worktree's pushes stay out of the release executable.
#[cfg(test)]
#[path = "wrapped_command_notices_snapshots_and_manual_push_tests.rs"]
mod tests;
