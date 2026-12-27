//! What:
//!  The commits a reference lock keeps off their branch,
//!  said on standard error by the next command of the worktree:
//!  the settlement those commits get,
//!  the lines that name them,
//!  and the name Git gives one of them in this repository.
//! Why:
//!   The record under the worktree's own Git directory is the only place that state exists,
//!  so every command of the worktree settles it,
//!  and the notices that name a push failure read these lines beside their own.
//!  The file stands before the notices' file in the folder's order,
//!  because the notices read the held commits and nothing here reads them back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // showHeldCommits(stripped, checks); heldPushLines(gitDir, context, cwd); commitNameOf(context, held)
//! ```

/// Import standard error as a stream whose whole lines a thread of its own writes,
///  so the command that says one never waits for the reader of it.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::{
    StandardErrorHand,
    StandardErrorOffTheCallingThread,
};
/// Import the record of a push the service has not landed yet,
///  which answers whether Git already holds its commit.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::GitRemoteRecord;
/// Import the one shape of a commit's short name.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name;
/// Import the shipped checks and the facts provider they ask.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Import the Git context every question of this step is asked with.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the words a command carries,
///  and the three questions the notices ask of them.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    command_region,
    command_word,
};
/// Import whether a program reads the command's output,
///  which keeps the words from it.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_machine_output::is_machine_read;
/// What:
///  `std::io::Write` is the trait that gives a stream `write_all` and `flush`,
///  which the `writeln!` macro calls.
///  Its siblings are `Read` and `Seek`,
///  which this file does not use.
/// Why:
///   A notice is written as a whole line,
///  and the macro needs the trait in scope to reach the method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the interface console.error satisfies
/// ```
use std::io::Write;
/// What:
///  `Path` is a borrowed filesystem path of raw OS bytes.
/// Why:
///  Every directory these lines are read from is a Git directory,
///  which is a byte string on a Unix system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving and with path rules.
/// ```
use std::path::Path;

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
pub(super) fn show_held_commits<F: RepositoryFacts>(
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
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Never,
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
            } => lines.extend(held_landed_notice_lines(&context, held, commit, false)),
            crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::LandedTheIndexWaits {
                commit,
            } => lines.extend(held_landed_notice_lines(&context, held, commit, true)),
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
                    crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::after_an_earlier(held),
                    !crate::the_background_commit_helper::landing_commits::held_commit_replay_reads::cannot_be_carried(&context, held),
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

/// What:
///  The lines a command prints when one held commit lands,
///  with the amend note when that commit was an amend that the moved branch made new.
/// Why:
///  "The amend a moved branch makes" promises the line naming the branch,
///  the commit that landed and that the commits already there were left as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldLandedNoticeLines(context, held, commit, waits): string[] { const lines = [landed(held, commit, waits)]; if (wasAmend(context, held)) lines.push(amendNote); return lines; }
/// ```
pub(crate) fn held_landed_notice_lines(
    context: &GitContext,
    held: &crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held,
    commit: &str,
    the_index_waits: bool,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::landed(
        held,
        commit,
        the_index_waits,
    )];
    let new_commit =
        crate::the_background_commit_helper::landing_commits::service_built_checks::read_commit(
            context,
            held.repository.as_path(),
            held.common_dir.as_path(),
            held.new.as_str(),
        );
    let old_commit =
        crate::the_background_commit_helper::landing_commits::service_built_checks::read_commit(
            context,
            held.repository.as_path(),
            held.common_dir.as_path(),
            held.old.as_str(),
        );
    if let (Some(new), Some(old)) = (new_commit, old_commit)
        && !new.parents.contains(&held.old)
        && new.parents == old.parents
    {
        let short = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name(
            context,
            held.repository.as_path(),
            held.common_dir.join("objects").as_path(),
            None,
            commit,
        );
        let note = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::amend_lands_as_new_note(
            held.reference.short().spoken().as_str(),
            short.as_str(),
        );
        lines.push(
            note.trim_start_matches("monochromatic-git-policy-cli: ")
                .to_owned(),
        );
    }
    return lines;
}

/// What:
///  Settles the worktree's held push records and answers the lines to show.
/// Why:
///   Both kinds of command settle from one call,
/// so a silent one cannot settle less than a speaking one,
/// and the remote question and the wake are made the same way for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldPushLines(gitDir, context, cwd) // heldPushNotices with the repository's record and the service's wake
/// ```
pub(super) fn held_push_lines(
    git_dir: &Path,
    context: &GitContext,
    cwd: &Path,
) -> crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::HeldSaid{
    let mut waker = crate::the_background_commit_helper::landing_commits::held_commit_push_release::PushWaker::Service(context);
    crate::the_background_commit_helper::landing_commits::held_commit_push_release::release_pushes_settled_on_branch(
        context,
        git_dir,
        &mut waker,
    );
    let record: GitRemoteRecord<'_> = GitRemoteRecord {
        context,
        cwd,
    };
    return crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices_naming_released(
        git_dir,
        &record,
        &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::AskTheService {
            context,
        },
    );
}

/// The name Git gives the held commit in this repository as it is now.
pub(super) fn commit_name_of(
    context: &GitContext,
    held: &crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held,
) -> String {
    let objects: std::path::PathBuf = held.common_dir.join("objects");
    return short_name(
        context,
        held.repository.as_path(),
        objects.as_path(),
        None,
        held.new.as_str(),
    );
}
