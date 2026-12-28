//! What:
//!  What a landed commit leaves the command to do:
//!  the result it returns,
//!  and the work after the landing,
//!  reported as far as it goes.
//! Why:
//!   Two paths end in a landed commit:
//!  the answer the service sent,
//! and the silence it left after the branch read proved the commit is in the branch.
//! Both report the landing,
//!  hand the after-commit work over and exit 0,
//! so one function builds them and neither can fail a commit that landed
//! (findings 6 of the third review and 3 of the fourth).
//!  A refusal from that work is a warning:
//! the commit is made,
//!  and the owner's rule is that commits never fail.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = theLandedCommit({ invocation, ready, events, commit, firstParent, ... });
//! ```

/// The command being run.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::{
    CommitInvocation,
    TransactionResult,
    TransactionStop,
};
/// The events the result carries.
/// A diagnostics line.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
/// The record of a held commit.
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    self,
};

/// The words a held commit ends with.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words;
/// The commit an amend makes when the branch moved under it.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend_replayed_the_commit_made_again::AmendedCommit;
/// What the branch shows once the service went silent.
use crate::the_background_commit_helper::landing_commits::service_branch_shows::{
    the_silent_service_after_a_prepare,
    the_silent_service_with_no_commit_to_look_for,
};
/// How to reach the service.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig;
/// The result and the after-commit work.
/// What the service path returns:
/// the transaction result for the lifecycle,
/// and the handoff when the commit landed.
pub struct ServiceCommit {
    /// What the policies and the landing came to.
    pub result: TransactionResult,
    /// How to leave the after-commit work for the service;
    /// absent when nothing landed.
    pub handoff: Option<ServiceHandoff>,
}

/// Standard error as a stream whose lines a thread of their own writes.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::{
    StandardErrorHand,
    StandardErrorOffTheCallingThread,
};
/// The commit the service built from the request,
/// when it did.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::Embedded;
/// The look for the commit a request that was already sent made,
/// and the record of a commit the same request left held behind a reference lock.
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::service_commit_looking_for_what_landed::{
    LookForWhatLanded,
    a_held_batch_of,
    looking_for_what_landed,
};
/// The landing report.
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::service_commit_requests_and_landing_report::report_landing;
/// The after-commit work handed to the service.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_handoff::ServiceHandoff;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
/// The words of a failure.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
/// What:
///  What a read of the branch after a lost answer came to:
///  the commit is there,
///  is not there,
///  or could not be told.
/// Why:
///  A closed connection keeps its own words only where the branch could not be told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WhatTheBranchShows } from './service_messages_the_failures_a_person_can_meet';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::WhatTheBranchShows;
/// The prepared commit and what it came to.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::{
    NativeInputs,
    Ready,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HAND_OVER_GREETING_WAIT;
/// The Git the short name of a held commit is asked for.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// A path on the filesystem.
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Everything a commit that landed still needs,
/// gathered so the answer that landed and the silence that ended in one take the same path.
pub(crate) struct LandedAftermath<'landed> {
    /// The command being run.
    pub(crate) invocation: &'landed CommitInvocation<'landed>,
    /// What the preparation came to.
    pub(crate) ready: &'landed Ready,
    /// The events the preparation captured,
    /// which the result carries.
    pub(crate) events: Vec<crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent>,
    /// The native inputs of the command.
    pub(crate) native_inputs: &'landed NativeInputs,
    /// The commit the command prepared,
    /// and nothing for a commit the service builds itself from the request.
    pub(crate) commit: Option<&'landed str>,
    /// The branch value it was made on.
    pub(crate) first_parent: String,
    /// A typed message that was saved and used.
    pub(crate) fixed_message: Option<&'landed PathBuf>,
    /// The commit the service built from the request,
    /// when it did.
    pub(crate) embedded_in_use: Option<&'landed Embedded>,
    /// The amend this commit was,
    /// when the branch moved and its changes became a new commit on top of it.
    pub(crate) amended_as_new: Option<&'landed AmendedCommit>,
    /// Commits earlier attempts prepared and left behind.
    pub(crate) unlanded: &'landed [String],
    /// The identity the request was sent with,
    /// which names its batch in the service's journal.
    pub(crate) request_id: &'landed str,
    /// The journal folder of the worktree's service,
    /// nothing when the environment names no state folder or the Git directory no instance.
    pub(crate) journal: Option<&'landed Path>,
    /// How to reach the service afterwards.
    pub(crate) config: ClientConfig,
}

