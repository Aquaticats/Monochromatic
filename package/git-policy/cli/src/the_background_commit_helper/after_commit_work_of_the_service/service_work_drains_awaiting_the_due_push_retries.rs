//! What:
//!  The pushes a round runs again because their retry is due,
//!  awaited by a caller that is itself a task of the runtime:
//!  one push per due record,
//!  a notice for the person on each way it can end,
//!  the plan the next try is kept in,
//!  and the programs a record held in memory given up with it.
//! Why:
//!   A push's retry is due when its own plan says so,
//!  and a record nothing will run keeps nothing,
//!  so each way a push ends gives up what its record held.
//!  They live beside the round that drains the queue,
//!  because that file is at the line bound the repository linter enforces (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing/serviceWorkDrainsAwaitingTheDuePushRetries.ts
//! export const runDuePushRetriesAwaiting = async (gitDir, handlers, candidates, replanning) => ...;
//! ```

use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::is_acceptable;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Replanning;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_planned_retry::{
    PlannedRetry,
    keep_the_plan_for_a_record_the_storage_refused,
    outcome_of,
    planned_retry,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_awaited::{
    clear_push_failures_before_awaiting,
    record_push_failure_awaiting,
    record_push_report_awaiting,
    record_push_skip_awaiting,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_cause_line::cause_or_silence;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_failure::{
    PROTECTED_BRANCH_TRIES,
    out_of_tries,
    out_of_tries_words,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::FIRST_PAUSE;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::Due;
use std::path::Path;
use std::time::Duration;
/// The clock that times a try and writes the fields of its line.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::{
    PushStepClock,
    PushTimes,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  Gives up the programs and transport settings the push `due` carries,
///  because that record can no longer run.
/// Why:
///   A due retry runs the plan's own item rather than a claimed record,
/// so it never reaches the settling a claimed push goes through,
/// and nothing else here would give the values up:
/// one of them can hold a password,
/// a plan queues the very same record id,
/// and a record nothing will run keeps nothing (`push_record_waiting_for_its_programs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forgetTheProgramsOf = (due) => forget(due.gitDir, due.item.id());
/// ```
fn forget_the_programs_of(due: &Due) {
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget(
        due.git_dir.as_path(),
        due.item.id().as_str(),
    );
}

/// What:
///  The journal line of one try of a push the plan made that did not land:
/// which try it was and what comes next,
/// then the step fields,
/// then the cause when there is one.
/// Why:
///   A slow try that failed again explains itself from this line,
/// as a landed one does from its own,
/// and the fields are written by the same function on both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineOfATry = (due, cameTo, times, cause) => `the push of ... ${cameTo} ${times.fields()}${cause ? `: ${cause}` : ''}`;
/// ```
fn line_of_a_try(
    due: &Due,
    came_to: &str,
    times: &PushTimes,
    cause: Option<String>,
) -> String {
    // What:     `map_or_else` builds the empty text when there is no cause, and `": "` plus the cause when there is one.
    // Why:      A line with no cause ends at its fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = cause === undefined ? '' : `: ${cause}`;
    // ```
    let tail: String = cause.map_or_else(String::new, |said| return format!(": {said}"));
    return format!(
        "the push of {:?} {} {came_to} {}{tail}",
        due.item.branch_ref,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
            due.item.repository.as_path()
        ),
        times.fields()
    );
}

/// What:
///  Run the pushes that are due again,
/// awaited by a caller that is itself a task of the runtime:
/// one push per due record,
/// a notice
///  for the person on each way it can end,
/// and the plan the next try is kept in.
/// Why:
///   A push starts Git,
/// so it is asked through the handlers' awaited face;
/// what it leaves for the person is a file,
///  so each record is a job of the pool;
/// and the words of a retry are planned by one function the synchronous face uses too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runDuePushRetriesAwaiting(gitDir, handlers, candidates, replanning)
/// ```
pub(crate) async fn run_due_push_retries_awaiting<H: WorkHandlers + Sync + ?Sized>(
    git_dir: &Path,
    handlers: &H,
    candidates: &[Due],
    replanning: &mut Replanning,
) {
    for due in candidates {
        if due.git_dir != git_dir {
            continue;
        }
        let branch: &str = due.item.branch_ref.as_str();
        let commit: &str = due.item.oid.as_str();
        if !is_acceptable(&due.item, git_dir) {
            warn(format!(
                "the push of {branch} {} is not tried again: its repository or branch record is no longer acceptable",
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                    due.item.repository.as_path()
                )
            ).as_str());
            replanning.forget(git_dir, branch).await;
            forget_the_programs_of(due);
            continue;
        }
        let pushing_since: std::time::SystemTime = std::time::SystemTime::now();
        let clock: std::sync::Arc<PushStepClock> = PushStepClock::starting();
        let verdict: Verdict = clock
            .timing(handlers.push_awaiting(std::slice::from_ref(&due.item)))
            .await;
        let times: PushTimes = clock.close();
        match verdict {
            Verdict::Done | Verdict::DoneWithNote(_) => {
                clear_push_failures_before_awaiting(git_dir, branch, pushing_since).await;
                replanning.forget(git_dir, branch).await;
                // The push landed on this plan's last try of the branch, so this record can no longer run and keeps no value. No plan
                //  carries it any more: the file went just above.
                forget_the_programs_of(due);
                log(format!(
                    "the push of {branch:?} {} landed on try {} {}",
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                        due.item.repository.as_path()
                    ),
                    due.attempt + 1,
                    times.fields()
                ).as_str());
            }
            Verdict::Delivered {
                commit: sent,
                said,
            } => {
                // This push landed on the branch's retry plan, so its account is a record the next command shows exactly as the
                //  round's own push leaves one: without it a server's line about a push the service made after a failure would
                //  reach nobody, and nothing makes an accepted push say it again. The step itself says in the journal what it could
                //  not record, with the words.
                if !said.is_empty() {
                    let _recorded: bool =
                        record_push_report_awaiting(git_dir, branch, sent.as_str(), said.as_str())
                            .await
                            .is_ok();
                }
                clear_push_failures_before_awaiting(git_dir, branch, pushing_since).await;
                replanning.forget(git_dir, branch).await;
                // The plan's last try landed the branch, so this record can no longer run and keeps no value.
                forget_the_programs_of(due);
                log(format!(
                    "the push of {branch:?} {} landed on try {} {}",
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                        due.item.repository.as_path()
                    ),
                    due.attempt + 1,
                    times.fields()
                ).as_str());
            }
            Verdict::Retry(text) => {
                // What:
                //  A push the service has given every try it gives a protected-branch refusal is reported as failed,
                //  with what the server
                //  said and how long the tries covered.
                // Why:
                //  That refusal can clear by itself, so it is retried;
                // and a rule of the branch that refuses every push (an unsigned commit on a
                //  branch that requires signatures) refuses every try as well,
                // so the tries end and the branch waits for the person
                //  instead of for ever.
                //  The words are the same whether or not this round keeps a plan,
                // so a drain that reports a retryable failure as failed still names what the server said.
                if out_of_tries(text.as_str(), due.attempt + 1) {
                    let said: String = format!(
                        "{}\n{}",
                        out_of_tries_words(replanning.first.unwrap_or(FIRST_PAUSE)),
                        text
                    );
                    warn(
                        line_of_a_try(
                            due,
                            format!(
                                "failed on try {} of {PROTECTED_BRANCH_TRIES} and needs you",
                                due.attempt + 1
                            )
                            .as_str(),
                            &times,
                            Some(cause_or_silence(text.as_str())),
                        )
                        .as_str(),
                    );
                    // The plan is the only durable record that this push is waiting for the person, so it goes only once the refusal
                    //  is written: a kill between the two would otherwise leave neither the plan nor the notice, nothing would try the
                    //  branch again, and the server's refusal would be said to nobody. A refusal the storage refused stays in the plan
                    //  for a later look, which asks the server again and says the same thing.
                    let recorded: Result<(), String> = record_push_failure_awaiting(
                        git_dir,
                        branch,
                        commit,
                        PushOutcome::Refused,
                        said.as_str(),
                    )
                    .await;
                    match recorded {
                        Ok(()) => {
                            replanning.forget(git_dir, branch).await;
                            // The person must act now, so the plan ends here and this record keeps no value of the command that asked for
                            //  its last try.
                            forget_the_programs_of(due);
                        }
                        Err(reason) => {
                            error(format!(
                                "the failed push of {commit} could not be recorded for the person: {reason}"
                            ).as_str());
                            // The refusal could not be written, so the plan stays: its next look asks the server again and says the same
                            //  thing. It is planned again so that the look comes after a pause and not at once.
                            keep_the_plan_for_a_record_the_storage_refused(
                                git_dir,
                                replanning,
                                due,
                                said.as_str(),
                            )
                            .await;
                        }
                    }
                    continue;
                }
                // The notice says what happens next, so it has to be what this round did: a plan kept, or none at all.
                //  The record's framing follows the same answer, and whether the push was refused or never finished.
                let first_pause: Option<Duration> = replanning.first;
                let planned: Option<PlannedRetry> = match first_pause {
                    Some(pause) => Some(
                        planned_retry(
                            git_dir,
                            replanning,
                            pause,
                            &due.item,
                            due.attempt + 1,
                            text.as_str(),
                        )
                        .await,
                    ),
                    None => None,
                };
                let planned_again: bool = match planned.as_ref() {
                    Some(kept) => kept.kept,
                    None => false,
                };
                // The try's own line: which try failed, what comes next, and where its time went.
                let comes_next: String = match planned.as_ref() {
                    Some(next) => format!(
                        "failed on try {}, try {} follows in {} seconds",
                        due.attempt + 1,
                        due.attempt + 2,
                        next.pause.as_secs()
                    ),
                    None => format!("failed on try {} and is not tried again", due.attempt + 1),
                };
                warn(
                    line_of_a_try(
                        due,
                        comes_next.as_str(),
                        &times,
                        Some(cause_or_silence(text.as_str())),
                    )
                    .as_str(),
                );
                let outcome: PushOutcome = outcome_of(text.as_str(), planned_again);
                let said: String = match planned {
                    Some(kept) => kept.words,
                    None => text,
                };
                let keeps_a_plan: bool = first_pause.is_some();
                if let Err(reason) =
                    record_push_failure_awaiting(git_dir, branch, commit, outcome, said.as_str())
                        .await
                {
                    error(format!(
                        "the failed push of {commit} {} could not be recorded for the person: {reason}",
                        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                            due.item.repository.as_path()
                        )
                    ).as_str());
                }
                // The record goes before the plan's file, as it does for every way a push ends here: a service killed
                //  between the two leaves a plan a later one tries again, never a notice that promises a retry nothing
                //  schedules.
                if !keeps_a_plan {
                    replanning.forget(git_dir, branch).await;
                    // No plan carries this push, so nothing runs its record again and the values of the command that asked for this try
                    //  are given up with it. A kept plan queues this same record id, so that ending alone keeps them.
                    forget_the_programs_of(due);
                }
            }
            Verdict::NoRemoteAtTheAddress {
                address,
                said,
            } => {
                // What:
                //  A plan whose try went to an address that holds no repository ends here, and the person is told once.
                // Why:
                //  A standing plan of such an address spends one try after another for as long as the clone lives, which is
                //  what `DISABLED` cost (issue 6320), and the owner's decision of 2026-11-13 is that it ends on the first
                //  refusal with one line. This is the round that owes the plan its try, so this is where it ends: the record
                //  goes first, then the journal line, then the plan's file, and a storage that refused the record keeps the
                //  plan for a later look.
                let recorded: Result<(), String> =
                    crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_awaited::record_no_remote_at_the_address_awaiting(
                        git_dir,
                        branch,
                        commit,
                        address.as_str(),
                        said.as_str(),
                    )
                    .await;
                if recorded.is_err() {
                    let kept: String = format!(
                        "failed on try {}, and its plan stays for a later look",
                        due.attempt + 1
                    );
                    warn(line_of_a_try(due, kept.as_str(), &times, None).as_str());
                    continue;
                }
                let ended: String =
                    format!("failed on try {} and is not tried again", due.attempt + 1);
                warn(line_of_a_try(due, ended.as_str(), &times, None).as_str());
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_address_that_cannot_be_a_remote::end_the_plan_in_the_journal(
                    branch,
                    commit,
                    due.item.repository.as_path(),
                    address.as_str(),
                    said.as_str(),
                );
                replanning.forget(git_dir, branch).await;
                // No plan carries this push, so nothing runs its record again and the values of the command that asked for this
                //  try are given up with it.
                forget_the_programs_of(due);
            }
            Verdict::Failed(text) => {
                warn(
                    line_of_a_try(
                        due,
                        format!("failed on try {} and needs you", due.attempt + 1).as_str(),
                        &times,
                        Some(cause_or_silence(text.as_str())),
                    )
                    .as_str(),
                );
                // The record of a refusal the person must act on is the last word about this push, so it is written
                //  before the plan's file goes: a kill between the two then leaves the plan, and a later service tries
                //  the push again instead of the person waiting for a try nothing schedules. A record the storage refused
                //  leaves the plan, planned again after a pause, so a later look says the same words and writes them then.
                let recorded: Result<(), String> = record_push_failure_awaiting(
                    git_dir,
                    branch,
                    commit,
                    PushOutcome::Refused,
                    text.as_str(),
                )
                .await;
                match recorded {
                    Ok(()) => {
                        replanning.forget(git_dir, branch).await;
                        // The person must act, so the plan ends here once the refusal is written, and a record no plan carries
                        //  keeps no value.
                        forget_the_programs_of(due);
                    }
                    Err(reason) => {
                        error(format!(
                            "the failed push of {commit} {} could not be recorded for the person: {reason}",
                            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                                due.item.repository.as_path()
                            )
                        ).as_str());
                        keep_the_plan_for_a_record_the_storage_refused(
                            git_dir,
                            replanning,
                            due,
                            text.as_str(),
                        )
                        .await;
                    }
                }
            }
            // No push answers this: it is a removal's answer. The plan stays for another look.
            Verdict::LeftForAServiceThatSees(why) => {
                warn(format!("the push of {branch:?} was not run: {why}").as_str());
            }
            Verdict::Skipped(text) => {
                let nothing_sent: String = format!("sent nothing on try {}", due.attempt + 1);
                if text.is_empty() {
                    let ended: String = format!("{nothing_sent} and is not tried again");
                    log(line_of_a_try(due, ended.as_str(), &times, None).as_str());
                    replanning.forget(git_dir, branch).await;
                    forget_the_programs_of(due);
                    continue;
                }
                // The skip's words go before the plan's file, as every other record of a push's end does here; a storage
                //  that refused them leaves the plan, planned again after a pause, so a later look writes them then.
                let recorded: Result<(), String> =
                    record_push_skip_awaiting(git_dir, branch, commit, text.as_str()).await;
                match recorded {
                    Ok(()) => {
                        let ended: String = format!("{nothing_sent} and is not tried again");
                        log(line_of_a_try(due, ended.as_str(), &times, None).as_str());
                        replanning.forget(git_dir, branch).await;
                        // Nothing ran and no plan carries the push, so the values of the command that asked for this try are given
                        //  up with it.
                        forget_the_programs_of(due);
                    }
                    Err(reason) => {
                        let kept: String =
                            format!("{nothing_sent}, and its plan stays for a later look");
                        warn(line_of_a_try(due, kept.as_str(), &times, None).as_str());
                        error(format!(
                            "the skipped push of {commit} {} could not be recorded for the person: {reason}",
                            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                                due.item.repository.as_path()
                            )
                        ).as_str());
                        keep_the_plan_for_a_record_the_storage_refused(
                            git_dir,
                            replanning,
                            due,
                            text.as_str(),
                        )
                        .await;
                    }
                }
            }
        }
    }
    return;
}
