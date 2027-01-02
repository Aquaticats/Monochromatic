//! What:
//!  The push of one branch:
//!  the commit the push may send,
//!  the records that hold it back,
//!  and the words each answer of Git and of the server comes to.
//! Why:
//!   A commit is pushed as the branch stands at the moment the push reads it,
//!  never as the newest record the drain claimed,
//!  so no commit the person has not decided on is published before its own gate answered.
//!  Both faces of the push are here,
//!  so the synchronous one cannot answer differently from the awaited one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function pushAwaiting(handlers: GitHandlers, items: WorkItem[]): Promise<Verdict> { /* ... */ }
//! ```

use super::service_work_branch_is_gone::branch_is_gone_words_awaiting;
use super::service_work_branch_questions::{
    branch_exists_awaiting,
    branch_tip_awaiting,
};
use super::service_work_git_handlers::GitHandlers;
use super::service_work_handlers_and_verdicts::WorkHandlers;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::{
    blocked_verdicts,
    undecided_commits,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::pushing_a_landed_commit::AutoPushOutcome;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_awaiting::push_once_awaiting;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// The proof that the address the push went to can never hold a repository,
/// which ends the plan of that branch.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_address_that_cannot_be_a_remote::proved_awaiting;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_failure::{
    final_failure,
    plain_words,
    retried_failure_record,
    unrecognised_rejection,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::{
    TheAnswerOfAJobAwaited,
    run_a_job_awaited_no_longer_than,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::AFTER_COMMIT_STATE_CEILING;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::begin_unfinished_work;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// What:
///  How many pushes this process runs now.
/// Why:
///   The check for a service's own gone worktree waits for a push and for nothing else the service counts
///   as unfinished work for its shutdown,
///  such as the task that removes its note at a stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushesInFlight = () => pushesInFlightCount;
/// ```
static PUSHES_IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

/// The number of pushes starting or running now.
pub(crate) fn pushes_in_flight() -> usize {
    return PUSHES_IN_FLIGHT.load(Ordering::SeqCst);
}

/// What:
///  A push that was started and has not ended or unwound.
/// Why:
///   The count goes down however the push ends,
///  including a cancelled future.
struct PushInFlight;

impl Drop for PushInFlight {
    fn drop(&mut self) {
        PUSHES_IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
    }
}
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

pub(crate) fn push(
    handlers: &GitHandlers,
    items: &[WorkItem],
) -> Verdict {
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(handlers.push_awaiting(items)) {
        Ok(verdict) => verdict,
        // The work did not happen, so the item is tried again rather than reported as a push that failed.
        Err(refusal) => Verdict::Retry(format!("the push could not run: {refusal}")),
    };
}

/// What:
///  The commits of one branch whose gate has not decided and the verdicts a gate kept,
///  read from the worktree and branch the job's state names,
///  undecided first and refused second.
/// Why:
///   A job of the blocking pool takes a state and a plain function;
///  the state owns the path and the branch so the job owns everything it reads.
///  A gate writes its refusal into the held record and its durable verdict record before it gives the held record up
///  (`work_item_holding.rs`,
///  `service_handoff.rs`),
///  so a refusal between these two reads is still in one list:
///  a record still undecided was read in the first,
///  and one already refused is in the second through its verdict record
///  or the refusal its held record states.
fn gate_records_of((work, branch): (PathBuf, String)) -> (Vec<String>, Vec<BlockedVerdict>) {
    let undecided: Vec<String> = undecided_commits(work.as_path(), branch.as_str());
    // A control holds the push here, between the two reads, so a gate can refuse in that window.
    #[cfg(test)]
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::run_on_any_thread(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::between_gate_reads_point(work.as_path()).as_str(),
    );
    let blocked: Vec<BlockedVerdict> = blocked_verdicts(work.as_path());
    return (undecided, blocked);
}

pub(super) fn push_awaiting<'a>(
    handlers: &'a GitHandlers,
    items: &'a [WorkItem],
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return Box::pin(async move {
        // What: Count the whole push, from the LFS upload to the Git push, as unfinished work of the service.
        // Why:  A removed worktree must not end the service between the upload and the push, and a stopping service starts no push.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pushInFlight = beginUnfinishedWork(false, 'a push'); if (!pushInFlight) return retry();
        // ```
        let Ok(_unfinished) = begin_unfinished_work(false, "a push") else {
            return Verdict::Retry(String::from(
                "the push was not started because the service is stopping",
            ));
        };
        PUSHES_IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
        let _push_in_flight: PushInFlight = PushInFlight;
        let Some(newest) = items.last() else {
            return Verdict::Done;
        };
        let git: PushGit = handlers.push_git_awaiting(newest).await;
        // What: A push whose command chose its transport stops here when this service no longer holds that choice, or holds
        //  it as a value this release cannot write in a line (`push_without_its_transport::gone`).
        // Why:  Those settings live only in the memory of the service that received them, so running the push through the
        //  manager's environment would speak a transport nobody asked for; nothing was sent, so the person is told why and
        //  given the command that pushes.
        let held: Option<crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms> =
            crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
                newest.git_dir.as_path(),
                newest.id().as_str(),
            );
        if let Some(gone) =
            crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::push_without_its_transport::gone(held.as_ref(), newest.transport)
        {
            return Verdict::Skipped(
                crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::push_without_its_transport::words(&git, newest, gone).await,
            );
        }
        // The commit this push may send is fixed before the worktree's records are read. Every commit's record is written before its
        //  branch moves, so every commit of the branch at this reading has a record in the reading, while a commit that lands after
        //  it has none; sending the branch's reference instead would publish that later commit before its own gate answered, and that
        //  gate may keep it local.
        let sent_up_to: String = match branch_tip_awaiting(&git, newest.branch_ref.as_str()).await {
            Ok(Some(commit)) => commit,
            Ok(None) => {
                // The branch named no commit at that reading, so nothing of it can be sent: it is either gone, which is said with wherever
                //  the commit still lives, or Git could not be asked, and the push is tried again. Never is the branch's reference sent
                //  instead, because it may name a commit by now.
                return match branch_exists_awaiting(&git, newest.branch_ref.as_str()).await {
                    Ok(Some(false)) => {
                        Verdict::Skipped(branch_is_gone_words_awaiting(&git, newest).await)
                    }
                    Ok(_) => Verdict::Retry(format!(
                        "the commit {} was not pushed: {} named no commit in this repository when the push read it, and the push is tried again",
                        newest.oid, newest.branch_ref
                    )),
                    Err(error) => Verdict::Retry(format!(
                        "the commit {} was not pushed: Git could not be asked whether {} exists in this repository ({error}), and the push is tried again",
                        newest.oid, newest.branch_ref
                    )),
                };
            }
            Err(error) => {
                return Verdict::Retry(format!(
                    "the commit {} was not pushed: Git could not be asked which commit {} names in this repository ({error}), and the push is tried again",
                    newest.oid, newest.branch_ref
                ));
            }
        };
        // The verdicts a post-commit gate kept and the commits whose own gate still runs are the worktree's own records:
        //  they are what makes this push stop before a commit the gate refused or still checks, however far the branch has moved.
        // The undecided records are read before the refused ones, in one job: a gate writes its refusal into the held record and
        //  its durable verdict record before it gives the held record up (`work_item_holding.rs`, `service_handoff.rs`), so a
        //  refusal that lands between the two reads is still in one list. The job of the blocking pool is awaited within the
        //  after-commit work's state ceiling, so a disk or a mount that stopped answering holds neither a runtime worker nor the
        //  push with no end.
        let work: PathBuf = work_directory(newest.git_dir.as_path());
        let branch: String = String::from(newest.branch_ref.as_str());
        let (undecided, blocked): (Vec<String>, Vec<BlockedVerdict>) =
            match run_a_job_awaited_no_longer_than(
                AFTER_COMMIT_STATE_CEILING,
                (work, branch),
                gate_records_of,
            )
            .await
            {
                TheAnswerOfAJobAwaited::Ran((undecided, blocked)) => (undecided, blocked),
                TheAnswerOfAJobAwaited::NotRun => {
                    return Verdict::Retry(format!(
                        "the commit {} was not pushed: the gate records of this worktree could not be read, because no place of the process's blocking pool came within {AFTER_COMMIT_STATE_CEILING:?}. Nothing of this branch was sent, and the push is tried again",
                        newest.oid
                    ));
                }
                TheAnswerOfAJobAwaited::NoAnswer => {
                    return Verdict::Retry(format!(
                        "the commit {} was not pushed: the gate records of this worktree gave no answer within {AFTER_COMMIT_STATE_CEILING:?}, so what a gate decided is not known. Nothing of this branch was sent, and the push is tried again",
                        newest.oid
                    ));
                }
            };
        let mut output: Vec<u8> = Vec::new();
        return match push_once_awaiting(
            &git,
            newest.branch_ref.as_str(),
            sent_up_to.as_str(),
            blocked.as_slice(),
            undecided.as_slice(),
            &mut output,
            handlers.settle_failed_merge_on_a_task,
        )
        .await
        {
            // A skip sent nothing: with words they are told; with none (no upstream and no origin, or a branch with no upstream
            //  whose tip the push remote already holds) there is nothing to back up and nothing to say, but an earlier failure
            //  of the branch is still true.
            Ok(result) if result.outcome == AutoPushOutcome::Skipped => {
                Verdict::Skipped(result.shown)
            }
            // A verdict held the push back: nothing was sent and nothing failed, so the branch is tried again by the retry plan the
            //  service keeps, and the words go to the person's record with the promise that plan keeps.
            Ok(result) if result.outcome == AutoPushOutcome::HeldBack => {
                Verdict::Retry(result.shown)
            }
            Ok(result) if result.exit_code == 0 => {
                // A matching push can carry a sibling the remote refused while this branch arrived: the branch is done, and the
                //  refused sibling is published nowhere, so the journal names it here and the record the next command shows carries
                //  it to the person.
                for line in crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::matching_push_delivered_the_recorded_branch::refused_lines(
                    result.shown.as_str(),
                ) {
                    warn(format!(
                        "a branch of this push was refused and was not published: {line}"
                    ).as_str());
                }
                // A push that exits 0 still holds words the person needs: the server's own `remote:` lines, the account of a
                //  reconcile it made, and the refusal of a remote-tracking reference it could not update, which is the only sign
                //  that the local view stayed behind. The command that ran the push returned long before it ended, so those words
                //  go to a record the next command shows once, which the step that settles this verdict writes. A push that simply
                //  landed says nothing and leaves no record.
                // The record is named for the commit this push sent, never for the newest record the drain claimed: a commit that
                //  landed after that claim is what the push sends (`sent_up_to`, read from the branch), so naming the record for the
                //  claimed commit would overwrite an unread record of that commit with words about another one, and label them as its.
                Verdict::Delivered {
                    commit: sent_up_to,
                    said: result.shown,
                }
            }
            // A branch the person deleted is not there to push, now or ever: nothing was sent, so nothing can pass by waiting, and
            //  the commit is named for the person with wherever it still lives. The repository is asked, never the words of the
            //  output: any program a push runs can print a line about a branch of its own.
            Ok(_result)
                if matches!(
                    branch_exists_awaiting(&git, newest.branch_ref.as_str()).await,
                    Ok(Some(false))
                ) =>
            {
                Verdict::Skipped(branch_is_gone_words_awaiting(&git, newest).await)
            }
            // A conflict, a login the service does not have and a server hook's decline need the person and stop the retry;
            //  every other failure can pass (a stall, the network, an LFS server error, a held lock, a host key this machine
            //  does not know), and the record of one whose words ask something of the person says what to do and that the
            //  service keeps its schedule.
            Ok(result) => match final_failure(result.shown.as_str()) {
                Some(cause) => Verdict::Failed(match plain_words(cause) {
                    Some(words) => format!("{words}\n{}", result.shown),
                    None => result.shown,
                }),
                // What: A failure the three causes above do not explain is asked about the address it went to, before any
                //       try of it is planned.
                // Why:  This release plans no later try for an address that holds no repository, so a plan written for it
                //       would spend one try after another for as long as the clone lives: the address `DISABLED` that rule
                //       `APQ` of `AGENTS.md` sets on a throwaway clone did exactly that, doubling to 600 s with no end
                //       (issue 6320), and the owner's decision of 2026-11-13 is that such a plan ends on the first refusal
                //       with one line, while an address that might come back keeps its retries
                //       (`push_address_that_cannot_be_a_remote`).
                None => {
                    match proved_awaiting(&git, newest.branch_ref.as_str(), result.shown.as_str())
                        .await
                    {
                        // What: The proof travels with the verdict, and the step that settles it writes the record and the
                        //       journal line and ends the plan, so the three are made in one place and in one order.
                        // Why:  A line that said the plan ended before the record that explains it was written would leave
                        //       the person a plan they cannot read the reason for.
                        Some(proof) => Verdict::NoRemoteAtTheAddress {
                            address: String::from(proof.address()),
                            said: result.shown,
                        },
                        None => {
                            // A rejection by the server whose reason is not known is tried again, and named so that it can be learned.
                            if let Some(line) = unrecognised_rejection(result.shown.as_str()) {
                                warn(format!(
                                    "the server rejected the push {} for a reason this release does not know, so it is tried again: {line}",
                                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                                        newest.repository.as_path()
                                    )
                                ).as_str());
                            }
                            Verdict::Retry(retried_failure_record(result.shown.as_str()))
                        }
                    }
                }
            },
            Err(error) => Verdict::Retry(format!("{error}")),
        };
    });
}