/// What:
///  The command's result for a commit that landed,
/// with the work after it reported as far as it goes.
/// Why:
///   A commit the branch shows as made is a landed commit even when its answer never arrived,
/// and the work after a landing is reported by one function for either path,
/// so neither can fail a commit that landed
/// (findings 6 of the third review and 3 of the fourth).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = theLandedCommit(input);
/// ```
pub(crate) fn the_landed_commit(input: LandedAftermath<'_>) -> ServiceCommit {
    // A commit the service builds itself has no commit of its own to name, so the branch value it was made on stands in.
    let commit: String = input
        .commit
        .unwrap_or(input.ready.base.as_str())
        .to_string();
    report_after_a_landing(report_landing(
        input.invocation,
        input.ready,
        input.native_inputs,
        commit.as_str(),
        input.first_parent.as_str(),
        input.fixed_message,
        input.embedded_in_use,
        input.amended_as_new,
        input.unlanded,
    ));
    let handoff: ServiceHandoff = ServiceHandoff {
        // What: The work after a landing is woken with the hand-over's own greeting bound, never with the wait the commit's own
        //       request is granted.
        // Why:  The push and upkeep records are written before the wake, and the service that answered this commit is running, so
        //       a greeting that does not come within that bound is a service that stopped after answering: the commit landed, and
        //       its command must not hold the person for a start it does not need (`wait_ceilings.rs`,
        //       `HAND_OVER_GREETING_WAIT`).
        config: ClientConfig {
            started_by_this_command: false,
            start_wait: HAND_OVER_GREETING_WAIT,
            start_ceiling: HAND_OVER_GREETING_WAIT,
            ..input.config
        },
        repository: input.ready.repository.clone(),
        git_dir: input.native_inputs.capture.layout.git_dir.clone(),
        reference: input.ready.reference.clone(),
        parent: input.first_parent,
    };
    let result: TransactionResult = TransactionResult {
        events: input.events,
        exit_code: 0,
        landed_oid: Some(commit),
        uses_lfs: input.ready.uses_lfs,
    };
    return ServiceCommit {
        result,
        handoff: Some(handoff),
    };
}

/// What:
///  What the command does when the service answered with a failure:
///  the landed commit when a bounded look finds the commit the request made or the branch shows it was made,
///  and the failure's words otherwise.
/// Why:
///   An answer that was lost is not proof that the service never took the request:
/// the audit of service restarts saw "this commit was not made ... Nothing in the repository changed"
/// while the commit was on the branch,
/// and the honest "not known" while the service landed it seconds later.
/// The journal names the commit the request's batch made or is making,
/// so one bounded look turns both into the true answer,
/// and a landed commit is never reported as a failure
/// (findings 6 of the third review and 3 of the fourth).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterASilentOrFailedService(failure, placed);
/// ```
pub(crate) fn after_a_silent_or_failed_service(
    failure: ClientFailure,
    placed: LandedAftermath<'_>,
) -> Result<ServiceCommit, TransactionStop> {
    // The failures a lost answer leaves: the service went silent, or it broke the connection after the request was written.
    let found: Option<String> = match failure {
        ClientFailure::ServiceSilent | ClientFailure::MayNotHaveLanded => {
            looking_for_what_landed(LookForWhatLanded {
                context: placed.invocation.context,
                cwd: placed.invocation.cwd,
                journal: placed.journal,
                id: placed.request_id,
                wait: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOKING_FOR_A_LANDED_COMMIT,
            })
        }
        _ => None,
    };
    if let Some(commit) = found {
        // The commit is made: the command reports the landing and succeeds, whatever the answer said.
        let mut landed: LandedAftermath<'_> = placed;
        landed.commit = Some(commit.as_str());
        return Ok(the_landed_commit(landed));
    }
    // The service made the commit and held it behind a reference lock, and only its answer was lost: the branch cannot show
    //  the commit while the lock stands, so the look above finds nothing, and the record of the hold is what says it was made.
    //  A received `held` answer exits 0, so this one does too (`held_commit_record.rs`, "Commits should never fail.").
    if matches!(
        failure,
        ClientFailure::ServiceSilent | ClientFailure::MayNotHaveLanded
    ) && let Some(journal) = placed.journal
        && let Some(held) = a_held_batch_of(
            journal,
            placed.native_inputs.capture.layout.git_dir.as_path(),
            placed.request_id,
        )
    {
        let ending: ServiceCommit =
            the_held_ending(placed.invocation.context, placed.invocation.cwd, &held);
        return Ok(ending);
    }
    // A commit the person interrupted is not made, and the command ends as the signal ends it: the words say what became of the
    //  commit, and the shell reports the death an interrupted native Git reports (`commit_command.rs`, `report_stop`).
    if let crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure::Interrupted {
        signal,
        sender,
        ..
    } = failure
    {
        return Err(TransactionStop::EndedBySignal {
            signal,
            sender,
            message: render(&failure),
        });
    }
    let worded: Option<ClientFailure> = match failure {
        // What: Both lost answers read the branch: the commit this command prepared where it prepared one, and where the
        //       service makes the commit itself, whether the branch still ends where it did. `matches!` answers whether the
        //       failure is the closed connection, and `if` on a match arm accepts that arm only when it is true.
        // Why:  The command says by itself whether the commit landed. A closed connection the branch cannot settle keeps its
        //       own words, which claim nothing about a silence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = commit ? afterAPrepare(commit) : withNoCommit(base);
        // const worded = read?.shows === 'unread' && failure === 'mayNotHaveLanded' ? failure : read;
        // ```
        ClientFailure::ServiceSilent | ClientFailure::MayNotHaveLanded => {
            let read: Option<ClientFailure> = match placed.commit {
                Some(_) => the_silent_service_after_a_prepare(
                    placed.invocation.context,
                    placed.invocation.cwd,
                    &placed.ready.reference,
                    placed.commit,
                ),
                None => the_silent_service_with_no_commit_to_look_for(
                    placed.invocation.context,
                    placed.invocation.cwd,
                    &placed.ready.reference,
                    placed.ready.base.as_str(),
                ),
            };
            match read {
                Some(ClientFailure::ServiceSilentAfterPreparing {
                    shows: WhatTheBranchShows::Unread,
                }) if matches!(failure, ClientFailure::MayNotHaveLanded) => Some(failure),
                settled => settled,
            }
        }
        other => Some(other),
    };
    let Some(reported) = worded else {
        // The branch holds the commit this command prepared, so the commit was made, and the command succeeds.
        return Ok(the_landed_commit(placed));
    };
    return Err(crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::client_stop(reported));
}

/// What:
///  The result a commit the service made and held behind a reference lock ends with,
///  and the words said about it.
/// Why:
///   The branch has not moved,
///  so nothing landed,
///  and the commit is kept:
///  the person is told what it waits for and which command clears the lock,
///  exactly as the answer that was lost would have said,
///  and the command exits `0`,
///  which a control reads through the result without a command and its preparation
///  (`service_landed_aftermath_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${PROGRAM}: ${heldAnswer(held, shortName(held.new), heldCount)}`); return { exitCode: 0, handoff: undefined }
/// ```
pub(crate) fn the_held_ending(
    context: &GitContext,
    cwd: &Path,
    held: &Held,
) -> ServiceCommit {
    let objects: PathBuf = held.common_dir.join("objects");
    let short: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name(
        context,
        cwd,
        objects.as_path(),
        None,
        held.new.as_str(),
    );
    let waiting: usize = held_commit_record::list(held.git_dir.as_path()).0.len();
    let words: String = held_commit_words::answer(
        held,
        short.as_str(),
        waiting,
        crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::after_an_earlier(held),
        !crate::the_background_commit_helper::landing_commits::held_commit_replay_reads::cannot_be_carried(context, held),
    );
    // What: The held commit's words go to the thread that writes standard error.
    // Why:  The exit status already says the result, and a reader that stopped draining must not
    //       keep the commit's own answer from returning.
    let mut notes: StandardErrorOffTheCallingThread<StandardErrorHand> =
        StandardErrorOffTheCallingThread::new();
    let _written = writeln!(
        notes,
        "{}: {words}",
        crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::PROGRAM.current
    );
    return ServiceCommit {
        result: TransactionResult {
            events: Vec::new(),
            exit_code: 0,
            landed_oid: None,
            uses_lfs: false,
        },
        handoff: None,
    };
}

/// What:
///  Take the work a landed commit leaves behind as far as it goes,
/// and report a refusal as a warning.
/// Why:
///   The commit landed,
/// and the owner's rule is that commits never fail:
/// so one function reports the work after a landing for both the acknowledged landing and the silence that ended in one,
/// and neither can turn a refusal into the command's failure (finding 3 of the fourth review).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reportAfterALanding(reportLanding(...));
/// ```
fn report_after_a_landing(reported: Result<(), TransactionStop>) {
    let Err(stop) = reported else {
        return;
    };
    return match stop {
        TransactionStop::NativeExit(code) => warn(
            "serviceCommit",
            format!("the commit landed and the work after it exited {code}").as_str(),
        ),
        TransactionStop::Message(words) => warn(
            "serviceCommit",
            format!("the commit landed and the work after it failed: {words}").as_str(),
        ),
        TransactionStop::Failed {
            code,
            message,
        } => warn(
            "serviceCommit",
            format!("the commit landed and the work after it failed ({code:?}): {message}")
                .as_str(),
        ),
        TransactionStop::EndedBySignal {
            signal,
            ..
        } => warn(
            "serviceCommit",
            format!("the commit landed and the work after it was interrupted by signal {signal}")
                .as_str(),
        ),
        TransactionStop::Client(failure) => warn(
            "serviceCommit",
            format!(
                "the commit landed and the work after it failed ({}): {}",
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_failure::failure_code(&failure),
                crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure)
            )
            .as_str(),
        ),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_landed_aftermath_tests.rs"]
mod tests;
